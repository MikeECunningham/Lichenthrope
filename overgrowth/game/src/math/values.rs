//! Value operations from Wolfire's vec2.h, vec3math.h, mat4.h and
//! quaternions.h. Preserve the order of the scalar operations. Copy inputs
//! before writing to allow assignment to self and aliased script outputs.
//! Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
use crate::{Ptr, view::Components};

type V3 = Components<3>;

#[inline]
pub(crate) unsafe fn scale(out: Ptr, vec: Ptr, k: f32) {
    unsafe {
        V3::load(vec).mul(V3::splat(k)).store(out);
    }
}

#[inline]
pub(crate) unsafe fn divide(out: Ptr, vec: Ptr, k: f32) {
    unsafe {
        V3::load(vec).div(V3::splat(k)).store(out);
    }
}

#[inline]
pub(crate) unsafe fn normalize(out: Ptr, vec: Ptr) {
    let v = unsafe { V3::load(vec) };
    let sq = v.length_squared();
    let unit = if sq == 0.0 {
        V3::splat(0.0)
    } else {
        v.div(V3::splat(sq.sqrt()))
    };
    unsafe {
        unit.store(out);
    }
}

#[inline]
pub(crate) unsafe fn distance(a: Ptr, b: Ptr) -> f32 {
    unsafe { V3::load(a).sub(V3::load(b)).length_squared().sqrt() }
}

#[inline]
pub(crate) unsafe fn xyz(out: Ptr, v: Ptr) {
    unsafe {
        V3::load(v).store(out);
    }
}

#[inline]
pub(crate) unsafe fn add2(out: Ptr, a: Ptr, b: Ptr) {
    unsafe {
        Components::<2>::load(a).add(Components::load(b)).store(out);
    }
}

#[inline]
pub(crate) unsafe fn sub2(out: Ptr, a: Ptr, b: Ptr) {
    unsafe {
        Components::<2>::load(a).sub(Components::load(b)).store(out);
    }
}

#[inline]
pub(crate) unsafe fn matrix_element(m: Ptr, index: i32) -> Ptr {
    m.cast::<f32>().wrapping_offset(index as isize).cast()
}

// vec4::operator=(const vec3&) updates only the spatial coordinates.
#[inline]
pub(crate) unsafe fn assign_xyz(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { V3::load(src).store(dst) }
}

// The quaternion and origin are adjacent in a BoneTransform. Preserve
// their bits even if the pose is between normalization passes.
#[inline]
pub(crate) unsafe fn assign_pose(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { Components::<7>::load(src).store(dst) }
}

#[inline]
pub(crate) unsafe fn assign_matrix(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { Components::<16>::load(src).store(dst) }
}

#[inline]
pub(crate) unsafe fn assign_rotation(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { Components::<4>::load(src).store(dst) }
}

#[inline]
pub(crate) unsafe fn clear<const N: usize>(dst: Ptr) {
    unsafe { dst.cast::<f32>().write_bytes(0, N) }
}

#[inline]
pub(crate) unsafe fn two_identity(dst: Ptr) {
    unsafe {
        super::mat4::mat4_load_identity(dst);
        super::mat4::mat4_load_identity(dst.add(64));
    }
}

// Preserve the native evaluation order and conversion points. The
// double-alpha overload converts the two weights independently for
// float vectors. The scalar overload promotes both endpoints instead.
#[inline]
pub(crate) extern "C" fn mix(a: f32, b: f32, t: f32) -> f32 {
    a * (1. - t) + b * t
}
#[inline]
pub(crate) fn mix_wide(a: f32, b: f32, t: f64) -> f32 {
    (f64::from(a) * (1. - t) + f64::from(b) * t) as f32
}
unsafe fn weighted<const N: usize, T: Copy>(out: Ptr, a: Ptr, b: Ptr, op: impl Fn(T, T) -> T) {
    unsafe {
        let lhs = a.cast::<[T; N]>().read_unaligned();
        let rhs = b.cast::<[T; N]>().read_unaligned();
        let value = std::array::from_fn(|i| op(lhs[i], rhs[i]));
        out.cast::<[T; N]>().write_unaligned(value);
    }
}
pub(crate) unsafe fn mix_vector<const N: usize>(out: Ptr, a: Ptr, b: Ptr, t: f32) {
    unsafe {
        weighted::<N, f32>(out, a, b, |x, y| mix(x, y, t));
    }
}
pub(crate) unsafe fn mix_pair(out: Ptr, a: Ptr, b: Ptr, t: f64) {
    unsafe {
        weighted::<2, f32>(out, a, b, |x, y| x * ((1. - t) as f32) + y * (t as f32));
    }
}
pub(crate) unsafe fn mix_position(out: Ptr, a: Ptr, b: Ptr, t: f64) {
    unsafe {
        weighted::<3, f64>(out, a, b, |x, y| x * (1. - t) + y * t);
    }
}
pub(crate) unsafe fn mix_rotation(out: Ptr, a: Ptr, b: Ptr, t: f32) {
    unsafe {
        super::quaternions::slerp(out, a, b, t);
    }
}

#[inline]
pub(crate) unsafe fn negate(out: Ptr, v: Ptr) {
    unsafe {
        scale(out, v, -1.0);
    }
}

#[inline]
pub(crate) unsafe fn divide_pixels(out: Ptr, v: Ptr, denominator: i32) {
    unsafe {
        let pixels = v.cast::<[i32; 2]>().read_unaligned();
        out.cast::<[i32; 2]>()
            .write_unaligned(pixels.map(|x| x / denominator));
    }
}

#[inline]
pub(crate) unsafe fn div2(out: Ptr, a: Ptr, b: Ptr) {
    unsafe {
        Components::<2>::load(a).div(Components::load(b)).store(out);
    }
}

#[inline]
pub(crate) unsafe fn normalize2(out: Ptr, v: Ptr) {
    // The old zero check also read vec[2] from a two-component value.
    // Only the two coordinates can contribute to its length.
    unsafe {
        let v = Components::<2>::load(v);
        let unit = if v.0 == [0.0, 0.0] {
            Components::splat(0.0)
        } else {
            v.div(Components::splat(v.length_squared().sqrt()))
        };
        unit.store(out);
    }
}

#[inline]
pub(crate) unsafe fn cross4(out: Ptr, a: Ptr, b: Ptr) {
    unsafe {
        let [x, y, z] = V3::load(a).cross(V3::load(b)).0;
        Components([x, y, z, 1.0]).store(out);
    }
}

#[inline]
pub(crate) unsafe fn lerp4(out: Ptr, a: Ptr, b: Ptr, t: f32) {
    unsafe {
        let lhs = Components::<4>::load(a).mul(Components::splat(1.0 - t));
        let rhs = Components::<4>::load(b).mul(Components::splat(t));
        lhs.add(rhs).store(out);
    }
}

#[inline]
pub(crate) unsafe fn matrix_at(m: Ptr, row: i32, col: i32) -> Ptr {
    unsafe { matrix_element(m, row + col * 4) }
}

#[inline]
pub(crate) unsafe fn set_rotation_part(m: Ptr, src: Ptr) {
    unsafe {
        let mut rotation = Components::<16>::load(src);
        super::mat4::mat4_set_rotation_part(m, std::ptr::from_mut(&mut rotation).cast());
    }
}

#[inline]
pub(crate) unsafe fn unit_rotation(out: Ptr, q: Ptr) {
    unsafe {
        super::quaternions::q_normalize(out, q);
    }
}

#[inline]
pub(crate) unsafe fn apply_rotation(out: Ptr, q: Ptr, v: Ptr) {
    unsafe {
        let p = super::quaternions::apply(q, v);
        out.cast::<crate::movement::Vec3>().write_unaligned(p);
    }
}

#[inline]
pub(crate) unsafe fn axis_angle(out: Ptr, q: Ptr) {
    unsafe {
        let p = super::quaternions::axis_value(q);
        out.cast::<crate::movement::Quaternion>().write_unaligned(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_results_keep_homogeneous_and_neighbor_components() {
        let mut a = [1f32, 0., 0., -6.];
        let mut b = [0f32, 1., 0., 4.];
        let p = a.as_mut_ptr().cast();
        let q = b.as_mut_ptr().cast();
        unsafe {
            cross4(p, p, q);
            lerp4(q, q, p, 0.25);
        }
        assert_eq!(a, [0., 0., 1., 1.]);
        assert_eq!(b, [0., 0.75, 0.25, 4.]);
        let p = a.as_mut_ptr().cast();
        unsafe { normalize2(p, p) }
        assert_eq!(a, [0., 0., 1., 1.]);
        let p = b.as_mut_ptr().cast();
        unsafe { normalize2(p, p) }
        assert_eq!(b, [0., 1., 0.25, 4.]);
    }

    #[test]
    fn matrices_use_column_stride_and_pixel_division_truncates() {
        let mut m = [0f32; 16];
        let p = m.as_mut_ptr().cast();
        unsafe { matrix_at(p, 2, 1).cast::<f32>().write(8.0) }
        assert_eq!(m[6], 8.);
        let mut x = [-7i32, 11];
        let p = x.as_mut_ptr().cast();
        unsafe { divide_pixels(p, p, 2) }
        assert_eq!(x, [-3, 5]);
    }

    #[test]
    fn normalization_allows_in_place_and_preserves_zero_rule() {
        let mut v = [0.0f32, -0.0, 0.0, 61.0];
        let p = v.as_mut_ptr().cast();
        unsafe { normalize(p, p) }
        assert_eq!(v.map(f32::to_bits), [0, 0, 0, 61f32.to_bits()]);
        v[0] = 4.;
        v[2] = 3.;
        let p = v.as_mut_ptr().cast();
        unsafe { normalize(p, p) }
        assert_eq!(v, [0.8, 0., 0.6, 61.]);
    }

    #[test]
    fn partial_assignment_retains_the_destination_w() {
        let mut dst = [0., 0., 0., -27.5f32];
        let mut xyz = [-0., 23., -14.5f32];
        let address = dst.as_mut_ptr().cast();
        unsafe {
            assert_eq!(assign_xyz(address, xyz.as_mut_ptr().cast()), address);
            assert_eq!(assign_xyz(address, address), address);
        }
        assert_eq!(
            dst.map(f32::to_bits),
            [-0., 23., -14.5, -27.5].map(f32::to_bits)
        );
    }

    #[test]
    fn assigning_a_matrix_does_not_read_a_partial_result() {
        let mut v: [f32; 17] = std::array::from_fn(|i| i as f32);
        let p = v.as_mut_ptr().cast();
        unsafe {
            let dst = matrix_element(p, 1);
            assert_eq!(assign_matrix(dst, p), dst);
        }
        assert!((1..17).all(|i| v[i] == (i - 1) as f32));
    }
}
