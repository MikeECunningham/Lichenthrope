// Matrix entry points used only by the C++ differential driver.
// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
use crate::{graphics::transform::*, matrix::*};
type Output = std::mem::MaybeUninit<M>;
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_m3_diagonal(out: *mut M3, k: f32) {
    unsafe { out.write(m3_diagonal(k)) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_m3_from(out: *mut M3, m: &M) {
    unsafe { out.write(m3_from(m)) }
}
#[unsafe(no_mangle)]
extern "C" fn lich_m3_vec(out: &mut V, m: &M3, v: &V) {
    *out = m3_vec(m, v);
}
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_m4_diagonal(out: *mut M, k: f32) {
    unsafe { out.write(diagonal(k)) }
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_read(out: &mut V4, m: &M, pos: i32, is_row: bool) {
    *out = read(m, pos, is_row);
}
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_m4_write(m: &mut M, pos: i32, is_row: bool, v: *const f32, n: usize) {
    if n == 3 || n == 4 {
        write(m, pos, is_row, unsafe { std::slice::from_raw_parts(v, n) });
    }
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_det(e: &M) -> f32 {
    det(e)
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_mul(out: &mut Output, a: &M, b: &M) {
    out.write(multiply(a, b));
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_add(out: &mut Output, a: &M, b: &M) {
    out.write(add(a, b));
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_sub(out: &mut Output, a: &M, b: &M) {
    out.write(sub(a, b));
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_neg(out: &mut Output, m: &M) {
    out.write(neg(m));
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_equal(a: &M, b: &M) -> bool {
    equal(a, b)
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_less(a: &M, b: &M) -> bool {
    less(a, b)
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_product(out: &mut Output, m: &M, k: f32) {
    out.write(product(m, k));
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_div(out: &mut Output, m: &M, k: f32) {
    out.write(div(m, k));
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_point(out: &mut V4, m: &M, v: &V4) {
    point(out, m, v)
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_rotate(out: &mut V, m: &M, v: &V, inverse: bool) {
    *out = rotate(m, v, inverse);
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_translate(out: &mut V, m: &M, v: &V, inverse: bool) {
    *out = translate(m, v, inverse);
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_transpose(out: &mut Output, m: &M) {
    out.write(transposed(m));
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_affine(out: &mut Output, m: &M, transpose: bool) {
    out.write(affine_inverse(m, transpose));
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_inverse_transpose(out: &mut Output, e: &M) {
    out.write(inverse_transpose(e));
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_scale(m: &mut M, v: &V) {
    set_scale(m, v)
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_axis(m: &mut M, angle: f64, axis: &V, degrees: bool) {
    crate::matrix::axis(m, angle, axis, degrees)
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_simple(m: &mut M, angle: f32, axis: u32) {
    simple(m, angle, axis)
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_euler(m: &mut M, x: f64, y: f64, z: f64, part: bool) {
    euler(m, x, y, z, part)
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_rotation(m: &mut M, src: &M) {
    copy_rotation(m, src)
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_perspective(
    m: &mut M,
    fov: f32,
    aspect: f32,
    n: f32,
    f: f32,
    infinite: bool,
) {
    perspective(m, fov, aspect, n, f, infinite)
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_ortho(m: &mut M, l: f32, r: f32, b: f32, t: f32, n: f32, f: f32) {
    ortho(m, l, r, b, t, n, f)
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_normalize(m: &mut M) {
    normalize_rotation(m)
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_orthogonal(m: &mut M, rows: bool) {
    orthogonal(m, rows)
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_look(m: &mut M, cam: &V, target: &V, up: &V) {
    look(m, cam, target, up)
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_add_rotation(m: &mut M, v: &V) {
    add_rotation(m, v)
}
#[unsafe(no_mangle)]
extern "C" fn lich_m4_axis_angle(out: &mut V4, m: &M) {
    axis_angle(out, m)
}
