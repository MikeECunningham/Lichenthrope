//
// Copyright (c) 2009-2010 Mikko Mononen memon@inside.org
//
// This software is provided 'as-is', without any express or implied
// warranty.  In no event will the authors be held liable for any damages
// arising from the use of this software.
// Permission is granted to anyone to use this software for any purpose,
// including commercial applications, and to alter it and redistribute it
// freely, subject to the following restrictions:
// 1. The origin of this software must not be misrepresented; you must not
//    claim that you wrote the original software. If you use this software
//    in a product, an acknowledgment in the product documentation would be
//    appreciated but is not required.
// 2. Altered source versions must be plainly marked as such, and must not be
//    misrepresented as being the original software.
// 3. This notice may not be removed or altered from any source distribution.
//
//! Altered Rust translation of the Recast operations used by Overgrowth.
//! Coordinates use x,z for the horizontal grid, y for elevation. Every
//! stage processes cells in row order, then bottom to top within a cell.
//! This ordering matters for floor selection and region IDs on stacked maps.
mod area;
mod contour;
mod detail;
mod mesh;
mod regions;
mod solid;
pub(crate) use detail::Detail;
pub(crate) use mesh::Mesh;
pub(crate) use solid::Solid;

type V = [f32; 3];
pub(crate) const WALKABLE: u8 = 63;
const NONE: u8 = 63;
const DIRECTIONS: [(i32, i32); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

#[derive(Clone, Copy, Debug)]
pub(crate) struct Grid {
    pub width: usize,
    pub depth: usize,
    pub low: V,
    pub high: V,
    pub size: f32,
    pub rise: f32,
}
impl Grid {
    fn index(&self, x: i32, z: i32) -> Option<usize> {
        if x < 0 || z < 0 || x as usize >= self.width || z as usize >= self.depth {
            return None;
        }
        Some(x as usize + z as usize * self.width)
    }
    /// Match DIRECTIONS. Compute the side boundaries once per solid
    /// column. After compaction a floor link already encodes validity.
    fn neighbors(&self, column: usize) -> [Option<usize>; 4] {
        let x = column % self.width;
        [
            (x != 0).then(|| column - 1),
            (column < self.width * (self.depth - 1)).then(|| column + self.width),
            (x + 1 < self.width).then(|| column + 1),
            (column >= self.width).then(|| column - self.width),
        ]
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Floor {
    pub y: u16,
    pub region: u16,
    pub links: [u8; 4],
    pub clearance: u8,
    pub area: u8,
}

#[derive(Default, Clone, Copy, Debug)]
pub(crate) struct Column {
    pub first: usize,
    pub count: usize,
}
impl Column {
    fn range(self) -> std::ops::Range<usize> {
        self.first..self.first + self.count
    }
}

pub(crate) struct Compact {
    pub grid: Grid,
    pub height: i32,
    pub climb: i32,
    pub columns: Vec<Column>,
    pub floors: Vec<Floor>,
    pub distance: Vec<u16>,
    pub max_distance: u16,
    pub max_regions: u16,
    pub border: i32,
}
impl Compact {
    #[inline]
    fn adjacent(&self, column: usize, i: usize, d: usize) -> Option<(usize, usize)> {
        let layer = self.floors[i].links[d & 3];
        if layer == NONE {
            return None;
        }
        // Solid::compact only writes links to existing neighbors. A query
        // along a real link never crosses a tile edge or wraps a row.
        let next = match d & 3 {
            0 => column - 1,
            1 => column + self.grid.width,
            2 => column + 1,
            _ => column - self.grid.width,
        };
        debug_assert_eq!(self.grid.neighbors(column)[d & 3], Some(next));
        debug_assert!((layer as usize) < self.columns[next].count);
        Some((next, self.columns[next].first + usize::from(layer)))
    }
}
fn sub(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] - b[i])
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn walkable([a, b, c]: [V; 3], slope_cosine: f32) -> bool {
    let normal = cross(sub(b, a), sub(c, a));
    let scale = 1. / dot(normal, normal).sqrt();
    normal[1] * scale > slope_cosine
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn links_preserve_column_edges_and_neighbor_layers() {
        for width in [1, 2, 9, 23] {
            for depth in [1, 2, 6, 17] {
                let grid = Grid {
                    width,
                    depth,
                    low: [0.; 3],
                    high: [20.; 3],
                    size: 1.,
                    rise: 1.,
                };
                let mut solid = Solid::new(grid).unwrap();
                for (col, floors) in solid.columns.iter_mut().enumerate() {
                    for layer in 0..4 {
                        if (col + 2 * layer) % 5 == 1 {
                            continue;
                        }
                        let low = (layer * 7 + col % 2) as i32;
                        floors.push(solid::Span {
                            low,
                            high: low + 1,
                            area: WALKABLE,
                        });
                    }
                }
                let field = solid.compact(3, 2);
                for (col, column) in field.columns.iter().enumerate() {
                    let [x, z] = [(col % width) as i32, (col / width) as i32];
                    for d in 0..8 {
                        let (dx, dz) = DIRECTIONS[d % 4];
                        let next = grid.index(x + dx, z + dz);
                        assert_eq!(grid.neighbors(col)[d % 4], next);
                        for i in column.range() {
                            let expected = next.and_then(|n| {
                                field.columns[n]
                                    .range()
                                    .find(|&j| field.floors[i].y.abs_diff(field.floors[j].y) <= 2)
                                    .map(|j| (n, j))
                            });
                            assert_eq!(field.adjacent(col, i, d), expected);
                        }
                    }
                }
            }
        }
    }
}
