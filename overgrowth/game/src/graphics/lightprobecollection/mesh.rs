//! Light probes used by the raster shader, light volumes, and ray queries.
//! Tessellation, sampling and shader packing never touch a scene pointer.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
use super::delaunay::{self, NONE, Tetra, decode, encode};

pub(crate) type V = [f32; 3];
pub(crate) type Cube = [V; 6];
#[derive(Clone, PartialEq)]
pub(crate) struct Probe {
    pub pos: V,
    pub negative: bool,
    pub color: Cube,
}

type D = [f64; 3];
fn delta(a: V, b: V) -> D {
    std::array::from_fn(|j| a[j] as f64 - b[j] as f64)
}
fn cross(a: D, b: D) -> D {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: D, b: D) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[derive(Clone)]
struct Cell {
    t: Tetra,
    origin: V,
    // Rows of the inverse edge matrix. Computed once per edit.
    inverse: [D; 3],
}
impl Cell {
    fn new(t: Tetra, points: &[V]) -> Self {
        let [origin, b, c, d] = t.vertices.map(|i| points[i]);
        let (x, y, z) = (delta(b, origin), delta(c, origin), delta(d, origin));
        let volume = dot(x, cross(y, z));
        let inverse = [cross(y, z), cross(z, x), cross(x, y)].map(|v| v.map(|n| n / volume));
        Self { t, origin, inverse }
    }
    fn weights(&self, p: V) -> [f64; 4] {
        let local = delta(p, self.origin);
        let [x, y, z] = self.inverse.map(|r| dot(r, local));
        [1. - x - y - z, x, y, z]
    }
}

#[derive(Default, Clone)]
struct Grid {
    bounds: [V; 2],
    dims: [usize; 3],
    ids: Vec<u32>,
}
fn bounds(points: impl IntoIterator<Item = V>) -> [V; 2] {
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for pt in points {
        for k in 0..3 {
            lo[k] = lo[k].min(pt[k]);
            hi[k] = hi[k].max(pt[k]);
        }
    }
    [lo, hi]
}
impl Grid {
    fn new(points: &[V], cells: &[Cell]) -> Self {
        let [lo, hi] = bounds(cells.iter().flat_map(|c| c.t.vertices.map(|i| points[i])));
        let base: [usize; 3] =
            std::array::from_fn(|i| ((hi[i] - lo[i]) * 0.25).ceil().max(1.) as usize);
        let mut dims = base;
        let mut percent = 100usize;
        while dims.iter().product::<usize>() > 1_000_000 {
            percent -= 1;
            dims = base.map(|n| (n * percent).div_ceil(100).max(1));
        }
        let words = dims.iter().product::<usize>().next_multiple_of(4);
        let mut grid = Self {
            bounds: [lo, hi],
            dims,
            ids: vec![NONE; words],
        };
        // A cell supplies a starting tetrahedron. A point can walk through
        // adjacent faces to reach its actual enclosing tetrahedron.
        for (i, c) in cells.iter().enumerate() {
            let [a, b] = bounds(c.t.vertices.map(|v| points[v])).map(|p| grid.coord(p));
            for x in a[0]..=b[0] {
                for y in a[1]..=b[1] {
                    let base = (x * dims[1] + y) * dims[2];
                    grid.ids[base + a[2]..=base + b[2]].fill(i as u32)
                }
            }
        }
        grid
    }
    fn coord(&self, p: V) -> [usize; 3] {
        let [a, b] = self.bounds;
        std::array::from_fn(|k| {
            let t = (p[k] - a[k]) / (b[k] - a[k]);
            ((t * self.dims[k] as f32) as usize).min(self.dims[k] - 1)
        })
    }
    fn index(&self, p: V) -> Option<usize> {
        let [a, b] = self.bounds;
        if (0..3).any(|k| !p[k].is_finite() || p[k] < a[k] || p[k] > b[k]) {
            return None;
        }
        let [x, y, z] = self.coord(p);
        let i = self.ids[(x * self.dims[1] + y) * self.dims[2] + z];
        (i != NONE).then_some(i as usize)
    }
}

#[derive(Clone)]
pub(crate) struct Field {
    points: Vec<[u16; 3]>,
    indices: Vec<usize>,
    pub probes: Vec<Probe>,
    cells: Vec<Cell>,
    grid: Grid,
}
impl Field {
    pub fn build(probes: Vec<Probe>) -> Option<Self> {
        let mut points = vec![];
        let mut indices = vec![];
        for (i, p) in probes.iter().enumerate() {
            if let Some(bits) = encode(p.pos) {
                points.push(bits);
                indices.push(i)
            }
        }
        let tetra = delaunay::triangulate(&points);
        if tetra.is_empty() {
            return None;
        }
        let decoded = points.iter().copied().map(decode).collect::<Vec<_>>();
        let cells = tetra
            .into_iter()
            .map(|t| Cell::new(t, &decoded))
            .collect::<Vec<_>>();
        let grid = Grid::new(&decoded, &cells);
        Some(Self {
            points,
            indices,
            probes,
            cells,
            grid,
        })
    }
    pub fn len(&self) -> usize {
        self.cells.len()
    }
    pub fn bounds(&self) -> [V; 2] {
        self.grid.bounds
    }
    pub fn dims(&self) -> [i32; 3] {
        self.grid.dims.map(|v| v as i32)
    }
    pub fn seeds(&self) -> &[u32] {
        &self.grid.ids
    }
    pub fn sample(&self, pos: V, out: &mut Cube, guess: i32) -> i32 {
        let Some(seed) = self.grid.index(pos) else {
            return -1;
        };
        let mut i = if (guess as usize) < self.len() {
            guess as usize
        } else {
            seed
        };
        // The previous voxel is a hint. A stale hint can never visit
        // invalid memory. The bound also catches cycles on flat faces.
        for _ in 0..self.len() {
            let Some(cell) = self.cells.get(i) else {
                return -1;
            };
            let w = cell.weights(pos);
            let mut k = 0;
            for j in 1..4 {
                if w[j] < w[k] {
                    k = j
                }
            }
            if w[k] < -1e-9 {
                i = cell.t.neighbors[k] as usize;
                continue;
            }
            let probes = cell.t.vertices.map(|v| &self.probes[self.indices[v]]);
            let mut weights = w.map(|x| x.max(0.) as f32);
            let mut total = f32::MIN_POSITIVE;
            for (f, p) in weights.iter_mut().zip(&probes) {
                if p.negative {
                    *f = f.min(f32::MIN_POSITIVE)
                }
                total += *f;
            }
            weights.iter_mut().for_each(|f| *f /= total);
            *out = std::array::from_fn(|f| {
                std::array::from_fn(|k| {
                    let mut light = 0.;
                    for j in 0..4 {
                        light += weights[j] * probes[j].color[f][k]
                    }
                    light
                })
            });
            return i as i32;
        }
        -1
    }
    pub fn packed(&self) -> Vec<u32> {
        let mut out = vec![0; 32 * self.len()];
        for (t, words) in self.cells.iter().zip(out.chunks_exact_mut(32)) {
            let mut count = 0;
            let mut sum = [0u16; 18];
            let mut colors = [[0u8; 18]; 4];
            for (j, &v) in t.t.vertices.iter().enumerate() {
                words[8 + j] = t.t.neighbors[j];
                for (k, axis) in self.points[v].iter().enumerate() {
                    let n = j * 3 + k;
                    words[n / 2] |= u32::from(*axis) << (16 - (n % 2) * 16)
                }
                let probe = &self.probes[self.indices[v]];
                if !probe.negative {
                    words[6] |= 1 << j;
                    count += 1;
                    for (k, &value) in probe.color.iter().flatten().enumerate() {
                        let byte = (value * 255. / 4.) as u8;
                        colors[j][k] = byte;
                        sum[k] += u16::from(byte);
                    }
                }
            }
            let average = if count > 0 {
                sum.map(|v| (v / count) as u8)
            } else {
                [0; 18]
            };
            for (j, color) in colors.iter_mut().enumerate() {
                if words[6] & (1 << j) == 0 {
                    *color = average
                }
            }
            for (k, &value) in colors.iter().flatten().enumerate() {
                words[12 + k / 4] |= u32::from(value) << (24 - (k % 4) * 8)
            }
        }
        out
    }

    pub fn edges(&self) -> Vec<V> {
        let mut links = std::collections::BTreeSet::new();
        for cell in &self.cells {
            for (i, &a) in cell.t.vertices.iter().enumerate() {
                for &b in &cell.t.vertices[..i] {
                    links.insert([a.min(b), a.max(b)]);
                }
            }
        }
        links
            .into_iter()
            .flat_map(|edge| edge.map(|v| decode(self.points[v])))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn probe(pos: V, color: V) -> Probe {
        Probe {
            pos,
            negative: false,
            color: [color; 6],
        }
    }
    fn sample_mesh() -> Vec<Probe> {
        vec![
            probe([0.; 3], [0.; 3]),
            probe([1., 0., 0.], [1., 0., 0.]),
            probe([0., 1., 0.], [0., 1., 0.]),
            probe([0., 0., 1.], [0., 0., 1.]),
            probe([1.2; 3], [1.2; 3]),
        ]
    }
    #[test]
    fn both_sides_of_a_shared_face_interpolate_and_shader_records_match() {
        let mesh = Field::build(sample_mesh()).unwrap();
        let mut cube = [[-1.; 3]; 6];
        let a = mesh.sample([0.1; 3], &mut cube, 99999);
        assert!(a >= 0);
        assert_eq!(cube, [[0.1; 3]; 6]);
        let b = mesh.sample([0.8; 3], &mut cube, a);
        assert!(b >= 0 && b != a);
        assert!((cube[0][0] - 0.8).abs() < 0.00001);
        assert_eq!(mesh.sample([-0.1; 3], &mut cube, b), -1);
        assert_eq!(mesh.seeds().len() % 4, 0);
        let gpu = mesh.packed();
        for (id, c) in mesh.cells.iter().enumerate() {
            let words = &gpu[id * 32..][..32];
            assert_eq!(words[6], 15);
            assert_eq!(&words[8..12], c.t.neighbors);
            for (i, v) in c.t.vertices.into_iter().enumerate() {
                let q = std::array::from_fn(|k| {
                    let n = i * 3 + k;
                    (words[n / 2] >> (16 - 16 * (n % 2))) as u16
                });
                assert_eq!(mesh.probes[v].pos, decode(q));
            }
        }
    }
    #[test]
    fn an_exclusion_probe_does_not_overpower_the_valid_corners() {
        let mut probes = sample_mesh();
        probes.truncate(4);
        probes[0].negative = true;
        probes[0].color = [[999.; 3]; 6];
        let mesh = Field::build(probes).unwrap();
        let mut cube = [[-1.; 3]; 6];
        assert_eq!(mesh.sample([0.25; 3], &mut cube, -1), 0);
        assert_eq!(cube, [[1. / 3.; 3]; 6]);
        assert_eq!(mesh.packed()[6].count_ones(), 3);
    }
}
