//! Operations used from GLM 0.9.4.2 by the client. Matrices are four
//! columns. Keep the order of products, adds and radians conversion from
//! that release. In particular the angle passed by Overgrowth is in degrees.
//! Derived from GLM by G-Truc Creation, under its MIT license.
use crate::Ptr;
use std::array::from_fn;

use crate::precision;

type Vec3 = [f32; 3];
type Vec4 = [f32; 4];
type Mat = [Vec4; 4];

fn diagonal(value: f32) -> Mat {
    from_fn(|col| from_fn(|row| if col == row { value } else { 0. }))
}

#[inline]
fn inner([x, y, z]: Vec3, [a, b, c]: Vec3) -> f32 {
    x * a + y * b + z * c
}

#[inline]
fn unit(v: Vec3) -> Vec3 {
    let inv = 1. / inner(v, v).sqrt();
    v.map(|x| x * inv)
}

#[inline]
fn combine(a: &Mat, b: Vec4) -> Vec4 {
    from_fn(|i| a[0][i] * b[0] + a[1][i] * b[1] + a[2][i] * b[2] + a[3][i] * b[3])
}

fn radians(degrees: f32) -> f32 {
    degrees * (std::f32::consts::PI / 180.)
}

fn rotation(mut m: Mat, angle: f32, axis: Vec3) -> Mat {
    let a = radians(angle);
    let (s, c) = precision::sin_cos(a);
    let [x, y, z] = unit(axis);
    let [tx, ty, tz] = [x, y, z].map(|k| (1. - c) * k);
    let basis = [
        [c + tx * x, 0. + tx * y + s * z, 0. + tx * z - s * y],
        [0. + ty * x - s * z, c + ty * y, 0. + ty * z + s * x],
        [0. + tz * x + s * y, 0. + tz * y - s * x, c + tz * z],
    ];
    let source = m;
    for (col, [a, b, c]) in basis.into_iter().enumerate() {
        m[col] = from_fn(|i| source[0][i] * a + source[1][i] * b + source[2][i] * c);
    }
    m
}

fn orthographic(left: f32, right: f32, bottom: f32, top: f32) -> Mat {
    let mut m = diagonal(1.);
    m[0][0] = 2. / (right - left);
    m[1][1] = 2. / (top - bottom);
    m[2][2] = -1.;
    m[3][0] = -(right + left) / (right - left);
    m[3][1] = -(top + bottom) / (top - bottom);
    m
}

fn projection(fov: f32, aspect: f32, near: f32, far: f32) -> Mat {
    let range = precision::tanf(radians(fov) / 2.) * near;
    let mut m = [[0.; 4]; 4];
    m[0][0] = 2. * near / (range * aspect - (-range) * aspect);
    m[1][1] = 2. * near / (range - (-range));
    m[2][2] = -(far + near) / (far - near);
    m[2][3] = -1.;
    m[3][2] = -(2. * far * near) / (far - near);
    m
}

// Shared SDK storage usually has f32 alignment. Attributes and imported
// matrix data can start in a packed buffer. Read every argument by value
// before the output is written, including for multiplication in place.
#[inline]
unsafe fn load<T: Copy>(p: Ptr) -> T {
    unsafe { p.cast::<T>().read_unaligned() }
}
#[inline]
unsafe fn store<T: Copy>(dst: Ptr, value: T) {
    unsafe {
        dst.cast::<T>().write_unaligned(value);
    }
}

pub(crate) unsafe fn identity(out: Ptr) {
    unsafe {
        store(out, diagonal(1.));
    }
}
pub(crate) unsafe fn scalar(out: Ptr, k: Ptr) {
    unsafe {
        store(out, diagonal(load(k)));
    }
}
pub(crate) unsafe fn matrix(out: Ptr, m: Ptr) {
    unsafe {
        store(out, load::<Mat>(m));
    }
}
pub(crate) unsafe fn zero(out: Ptr) {
    unsafe {
        store(out, [0f32; 4]);
    }
}
pub(crate) unsafe fn xyz(out: Ptr, x: Ptr, y: Ptr, z: Ptr) {
    unsafe {
        store::<Vec3>(out, [load(x), load(y), load(z)]);
    }
}
pub(crate) unsafe fn xy_i(out: Ptr, x: Ptr, y: Ptr, z: Ptr) {
    unsafe {
        store::<Vec3>(out, [load(x), load(y), load::<i32>(z) as f32]);
    }
}
pub(crate) unsafe fn x_d_z(out: Ptr, x: Ptr, y: Ptr, z: Ptr) {
    unsafe {
        store::<Vec3>(out, [load(x), load::<f64>(y) as f32, load(z)]);
    }
}
pub(crate) unsafe fn dd_z(out: Ptr, x: Ptr, y: Ptr, z: Ptr) {
    unsafe {
        store::<Vec3>(out, [load::<f64>(x) as f32, load::<f64>(y) as f32, load(z)]);
    }
}
pub(crate) unsafe fn xyzw(out: Ptr, x: Ptr, y: Ptr, z: Ptr, w: Ptr) {
    unsafe {
        store::<Vec4>(out, [load(x), load(y), load(z), load(w)]);
    }
}
pub(crate) unsafe fn column(m: Ptr, i: u64) -> Ptr {
    unsafe { m.add(i as usize * size_of::<Vec4>()) }
}
pub(crate) unsafe fn component(v: Ptr, i: u64) -> Ptr {
    unsafe { v.add(i as usize * size_of::<f32>()) }
}
pub(crate) unsafe fn different(a: Ptr, b: Ptr) -> bool {
    unsafe { load::<[f32; 2]>(a) != load::<[f32; 2]>(b) }
}
pub(crate) unsafe fn assign<const N: usize>(out: Ptr, source: Ptr) -> Ptr {
    unsafe { std::ptr::copy(source, out, N * size_of::<f32>()) }
    out
}
pub(crate) unsafe fn dot3(a: Ptr, b: Ptr) -> f32 {
    unsafe { inner(load(a), load(b)) }
}
pub(crate) unsafe fn dot4(a: Ptr, b: Ptr) -> f32 {
    unsafe {
        let [x, y, z, w] = load::<Vec4>(a);
        let [i, j, k, l] = load::<Vec4>(b);
        x * i + y * j + z * k + w * l
    }
}
pub(crate) unsafe fn cross(out: Ptr, a: Ptr, b: Ptr) {
    unsafe {
        let [x, y, z] = load::<Vec3>(a);
        let [u, v, w] = load::<Vec3>(b);
        store(out, [y * w - z * v, z * u - x * w, x * v - y * u]);
    }
}
pub(crate) unsafe fn length(v: Ptr) -> f32 {
    let a: Vec3 = unsafe { load(v) };
    inner(a, a).sqrt()
}
pub(crate) unsafe fn normalize(out: Ptr, v: Ptr) {
    unsafe {
        store(out, unit(load(v)));
    }
}
pub(crate) unsafe fn subtract(out: Ptr, a: Ptr, b: Ptr) {
    unsafe {
        let (a, b) = (load::<Vec3>(a), load::<Vec3>(b));
        store::<Vec3>(out, from_fn(|i| a[i] - b[i]));
    }
}
pub(crate) unsafe fn add(out: Ptr, a: Ptr, b: Ptr) {
    unsafe {
        let (a, b) = (load::<Mat>(a), load::<Mat>(b));
        store::<Mat>(out, from_fn(|c| from_fn(|i| a[c][i] + b[c][i])));
    }
}
pub(crate) unsafe fn add_assign(out: Ptr, b: Ptr) -> Ptr {
    unsafe {
        add(out, out, b);
    }
    out
}
pub(crate) unsafe fn multiply(out: Ptr, a: Ptr, b: Ptr) {
    unsafe {
        let a = load(a);
        store(out, load::<Mat>(b).map(|col| combine(&a, col)));
    }
}
pub(crate) unsafe fn transform(out: Ptr, m: Ptr, v: Ptr) {
    unsafe {
        store(out, combine(&load(m), load(v)));
    }
}
pub(crate) unsafe fn scale(out: Ptr, m: Ptr, v: Ptr) {
    unsafe {
        let mut m = load::<Mat>(m);
        for (column, factor) in m.iter_mut().zip(load::<Vec3>(v)) {
            *column = column.map(|x| x * factor);
        }
        store(out, m);
    }
}
pub(crate) unsafe fn translate(out: Ptr, m: Ptr, v: Ptr) {
    unsafe {
        let mut m = load::<Mat>(m);
        let [x, y, z] = load::<Vec3>(v);
        m[3] = from_fn(|i| m[0][i] * x + m[1][i] * y + m[2][i] * z + m[3][i]);
        store(out, m);
    }
}
pub(crate) unsafe fn rotate(out: Ptr, m: Ptr, a: Ptr, v: Ptr) {
    unsafe {
        store(out, rotation(load(m), load(a), load(v)));
    }
}
pub(crate) unsafe fn reverse_z(out: Ptr, m: Ptr) {
    unsafe {
        let mut flip = diagonal(1.);
        flip[2][2] = -0.5;
        flip[3][2] = 0.5;
        store(out, load::<Mat>(m).map(|v| combine(&flip, v)));
    }
}
pub(crate) unsafe fn ortho(out: Ptr, l: Ptr, r: Ptr, b: Ptr, t: Ptr) {
    unsafe {
        store(out, orthographic(load(l), load(r), load(b), load(t)));
    }
}
pub(crate) unsafe fn ortho_depth(out: Ptr, l: Ptr, r: Ptr, b: Ptr, t: Ptr, n: Ptr, f: Ptr) {
    unsafe {
        let mut m = orthographic(load(l), load(r), load(b), load(t));
        let (near, far) = (load::<f32>(n), load::<f32>(f));
        m[2][2] = -2. / (far - near);
        m[3][2] = -(far + near) / (far - near);
        store(out, m);
    }
}
pub(crate) unsafe fn perspective(out: Ptr, fov: Ptr, aspect: Ptr, n: Ptr, f: Ptr) {
    unsafe {
        store(out, projection(load(fov), load(aspect), load(n), load(f)));
    }
}
