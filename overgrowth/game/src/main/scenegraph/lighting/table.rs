//! Pack the shader's two interleaved lookups followed by two variable-length
//! lists. Items within a cell are newest first, as in the original head lists.
// SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
use super::bounds::Grid;

const INDEX_BITS: u32 = 24;
const MAX_OFFSET: u32 = (1 << INDEX_BITS) - 1;
const MAX_PER_CELL: u32 = u8::MAX as u32;

#[derive(Default)]
pub(super) struct Table {
    previous: Vec<Grid>,
    pub pending: Vec<Grid>,
    shape: [u32; 3],
    split: usize,
    pub words: Vec<u32>,
    written: Vec<u8>,
    pub light_start: u32,
    pub clipped: usize,
}

fn visit(bounds: Grid, [w, _, d]: [u32; 3], kind: usize, mut f: impl FnMut(usize)) {
    let [x0, x1, y0, y1, z0, z1] = bounds;
    for y in y0..y1 {
        for x in x0..x1 {
            let first = ((y * w + x) * d + z0) as usize;
            for cell in first..first + (z1 - z0) as usize {
                f(2 * cell + kind);
            }
        }
    }
}

impl Table {
    /// Only the projection intervals and their order affect this table.
    /// Material data and the view's uniform block can change independently.
    pub fn encode(&mut self, shape: [u32; 3], split: usize) -> Option<()> {
        if self.shape == shape
            && self.split == split
            && self.pending == self.previous
            && !self.words.is_empty()
        {
            return Some(());
        }
        let [width, height, depth] = shape;
        let cells = width.checked_mul(height)?.checked_mul(depth)?;
        // A malformed viewport must not drive a multi-gigabyte allocation.
        if cells == 0 || cells > MAX_OFFSET || split > self.pending.len() {
            return None;
        }
        self.shape = [0; 3];
        self.clipped = 0;
        let header = cells as usize * 2;
        self.words.clear();
        self.words.resize(header, 0);
        let (decals, lights) = self.pending.split_at(split);
        let batches = [decals, lights];
        for (kind, items) in batches.iter().enumerate() {
            for &bounds in *items {
                let [x0, x1, y0, y1, z0, z1] = bounds;
                if x0 >= x1 || x1 > width || y0 >= y1 || y1 > height || z0 >= z1 || z1 > depth {
                    return None;
                }
                visit(bounds, shape, kind, |i| self.words[i] += 1);
            }
        }
        let mut offsets = [0u32; 2];
        for pair in self.words.chunks_exact_mut(2) {
            for (word, start) in pair.iter_mut().zip(&mut offsets) {
                if *start > MAX_OFFSET {
                    return None;
                }
                let count = (*word).min(MAX_PER_CELL);
                self.clipped += (*word - count) as usize;
                *word = (count << INDEX_BITS) | *start;
                *start += count;
            }
        }
        let light_start = header + offsets[0] as usize;
        self.words.resize(light_start + offsets[1] as usize, 0);
        self.written.clear();
        self.written.resize(header, 0);
        let (lut, lists) = self.words.split_at_mut(header);
        let (first, second) = lists.split_at_mut(offsets[0] as usize);
        for (kind, (items, list)) in batches.into_iter().zip([first, second]).enumerate() {
            // Never wrap a count into adjacent bits. On an overfull cell
            // retain its newest 255 contributions, keeping other cells intact.
            for (id, &bounds) in items.iter().enumerate().rev() {
                visit(bounds, shape, kind, |i| {
                    let n = &mut self.written[i];
                    if *n != u8::MAX {
                        list[(lut[i] & MAX_OFFSET) as usize + *n as usize] = id as u32;
                        *n += 1;
                    }
                });
            }
        }
        self.light_start = light_start as u32;
        self.shape = shape;
        self.split = split;
        std::mem::swap(&mut self.previous, &mut self.pending);
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Independent gather-per-cell oracle for the shader wire format.
    fn original(shape: [u32; 3], boxes: &[Grid], split: usize) -> (Vec<u32>, u32) {
        let [w, h, d] = shape;
        let mut words = vec![];
        let mut lists = [vec![], vec![]];
        for y in 0..h {
            for x in 0..w {
                for z in 0..d {
                    for (k, items) in [&boxes[..split], &boxes[split..]].iter().enumerate() {
                        let start = lists[k].len();
                        for (idx, &[l, r, b, t, n, f]) in items.iter().enumerate().rev() {
                            if (l..r).contains(&x) && (b..t).contains(&y) && (n..f).contains(&z) {
                                lists[k].push(idx as u32);
                                if lists[k].len() == start + 255 {
                                    break;
                                }
                            }
                        }
                        words.push(start as u32 | ((lists[k].len() - start) as u32) << 24);
                    }
                }
            }
        }
        words.append(&mut lists[0]);
        let start = words.len();
        words.append(&mut lists[1]);
        (words, start as u32)
    }

    #[test]
    fn flat_tables_match_the_original_for_empty_mixed_and_moving_views() {
        let mut table = Table::default();
        let mut seed = 57u32;
        let mut next = |limit: u32| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) % limit
        };
        for count in 0..92 {
            let shape = [1 + next(17), 1 + next(9), 1 + next(16)];
            let split = next(count + 1) as usize;
            let mut boxes = vec![];
            for _ in 0..count {
                let [x, y, z] = shape.map(&mut next);
                boxes.push([
                    x,
                    x + 1 + next(shape[0] - x),
                    y,
                    y + 1 + next(shape[1] - y),
                    z,
                    z + 1 + next(shape[2] - z),
                ]);
            }
            let (reference, start) = original(shape, &boxes, split);
            for _ in 0..2 {
                table.pending.clone_from(&boxes);
                table.encode(shape, split).unwrap();
                assert_eq!(table.words, reference);
                assert_eq!(table.light_start, start);
            }
        }
    }

    #[test]
    fn overflow_and_bad_ranges_do_not_corrupt_nearby_cells() {
        let mut table = Table::default();
        let mut boxes = vec![[0, 1, 0, 1, 0, 1]; 300];
        boxes.push([0, 2, 0, 1, 0, 1]);
        table.pending = boxes.clone();
        table.encode([2, 1, 1], 301).unwrap();
        assert_eq!(table.clipped, 46);
        assert_eq!(table.words, original([2, 1, 1], &boxes, 301).0);
        table.pending = boxes;
        assert_eq!(table.encode([1, 1, 1], 301), None);
        assert_eq!(table.encode([u32::MAX, u32::MAX, 16], 301), None);
        table.encode([2, 1, 1], 301).unwrap();
        assert_eq!(table.clipped, 46);
    }
}
