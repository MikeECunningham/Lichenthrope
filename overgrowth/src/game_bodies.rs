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
use std::{array::from_fn, ffi::c_void, mem::MaybeUninit, slice};

const STATIC: i16 = 2;
const DYNAMIC: i16 = 1;
const DECAL: i16 = 64;

#[repr(C)]
struct Settings {
    friction: f32,
    restitution: f32,
    sleep_linear: f32,
    sleep_angular: f32,
    group: i16,
    mask: i16,
}

#[unsafe(no_mangle)]
extern "C" fn lich_game_body(mass: f32, flags: u8, out: &mut MaybeUninit<Settings>) -> bool {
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
    out.write(Settings {
        friction: 1.,
        restitution: 0.4,
        sleep_linear: 2.4,
        sleep_angular: 3.,
        group,
        mask,
    });
    dynamic
}

#[unsafe(no_mangle)]
pub(in crate::physics) extern "C" fn lich_game_primitive(
    flags: u8,
    size: Option<&V>,
    half: *mut Vector,
) -> f32 {
    if let Some(size) = size {
        unsafe { half.write(Vector::new(scale(*size, 0.5))) };
    }
    if flags & 8 == 0 { 1. } else { 0. }
}

type Mat4 = [f32; 16];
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

#[unsafe(no_mangle)]
extern "C" fn lich_game_bone_matrix(start: &V, end: &V, out: &mut MaybeUninit<Mat4>) {
    out.write(orientation(
        sub(*end, *start),
        scale(add(*start, *end), 0.5),
    ));
}

#[repr(C)]
struct Capsule {
    matrix: Mat4,
    center: V,
    points: [Vector; 2],
    radii: [f32; 2],
}
fn distance(a: V, b: V) -> f32 {
    let delta = sub(a, b);
    scalar::sqrt(dot(delta, delta))
}
#[unsafe(no_mangle)]
extern "C" fn lich_game_capsule(start: &V, end: &V, radius: f32, out: &mut MaybeUninit<Capsule>) {
    let center = scale(add(*start, *end), 0.5);
    // Do not simplify to end-start. The original rounds both offsets
    // around the midpoint before obtaining the length and direction.
    let a = sub(*start, center);
    let b = sub(*end, center);
    let h = distance(a, b) * 0.5;
    out.write(Capsule {
        matrix: orientation(sub(b, a), [0.; 3]),
        center,
        points: [Vector::new([0., 0., h]), Vector::new([0., 0., -h])],
        radii: [radius; 2],
    });
}

#[repr(C)]
struct Spike {
    local: Transform,
    bounds: [Vector; 4],
    erp: f32,
    cfm: f32,
    target: f32,
    force: f32,
}
#[unsafe(no_mangle)]
extern "C" fn lich_game_slide_joint(
    body: &Transform,
    from: &V,
    to: &V,
    pos: &V,
    out: &mut MaybeUninit<Spike>,
) {
    let axis = normalize(sub(*to, *from));
    // Keep the same single-precision direction seed and second normalization.
    let normal = normalize(cross(axis, [31.1341, 51_513.6, 6_314_123.123_1_f64 as f32]));
    let z = unit(axis);
    let y = unit(normal);
    let x = cross(y, z);
    let strength = 0.999;
    out.write(Spike {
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
    });
}

// A standalone triangle marks the pivot of some hulls. Preserve the
// original loop's use of the *incidence count* as its lookup index. For
// valid meshes it samples vertex 1 three times, not each marker vertex.
fn center_hull(vertices: &mut [V], faces: &[u32], center: &mut V) -> usize {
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

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_game_center_hull(
    vertices: *mut V,
    n: usize,
    faces: *const u32,
    count: usize,
    center: &mut V,
) -> usize {
    if n == 0 || count == 0 {
        return n;
    }
    unsafe {
        center_hull(
            slice::from_raw_parts_mut(vertices, n),
            slice::from_raw_parts(faces, count),
            center,
        )
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_game_static_entry(
    transform: &Mat4,
    vertices: *const V,
    n: usize,
    faces: *const u32,
    count: usize,
    base: u32,
    out: *mut V,
    indices: *mut i32,
) {
    for i in 0..n {
        let [x, y, z] = unsafe { vertices.add(i).read() };
        let point = from_fn(|r| {
            transform[r] * x + transform[4 + r] * y + transform[8 + r] * z + transform[12 + r]
        });
        unsafe { out.add(i).write(point) };
    }
    for i in 0..count {
        unsafe {
            indices
                .add(i)
                .write(base.wrapping_add(faces.add(i).read()) as i32)
        };
    }
}

type Handle = *mut c_void;
// Scan through callbacks instead of aliasing std::pair storage as Rust
// tuples. The game keeps empty slots in both queues until the next purge.
#[unsafe(no_mangle)]
extern "C" fn lich_game_constraints(
    queue: Handle,
    body: Handle,
    count: usize,
    owner: extern "C" fn(Handle, usize) -> Handle,
    remove: extern "C" fn(Handle, usize),
) {
    for i in 0..count {
        if body.is_null() || owner(queue, i) == body {
            remove(queue, i);
        }
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_game_link_joint(
    world: Handle,
    joint: Handle,
    count: i32,
    at: extern "C" fn(Handle, i32) -> Handle,
) -> bool {
    !(0..count).rev().any(|i| at(world, i) == joint)
}

// Source/Physics/bulletobject.cpp. The OpenGL matrix is column major.
// Bullet ignores the homogeneous row and stores three padded xyz rows.
#[unsafe(no_mangle)]
extern "C" fn lich_game_to_gl(t: &Transform, out: &mut MaybeUninit<Mat4>) {
    let mut m = [0.; 16];
    for col in 0..3 {
        for row in 0..3 {
            m[col * 4 + row] = t.basis[row].xyz[col];
        }
    }
    m[12..15].copy_from_slice(&t.origin.xyz);
    m[15] = 1.;
    out.write(m);
}

#[unsafe(no_mangle)]
extern "C" fn lich_game_from_gl(
    m: &Mat4,
    origin: Option<&Vector>,
    out: &mut MaybeUninit<Transform>,
) {
    out.write(Transform {
        basis: from_fn(|row| Vector::new([m[row], m[4 + row], m[8 + row]])),
        origin: origin
            .copied()
            .unwrap_or_else(|| Vector::new([m[12], m[13], m[14]])),
    });
}
#[unsafe(no_mangle)]
extern "C" fn lich_game_from_quat(q: &[f32; 4], origin: &Vector, out: &mut MaybeUninit<Transform>) {
    out.write(Transform {
        basis: super::super::dynamics::rotation(*q).map(Vector::new),
        origin: *origin,
    });
}
#[unsafe(no_mangle)]
extern "C" fn lich_game_restore_inertia(inverse: &Vector, out: &mut MaybeUninit<Vector>) {
    // Infinite inertia on a locked axis converts back to zero in Bullet.
    out.write(Vector::new(inverse.xyz.map(|v| 1. / v)));
}
#[unsafe(no_mangle)]
extern "C" fn lich_game_awake(state: i32) -> i32 {
    i32::from(matches!(state, 1 | 4))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn collision_mask_precedence() {
        let mut out = MaybeUninit::uninit();
        assert!(!lich_game_body(0., 1, &mut out));
        assert_eq!(unsafe { out.assume_init_ref() }.mask, -1);
        assert!(lich_game_body(1., 19, &mut out));
        assert_eq!(unsafe { out.assume_init_ref() }.mask, DECAL);
        lich_game_body(1., 51, &mut out);
        let s = unsafe { out.assume_init() };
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
