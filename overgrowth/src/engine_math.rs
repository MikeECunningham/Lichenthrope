//! Source/Math/{enginemath,vec2math,vec3math,vec4math}.cpp,
//! Wolfire Games LLC, 2022. Apache-2.0.
//! The existing Linux x86-64 callers expect the Itanium names and SysV
//! value returns. These are POD float arrays. No C++ object files for these
//! four units are linked into the game.
use crate::collision::{cross, dot, normalize};
use crate::physics::scalar::{acos, atan2, cos, sin, sqrt};
use crate::random::draw;

type V = [f32; 3];

/// Read three components, including for legacy vec4 length calls which
/// deliberately ignore w. The input can be embedded in a packed field.
#[cfg(lich_client)]
#[inline]
pub(crate) unsafe fn spatial_length(v: crate::Ptr) -> f32 {
    len3(&unsafe { v.cast::<V>().read_unaligned() })
}
#[repr(C)]
struct V2([f32; 2]);
#[repr(C)]
struct V3(V);
const RAD: f32 = (std::f64::consts::PI / 180.) as f32;

#[cfg_attr(not(lich_client), unsafe(export_name = "_Z6lengthRK4vec2"))]
extern "C" fn len2(a: &[f32; 2]) -> f32 {
    sqrt(a[0] * a[0] + a[1] * a[1])
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z15components_min2RK4vec2S1_"))]
extern "C" fn minimum(a: &[f32; 2], b: &[f32; 2]) -> V2 {
    V2(std::array::from_fn(
        |i| if a[i] < b[i] { a[i] } else { b[i] },
    ))
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z15components_max2RK4vec2S1_"))]
extern "C" fn maximum(a: &[f32; 2], b: &[f32; 2]) -> V2 {
    V2(std::array::from_fn(
        |i| if a[i] > b[i] { a[i] } else { b[i] },
    ))
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z6lengthRK4vec3"))]
pub(crate) extern "C" fn len3(a: &V) -> f32 {
    sqrt(dot(*a, *a))
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z9xz_lengthRK4vec3"))]
extern "C" fn xz(a: &V) -> f32 {
    sqrt(a[0] * a[0] + a[2] * a[2])
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z9normalizeRK4vec3"))]
extern "C" fn norm(a: &V) -> V3 {
    V3(normalize(*a))
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z6lengthRK4vec4"))]
pub(crate) extern "C" fn len4(a: &[f32; 4]) -> f32 {
    len3(&[a[0], a[1], a[2]])
}

#[allow(clippy::approx_constant)] // Original branch threshold differs from sqrt(1/2).
fn basis(n: V) -> (V, V) {
    if n[2].abs() > 0.7071067 {
        let a = n[1] * n[1] + n[2] * n[2];
        let k = 1. / sqrt(a);
        let p = [0., -n[2] * k, n[1] * k];
        (p, [a * k, -n[0] * p[2], n[0] * p[1]])
    } else {
        let a = n[0] * n[0] + n[1] * n[1];
        let k = 1. / sqrt(a);
        let p = [-n[1] * k, n[0] * k, 0.];
        (p, [-n[2] * p[1], n[2] * p[0], a * k])
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z10PlaneSpaceRK4vec3RS_S2_"))]
unsafe extern "C" fn plane(n: *const V, p: *mut V, q: *mut V) {
    // SAFETY: borrow inputs before writing to possibly overlapping outputs.
    let (a, b) = basis(unsafe { *n });
    unsafe {
        *p = a;
        *q = b;
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z17RangedRandomFloatff"))]
pub(crate) extern "C" fn ranged(min: f32, max: f32) -> f32 {
    crate::random::range(min, max)
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z15RangedRandomIntii"))]
extern "C" fn ranged_int(min: i32, max: i32) -> i32 {
    let word = draw();
    let width = max.wrapping_sub(min).wrapping_add(1);
    if width == 0 {
        return min.wrapping_add(word);
    }
    min.wrapping_add(word % width)
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z5Rangefff"))]
extern "C" fn range(v: f32, min: f32, max: f32) -> f32 {
    let t = (v - min) / (max - min);
    // std::max(0, NaN) returns 0 for zero-width intervals.
    if t.is_nan() { 0. } else { t.clamp(0., 1.) }
}
#[allow(clippy::approx_constant)] // Camera convention uses this exact divisor.
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z23YAxisRotationFromVectorRK4vec3"))]
extern "C" fn yaw(point: &V) -> f32 {
    let v = normalize([point[0], 0., point[2]]);
    let angle = acos(v[2]) / 3.1415 * 180.;
    if v[0] < 0. {
        -angle + 180.
    } else {
        angle + 180.
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z17AngleAxisRotationRK4vec3S1_f"))]
extern "C" fn axis_degrees(p: &V, n: &V, angle: f32) -> V3 {
    axis(p, n, angle * RAD)
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z23AngleAxisRotationRadianRK4vec3S1_f"))]
extern "C" fn axis(p: &V, n: &V, angle: f32) -> V3 {
    let c = cos(angle);
    let s = sin(angle);
    let along = dot(*p, *n);
    let tangent = cross(*p, *n);
    V3(std::array::from_fn(|i| {
        p[i] * c + n[i] * along * (1. - c) + tangent[i] * s
    }))
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z10doRotationRK4vec3fff"))]
extern "C" fn degrees(p: &V, x: f32, y: f32, z: f32) -> V3 {
    rotate(p, x * RAD, y * RAD, z * RAD)
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z16doRotationRadianRK4vec3fff"))]
extern "C" fn rotate(p: &V, x: f32, y: f32, z: f32) -> V3 {
    let [mut a, mut b, mut c] = *p;
    if y != 0. {
        let (s, k) = (sin(y), cos(y));
        (c, a) = (c * k - a * s, c * s + a * k);
    }
    if z != 0. {
        let (s, k) = (sin(z), cos(z));
        (a, b) = (a * k - b * s, b * k + a * s);
    }
    if x != 0. {
        let (s, k) = (sin(x), cos(x));
        (b, c) = (b * k - c * s, b * s + c * k);
    }
    V3([a, b, c])
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z25GetRotationBetweenVectorsRK4vec3S1_R10quaternion"))]
pub(crate) unsafe extern "C" fn between(a: *const V, b: *const V, out: *mut [f32; 4]) {
    // SAFETY: the two input vectors and four-float quaternion are borrowed.
    let (a, b) = unsafe { (*a, *b) };
    let n = normalize(cross(a, b));
    let up = normalize(a);
    let dir = normalize(b);
    let half = atan2(-dot(dir, cross(up, n)), dot(dir, up)) / 2.;
    let k = sin(half);
    unsafe {
        *out = [n[0] * k, n[1] * k, n[2] * k, cos(half)];
    }
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z4log2j"))]
extern "C" fn log2(x: u32) -> i32 {
    31 - x.leading_zeros() as i32
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z8popcountm"))]
extern "C" fn popcount(x: u64) -> i32 {
    x.count_ones() as i32
}

// Source/Physics/physics.cpp has no integrator. The time-varying field is
// sampled by grass, particles and the character display scripts.
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN7Physics6UpdateEv"))]
extern "C" fn update(_physics: *mut std::ffi::c_void) {}
#[cfg_attr(not(lich_client), unsafe(export_name = "_ZN7Physics7GetWindE4vec3ff"))]
extern "C" fn wind(_physics: *mut std::ffi::c_void, p: V3, time: f32, rate: f32) -> V3 {
    use crate::movement::Vec3;
    let [x, y, z] = p.0;
    let Vec3(x, y, z) = crate::wind_at(Vec3(x, y, z), time, rate);
    V3([x, y, z])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conventions() {
        assert_eq!(len4(&[0., 3., 4., 20.]), 5.);
        assert_eq!(log2(0), -1);
        assert_eq!(log2(65535), 15);
        assert_eq!(popcount(u64::MAX), 64);
        assert_eq!(range(5., 5., 5.), 0.);
        assert_eq!(range(2., 4., 0.), 0.5);
        assert_eq!(norm(&[0.; 3]).0, [0.; 3]);
        assert_eq!(
            minimum(&[0., f32::NAN], &[-0., 4.]).0.map(f32::to_bits),
            [(-0.0_f32).to_bits(), 4f32.to_bits()]
        );
    }
    #[test]
    fn angle_axis_and_euler_rotation_have_opposite_signs() {
        let p = [1., 0., 0.];
        let n = [0., 1., 0.];
        assert_eq!(degrees(&p, 0., 90., 0.).0[2], -1.);
        assert_eq!(axis_degrees(&p, &n, 90.).0[2], 1.);
    }
    #[test]
    fn tangent_bases() {
        for n in [
            [0., 0., 1.],
            [0., 1., 0.],
            [1., 0., 0.],
            normalize([0.1, 0.2, -0.4]),
        ] {
            let (p, q) = basis(n);
            assert!(dot(p, q).abs() < 1e-6 && dot(p, n).abs() < 1e-6 && dot(q, n).abs() < 1e-6);
            assert!((len3(&p) - 1.).abs() < 1e-6 && (len3(&q) - 1.).abs() < 1e-6);
        }
    }
}
