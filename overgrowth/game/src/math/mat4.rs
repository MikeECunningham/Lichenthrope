//! Math/mat4 from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: mat4.cpp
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

// Adapters for legacy scene records and script objects. Each Ptr here is a
// float-aligned column-major matrix or vector, with enough elements for the
// specified operation. Outputs may be uninitialized or overlap an input.
// Compute the full value before storing and never construct a reference
// to uninitialized destination memory.
use super::matrix;
use crate::{
    Ptr,
    graphics::transform::{self, M, V, V4, identity},
    view::Components,
};

#[inline]
unsafe fn store(dst: Ptr, value: M) -> Ptr {
    unsafe { dst.cast::<M>().write(value) }
    dst
}
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn initialize_mat4_mat4(
    this: Ptr,
    e0: f32,
    e1: f32,
    e2: f32,
    e3: f32,
    e4: f32,
    e5: f32,
    e6: f32,
    e7: f32,
    e8: f32,
    e9: f32,
    e10: f32,
    e11: f32,
    e12: f32,
    e13: f32,
    e14: f32,
    e15: f32,
) {
    unsafe {
        store(
            this,
            [
                e0, e1, e2, e3, e4, e5, e6, e7, e8, e9, e10, e11, e12, e13, e14, e15,
            ],
        );
    }
}

#[inline]
pub(crate) unsafe fn initialize_mat4_mat4_2(this: Ptr, rhs: Ptr) {
    unsafe { this.cast::<M>().copy_from(rhs.cast(), 1) }
}
pub(crate) use initialize_mat4_mat4_2 as initialize_mat4_mat4_3;

pub(crate) unsafe fn initialize_mat4_mat4_4(this: Ptr, k: f32) {
    unsafe {
        store(this, matrix::diagonal(k));
    }
}
#[inline]
pub(crate) unsafe fn mat4_load_identity(this: Ptr) {
    unsafe {
        store(this, identity());
    }
}
pub(crate) unsafe fn mat4_get_column(this: Ptr, p: i32) -> Components<4> {
    unsafe { Components(matrix::read(&*this.cast::<M>(), p, false)) }
}
pub(crate) unsafe fn mat4_get_column_vec3(this: Ptr, p: i32) -> Components<3> {
    unsafe { mat4_get_column(this, p).xyz() }
}
pub(crate) unsafe fn mat4_set_column_2(this: Ptr, p: i32, v: Ptr) {
    if (0..4).contains(&p) {
        unsafe {
            this.cast::<V4>()
                .add(p as usize)
                .cast::<V>()
                .write(v.cast::<V>().read())
        }
    }
}

#[inline]
pub(crate) unsafe fn mat4_add(output: Ptr, this: Ptr, b: Ptr) -> Ptr {
    unsafe { store(output, matrix::add(&*this.cast(), &*b.cast())) }
}
#[inline]
pub(crate) unsafe fn mat4_star(output: Ptr, this: Ptr, b: Ptr) -> Ptr {
    unsafe { store(output, transform::multiply(&*this.cast(), &*b.cast())) }
}
pub(crate) unsafe fn mat4_star_2(output: Ptr, this: Ptr, k: f32) -> Ptr {
    unsafe { store(output, matrix::product(&*this.cast(), k)) }
}
pub(crate) unsafe fn mat4_add_assign(this: Ptr, b: Ptr) {
    unsafe {
        mat4_add(this, this, b);
    }
}
pub(crate) unsafe fn mat4_mul_assign(this: Ptr, b: Ptr) {
    unsafe {
        mat4_star(this, this, b);
    }
}
pub(crate) unsafe fn mat4_equal(this: Ptr, b: Ptr) -> bool {
    unsafe { matrix::equal(&*this.cast(), &*b.cast()) }
}
pub(crate) unsafe fn mat4_different(this: Ptr, b: Ptr) -> bool {
    unsafe { !mat4_equal(this, b) }
}
pub(crate) unsafe fn mat4_star_3(this: Ptr, v: Ptr) -> Components<4> {
    let mut out = [0.; 4];
    unsafe { transform::point(&mut out, &*this.cast(), &*v.cast()) }
    Components(out)
}
pub(crate) unsafe fn mat4_star_4(this: Ptr, v: Ptr) -> Components<3> {
    let [x, y, z] = unsafe { v.cast::<V>().read() };
    let mut out = [0.; 4];
    unsafe { transform::point(&mut out, &*this.cast(), &[x, y, z, 1.]) }
    Components(out).xyz()
}
pub(crate) unsafe fn mat4_get_rotatedvec3(this: Ptr, v: Ptr) -> Components<3> {
    unsafe { Components(matrix::rotate(&*this.cast(), &*v.cast(), false)) }
}
pub(crate) unsafe fn mat4_get_translatedvec3(this: Ptr, v: Ptr) -> Components<3> {
    unsafe { Components(matrix::translate(&*this.cast(), &*v.cast(), false)) }
}

pub(crate) unsafe fn transpose(output: Ptr, a: Ptr) -> Ptr {
    unsafe { store(output, matrix::transposed(&*a.cast())) }
}
pub(crate) unsafe fn invert(output: Ptr, a: Ptr) -> Ptr {
    unsafe {
        store(
            output,
            matrix::transposed(&matrix::inverse_transpose(&*a.cast())),
        )
    }
}
pub(crate) unsafe fn mat4_get_inverse_transpose(output: Ptr, this: Ptr) -> Ptr {
    unsafe { store(output, matrix::inverse_transpose(&*this.cast())) }
}

fn scaled(v: V) -> M {
    let mut result = identity();
    matrix::set_scale(&mut result, &v);
    result
}
pub(crate) unsafe fn mat4_set_scale(this: Ptr, v: Ptr) {
    unsafe {
        store(this, scaled(v.cast::<V>().read()));
    }
}
pub(crate) unsafe fn mat4_set_uniform_scale(this: Ptr, k: f32) {
    unsafe {
        store(this, scaled([k; 3]));
    }
}
pub(crate) unsafe fn mat4_set_translation_part(this: Ptr, v: Ptr) {
    unsafe { mat4_set_column_2(this, 3, v) }
}
pub(crate) unsafe fn mat4_get_translation_part(this: Ptr) -> Components<3> {
    unsafe { Components(this.cast::<f32>().add(12).cast::<V>().read()) }
}
pub(crate) unsafe fn mat4_set_translation(this: Ptr, v: Ptr) {
    let mut t = identity();
    unsafe {
        t[12..15].copy_from_slice(&*v.cast::<V>());
        store(this, t);
    }
}
pub(crate) unsafe fn mat4_add_translation(this: Ptr, v: Ptr) {
    unsafe {
        let t = mat4_get_translatedvec3(this, v);
        t.store(this.cast::<f32>().add(12).cast());
    }
}
pub(crate) unsafe fn mat4_set_rotation_axis_rad(this: Ptr, a: f64, v: Ptr) {
    let mut result = identity();
    unsafe {
        matrix::axis(&mut result, a, &*v.cast(), false);
        store(this, result);
    }
}
unsafe fn rotate(this: Ptr, a: f32, axis: u32) {
    let mut result = identity();
    matrix::simple(&mut result, a, axis);
    unsafe {
        store(this, result);
    }
}
pub(crate) unsafe fn mat4_set_rotation_x(this: Ptr, a: f32) {
    unsafe { rotate(this, a, 0) }
}
pub(crate) unsafe fn mat4_set_rotation_y(this: Ptr, a: f32) {
    unsafe { rotate(this, a, 1) }
}
pub(crate) unsafe fn mat4_set_rotation_z(this: Ptr, a: f32) {
    unsafe { rotate(this, a, 2) }
}
pub(crate) unsafe fn mat4_set_rotation_part(this: Ptr, a: Ptr) {
    unsafe {
        let src = a.cast::<M>().read();
        matrix::copy_rotation(&mut *this.cast(), &src);
    }
}
pub(crate) unsafe fn mat4_get_rotation_part(output: Ptr, this: Ptr) -> Ptr {
    let mut result = identity();
    unsafe {
        matrix::copy_rotation(&mut result, &*this.cast());
        store(output, result)
    }
}
pub(crate) unsafe fn mat4_set_ortho(this: Ptr, l: f32, r: f32, b: f32, t: f32, n: f32, f: f32) {
    let mut result = identity();
    matrix::ortho(&mut result, l, r, b, t, n, f);
    unsafe {
        store(this, result);
    }
}
pub(crate) unsafe fn mat4_add_rotation(this: Ptr, v: Ptr) {
    unsafe {
        let change = v.cast::<V>().read();
        matrix::add_rotation(&mut *this.cast(), &change);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::MaybeUninit;

    #[test]
    fn aliased_script_outputs_read_the_original_operands() {
        let mut a = identity();
        a[0] = 2.;
        a[5] = 3.;
        a[12..15].copy_from_slice(&[2., 4., 7.]);
        let squared = transform::multiply(&a, &a);
        let mut rhs = a;
        let mut out = MaybeUninit::<M>::uninit();
        let p: Ptr = (&raw mut a).cast();
        let q: Ptr = (&raw mut rhs).cast();
        unsafe {
            // Script temporaries can be uninitialized. Assignment can also alias
            // the right argument or both operands at once.
            mat4_star(out.as_mut_ptr().cast(), p, q);
            assert_eq!(out.assume_init(), squared);
            mat4_star(q, p, q);
            mat4_mul_assign(p, p);
            assert_eq!(rhs, squared);
            assert_eq!(a, squared);
            transpose(p, p);
            assert_eq!(a, matrix::transposed(&squared));
            mat4_set_rotation_part(q, q);
            assert_eq!(rhs, squared);
        }
    }

    #[test]
    fn column_bounds_and_in_place_subvectors() {
        let mut a = identity();
        let p: Ptr = (&raw mut a).cast();
        unsafe {
            for invalid in [-1, 4, i32::MIN, i32::MAX] {
                assert_eq!(mat4_get_column(p, invalid).0, [0.; 4]);
                mat4_set_column_2(p, invalid, p);
                assert_eq!(a, identity());
            }
            mat4_set_translation_part(p, p);
            assert_eq!(mat4_get_column(p, 3).0, [1., 0., 0., 1.]);
            mat4_add_translation(p, p.cast::<f32>().add(12).cast());
            assert_eq!(mat4_get_column(p, 3).0, [2., 0., 0., 1.]);
        }
    }
}
