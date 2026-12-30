// Port of the shape and body setup in Overgrowth Source/Physics/bulletworld.cpp.
// Copyright 2022 Wolfire Games LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Body construction, collision layers, bone frames and game constraints.
//! Retain the original ordering of arithmetic when changing coordinate
//! spaces. Bullet normalizes with a reciprocal, while vec3 divides by length.

use super::{
    Transform, V, Vector, add, cross, dot, frame, normalize, scalar, scale, sub, transpose, unit,
};
use std::array::from_fn;

const STATIC: i16 = 2;
const DYNAMIC: i16 = 1;
const DECAL: i16 = 64;

#[repr(C)]
pub struct Settings {
    pub friction: f32,
    pub restitution: f32,
    pub sleep_linear: f32,
    pub sleep_angular: f32,
    pub group: i16,
    pub mask: i16,
}

pub fn body_settings(mass: f32, flags: u8) -> (Settings, bool) {
    let dynamic = mass != 0.;
    let (mut group, mut mask) = if dynamic {
        (DYNAMIC, -1)
    } else {
        (STATIC, !STATIC)
    };
    // These are XOR toggles in Overgrowth, even for a static body that
    // already excludes static contacts. Abstract items have final say.
    if flags & 1 != 0 {
        mask ^= STATIC;
    }
    if flags & 2 != 0 {
        mask ^= DYNAMIC;
    }
    if flags & 16 != 0 {
        mask = DECAL;
    }
    if flags & 32 != 0 {
        group = STATIC;
        mask = !STATIC;
    }
    (
        Settings {
            friction: 1.,
            restitution: 0.4,
            sleep_linear: 2.4,
            sleep_angular: 3.,
            group,
            mask,
        },
        dynamic,
    )
}

pub fn half_extents(size: V) -> Vector {
    Vector::new(scale(size, 0.5))
}

pub fn primitive_mass(flags: u8) -> f32 {
    if flags & 8 == 0 { 1. } else { 0. }
}

pub type Mat4 = [f32; 16];
fn orientation(delta: V, origin: V) -> Mat4 {
    let z = normalize(delta);
    let mut up = [0., 0., 1.];
    if dot(up, z).abs() > 0.95 {
        up = [1., 0., 0.];
    }
    let right = normalize(cross(up, z));
    let up = normalize(cross(z, right));
    let mut matrix = [0.; 16];
    for (column, v) in [right, up, z, origin].into_iter().enumerate() {
        matrix[column * 4..column * 4 + 3].copy_from_slice(&v);
    }
    matrix[15] = 1.;
    matrix
}

pub fn bone_matrix(start: &V, end: &V) -> Mat4 {
    orientation(sub(*end, *start), scale(add(*start, *end), 0.5))
}

#[repr(C)]
pub struct Capsule {
    pub matrix: Mat4,
    pub center: V,
    pub points: [Vector; 2],
    pub radii: [f32; 2],
}
fn distance(a: V, b: V) -> f32 {
    let delta = sub(a, b);
    scalar::sqrt(dot(delta, delta))
}
pub fn capsule(start: &V, end: &V, radius: f32) -> Capsule {
    let center = scale(add(*start, *end), 0.5);
    // Do not simplify to end-start. The original rounds both offsets
    // around the midpoint before obtaining the length and direction.
    let a = sub(*start, center);
    let b = sub(*end, center);
    let h = distance(a, b) * 0.5;
    Capsule {
        matrix: orientation(sub(b, a), [0.; 3]),
        center,
        points: [Vector::new([0., 0., h]), Vector::new([0., 0., -h])],
        radii: [radius; 2],
    }
}

#[repr(C)]
pub struct Spike {
    pub local: Transform,
    pub bounds: [Vector; 4],
    pub erp: f32,
    pub cfm: f32,
    pub target: f32,
    pub force: f32,
}
pub fn slide_joint(body: &Transform, from: &V, to: &V, pos: &V) -> Spike {
    let axis = normalize(sub(*to, *from));
    // Keep the same single-precision direction seed and second normalization.
    let normal = normalize(cross(axis, [31.1341, 51_513.6, 6_314_123.123_1_f64 as f32]));
    let z = unit(axis);
    let y = unit(normal);
    let x = cross(y, z);
    let strength = 0.999;
    Spike {
        local: frame(body, *pos, transpose([x, y, z])),
        bounds: [
            [0., 0., -distance(*from, *pos)],
            [0., 0., distance(*to, *pos)],
            [0., 0., 1.],
            [0., 0., -1.],
        ]
        .map(Vector::new),
        erp: 0.2 * strength,
        cfm: 1. - strength,
        target: 0.,
        force: 5.,
    }
}

// A standalone triangle marks the pivot of some hulls. Preserve the
// original loop's use of the *incidence count* as its lookup index. For
// valid meshes it samples vertex 1 three times, not each marker vertex.
pub fn center_hull(vertices: &mut [V], faces: &[u32], center: &mut V) -> usize {
    if vertices.is_empty() || faces.is_empty() {
        return vertices.len();
    }
    let mut uses = vec![0usize; vertices.len()];
    if !faces.len().is_multiple_of(3) {
        return vertices.len();
    }
    for &id in faces {
        let Some(slot) = uses.get_mut(id as usize) else {
            return vertices.len();
        };
        *slot += 1;
    }
    if uses.iter().filter(|&&count| count == 1).count() != 3 {
        return vertices.len();
    }
    let mut mean = [0.; 3];
    for _ in 0..3 {
        mean = add(mean, vertices[1]);
    }
    mean = mean.map(|v| v / 3.);
    for v in vertices.iter_mut() {
        *v = sub(*v, mean);
    }
    let mut size = vertices.len();
    let mut i = 0;
    while i < size {
        if uses[i] == 1 {
            size -= 1;
            uses[i] = uses[size];
            vertices[i] = vertices[size];
        } else {
            i += 1;
        }
    }
    *center = add(*center, mean);
    size
}

// Source/Physics/bulletobject.cpp. The OpenGL matrix is column major.
// Bullet ignores the homogeneous row and stores three padded xyz rows.
pub fn to_matrix(t: &Transform) -> Mat4 {
    let mut m = [0.; 16];
    for col in 0..3 {
        for row in 0..3 {
            m[col * 4 + row] = t.basis[row].xyz[col];
        }
    }
    m[12..15].copy_from_slice(&t.origin.xyz);
    m[15] = 1.;
    m
}

pub fn from_matrix(m: &Mat4, origin: Option<&Vector>) -> Transform {
    Transform {
        basis: from_fn(|row| Vector::new([m[row], m[4 + row], m[8 + row]])),
        origin: origin
            .copied()
            .unwrap_or_else(|| Vector::new([m[12], m[13], m[14]])),
    }
}
pub fn from_quaternion(q: &[f32; 4], origin: &Vector) -> Transform {
    Transform {
        basis: super::super::dynamics::rotation(*q).map(Vector::new),
        origin: *origin,
    }
}
pub fn restore_inertia(inverse: &Vector) -> Vector {
    // Infinite inertia on a locked axis converts back to zero in Bullet.
    Vector::new(inverse.xyz.map(|v| 1. / v))
}
pub fn awake(state: i32) -> bool {
    matches!(state, 1 | 4)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn collision_mask_precedence() {
        let (s, dynamic) = body_settings(0., 1);
        assert!(!dynamic);
        assert_eq!(s.mask, -1);
        let (s, dynamic) = body_settings(1., 19);
        assert!(dynamic);
        assert_eq!(s.mask, DECAL);
        let (s, _) = body_settings(1., 51);
        assert_eq!((s.group, s.mask), (STATIC, !STATIC));
    }
    #[test]
    fn bone_frames_follow_vertical_and_zero_length_segments() {
        let v = orientation([0., 0., 3.], [3., 2., 1.]);
        assert_eq!(v[0..3], [0., -1., 0.]);
        assert_eq!(v[4..7], [1., 0., 0.]);
        assert_eq!(v[12..], [3., 2., 1., 1.]);
        let empty = orientation([0.; 3], [0.; 3]);
        assert!(empty[..15].iter().all(|&v| v == 0.));
    }
    #[test]
    fn malformed_marker_does_not_recenter_or_truncate() {
        let mut v = [[1., 2., 3.]; 4];
        let mut c = [1.; 3];
        for faces in [&[0, 1, 7][..], &[0, 1], &[0, 0, 2]] {
            assert_eq!(center_hull(&mut v, faces, &mut c), 4);
            assert_eq!(c, [1.; 3]);
        }
    }
}
