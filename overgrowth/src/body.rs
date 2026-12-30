// Port of Source/Physics/bulletobject.cpp and Source/Math/mat4.cpp.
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

//! Rigid-body motion and rendering. Bullet owns the world and the solver.
//! Here its transform is a column-major OpenGL matrix. Its translation locates
//! the center of mass, while the interpolated display pose locates the mesh.

#![cfg_attr(lich_client, forbid(unsafe_code))]

use crate::collision::{cross, dot, sub};
use std::array::from_fn;

type V = [f32; 3];
type Matrix = [f32; 16];

fn rotate(m: &Matrix, [x, y, z]: V) -> V {
    from_fn(|row| m[row] * x + m[4 + row] * y + m[8 + row] * z)
}

fn translation(m: &Matrix) -> V {
    [m[12], m[13], m[14]]
}

fn plus(a: V, b: V) -> V {
    from_fn(|i| a[i] + b[i])
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_body_point(m: &Matrix, point: &V, out: &mut V) {
    *out = plus(rotate(m, *point), translation(m));
}

// Right operand is always a Bullet transform, whose bottom row is 0 0 0 1.
// Bullet only consumes the first three rows of the product.
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_body_apply(change: &Matrix, world: &Matrix, out: &mut Matrix) {
    *out = *world;
    for start in [0, 4, 8] {
        let axis = [world[start], world[start + 1], world[start + 2]];
        out[start..start + 3].copy_from_slice(&rotate(change, axis));
    }
    out[12..15].copy_from_slice(&plus(
        rotate(change, translation(world)),
        translation(change),
    ));
}

fn offset_origin(world: &Matrix, origin: V, offset: V) -> V {
    // GetRotationPart() * vec3 uses homogeneous w=1 with a zero translation.
    let displacement = rotate(world, offset).map(|x| x + 0.0);
    plus(origin, displacement)
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_body_origin(
    world: &Matrix,
    mesh_position: &V,
    offset: &V,
    out: &mut V,
) {
    // SetTransform(position, rotation, scale) also uses the previous rotation.
    *out = offset_origin(world, *mesh_position, *offset);
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_body_position(world: &Matrix, offset: &V, out: &mut V) {
    *out = offset_origin(world, translation(world), offset.map(|x| -x));
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_body_display(world: &mut Matrix, offset: &V, scale: &V) {
    let mut pos = [0.; 3];
    lich_body_position(world, offset, &mut pos);
    world[12..15].copy_from_slice(&pos);
    // Scaling is applied to columns after compensating for center of mass.
    for (column, factor) in world.as_chunks_mut::<4>().0.iter_mut().zip(scale) {
        for entry in &mut column[..3] {
            *entry *= factor.abs();
        }
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_body_target_velocity(
    current: &V,
    target: &V,
    timestep: f32,
    frames: i32,
    out: &mut V,
) {
    // The game divides vec3 components directly. The angular path uses
    // btVector3, which multiplies by each reciprocal instead.
    *out = sub(*target, *current).map(|x| x / timestep / frames as f32);
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_body_angular_velocity(
    axis: &V,
    angle: f32,
    timestep: f32,
    frames: i32,
    out: &mut V,
) {
    *out = axis.map(|x| x * angle * (1.0 / timestep) * (1.0 / frames as f32));
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_body_local_velocity(linear: &V, angular: &V, point: &V, out: &mut V) {
    *out = plus(*linear, cross(*angular, *point));
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_body_add_velocity(current: &V, delta: &V, out: &mut V) {
    *out = plus(*current, *delta);
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_body_inertia(row0: &V, row1: &V, row2: &V, factor: &V, axis: &V) -> f32 {
    let rows = [*row0, *row1, *row2];
    let scaled = from_fn(|i| dot(rows[i], *axis) * factor[i]);
    1.0 / dot(scaled, *axis)
}

fn blend<const N: usize>(old: [f32; N], new: [f32; N], weight: f32) -> [f32; N] {
    from_fn(|i| old[i] * (1.0 - weight) + new[i] * weight)
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_body_mix_velocity(
    linear: &V,
    angular: &V,
    other_linear: &V,
    other_angular: &V,
    weight: f32,
    new_linear: &mut V,
    new_angular: &mut V,
) {
    *new_linear = blend(*linear, *other_linear, weight);
    *new_angular = blend(*angular, *other_angular, weight);
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_body_mix_origin(
    current: &V,
    other: &V,
    weight: f32,
    rotation_x: f32,
    out: &mut V,
) -> i32 {
    // The original discards the entire transform on an invalid slerp.
    if rotation_x.is_nan() {
        return 0;
    }
    // Bullet's lerp differs from the game's weighted sum for rendering.
    *out = from_fn(|i| current[i] + (other[i] - current[i]) * weight);
    1
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_body_interp_position(
    old: &Matrix,
    new: &Matrix,
    weight: f32,
    out: &mut V,
) {
    *out = blend(translation(old), translation(new), weight);
}

fn rotation_part(m: &Matrix) -> Matrix {
    let mut basis = *m;
    basis[3] = 0.;
    basis[7] = 0.;
    basis[11..15].fill(0.);
    basis[15] = 1.;
    basis
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_body_interp_rotation(
    old: &Matrix,
    new: &Matrix,
    weight: f32,
    out: &mut Matrix,
) {
    // This is elementwise interpolation, including nonuniform display scale.
    *out = blend(rotation_part(old), rotation_part(new), weight);
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_body_history_weight(
    error: f32,
    period: i32,
    progress: i32,
    offset: f32,
    weight: &mut f32,
) -> usize {
    let mult = 1.0 / period as f32;
    let mut t = mult * progress as f32 + (error - offset) * mult;
    let mut base = 0;
    while t < 0.0 {
        // Reject offsets so large that adding one frame cannot advance time.
        let next = t + 1.0;
        if next == t {
            *weight = 1.;
            return 0;
        }
        t = next;
        base += 1;
    }
    *weight = t;
    base
}

/// Current and previous matrices are adjacent even when optional history
/// storage is disabled. Both are initialized by the BulletObject constructor.
#[repr(C)]
pub(crate) struct Poses {
    pub current: Matrix,
    pub previous: Matrix,
}

impl Poses {
    pub fn reset(&mut self, pose: Matrix) {
        self.current = pose;
        self.previous = pose;
    }

    pub fn record(&mut self, pose: Matrix, history: &mut [Matrix]) {
        record(pose, &mut self.current, &mut self.previous, history);
    }
}

fn record(incoming: Matrix, current: &mut Matrix, previous: &mut Matrix, history: &mut [Matrix]) {
    *previous = *current;
    *current = incoming;
    if !history.is_empty() {
        history.copy_within(..history.len() - 1, 1);
        history[0] = incoming;
    }
}

#[cfg(not(lich_client))]
/// # Safety
/// The adapter supplies `count` contiguous initialized mat4 entries separate
/// from the object's current, previous and incoming transforms. A null history
/// is permitted only when count is zero.
#[unsafe(no_mangle)]
pub(crate) unsafe extern "C" fn lich_body_record(
    incoming: &Matrix,
    current: &mut Matrix,
    previous: &mut Matrix,
    history: *mut Matrix,
    count: usize,
) {
    let poses = if count == 0 {
        &mut [][..]
    } else {
        unsafe { std::slice::from_raw_parts_mut(history, count) }
    };
    record(*incoming, current, previous, poses);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(x: f32) -> Matrix {
        // A quarter turn around Z, followed by translation.
        [
            0., 1., 0., 0., -1., 0., 0., 0., 0., 0., 1., 0., x, 5., 3., 1.,
        ]
    }

    #[test]
    fn animation_targets_keep_the_two_native_rounding_paths() {
        let mut linear = [0.; 3];
        let mut angular = [0.; 3];
        let dt = 1. / 120.;
        lich_body_target_velocity(&[0.; 3], &[1.7, 0., 0.], dt, -7, &mut linear);
        lich_body_angular_velocity(&[1., 0., 0.], 1.7, dt, -7, &mut angular);
        // Comparing with a tolerance would miss this one-ULP difference.
        assert_eq!(linear[0].to_bits(), 0xc1e9_2492);
        assert_eq!(angular[0].to_bits(), 0xc1e9_2493);
    }

    #[test]
    fn mesh_offset_is_rotated_before_display_scale() {
        let mut world = pose(10.);
        let offset = [1., 2., 3.];
        let mut mesh = [0.; 3];
        let mut origin = [0.; 3];
        lich_body_position(&world, &offset, &mut mesh);
        assert_eq!(mesh, [12., 4., 0.]);
        lich_body_origin(&world, &mesh, &offset, &mut origin);
        assert_eq!(origin, translation(&world));
        lich_body_display(&mut world, &offset, &[-2., 3., -4.]);
        assert_eq!(translation(&world), mesh);
        assert_eq!([world[1], world[4], world[10]], [2., -3., 4.]);
    }

    #[test]
    fn applying_a_change_transforms_the_world_origin_and_basis() {
        let mut combined = [0.; 16];
        let mut point = [0.; 3];
        lich_body_apply(&pose(4.), &pose(2.), &mut combined);
        assert_eq!(translation(&combined), [-1., 7., 6.]);
        lich_body_point(&combined, &[5., 1., -2.], &mut point);
        assert_eq!(point, [-6., 6., 4.]);
    }

    #[test]
    fn point_velocity_and_inertia_respect_axis_and_angular_locks() {
        let mut out = [0.; 3];
        lich_body_local_velocity(&[1., 2., 3.], &[0., 0., 2.], &[4., 0., 0.], &mut out);
        assert_eq!(out, [1., 10., 3.]);
        let inertia = |axis| {
            lich_body_inertia(
                &[2., 0., 0.],
                &[0., 4., 0.],
                &[0., 0., 1.],
                &[0., 0.5, 1.],
                &axis,
            )
        };
        assert_eq!(inertia([0., 1., 0.]), 0.5);
        assert_eq!(inertia([1., 0., 0.]), f32::INFINITY);
    }

    #[test]
    fn motion_blends_extrapolate_and_invalid_slerp_preserves_pose() {
        let mut v = [0.; 3];
        let mut w = [0.; 3];
        lich_body_mix_velocity(&[2.; 3], &[4.; 3], &[8.; 3], &[0.; 3], 1.5, &mut v, &mut w);
        assert_eq!(v, [11.; 3]);
        assert_eq!(w, [-2.; 3]);
        let mut origin = [1.; 3];
        assert_eq!(lich_body_mix_origin(&v, &w, 0.25, f32::NAN, &mut origin), 0);
        assert_eq!(origin, [1.; 3]);
        assert_eq!(lich_body_mix_origin(&v, &w, 0.25, 0., &mut origin), 1);
        assert_eq!(origin, [7.75; 3]);
    }

    #[test]
    fn display_interpolation_keeps_scale_and_removes_translation_from_rotation() {
        let mut old = pose(10.);
        old[1] = 3.;
        let mut new = pose(2.);
        new[4] = -5.;
        let mut position = [0.; 3];
        let mut rotation = [0.; 16];
        lich_body_interp_position(&old, &new, 0.25, &mut position);
        lich_body_interp_rotation(&old, &new, 0.25, &mut rotation);
        assert_eq!(position, [8., 5., 3.]);
        assert_eq!(translation(&rotation), [0.; 3]);
        assert_eq!([rotation[1], rotation[4], rotation[15]], [2.5, -2., 1.]);
    }

    #[test]
    fn delayed_samples_wrap_into_earlier_frames_without_clamping_positive_time() {
        let mut weight = 0.;
        assert_eq!(lich_body_history_weight(0.25, 4, 1, 7., &mut weight), 2);
        assert_eq!(weight, 0.5625);
        assert_eq!(lich_body_history_weight(0.25, 4, 5, 0., &mut weight), 0);
        assert_eq!(weight, 1.3125);
        assert_eq!(
            lich_body_history_weight(0.5, 1, 0, f32::INFINITY, &mut weight),
            0
        );
        assert_eq!(weight, 1.);
    }

    #[test]
    fn recorded_history_is_newest_first_and_stops_when_disabled() {
        let mut poses = Poses {
            current: pose(3.),
            previous: pose(2.),
        };
        let mut history = [poses.current, poses.previous, pose(1.)];
        poses.record(pose(4.), &mut history);
        assert_eq!(history, [pose(4.), pose(3.), pose(2.)]);
        assert_eq!(poses.previous, pose(3.));
        poses.record(pose(5.), &mut []);
        assert_eq!(history, [pose(4.), pose(3.), pose(2.)]);
        assert_eq!(poses.current, pose(5.));
        assert_eq!(poses.previous, pose(4.));
        poses.reset(pose(8.));
        assert_eq!(poses.current, pose(8.));
        assert_eq!(poses.previous, pose(8.));
    }
}
