//! Incremental 3D Delaunay triangulation for authored light probes.
//! The shader encodes each axis as a 16-bit coordinate. Do topology tests
//! on that same lattice so distinct vertices can't merge during upload.
// SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
use super::mesh::V;
use std::collections::{BTreeMap, BTreeSet};

type P = [i64; 3];
type Corners = [usize; 4];
type Face = [usize; 3];
pub(super) const NONE: u32 = u32::MAX;
const LIMIT: usize = 4 * 1024 * 1024 / 128; // Original light buffer, eight RGBA32UI texels per tetrahedron.
#[derive(Debug, Clone)]
pub(super) struct Tetra {
    pub vertices: Corners,
    pub neighbors: [u32; 4],
}

pub(super) fn encode(p: V) -> Option<[u16; 3]> {
    let q = p.map(|v| v * 10. + 32767.5);
    q.iter()
        .all(|v| (0.0..65536.).contains(v))
        .then(|| q.map(|v| v as u16))
}
pub(super) fn decode(q: [u16; 3]) -> V {
    q.map(|v| (v as f32 - 32767.) / 10.)
}

fn minus(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] - b[i])
}
fn volume([x, y, z]: P, b: P, c: P) -> i128 {
    // Cross products fit in i64 even for the enclosing tetrahedron.
    i128::from(x) * i128::from(b[1] * c[2] - b[2] * c[1])
        + i128::from(y) * i128::from(b[2] * c[0] - b[0] * c[2])
        + i128::from(z) * i128::from(b[0] * c[1] - b[1] * c[0])
}
fn orientation([a, b, c, d]: [P; 4]) -> i128 {
    volume(minus(b, a), minus(c, a), minus(d, a))
}
fn norm(p: P) -> i128 {
    i128::from(p[0] * p[0] + p[1] * p[1] + p[2] * p[2])
}
fn in_sphere(t: [P; 4], p: P) -> bool {
    // The degree-five determinant needs at most 118 signed bits for
    // coordinate differences bounded by 2^22. A new vertex wins ties
    // on a shared sphere, so the entire flat cavity is retriangulated.
    let [a, b, c, d] = t.map(|q| minus(q, p));
    norm(b) * volume(a, c, d) + norm(d) * volume(a, b, c)
        <= norm(a) * volume(b, c, d) + norm(c) * volume(a, b, d)
}
fn face(t: Corners, opposite: usize) -> Face {
    let mut f = t;
    f.swap(3, opposite);
    let mut key = [f[0], f[1], f[2]];
    key.sort_unstable();
    key
}
fn orient(mut t: Corners, p: &[P]) -> Option<Corners> {
    match orientation(t.map(|i| p[i])).signum() {
        0 => None,
        -1 => {
            t.swap(1, 2);
            Some(t)
        }
        _ => Some(t),
    }
}
pub(super) fn triangulate(points: &[[u16; 3]]) -> Vec<Tetra> {
    if points.len() < 4 {
        return vec![];
    }
    let mut unique = BTreeSet::new();
    let mut vertices: Vec<P> = points
        .iter()
        .map(|q| q.map(|v| i64::from(v) - 32767))
        .collect();
    const R: i64 = 1 << 21;
    let n = vertices.len();
    vertices.extend([[-R, -R, -R], [R, R, -R], [R, -R, R], [-R, R, R]]);
    let mut cells = vec![orient([n, n + 1, n + 2, n + 3], &vertices).unwrap()];
    let mut wall = BTreeSet::new();
    for i in 0..n {
        if !unique.insert(vertices[i]) {
            continue;
        }
        wall.clear();
        cells.retain(|&t| {
            if !in_sphere(t.map(|k| vertices[k]), vertices[i]) {
                return true;
            }
            for j in 0..4 {
                let key = face(t, j);
                if !wall.insert(key) {
                    wall.remove(&key);
                }
            }
            false
        });
        for &[a, b, c] in &wall {
            if let Some(t) = orient([a, b, c, i], &vertices) {
                cells.push(t)
            }
        }
        if cells.len() > 2 * LIMIT {
            return vec![];
        }
    }
    cells.retain(|t| t.iter().all(|v| *v < n));
    if cells.len() > LIMIT {
        return vec![];
    }
    let mut result: Vec<_> = cells
        .into_iter()
        .map(|vertices| Tetra {
            vertices,
            neighbors: [NONE; 4],
        })
        .collect();
    let mut boundary = BTreeMap::<Face, (usize, usize)>::new();
    for i in 0..result.len() {
        for j in 0..4 {
            let f = face(result[i].vertices, j);
            if let Some((k, l)) = boundary.remove(&f) {
                result[k].neighbors[l] = i as u32;
                result[i].neighbors[j] = k as u32;
            } else {
                boundary.insert(f, (i, j));
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cube_ties_and_duplicate_points_have_reciprocal_neighbors() {
        let mut points: Vec<_> = (0..8).map(|n| [n & 1, n >> 1 & 1, n >> 2]).collect();
        points.extend_from_within(..);
        let tetra = triangulate(&points);
        assert_eq!(tetra.len(), 6);
        let mut exterior = 0;
        for (id, t) in tetra.iter().enumerate() {
            assert!(t.vertices.iter().all(|i| *i < 8));
            assert_eq!(orientation(t.vertices.map(|i| points[i].map(i64::from))), 1);
            for (j, &other) in t.neighbors.iter().enumerate() {
                if other == NONE {
                    exterior += 1;
                    continue;
                }
                let adj = &tetra[other as usize];
                let i = adj.neighbors.iter().position(|n| *n == id as u32).unwrap();
                assert_eq!(face(t.vertices, j), face(adj.vertices, i));
            }
        }
        assert_eq!(exterior, 12);
    }
    #[test]
    fn coplanar_and_bad_coordinates_never_generate_collapsed_meshes() {
        let points = (0..25).map(|i| [i % 5, i / 5, 15]).collect::<Vec<_>>();
        assert!(triangulate(&points).is_empty());
        assert_eq!(encode([f32::NAN; 3]), None);
        assert_eq!(encode([3277.; 3]), None);
        assert_eq!(decode(encode([1., -2., 0.]).unwrap()), [1., -2., 0.]);
    }
    #[test]
    fn no_other_probe_strictly_inside_a_circumsphere() {
        let mut seed = 19u32;
        let mut number = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 16) as u16
        };
        let coords: Vec<_> = (0..85).map(|_| [number(), number(), number()]).collect();
        let p: Vec<_> = coords.iter().map(|v| v.map(i64::from)).collect();
        let cells = triangulate(&coords);
        assert!(cells.len() > 300);
        for cell in &cells {
            let t = cell.vertices.map(|i| p[i]);
            assert!(orientation(t) > 0);
            for (i, &v) in p.iter().enumerate() {
                if !cell.vertices.contains(&i) {
                    assert!(!in_sphere(t, v))
                }
            }
        }
    }
}
