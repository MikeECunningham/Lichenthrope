//! Math/quaternions from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: quaternions.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

//!
//! Linux x86-64 game ABI. An Overdone quaternion has a user-declared
//! copy constructor, so by-value arguments and results use caller storage.
//! Vec3 and vec4 are plain floats and travel in SSE registers instead.
//! Copy the inputs before writing any result. The in-place calls are also
//! used for overlapping source and destination bones.

use crate::Ptr;
use crate::movement::{BoneTransform, Quaternion, Vec3};
use crate::quaternions::*;

#[inline]
unsafe fn read<T: Copy>(source: Ptr) -> T {
    unsafe { source.cast::<T>().read_unaligned() }
}

#[inline]
unsafe fn store<T: Copy>(dst: Ptr, value: T) -> Ptr {
    unsafe { dst.cast::<T>().write_unaligned(value) };
    dst
}

#[inline]
unsafe fn rot(p: Ptr) -> Quaternion {
    unsafe { read(p) }
}

#[inline]
unsafe fn vec(p: Ptr) -> Vec3 {
    unsafe { read(p) }
}

pub(crate) unsafe extern "C" fn copy_1(out: Ptr, other: Ptr) {
    unsafe {
        store(out, rot(other));
    }
}

/// The fourth input word is an angle, not a quaternion scalar.
#[inline]
pub(crate) unsafe fn axis_from_words(out: Ptr, axis: Ptr) {
    unsafe { axis_1(out, rot(axis)) }
}

pub(crate) unsafe extern "C" fn axis_1(out: Ptr, axis: Quaternion) {
    unsafe {
        store(out, lich_q_axis(&axis.axis, axis.w, false));
    }
}

pub(crate) unsafe fn initialize_quaternion_quaternion(this: Ptr) {
    unsafe {
        store(this, BoneTransform::IDENTITY.rotation);
    }
}

pub(crate) unsafe extern "C" fn initialize_quaternion_quaternion_2(
    this: Ptr,
    x: f32,
    y: f32,
    z: f32,
    w: f32,
) {
    unsafe {
        store(
            this,
            Quaternion {
                axis: Vec3(x, y, z),
                w,
            },
        );
    }
}

pub(crate) unsafe extern "C" fn quaternion_add_assign(this: Ptr, b: Ptr) -> Ptr {
    unsafe { store(this, lich_q_sum(&rot(this), &rot(b))) }
}

pub(crate) unsafe extern "C" fn q_normalize(output: Ptr, q: Ptr) -> Ptr {
    unsafe { store(output, lich_q_normalize(&rot(q), true)) }
}

pub(crate) unsafe extern "C" fn quat_mult(output: Ptr, a: Ptr, b: Ptr) -> Ptr {
    unsafe { store(output, lich_q_product(&rot(a), &rot(b), true)) }
}

#[inline]
pub(crate) unsafe fn quaternion_from_axis_angle(output: Ptr, axis: Ptr, angle: f32) -> Ptr {
    unsafe { store(output, lich_q_axis(&vec(axis), angle, true)) }
}

pub(crate) unsafe extern "C" fn invert(output: Ptr, q: Ptr) -> Ptr {
    unsafe { store(output, lich_q_inverse(&rot(q), true)) }
}

pub(crate) unsafe extern "C" fn invert_by_val(output: Ptr, q: Ptr) -> Ptr {
    unsafe { invert(output, q) }
}

pub(crate) unsafe extern "C" fn quaternion_multiply_vector(q: Ptr, p: Ptr) {
    unsafe {
        star_2(p, q, p);
    }
}

pub(crate) unsafe extern "C" fn slerp(output: Ptr, a: Ptr, b: Ptr, t: f32) -> Ptr {
    unsafe { store(output, lich_q_slerp(Some(&rot(a)), &rot(b), t)) }
}

pub(crate) unsafe extern "C" fn quaternion_from_mat4(output: Ptr, m: Ptr) -> Ptr {
    unsafe { store(output, lich_q_from_matrix(&read(m))) }
}

pub(crate) unsafe extern "C" fn mat4_from_quaternion(output: Ptr, q: Ptr) -> Ptr {
    unsafe {
        let mut m = [0.; 16];
        lich_q_to_mat4(&rot(q), &mut m);
        store(output, m)
    }
}

pub(crate) unsafe extern "C" fn mat3_from_quaternion(output: Ptr, q: Ptr) -> Ptr {
    unsafe {
        let mut m = [0.; 9];
        lich_q_to_mat3(&rot(q), &mut m);
        store(output, m)
    }
}

pub(crate) unsafe extern "C" fn star(output: Ptr, a: Ptr, b: Ptr) -> Ptr {
    unsafe { quat_mult(output, a, b) }
}

#[inline]
pub(crate) unsafe fn star_2(output: Ptr, q: Ptr, p: Ptr) -> Ptr {
    unsafe { store(output, lich_q_rotate_point(&rot(q), &vec(p))) }
}

pub(crate) unsafe extern "C" fn add(output: Ptr, a: Ptr, b: Ptr) -> Ptr {
    unsafe { store(output, lich_q_sum(&rot(a), &rot(b))) }
}

pub(crate) unsafe extern "C" fn different(a: Ptr, b: Ptr) -> bool {
    unsafe { !equal(a, b) }
}

pub(crate) unsafe extern "C" fn equal(a: Ptr, b: Ptr) -> bool {
    unsafe { lich_q_equal(&rot(a), &rot(b)) }
}

#[inline]
pub(crate) unsafe fn quaternion_to_euler(output: Ptr, q: Ptr) -> Ptr {
    unsafe { store(output, lich_q_to_euler(&rot(q))) }
}

pub(crate) unsafe extern "C" fn euler_to_quaternion(output: Ptr, angles: Ptr) -> Ptr {
    unsafe { store(output, lich_q_euler(&vec(angles), false, false)) }
}

pub(crate) unsafe extern "C" fn axis_value(q: Ptr) -> Quaternion {
    unsafe { lich_q_to_axis(&rot(q), true) }
}

pub(crate) unsafe extern "C" fn apply(q: Ptr, p: Ptr) -> Vec3 {
    unsafe { lich_q_rotate_point(&rot(q), &vec(p)) }
}
