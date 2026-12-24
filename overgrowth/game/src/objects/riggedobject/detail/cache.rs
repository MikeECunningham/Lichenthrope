// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! The original version 11 format starts at an unaligned offset. Validate
//! one immutable snapshot, including every child morph, before allocating
//! any model IDs. An incomplete or outdated entry is an ordinary miss.
#![forbid(unsafe_code)]

use std::{fs::File, io::Read, path::Path};

pub(super) const VERSION: i32 = 11;
pub(super) struct Body<'a> {
    pub positions: &'a [[u8; 4]],
    pub weights: &'a [[u8; 16]],
    pub bones: &'a [[u8; 16]],
    pub uvs: &'a [[u8; 4]],
    pub faces: &'a [[u8; 4]],
}
pub(super) struct Shape<'a> {
    pub positions: &'a [[u8; 4]],
    pub uvs: &'a [[u8; 4]],
    pub moved: &'a [[u8; 4]],
    pub shifted: &'a [[u8; 4]],
}
pub(super) struct Mesh<'a> {
    pub bodies: [Body<'a>; 3],
    pub shapes: Vec<Shape<'a>>,
}

struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take<const N: usize>(&mut self, n: usize) -> Option<&'a [[u8; N]]> {
        let (data, rest) = self.0.split_at_checked(n.checked_mul(N)?)?;
        self.0 = rest;
        Some(data.as_chunks::<N>().0)
    }
    fn count(&mut self, max: usize) -> Option<usize> {
        let n = usize::try_from(i32::from_ne_bytes(self.take(1)?[0])).ok()?;
        (n <= max).then_some(n)
    }
    fn body(&mut self, indices: usize) -> Option<Body<'a>> {
        let n = self.count(indices)?;
        let positions = self.take(n * 3)?;
        let weights = self.take(n)?;
        let bones = self.take(n)?;
        let uvs = self.take(n * 2)?;
        let triangles = self.count(indices / 3)?;
        let faces = self.take(triangles * 3)?;
        if faces.iter().any(|v| u32::from_ne_bytes(*v) as usize >= n) {
            return None;
        }
        Some(Body {
            positions,
            weights,
            bones,
            uvs,
            faces,
        })
    }
    fn changes(&mut self, n: usize) -> Option<&'a [[u8; 4]]> {
        // Live animation consumes only the sparse lists. Dense flags are
        // temporary scratch for generating these lists on a cache miss.
        self.take::<1>(n)?;
        let len = self.count(n)?;
        let indices = self.take(len)?;
        let mut min = 0;
        for word in indices {
            let index = u32::from_ne_bytes(*word) as usize;
            if !(min..n).contains(&index) {
                return None;
            }
            min = index + 1;
        }
        Some(indices)
    }
}

pub(super) fn load(path: &Path, indices: usize, targets: usize) -> Option<Vec<u8>> {
    let file = File::open(path).ok()?;
    let size = usize::try_from(file.metadata().ok()?.len()).ok()?;
    // A reduction starts from the expanded triangle list. Even a model
    // consisting entirely of UV seams cannot produce more vertices than
    // source indices. Bound reads by the actual asset, never a file count.
    let per_level = indices.checked_mul(56)?.checked_add(8)?;
    let per_shape = indices.checked_mul(30)?.checked_add(8)?;
    let max = per_level
        .checked_add(per_shape.checked_mul(targets)?)?
        .checked_mul(3)?
        .checked_add(10)?;
    if !(34..=max).contains(&size) {
        return None;
    }
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(size).ok()?;
    file.take(size as u64).read_to_end(&mut bytes).ok()?;
    (bytes.len() == size).then_some(bytes)
}

pub(super) fn parse(
    bytes: &[u8],
    checksum: u16,
    indices: usize,
    roots: usize,
    targets: usize,
) -> Option<Mesh<'_>> {
    let mut r = Reader(bytes);
    if i32::from_ne_bytes(r.take(1)?[0]) != VERSION || u16::from_ne_bytes(r.take(1)?[0]) != checksum
    {
        return None;
    }
    let bodies = [r.body(indices)?, r.body(indices)?, r.body(indices)?];
    if r.count(roots)? != roots || targets < roots {
        return None;
    }
    let mut shapes = Vec::with_capacity(targets * 3);
    for _ in 0..targets {
        for body in &bodies {
            let n = body.weights.len();
            shapes.push(Shape {
                positions: r.take(n * 3)?,
                uvs: r.take(n * 2)?,
                moved: r.changes(n)?,
                shifted: r.changes(n)?,
            });
        }
    }
    r.0.is_empty().then_some(Mesh { bodies, shapes })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Vec<u8> {
        let mut v = VERSION.to_ne_bytes().to_vec();
        v.extend(123u16.to_ne_bytes());
        for _ in 0..3 {
            v.extend(3i32.to_ne_bytes());
            v.extend([0; 3 * 52]);
            for word in [1i32, 0, 1, 2] {
                v.extend(word.to_ne_bytes());
            }
        }
        v.extend(1i32.to_ne_bytes());
        for _ in 0..6 {
            v.extend([0; 3 * 20]);
            for _ in 0..2 {
                v.extend([1, 0, 1]);
                for word in [2i32, 0, 2] {
                    v.extend(word.to_ne_bytes());
                }
            }
        }
        v
    }
    #[test]
    fn every_truncation_and_a_changed_child_tree_are_misses() {
        let v = sample();
        let mesh = parse(&v, 123, 3, 1, 2).unwrap();
        assert_eq!(mesh.shapes.len(), 6);
        assert_eq!(mesh.shapes[5].shifted[1], 2i32.to_ne_bytes());
        for n in 0..v.len() {
            assert!(parse(&v[..n], 123, 3, 1, 2).is_none(), "{n}");
        }
        assert!(parse(&v, 123, 3, 1, 1).is_none());
        assert!(parse(&v, 123, 3, 2, 2).is_none());
        assert!(parse(&v, 222, 3, 1, 2).is_none());
    }
    #[test]
    fn reject_out_of_range_faces_counts_and_morph_indices() {
        let v = sample();
        for (at, value) in [
            (6, i32::MAX),
            (6, -1),
            (10 + 156, 2),
            (10 + 156 + 4, 3),
            (v.len() - 12, -1),
            (v.len() - 4, 3),
            (v.len() - 4, 0),
        ] {
            let mut bad = v.clone();
            bad[at..at + 4].copy_from_slice(&value.to_ne_bytes());
            assert!(parse(&bad, 123, 3, 1, 2).is_none(), "{at}");
        }
    }
}
