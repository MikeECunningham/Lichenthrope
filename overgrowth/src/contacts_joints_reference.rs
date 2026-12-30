// Port of the joint setup in Overgrowth Source/Physics/bulletworld.cpp.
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

/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2003-2006 Erwin Coumans  http://continuousphysics.com/Bullet/

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

//! Adapters for the standalone native comparison programs.
//! The client shares the Rust types and has no C symbols for these calls.
use super::{game_bodies::*, *};
use std::{ffi::c_void, mem::MaybeUninit, slice};
#[unsafe(no_mangle)]
extern "C" fn lich_joint_ball(
    a: &Transform,
    b: &Transform,
    anchor: Option<&V>,
    out_a: &mut MaybeUninit<Vector>,
    out_b: &mut MaybeUninit<Vector>,
) -> f32 {
    let (new_out_a, new_out_b, new_result) = ball_joint(a, b, anchor);
    out_a.write(new_out_a);
    out_b.write(new_out_b);
    new_result
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_hinge(
    t: &Transform,
    anchor: &V,
    axis: &V,
    out_point: &mut MaybeUninit<Vector>,
    out_axis: &mut MaybeUninit<Vector>,
) {
    let (new_out_point, new_out_axis) = hinge_joint(t, anchor, axis);
    out_point.write(new_out_point);
    out_axis.write(new_out_axis);
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_hinge_range(
    angle: f32,
    low: f32,
    high: f32,
    out: &mut MaybeUninit<[f32; 2]>,
) {
    out.write(hinge_range(angle, low, high));
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_fixed_update(columns: &Basis, out: &mut MaybeUninit<Basis>) {
    out.write(fixed_basis(columns));
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_frames(
    a: &Transform,
    b: &Transform,
    anchor: &V,
    parent: Option<&V>,
    child: Option<&V>,
    out_a: &mut MaybeUninit<Transform>,
    out_b: &mut MaybeUninit<Transform>,
) {
    let (new_out_a, new_out_b) = joint_frames(a, b, anchor, parent, child);
    out_a.write(new_out_a);
    out_b.write(new_out_b);
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_angle_axes(display: &V, anchor: &V, out: &mut MaybeUninit<Matrix>) {
    out.write(angle_axes(display, anchor));
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_torque(
    a: &Basis,
    b: &Basis,
    axis: &V,
    amount: f32,
    out_a: &mut MaybeUninit<Vector>,
    out_b: &mut MaybeUninit<Vector>,
) {
    let (new_out_a, new_out_b) = torque(a, b, axis, amount);
    out_a.write(new_out_a);
    out_b.write(new_out_b);
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_anchor(t: &Transform, local: &V, out: &mut MaybeUninit<V>) {
    out.write(anchor(t, local));
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_limits(low: &V, high: &V, out: &mut MaybeUninit<[V; 2]>) {
    out.write(angular_limits(low, high));
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_twist(
    current: f32,
    delta: f32,
    low: &V,
    high: &V,
    out: &mut MaybeUninit<[V; 2]>,
) {
    out.write(twist(current, delta, low, high));
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_strength(strength: f32, out: &mut MaybeUninit<[f32; 2]>) {
    out.write(joint_strength(strength));
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_drag(
    t: &Transform,
    from: &V,
    to: &V,
    temporary: i32,
    local: &mut MaybeUninit<Vector>,
    target: &mut MaybeUninit<Vector>,
    settings: &mut MaybeUninit<[f32; 2]>,
) {
    let (new_local, new_target, new_settings) = drag_joint(t, from, to, temporary != 0);
    local.write(new_local);
    target.write(new_target);
    settings.write(new_settings);
}

#[unsafe(no_mangle)]
extern "C" fn lich_game_body(mass: f32, flags: u8, out: &mut MaybeUninit<Settings>) -> bool {
    let (new_out, new_result) = body_settings(mass, flags);
    out.write(new_out);
    new_result
}

#[unsafe(no_mangle)]
pub(in crate::physics) extern "C" fn lich_game_primitive(
    flags: u8,
    size: Option<&V>,
    half: *mut Vector,
) -> f32 {
    if let Some(size) = size {
        unsafe { half.write(half_extents(*size)) };
    }
    primitive_mass(flags)
}

#[unsafe(no_mangle)]
extern "C" fn lich_game_bone_matrix(start: &V, end: &V, out: &mut MaybeUninit<Mat4>) {
    out.write(bone_matrix(start, end));
}

#[unsafe(no_mangle)]
extern "C" fn lich_game_capsule(start: &V, end: &V, radius: f32, out: &mut MaybeUninit<Capsule>) {
    out.write(capsule(start, end, radius));
}

#[unsafe(no_mangle)]
extern "C" fn lich_game_slide_joint(
    body: &Transform,
    from: &V,
    to: &V,
    pos: &V,
    out: &mut MaybeUninit<Spike>,
) {
    out.write(slide_joint(body, from, to, pos));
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
        let point = std::array::from_fn(|r| {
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

#[unsafe(no_mangle)]
extern "C" fn lich_game_to_gl(t: &Transform, out: &mut MaybeUninit<Mat4>) {
    out.write(to_matrix(t));
}

#[unsafe(no_mangle)]
extern "C" fn lich_game_from_gl(
    m: &Mat4,
    origin: Option<&Vector>,
    out: &mut MaybeUninit<Transform>,
) {
    out.write(from_matrix(m, origin));
}

#[unsafe(no_mangle)]
extern "C" fn lich_game_from_quat(q: &[f32; 4], origin: &Vector, out: &mut MaybeUninit<Transform>) {
    out.write(from_quaternion(q, origin));
}

#[unsafe(no_mangle)]
extern "C" fn lich_game_restore_inertia(inverse: &Vector, out: &mut MaybeUninit<Vector>) {
    out.write(restore_inertia(inverse));
}

#[unsafe(no_mangle)]
extern "C" fn lich_game_awake(state: i32) -> i32 {
    i32::from(awake(state))
}
