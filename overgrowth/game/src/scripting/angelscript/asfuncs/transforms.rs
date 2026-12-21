//! AngelScript value operations. Read arguments before writing any output.
//! ObjectFirst and ObjectLast have different copy constructor conventions.
// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
use crate::{
    Ptr,
    graphics::transform::{self, M},
    math::{
        matrix,
        script::operand::{Arg, Output},
    },
    movement::{BoneTransform as Bone, Quaternion, Vec3},
    quaternions::{
        lich_q_axis, lich_q_from_matrix, lich_q_product, lich_q_rotate_point, lich_q_slerp,
    },
    view::Components,
};
type M3 = [f32; 9];

pub(super) extern "C" fn axis_angle(v: Components<4>, out: &Output<Quaternion>) {
    let [x, y, z, w] = v.0;
    out.init(lich_q_axis(&Vec3(x, y, z), w, false));
}
pub(super) extern "C" fn rotation(out: &Output<Quaternion>, m: &Arg<M>) -> Ptr {
    out.store(lich_q_from_matrix(&m.read()))
}
pub(super) extern "C" fn assign(dst: &Arg<Quaternion>, src: &Arg<Quaternion>) -> Ptr {
    dst.assign(src.read())
}
pub(super) extern "C" fn product(
    out: &Output<Quaternion>,
    a: &Arg<Quaternion>,
    b: &Arg<Quaternion>,
) -> Ptr {
    out.store(lich_q_product(&a.read(), &b.read(), true))
}
pub(super) extern "C" fn rotate(a: &Arg<Quaternion>, b: &Arg<Vec3>) -> Components<3> {
    let Vec3(x, y, z) = lich_q_rotate_point(&a.read(), &b.read());
    Components([x, y, z])
}
pub(super) extern "C" fn interpolate(
    out: &Output<Quaternion>,
    a: &Arg<Quaternion>,
    b: &Arg<Quaternion>,
    t: f32,
) -> Ptr {
    out.store(lich_q_slerp(Some(&a.read()), &b.read(), t))
}
pub(super) extern "C" fn destroy(_: Ptr) {}

pub(super) extern "C" fn bone(out: &Output<Bone>) {
    out.init(Bone::IDENTITY)
}
pub(super) extern "C" fn bone_copy(out: &Output<Bone>, src: &Arg<Bone>) {
    out.init(src.read())
}
pub(super) extern "C" fn from_matrix(out: &Output<Bone>, m: &Arg<M>) {
    out.init(Bone::from_matrix(&m.read()))
}
pub(super) extern "C" fn to_matrix(out: &Output<M>, b: &Arg<Bone>) -> Ptr {
    out.store(b.read().matrix())
}
pub(super) extern "C" fn compose(out: &Output<Bone>, a: &Arg<Bone>, b: &Arg<Bone>) -> Ptr {
    out.store(a.read().compose(b.read()))
}
pub(super) extern "C" fn equal(a: &Arg<Bone>, b: &Arg<Bone>) -> bool {
    let (a, b) = (a.read(), b.read());
    a.origin == b.origin && a.rotation == b.rotation
}
pub(super) extern "C" fn rotate_bone(
    out: &Output<Bone>,
    q: &Arg<Quaternion>,
    b: &Arg<Bone>,
) -> Ptr {
    out.store(b.read().rotated_by(q.read()))
}
pub(super) extern "C" fn transform_point(a: &Arg<Bone>, b: &Arg<Vec3>) -> Components<3> {
    let Vec3(x, y, z) = a.read().point(b.read());
    Components([x, y, z])
}
pub(super) extern "C" fn invert_bone(out: &Output<Bone>, b: &Arg<Bone>) -> Ptr {
    out.store(b.read().inverse())
}
pub(super) extern "C" fn blend(out: &Output<Bone>, a: &Arg<Bone>, b: &Arg<Bone>, t: f32) -> Ptr {
    out.store(a.read().blend(b.read(), t))
}

pub(super) extern "C" fn mat3(out: &Output<M3>) {
    out.init(matrix::m3_diagonal(1.))
}
pub(super) extern "C" fn mat3_point(m: &Arg<M3>, v: &Arg<[f32; 3]>) -> Components<3> {
    Components(matrix::m3_vec(&m.read(), &v.read()))
}
pub(super) extern "C" fn mat4(out: &Output<M>) {
    out.init(transform::identity())
}
pub(super) extern "C" fn transpose(out: &Output<M>, m: &Arg<M>) -> Ptr {
    out.store(matrix::transposed(&m.read()))
}
pub(super) extern "C" fn inverse(out: &Output<M>, m: &Arg<M>) -> Ptr {
    out.store(matrix::transposed(&matrix::inverse_transpose(&m.read())))
}
pub(super) extern "C" fn mix(out: &Output<M>, a: &Arg<M>, b: &Arg<M>, t: f32) -> Ptr {
    let (a, b) = (a.read(), b.read());
    out.store(std::array::from_fn(|i| {
        crate::math::values::mix(a[i], b[i], t)
    }))
}
pub(super) extern "C" fn set_rotation(src: &Arg<M>, dst: &Arg<M>) {
    let mut value = dst.read();
    matrix::copy_rotation(&mut value, &src.read());
    dst.assign(value);
}
pub(super) extern "C" fn get_rotation(out: &Output<M>, src: &Arg<M>) -> Ptr {
    let mut value = transform::identity();
    matrix::copy_rotation(&mut value, &src.read());
    out.store(value)
}
// The SDK's column API operates on XYZ, leaves W alone and ignores invalid
// writes. An invalid read returns a zero vector. opIndex separately throws.
pub(super) extern "C" fn set_column(i: i32, v: Components<3>, m: &Arg<M>) {
    if (0..4).contains(&i) {
        let mut value = m.read();
        let offset = i as usize * 4;
        value[offset..offset + 3].copy_from_slice(&v.0);
        m.assign(value);
    }
}
pub(super) extern "C" fn get_column(i: i32, m: &Arg<M>) -> Components<3> {
    Components(matrix::read(&m.read(), i, false)).xyz()
}
pub(super) extern "C" fn set_translation(v: Components<3>, m: &Arg<M>) {
    set_column(3, v, m)
}
pub(super) extern "C" fn get_translation(m: &Arg<M>) -> Components<3> {
    get_column(3, m)
}
