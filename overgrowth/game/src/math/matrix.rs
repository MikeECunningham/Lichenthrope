//! Rust port of Wolfire Games' mat3.cpp and mat4.cpp, © 2022 Wolfire Games LLC,
//! Apache-2.0. Overdone uses column-major matrices and reversed-Z projection.
//! Operations preserve the order of products, the affine shortcuts and the
//! distinct rounding points of the original C++ implementations.
//!
//! All matrix storage is owned by the caller. Form the result before
//! overwriting an operand, including when a script assigns to itself.
#![forbid(unsafe_code)]
use crate::graphics::transform::*;
use crate::physics::scalar::{self, acos};
use std::{array::from_fn, f64::consts::PI};
pub(crate) type M3 = [f32; 9];

fn sqrt(x: f32) -> f32 {
    if crate::job::presenting() {
        x.sqrt()
    } else {
        scalar::sqrt(x)
    }
}
fn sin_cos(x: f32) -> (f32, f32) {
    if crate::job::presenting() {
        x.sin_cos()
    } else {
        (scalar::sin(x), scalar::cos(x))
    }
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalize(v: V) -> V {
    let n = dot(v, v);
    if n == 0. {
        return [0.; 3];
    }
    let len = sqrt(n);
    v.map(|x| x / len)
}
pub(crate) fn transposed(m: &M) -> M {
    from_fn(|i| m[i % 4 * 4 + i / 4])
}

pub(crate) fn m3_diagonal(k: f32) -> M3 {
    from_fn(|i| if i % 4 == 0 { k } else { 0. })
}
pub(crate) fn m3_from(m: &M) -> M3 {
    from_fn(|i| m[i / 3 * 4 + i % 3])
}
pub(crate) fn m3_vec(m: &M3, v: &V) -> V {
    from_fn(|i| m[i] * v[0] + m[i + 3] * v[1] + m[i + 6] * v[2])
}
pub(crate) fn diagonal(k: f32) -> M {
    from_fn(|i| if i % 5 == 0 { k } else { 0. })
}
pub(crate) fn read(m: &M, pos: i32, is_row: bool) -> V4 {
    let p = pos as usize;
    if p >= 4 {
        [0.; 4]
    } else if is_row {
        from_fn(|j| m[p + j * 4])
    } else {
        from_fn(|j| m[p * 4 + j])
    }
}
pub(crate) fn write(m: &mut M, pos: i32, is_row: bool, v: &[f32]) {
    let n = v.len();
    let p = pos as usize;
    if p < 4 && (n == 3 || n == 4) {
        for j in 0..n {
            m[if is_row { p + j * 4 } else { p * 4 + j }] = v[j];
        }
    }
}
pub(crate) fn det(e: &M) -> f32 {
    // The public method returns only the upper-left 3x3 determinant.
    e[0] * e[5] * e[10] - e[0] * e[6] * e[9] - e[1] * e[4] * e[10]
        + e[2] * e[4] * e[9]
        + e[1] * e[6] * e[8]
        - e[2] * e[5] * e[8]
}

pub(crate) fn add(a: &M, b: &M) -> M {
    from_fn(|i| a[i] + b[i])
}
pub(crate) fn sub(a: &M, b: &M) -> M {
    from_fn(|i| a[i] - b[i])
}
pub(crate) fn neg(m: &M) -> M {
    m.map(|x| -x)
}
pub(crate) fn equal(a: &M, b: &M) -> bool {
    a == b
}
pub(crate) fn less(a: &M, b: &M) -> bool {
    // The engine asks whether *any* corresponding entry is smaller.
    (0..16).any(|i| a[i] < b[i])
}
pub(crate) fn product(m: &M, k: f32) -> M {
    m.map(|x| x * k)
}
fn divide(m: M, k: f32) -> M {
    if k == 0. || k == 1. {
        m
    } else {
        let t = 1. / k;
        m.map(|x| x * t)
    }
}
pub(crate) fn div(m: &M, k: f32) -> M {
    divide(*m, k)
}

pub(crate) fn rotate(m: &M, v: &V, inverse: bool) -> V {
    from_fn(|i| dot(if inverse { column(m, i) } else { row(m, i) }, *v))
}
pub(crate) fn translate(m: &M, v: &V, inverse: bool) -> V {
    from_fn(|i| {
        if inverse {
            v[i] - m[12 + i]
        } else {
            v[i] + m[12 + i]
        }
    })
}

pub(crate) fn affine_inverse(m: &M, transpose: bool) -> M {
    let t = column(m, 3);
    let mut r = identity();
    for i in 0..3 {
        let c = column(m, i);
        r[i * 4..i * 4 + 3].copy_from_slice(&c);
        r[i * 4 + 3] = -dot(c, t);
    }
    if transpose { r } else { transposed(&r) }
}

// Preserve even the asymmetric last four cofactor expressions, since
// regrouping either triplet changes the rounding of the inverse.
pub(crate) fn inverse_transpose(e: &M) -> M {
    let mut t = [0.; 12];
    let mut r = [0.; 16];
    // calculate pairs for first 8 elements (cofactors)
    t[0] = e[10] * e[15];
    t[1] = e[11] * e[14];
    t[2] = e[9] * e[15];
    t[3] = e[11] * e[13];
    t[4] = e[9] * e[14];
    t[5] = e[10] * e[13];
    t[6] = e[8] * e[15];
    t[7] = e[11] * e[12];
    t[8] = e[8] * e[14];
    t[9] = e[10] * e[12];
    t[10] = e[8] * e[13];
    t[11] = e[9] * e[12];

    // calculate first 8 elements (cofactors)
    r[0] = t[0] * e[5] + t[3] * e[6] + t[4] * e[7] - t[1] * e[5] - t[2] * e[6] - t[5] * e[7];

    r[1] = t[1] * e[4] + t[6] * e[6] + t[9] * e[7] - t[0] * e[4] - t[7] * e[6] - t[8] * e[7];

    r[2] = t[2] * e[4] + t[7] * e[5] + t[10] * e[7] - t[3] * e[4] - t[6] * e[5] - t[11] * e[7];

    r[3] = t[5] * e[4] + t[8] * e[5] + t[11] * e[6] - t[4] * e[4] - t[9] * e[5] - t[10] * e[6];

    r[4] = t[1] * e[1] + t[2] * e[2] + t[5] * e[3] - t[0] * e[1] - t[3] * e[2] - t[4] * e[3];

    r[5] = t[0] * e[0] + t[7] * e[2] + t[8] * e[3] - t[1] * e[0] - t[6] * e[2] - t[9] * e[3];

    r[6] = t[3] * e[0] + t[6] * e[1] + t[11] * e[3] - t[2] * e[0] - t[7] * e[1] - t[10] * e[3];

    r[7] = t[4] * e[0] + t[9] * e[1] + t[10] * e[2] - t[5] * e[0] - t[8] * e[1] - t[11] * e[2];

    // calculate pairs for second 8 elements (cofactors)
    t[0] = e[2] * e[7];
    t[1] = e[3] * e[6];
    t[2] = e[1] * e[7];
    t[3] = e[3] * e[5];
    t[4] = e[1] * e[6];
    t[5] = e[2] * e[5];
    t[6] = e[0] * e[7];
    t[7] = e[3] * e[4];
    t[8] = e[0] * e[6];
    t[9] = e[2] * e[4];
    t[10] = e[0] * e[5];
    t[11] = e[1] * e[4];

    // calculate second 8 elements (cofactors)
    r[8] = t[0] * e[13] + t[3] * e[14] + t[4] * e[15] - t[1] * e[13] - t[2] * e[14] - t[5] * e[15];

    r[9] = t[1] * e[12] + t[6] * e[14] + t[9] * e[15] - t[0] * e[12] - t[7] * e[14] - t[8] * e[15];

    r[10] =
        t[2] * e[12] + t[7] * e[13] + t[10] * e[15] - t[3] * e[12] - t[6] * e[13] - t[11] * e[15];

    r[11] =
        t[5] * e[12] + t[8] * e[13] + t[11] * e[14] - t[4] * e[12] - t[9] * e[13] - t[10] * e[14];

    r[12] = t[2] * e[10] + t[5] * e[11] + t[1] * e[9] - t[4] * e[11] - t[0] * e[9] - t[3] * e[10];

    r[13] = t[8] * e[11] + t[0] * e[8] + t[7] * e[10] - t[6] * e[10] - t[9] * e[11] - t[1] * e[8];

    r[14] = t[6] * e[9] + t[11] * e[11] + t[3] * e[8] - t[10] * e[11] - t[2] * e[8] - t[7] * e[9];

    r[15] = t[10] * e[10] + t[4] * e[8] + t[9] * e[9] - t[8] * e[9] - t[11] * e[10] - t[5] * e[8];

    // calculate determinant
    let det = e[0] * r[0] + e[1] * r[1] + e[2] * r[2] + e[3] * r[3];

    if det == 0. {
        identity()
    } else {
        divide(r, det)
    }
}
pub(crate) fn set_scale(m: &mut M, v: &V) {
    *m = identity();
    for i in 0..3 {
        m[i * 5] = v[i];
    }
}
fn trig(x: f64) -> (f64, f64) {
    if crate::job::presenting() {
        x.sin_cos()
    } else {
        (libm::sin(x), libm::cos(x))
    }
}
fn radians(x: f64) -> f64 {
    PI * x / 180.
}
pub(crate) fn axis(m: &mut M, angle: f64, axis: &V, degrees: bool) {
    let [x, y, z] = normalize(*axis);
    let (s, c) = trig(if degrees { radians(angle) } else { angle });
    let (s, c) = (s as f32, c as f32);
    let w = 1. - c;
    let diag = |x: f32| x * x + c * (1. - x * x);
    *m = [
        diag(x),
        x * y * w + s * z,
        x * z * w - s * y,
        0.,
        x * y * w - s * z,
        diag(y),
        y * z * w + s * x,
        0.,
        x * z * w + s * y,
        y * z * w - s * x,
        diag(z),
        0.,
        0.,
        0.,
        0.,
        1.,
    ];
}
pub(crate) fn simple(m: &mut M, angle: f32, axis: u32) {
    let (s, c) = sin_cos(angle);
    let i = (axis as usize + 1) % 3;
    let j = (i + 1) % 3;
    *m = identity();
    m[i * 5] = c;
    m[j * 5] = c;
    m[i * 4 + j] = s;
    m[j * 4 + i] = -s;
}
pub(crate) fn euler(m: &mut M, x: f64, y: f64, z: f64, part: bool) {
    let (sr, cr) = trig(radians(x));
    let (sp, cp) = trig(radians(y));
    let (sy, cy) = trig(radians(z));
    if !part {
        *m = identity();
    }
    m[0] = (cp * cy) as f32;
    m[1] = (cp * sy) as f32;
    m[2] = -sp as f32;
    let srsp = sr * sp;
    let crsp = cr * sp;
    m[4] = (srsp * cy - cr * sy) as f32;
    m[5] = (srsp * sy + cr * cy) as f32;
    m[6] = (sr * cp) as f32;
    m[8] = (crsp * cy + sr * sy) as f32;
    m[9] = (crsp * sy - sr * cy) as f32;
    m[10] = (cr * cp) as f32;
}
pub(crate) fn copy_rotation(m: &mut M, src: &M) {
    for i in [0, 4, 8] {
        m[i..i + 3].copy_from_slice(&src[i..i + 3]);
    }
}
pub(crate) fn perspective(m: &mut M, fov: f32, aspect: f32, n: f32, f: f32, infinite: bool) {
    let half = fov * (std::f32::consts::PI / 180.) * 0.5;
    let e = 1.
        / if crate::job::presenting() {
            half.tan()
        } else {
            libm::tan(f64::from(half)) as f32
        };
    *m = [0.; 16];
    m[0] = e / aspect;
    m[5] = e;
    m[11] = -1.;
    if infinite {
        m[14] = n;
    } else {
        m[10] = n / (f - n);
        m[14] = (f * n) / (f - n);
    }
}
pub(crate) fn ortho(m: &mut M, l: f32, r: f32, b: f32, t: f32, n: f32, f: f32) {
    *m = identity();
    m[0] = 2. / (r - l);
    m[5] = 2. / (t - b);
    m[10] = 1. / (f - n);
    m[12] = -(r + l) / (r - l);
    m[13] = -(t + b) / (t - b);
    m[14] = f / (f - n);
}
pub(crate) fn normalize_rotation(m: &mut M) {
    // NormalizeBases deliberately divides without normalize()'s zero guard.
    for i in 0..3 {
        let v = column(m, i);
        let length = sqrt(dot(v, v));
        for x in &mut m[i * 4..i * 4 + 3] {
            *x /= length;
        }
    }
}
fn reject(v: V, axis: V) -> V {
    let d = dot(axis, v);
    from_fn(|i| v[i] - axis[i] * d)
}
pub(crate) fn orthogonal(m: &mut M, rows: bool) {
    // OrthoNormalizeBases works on columns and removes only the first
    // column. The free orthonormalize() does full Gram-Schmidt on rows.
    let read = if rows { row } else { column };
    let x = normalize(read(m, 0));
    let y = normalize(reject(read(m, 1), x));
    let z = reject(read(m, 2), x);
    let z = normalize(if rows { reject(z, y) } else { z });
    for (i, v) in [x, y, z].into_iter().enumerate() {
        for (j, x) in v.into_iter().enumerate() {
            m[if rows { i + j * 4 } else { j + i * 4 }] = x;
        }
    }
}
pub(crate) fn look(m: &mut M, cam: &V, target: &V, up: &V) {
    let dir = normalize(from_fn(|i| target[i] - cam[i]));
    let right = normalize(cross(dir, *up));
    let vertical = normalize(cross(right, dir));
    let mut r = identity();
    let mut t = identity();
    for i in 0..3 {
        r[i * 4] = right[i];
        r[i * 4 + 1] = vertical[i];
        r[i * 4 + 2] = -dir[i];
        t[12 + i] = -cam[i];
    }
    *m = multiply(&r, &t);
}
pub(crate) fn add_rotation(m: &mut M, v: &V) {
    let angle = sqrt(dot(*v, *v));
    if angle == 0. {
        return;
    }
    let axis = v.map(|x| x / angle);
    let (s, c) = sin_cos(angle);
    for j in 0..3 {
        let p = column(m, j);
        let d = dot(p, axis);
        let perp = cross(p, axis);
        for i in 0..3 {
            m[j * 4 + i] = p[i] * c + axis[i] * d * (1. - c) + perp[i] * s;
        }
    }
}
#[allow(clippy::approx_constant)] // the source rounds the fallback axis to 4 decimals
pub(crate) fn axis_angle(out: &mut V4, m: &M) {
    const EPS: f32 = 1e-5;
    let d = [m[6] - m[9], m[8] - m[2], m[1] - m[4]];
    let trace = m[0] + m[5] + m[10];
    if d.iter().all(|x| x.abs() < EPS) {
        let sums = [m[6] + m[9], m[8] + m[2], m[1] + m[4]];
        if sums.iter().all(|x| x.abs() < 0.1) && (trace - 3.).abs() < 0.1 {
            *out = [1., 0., 0., 0.];
            return;
        }
        let diag = [m[0], m[5], m[10]].map(|x| (x + 1.) / 2.);
        let k = if diag[0] > diag[1] && diag[0] > diag[2] {
            0
        } else if diag[1] > diag[2] {
            1
        } else {
            2
        };
        *out = [0.7071, 0.7071, 0.7071, PI as f32];
        if diag[k] < EPS {
            out[k] = 0.;
        } else {
            out[k] = sqrt(diag[k]);
            for i in 0..3 {
                if i != k {
                    out[i] = (sums[3 - i - k] / 4.) / out[k];
                }
            }
        }
    } else {
        let s = sqrt(dot(d, d));
        let s = if f64::from(s.abs()) < 0.001 { 1. } else { s };
        *out = [d[0] / s, d[1] / s, d[2] / s, acos((trace - 1.) / 2.)];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn affine_point_and_direction_use_different_homogeneous_weights() {
        let mut a = identity();
        a[12..15].copy_from_slice(&[4., -1., 2.]);
        let mut p = [0.; 4];
        point(&mut p, &a, &[1., 2., 3., 1.]);
        assert_eq!(p, [5., 1., 5., 1.]);
        point(&mut p, &a, &[1., 2., 3., -0.]);
        assert_eq!(p, [1., 2., 3., 0.]);
        assert_eq!(p[3].to_bits(), (-0f32).to_bits());
        let mut b = identity();
        set_scale(&mut b, &[2., 3., 4.]);
        assert_eq!(column(&multiply(&a, &b), 3), [4., -1., 2.]);
        assert_eq!(column(&multiply(&b, &a), 3), [8., -3., 8.]);
    }
    #[test]
    fn inverse_falls_back_to_identity_on_singular_mat4() {
        let mut singular = identity();
        singular[15] = 0.;
        assert_eq!(det(&singular), 1.);
        let r = inverse_transpose(&singular);
        assert_eq!(r, identity());
        let mut regular = identity();
        regular[0] = 4.;
        regular[5] = -2.;
        regular[12] = 17.;
        let r = inverse_transpose(&regular);
        let inv = transposed(&r);
        assert_eq!(multiply(&regular, &inv), identity());
        assert_eq!(divide(regular, 0.), regular);
    }
    #[test]
    fn reversed_z_preserves_near_and_far_depths() {
        let mut p = identity();
        let depth = |m: &M, d: f32| {
            let mut r = [0.; 4];
            point(&mut r, m, &[0., 0., -d, 1.]);
            r[2] / r[3]
        };
        perspective(&mut p, 77., 1.6, 1., 128., false);
        assert_eq!(depth(&p, 1.), 1.);
        assert_eq!(depth(&p, 128.), 0.);
        perspective(&mut p, 77., 1.6, 1., 128., true);
        assert_eq!(depth(&p, 1.), 1.);
        assert_eq!(depth(&p, 128.), 1. / 128.);
        ortho(&mut p, -2., 7., -5., 1., 1., 128.);
        assert_eq!(depth(&p, 1.), 1.);
        assert_eq!(depth(&p, 128.), 0.);
    }
    #[test]
    fn half_turn_picks_the_largest_axis_and_keeps_partial_rotation_translation() {
        let mut a = identity();
        let mut angle = [0.; 4];
        axis_angle(&mut angle, &a);
        assert_eq!(angle, [1., 0., 0., 0.]);
        for i in 0..3 {
            let mut direction = [0.; 3];
            direction[i] = 1.;
            axis(&mut a, 180., &direction, true);
            axis_angle(&mut angle, &a);
            assert_eq!(angle[i], 1.);
            assert_eq!(angle[3], std::f32::consts::PI);
        }
        a[12] = 3.;
        euler(&mut a, 30., 100., 60., true);
        assert_eq!(a[12], 3.);
        euler(&mut a, 30., 100., 60., false);
        assert_eq!(a[12], 0.);
    }
}
