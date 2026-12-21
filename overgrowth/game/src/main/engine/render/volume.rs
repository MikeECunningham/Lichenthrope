// SPDX-License-Identifier: Apache-2.0
//! Bake the six ambient cube faces in adjacent strips of a 3D BGRA texture.
//! A worker receives only disjoint Z slices, the transform and probe data.
#![forbid(unsafe_code)]
use crate::graphics::{
    lightprobecollection::mesh::{Cube, Field},
    transform::{self, M, V, V4},
};

const SIDE: usize = 100;
pub(super) const DIMS: [i32; 3] = [(6 * SIDE) as i32, SIDE as i32, SIDE as i32];

pub(super) fn bake(transform: &M, field: Option<&Field>) -> Vec<V4> {
    let Some(probes) = field else {
        return vec![[0.; 4]; 6 * SIDE * SIDE * SIDE];
    };
    sample::<SIDE>(transform, |point, cube| probes.sample(point, cube, -1))
}

fn sample<const N: usize>(transform: &M, lookup: impl Fn(V, &mut Cube) -> i32 + Sync) -> Vec<V4> {
    let mut pixels = vec![[0.; 4]; 6 * N * N * N];
    let mut planes: Vec<_> = pixels.chunks_exact_mut(6 * N * N).enumerate().collect();
    let coords: [f32; N] = std::array::from_fn(|i| (i as f32 / N as f32 - 0.5) * 2.);
    crate::job::chunks(&mut planes, 1, |work| {
        for (z, plane) in work {
            for (y, row) in plane.chunks_exact_mut(6 * N).enumerate() {
                for x in 0..N {
                    let mut pos = [0.; 4];
                    transform::point(&mut pos, transform, &[coords[x], coords[y], coords[*z], 1.]);
                    let mut cube = [[0.; 3]; 6];
                    if lookup([pos[0], pos[1], pos[2]], &mut cube) < 0 {
                        continue;
                    }
                    for (face, [r, g, b]) in cube.into_iter().enumerate() {
                        row[face * N + x] = [b, g, r, 1.];
                    }
                }
            }
        }
    });
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slabs_match_the_reference_xyz_loop_and_keep_missing_probes_transparent() {
        const N: usize = 9;
        let m = [
            0., 1., 2., 0., 3., 4., 5., 0., -2., 0., 4., 0., 1., 0., 2., 1.,
        ];
        let lookup = |[x, y, z]: V, c: &mut Cube| {
            if z < 0. {
                return -1;
            }
            *c = std::array::from_fn(|i| [x + i as f32, y, z]);
            0
        };
        let pixels = sample::<N>(&m, lookup);
        let mut reference = vec![[0.; 4]; pixels.len()];
        for x in 0..N {
            for y in 0..N {
                for z in 0..N {
                    let [a, b, c] = [x, y, z].map(|i| (i as f32 / N as f32 - 0.5) * 2.);
                    let mut pos = [0.; 4];
                    transform::point(&mut pos, &m, &[a, b, c, 1.]);
                    let mut cube = [[0.; 3]; 6];
                    let hit = lookup([pos[0], pos[1], pos[2]], &mut cube);
                    for face in 0..6 {
                        let idx = z * (6 * N * N) + y * (6 * N) + x + face * N;
                        let [r, g, b] = cube[face];
                        reference[idx] = [b, g, r, if hit == -1 { 0. } else { 1. }];
                    }
                }
            }
        }
        assert_eq!(pixels, reference);
    }
}
