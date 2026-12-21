// SPDX-License-Identifier: Apache-2.0
//! Fill reflected transforms and detail coordinates in their original order.
//! The RT depth pass visits only blades within range. Its scratch space is
//! bounded by one shader block, independent of the size of the grass patch.
#![forbid(unsafe_code)]
use crate::graphics::{
    shaders::draw_capacity,
    transform::{M, V, V4},
};
use std::cell::Cell;

thread_local! {static SPARE:Cell<Vec<u8>>=const {Cell::new(Vec::new())};}

pub(super) struct Layout {
    pub bytes: i32,
    pub maximum: usize,
    pub fields: [Option<usize>; 2],
    pub limit: i32,
}

impl Layout {
    pub(super) fn submit(
        &self,
        transforms: &[M],
        coords: &[V4],
        near: Option<(V, f32)>,
        mut draw: impl FnMut(&[u8], usize),
    ) {
        let size = draw_capacity(self.bytes, self.maximum, self.fields, self.limit);
        let len = transforms.len().min(coords.len());
        if size == 0 || len == 0 {
            return;
        }
        let mut bytes = SPARE.take();
        bytes.resize(self.bytes as usize, 0);
        let [mat, uv] = self.fields;
        if let Some(([x, y, z], range)) = near {
            let mut used = 0;
            for (m, t) in transforms.iter().zip(coords) {
                let [dx, dy, dz] = [m[12] - x, m[13] - y, m[14] - z];
                if !(dx * dx + dy * dy + dz * dz <= range * range) {
                    continue;
                }
                if let Some(start) = mat {
                    let offset = start + used * 64;
                    bytes[offset..offset + 64].copy_from_slice(bytemuck::bytes_of(m));
                }
                if let Some(start) = uv {
                    let offset = start + used * 16;
                    bytes[offset..offset + 16].copy_from_slice(bytemuck::bytes_of(t));
                }
                used += 1;
                if used == size {
                    draw(&bytes, used);
                    used = 0;
                }
            }
            if used > 0 {
                draw(&bytes, used);
            }
        } else {
            for (m, t) in transforms[..len]
                .chunks(size)
                .zip(coords[..len].chunks(size))
            {
                if let Some(start) = mat {
                    bytes[start..][..size_of_val(m)].copy_from_slice(bytemuck::cast_slice(m));
                }
                if let Some(start) = uv {
                    bytes[start..][..size_of_val(t)].copy_from_slice(bytemuck::cast_slice(t));
                }
                draw(&bytes, m.len());
            }
        }
        SPARE.set(bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn near_and_full_batches_keep_coordinates_paired_in_either_field_order() {
        let mut transforms = vec![[0.; 16]; 11];
        let mut coords = vec![[0.; 4]; 11];
        for (i, m) in transforms.iter_mut().enumerate() {
            m[12] = i as f32;
            coords[i][1] = i as f32 + 10.;
        }
        for (a, b) in [(0, 192), (48, 0)] {
            let layout = Layout {
                bytes: 240,
                maximum: 256,
                fields: [Some(a), Some(b)],
                limit: 200,
            };
            for near in [None, Some(([5., 0., 0.], 3.))] {
                let mut seen = vec![];
                layout.submit(&transforms, &coords, near, |bytes, count| {
                    assert!(count <= 3);
                    for i in 0..count {
                        let read =
                            |at: usize| f32::from_ne_bytes(bytes[at..at + 4].try_into().unwrap());
                        let x = read(a + i * 64 + 48);
                        assert_eq!(read(b + i * 16 + 4), x + 10.);
                        seen.push(x as i32);
                    }
                });
                let expected = if near.is_some() { 2..9 } else { 0..11 };
                assert_eq!(seen, expected.collect::<Vec<_>>());
            }
        }
    }

    #[test]
    fn malformed_fields_and_incomplete_pairs_cannot_escape_their_slices() {
        let mut l = Layout {
            bytes: 80,
            maximum: 80,
            fields: [Some(0), Some(60)],
            limit: 2,
        };
        l.submit(&[[1.; 16]], &[[2.; 4]], None, |_, _| {
            panic!("overlapping fields")
        });
        l.fields[1] = Some(64);
        let mut drawn = 0;
        l.submit(&[[1.; 16]; 9], &[[2.; 4]; 3], None, |_, n| drawn += n);
        assert_eq!(drawn, 3);
    }
}
