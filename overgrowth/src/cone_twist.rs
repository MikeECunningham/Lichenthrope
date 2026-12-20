/*
Bullet Continuous Collision Detection and Physics Library
btConeTwistConstraint is Copyright (c) 2007 Starbreeze Studios

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.

Written by: Marcus Hennix
*/

//! Altered Bullet 2.89 btConeTwistConstraint.cpp. Swing is a rotation
//! about the YZ plane, with different angular limits on the ellipse's axes.
//! Twist uses the local X axis. Only the active solver writes row buffers.

use super::{
    collision::{cross, dot},
    dynamics::{
        Basis, Matrix, Quaternion, Transform, V, Vector, add, apply, compose, conjugate, multiply,
        normalize, orientation, rotate, rotation, rows, scale, transpose,
    },
    joints::{Rows, shortest_arc},
    scalar,
};
use std::{
    f32::consts::{FRAC_PI_4, PI},
    mem::MaybeUninit,
};

const X: V = [1., 0., 0.];
const EPS: f32 = f32::EPSILON;
const DEFAULT_FIX: f32 = 0.05;

fn neg(v: V) -> V {
    v.map(|x| -x)
}
fn length(v: V) -> f32 {
    scalar::sqrt(dot(v, v))
}
fn unit(v: V) -> V {
    scale(v, 1.0 / length(v))
}
fn fuzzy(x: f32) -> bool {
    x.abs() < EPS
}
fn xyz([x, y, z, _]: Quaternion) -> V {
    [x, y, z]
}
fn angle(q: Quaternion) -> f32 {
    2.0 * scalar::acos(q[3].clamp(-1., 1.))
}
fn axis_angle(v: V, angle: f32) -> Quaternion {
    let [x, y, z] = scale(v, scalar::sin(angle * 0.5) / length(v));
    [x, y, z, scalar::cos(angle * 0.5)]
}

#[repr(C)]
struct Limits {
    a: f32,
    b: f32,
    twist: f32,
    softness: f32,
    fix: f32,
}

impl Limits {
    fn locked(&self, span: f32) -> bool {
        // With both the threshold and span set to zero, stock Bullet
        // divides by the radius of a collapsed ellipse. Use the same
        // constrained axis as the normal positive-threshold path.
        span == 0. || span < self.fix
    }
    fn fixed(&self) -> bool {
        self.locked(self.a) && self.locked(self.b)
    }
    fn ratio(&self, angle: f32, limit: f32) -> f32 {
        if angle < limit && self.softness < 1.0 - EPS {
            (angle - limit * self.softness) / (limit - limit * self.softness)
        } else {
            1.0
        }
    }
}

// The native object retains its last twist angle when the motor takes over.
// Each pointer addresses a distinct member, some uninitialized on first use.
#[repr(C)]
struct Feedback<'a> {
    swing: &'a mut MaybeUninit<bool>,
    twist: &'a mut MaybeUninit<bool>,
    swing_axis: &'a mut MaybeUninit<Vector>,
    twist_axis: &'a mut MaybeUninit<Vector>,
    twist_axis_a: &'a mut MaybeUninit<Vector>,
    swing_correction: &'a mut MaybeUninit<f32>,
    twist_correction: &'a mut MaybeUninit<f32>,
    twist_angle: &'a mut MaybeUninit<f32>,
    sign: &'a mut MaybeUninit<f32>,
    k_swing: &'a mut MaybeUninit<f32>,
    k_twist: &'a mut MaybeUninit<f32>,
    swing_ratio: &'a mut MaybeUninit<f32>,
    twist_ratio: &'a mut MaybeUninit<f32>,
}

impl Feedback<'_> {
    fn reset(&mut self) {
        self.swing.write(false);
        self.twist.write(false);
        self.swing_correction.write(0.);
        self.sign.write(0.);
    }
}

fn ellipse(a: f32, b: f32, x: f32, y: f32) -> f32 {
    if x.abs() > EPS {
        // Drawing and direct queries can still request a degenerate cone.
        if a == 0. {
            return if y == 0. { b.abs() } else { 0. };
        }
        if b == 0. {
            return 0.;
        }
        let slope = (y * y) / (x * x);
        let norm = 1.0 / (b * b) + slope / (a * a);
        scalar::sqrt((1. + slope) / norm)
    } else {
        a
    }
}

fn swing(a: f32, b: f32, q: Quaternion) -> (f32, V, f32) {
    let s = angle(q);
    if s > EPS {
        let axis = unit(xyz(q));
        (s, axis, ellipse(a, b, axis[1], -axis[2]))
    } else {
        (s, [0.; 3], 0.)
    }
}

fn ellipse_normal(a: f32, b: f32, axis: V) -> V {
    let y = -axis[2];
    let z = axis[1];
    if z.abs() > EPS {
        if a == 0. {
            return if b == 0. || y == 0. {
                axis
            } else {
                [0., 0., axis[2].signum()]
            };
        }
        let grad = (y / z) * (b / a);
        let adjusted = (grad * z).abs();
        let y = if y > 0. { adjusted } else { -adjusted };
        let inv = 1.0 / length([axis[0], z, y]);
        scale([axis[0], z, -y], inv)
    } else {
        axis
    }
}

fn twist(mut q: Quaternion) -> (f32, V) {
    let mut t = angle(q);
    if t > PI {
        q = q.map(|x| -x);
        t = angle(q);
    }
    (t, if t > EPS { unit(xyz(q)) } else { xyz(q) })
}

// The motor path omits normalization of the rotated X axis. Preserve the
// extra rounding in the angular solver even for perfectly unit inputs.
fn split(q: Quaternion, normalize_axis: bool) -> (Quaternion, Quaternion) {
    let v = rotate(q, X);
    let cone = normalize(shortest_arc(X, if normalize_axis { unit(v) } else { v }));
    (cone, normalize(compose(conjugate(cone), q)))
}

#[unsafe(no_mangle)]
extern "C" fn lich_cone_swing(
    a: f32,
    b: f32,
    q: &Quaternion,
    out: &mut MaybeUninit<f32>,
    axis: &mut MaybeUninit<Vector>,
    limit: &mut MaybeUninit<f32>,
) {
    let (s, v, l) = swing(a, b, *q);
    out.write(s);
    if s > EPS {
        axis.write(Vector::new(v));
        limit.write(l);
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_cone_twist(
    q: &Quaternion,
    out: &mut MaybeUninit<f32>,
    axis: &mut MaybeUninit<Vector>,
) {
    let (t, v) = twist(*q);
    out.write(t);
    axis.write(Vector::new(v));
}

#[unsafe(no_mangle)]
extern "C" fn lich_cone_normal(a: f32, b: f32, v: &mut Vector) {
    v.xyz = ellipse_normal(a, b, v.xyz);
}

#[unsafe(no_mangle)]
extern "C" fn lich_cone_point(a: f32, b: f32, theta: f32, len: f32, out: &mut MaybeUninit<Vector>) {
    let x = scalar::cos(theta);
    let y = scalar::sin(theta);
    let q = axis_angle([0., x, -y], ellipse(a, b, x, y));
    out.write(Vector::new(rotate(q, [len, 0., 0.])));
}

fn motor_target(l: &Limits, q: Quaternion) -> Quaternion {
    let (mut cone, mut spin) = split(q, false);
    // Motor clamping uses the fixed default threshold, even for a constraint
    // with a user-defined solver threshold.
    if l.a >= DEFAULT_FIX && l.b >= DEFAULT_FIX {
        let (s, v, max) = swing(l.a, l.b, cone);
        if s.abs() > EPS {
            cone = axis_angle(v, s.min(max));
        }
    }
    if l.twist >= DEFAULT_FIX {
        let (t, v) = twist(spin);
        if t.abs() > EPS {
            spin = axis_angle(v, t.min(l.twist));
        }
    }
    compose(cone, spin)
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_cone_target(
    l: &Limits,
    input: *const Quaternion,
    frame_a: Option<&Transform>,
    frame_b: Option<&Transform>,
    out: *mut Quaternion,
) {
    // Passing getMotorTarget() to either setter can alias the output.
    let mut q = unsafe { input.read() };
    if let (Some(a), Some(b)) = (frame_a, frame_b) {
        let qa = orientation(rows(&a.basis));
        let qb = orientation(rows(&b.basis));
        q = compose(compose(conjugate(qb), q), qa);
    }
    unsafe {
        out.write(motor_target(l, q));
    }
}

fn motor_correction(target: Quaternion, a: Matrix, b: Matrix, result: &mut Feedback<'_>) {
    let delta = orientation(multiply(multiply(b, rotation(target)), transpose(a)));
    let v = xyz(delta);
    if !fuzzy(dot(v, v)) {
        result.swing_axis.write(Vector::new(unit(v)));
        let correction = angle(delta);
        result.swing_correction.write(correction);
        result.swing.write(!fuzzy(correction));
    }
}

fn constrained_swing(l: &Limits, a: Matrix, b: Matrix, out: &mut Feedback<'_>) -> bool {
    let [i, j, k] = transpose(a);
    let axis = transpose(b)[0];
    let mut coords = [dot(axis, i), dot(axis, j), dot(axis, k)];
    if l.fixed() {
        let solve = !fuzzy(coords[1]) || !fuzzy(coords[2]);
        if solve {
            out.swing_axis.write(Vector::new(neg(cross(axis, i))));
        }
        return solve;
    }
    let (index, limit) = if l.locked(l.a) { (2, l.b) } else { (1, l.a) };
    let solve = !fuzzy(coords[0]) || !fuzzy(coords[index]);
    if solve && limit >= l.fix {
        coords[3 - index] = 0.;
        let span = scalar::atan2(coords[index], coords[0]);
        if span > limit || span < -limit {
            coords[0] = scalar::cos(limit);
            coords[index] = if span > limit {
                scalar::sin(limit)
            } else {
                -scalar::sin(limit)
            };
        }
    }
    let target = unit(apply(a, coords));
    let mut correction = neg(cross(axis, target));
    let size = length(correction);
    out.swing_correction.write(size);
    if !fuzzy(size) {
        correction = unit(correction);
    }
    out.swing_axis.write(Vector::new(correction));
    solve
}

fn effective_mass(axis: V, a: &Basis, b: &Basis) -> f32 {
    let denom = |m: &Basis| dot(axis, apply(transpose(rows(m)), axis));
    1.0 / (denom(a) + denom(b))
}

#[unsafe(no_mangle)]
extern "C" fn lich_cone_angles(
    l: &Limits,
    a: &Transform,
    b: &Transform,
    fa: &Transform,
    fb: &Transform,
    inv_a: &Basis,
    inv_b: &Basis,
    target: Option<&Quaternion>,
    out: &mut Feedback<'_>,
) {
    out.reset();
    let frames = || {
        (
            multiply(rows(&a.basis), rows(&fa.basis)),
            multiply(rows(&b.basis), rows(&fb.basis)),
        )
    };
    if let Some(q) = target {
        let (ma, mb) = frames();
        motor_correction(*q, ma, mb, out);
        return;
    }
    let qa = compose(orientation(rows(&a.basis)), orientation(rows(&fa.basis)));
    let qb = compose(orientation(rows(&b.basis)), orientation(rows(&fb.basis)));
    let (cone, spin) = split(compose(conjugate(qb), qa), true);
    let solve = if !l.locked(l.a) && !l.locked(l.b) {
        let (s, v, limit) = swing(l.a, l.b, cone);
        let solve = s > limit * l.softness;
        if solve {
            out.swing_ratio.write(l.ratio(s, limit));
            out.swing_correction.write(s - limit * l.softness);
            let axis = rotate(qb, neg(ellipse_normal(l.a, l.b, v)));
            out.swing_axis.write(Vector::new(axis));
            out.twist_axis_a.write(Vector::new([0.; 3]));
            out.k_swing.write(effective_mass(axis, inv_a, inv_b));
        }
        solve
    } else {
        let (ma, mb) = frames();
        constrained_swing(l, ma, mb, out)
    };
    out.swing.write(solve);
    if l.twist >= 0. {
        let (t, v) = twist(spin);
        out.twist_angle.write(t);
        if t > l.twist * l.softness {
            out.twist.write(true);
            out.twist_ratio.write(l.ratio(t, l.twist));
            out.twist_correction.write(t - l.twist * l.softness);
            let axis = rotate(qb, neg(v));
            out.twist_axis.write(Vector::new(axis));
            out.k_twist.write(effective_mass(axis, inv_a, inv_b));
        }
        if solve {
            out.twist_axis_a.write(Vector::new(rotate(qa, neg(v))));
        }
    } else {
        out.twist_angle.write(0.);
    }
}

// The older public calcAngleInfo API uses btAtan2Fast and measures the two
// swing angles separately. Keep its approximation and tie rules independent.
fn fast_atan(y: f32, x: f32) -> f32 {
    let a = y.abs();
    let value = if x >= 0. {
        FRAC_PI_4 - FRAC_PI_4 * ((x - a) / (x + a))
    } else {
        3. * FRAC_PI_4 - FRAC_PI_4 * ((x + a) / (a - x))
    };
    if y < 0. { -value } else { value }
}

#[unsafe(no_mangle)]
extern "C" fn lich_cone_legacy(
    l: &Limits,
    a: &Transform,
    b: &Transform,
    fa: &Transform,
    fb: &Transform,
    out: &mut Feedback<'_>,
) {
    out.reset();
    let [i, j, k] = transpose(multiply(rows(&a.basis), rows(&fa.basis)));
    let [x, y, _] = transpose(multiply(rows(&b.basis), rows(&fb.basis)));
    let measured = |span: f32, d: V| {
        if span >= DEFAULT_FIX {
            let (u, v) = (dot(x, i), dot(x, d));
            let factor = (v * v + u * u) * 10. * 10.;
            (d, fast_atan(v, u) * (factor / (factor + 1.)))
        } else {
            ([0.; 3], 0.)
        }
    };
    let (j, s) = measured(l.a, j);
    let (k, t) = measured(l.b, k);
    let ellipse = (s * s).abs() * (1. / (l.a * l.a)) + (t * t).abs() * (1. / (l.b * l.b));
    if ellipse > 1.0 {
        out.swing_correction.write(ellipse - 1.);
        out.swing.write(true);
        let v = unit(cross(x, add(scale(j, dot(x, j)), scale(k, dot(x, k)))));
        out.swing_axis
            .write(Vector::new(if dot(x, i) >= 0. { v } else { neg(v) }));
    }
    if l.twist >= 0. {
        let reference = rotate(shortest_arc(x, i), y);
        let t = fast_atan(dot(reference, k), dot(reference, j));
        out.twist_angle.write(t);
        let limit = if l.twist > DEFAULT_FIX { l.twist } else { 0. };
        if t <= -limit || t > limit {
            let axis = unit(scale(add(x, i), 0.5));
            let (correction, axis) = if t <= -limit {
                (-(t + l.twist), neg(axis))
            } else {
                (t - l.twist, axis)
            };
            out.twist_correction.write(correction);
            out.twist.write(true);
            out.twist_axis.write(Vector::new(axis));
        }
    }
}

#[repr(C)]
struct Params {
    flags: i32,
    motor: i32,
    bias: f32,
    relax: f32,
    lin_cfm: f32,
    lin_erp: f32,
    ang_cfm: f32,
    max_impulse: f32,
}

#[unsafe(no_mangle)]
extern "C" fn lich_cone_count(l: &Limits, swing: bool, twist: bool) -> i32 {
    3 + i32::from(swing) + i32::from(swing && l.fixed()) + i32::from(twist)
}

#[unsafe(no_mangle)]
extern "C" fn lich_cone_rows(
    info: &Rows,
    l: &Limits,
    p: &Params,
    a: &Transform,
    b: &Transform,
    fa: &Transform,
    fb: &Transform,
    swing: Option<&Vector>,
    twist: Option<&Vector>,
    swing_error: f32,
    twist_error: f32,
) {
    let ra = apply(rows(&a.basis), fa.origin.xyz);
    let rb = apply(rows(&b.basis), fb.origin.xyz);
    info.pivot(ra, rb, true);
    let k = info.fps
        * if p.flags & 2 != 0 {
            p.lin_erp
        } else {
            info.erp
        };
    for i in 0..3 {
        info.scalar(
            info.error,
            i,
            k * (rb[i] + b.origin.xyz[i] - ra[i] - a.origin.xyz[i]),
        );
        info.bounds(i, -f32::MAX, f32::MAX);
        if p.flags & 1 != 0 {
            info.scalar(info.cfm, i, p.lin_cfm);
        }
    }
    let angular = |row: usize, axis: V, error: f32| {
        info.axes(row, true, scale(scale(axis, p.relax), p.relax));
        info.scalar(info.error, row, info.fps * p.bias * error);
        if p.flags & 4 != 0 {
            info.scalar(info.cfm, row, p.ang_cfm);
        }
    };
    let mut row = 3;
    if let Some(axis) = swing {
        if l.fixed() {
            let [_, y, z] = transpose(multiply(rows(&a.basis), rows(&fa.basis)));
            for direction in [y, z] {
                info.axes(row, true, direction);
                info.scalar(
                    info.error,
                    row,
                    info.fps * p.relax * dot(axis.xyz, direction),
                );
                info.bounds(row, -f32::MAX, f32::MAX);
                row += 1;
            }
        } else {
            angular(row, axis.xyz, swing_error);
            let upper = if p.motor != 0 && p.max_impulse >= 0. {
                p.max_impulse
            } else {
                f32::MAX
            };
            info.bounds(row, 0., upper);
            row += 1;
        }
    }
    if let Some(axis) = twist {
        angular(row, axis.xyz, twist_error);
        if l.twist > 0. {
            if twist_error > 0. {
                info.bounds(row, 0., f32::MAX);
            } else {
                info.bounds(row, -f32::MAX, 0.);
            }
        } else {
            info.bounds(row, -f32::MAX, f32::MAX);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const Y: V = [0., 1., 0.];
    const Z: V = [0., 0., 1.];
    const ZERO: V = [0.; 3];

    fn limits(a: f32, b: f32, twist: f32) -> Limits {
        Limits {
            a,
            b,
            twist,
            softness: 0.5,
            fix: DEFAULT_FIX,
        }
    }

    fn identity() -> Transform {
        Transform {
            basis: [X, Y, Z].map(Vector::new),
            origin: Vector::new(ZERO),
        }
    }

    #[test]
    fn zero_threshold_does_not_unlock_a_collapsed_axis() {
        let mut l = limits(0., 0., 0.);
        l.fix = 0.;
        assert!(l.fixed());
        assert_eq!(lich_cone_count(&l, true, true), 6);
        l.b = 0.45;
        assert!(!l.fixed());
        assert!(l.locked(l.a));
        assert!(!l.locked(l.b));
        assert_eq!(ellipse(0., l.b, 1., 0.), l.b);
        assert_eq!(ellipse(0., l.b, 1., 1.), 0.);
        assert_eq!(ellipse_normal(0., l.b, [0., 0.6, 0.8]), [0., 0., 1.]);
        for (a, b) in [(0., 0.), (0., 0.45), (0.45, 0.)] {
            let mut result = MaybeUninit::uninit();
            lich_cone_point(a, b, 0., 1., &mut result);
            assert!(
                unsafe { result.assume_init() }
                    .xyz
                    .into_iter()
                    .all(f32::is_finite)
            );
        }
    }

    #[test]
    fn ellipse_endpoints_and_drawing_use_the_correct_span() {
        let (a, b) = (0.8, 0.35);
        assert_eq!(ellipse(a, b, 0., 1.), a);
        assert!((ellipse(a, b, 1., 0.) - b).abs() < 1e-6);
        let mut point = MaybeUninit::uninit();
        lich_cone_point(a, b, 0., 2., &mut point);
        let [x, y, z] = unsafe { point.assume_init() }.xyz;
        assert!((x - 2. * scalar::cos(b)).abs() < 1e-6);
        assert_eq!(y, 0.);
        assert!((z + 2. * scalar::sin(b)).abs() < 1e-6);

        // With no swing, the native helper only writes the angle.
        let mut axis = MaybeUninit::new(Vector::new(Z));
        let mut limit = MaybeUninit::new(3.);
        let mut angle = MaybeUninit::uninit();
        lich_cone_swing(a, b, &[0., 0., 0., 1.], &mut angle, &mut axis, &mut limit);
        assert_eq!(unsafe { angle.assume_init() }, 0.);
        assert_eq!(unsafe { limit.assume_init() }, 3.);
        assert_eq!(unsafe { axis.assume_init() }.xyz, Z);
    }

    #[test]
    fn motor_clamps_swing_and_twist_separately_across_the_quaternion_sign_flip() {
        let l = limits(0.45, 0.8, 0.2);
        let q = compose(axis_angle(Z, 1.), axis_angle(X, 0.6));
        let target = motor_target(&l, q.map(|v| -v));
        let (cone, spin) = split(target, true);
        assert!((angle(cone) - l.a).abs() < 5e-6);
        assert!((twist(spin).0 - l.twist).abs() < 5e-6);
        assert_eq!(l.ratio(0.75, 1.0), 0.5);
        assert_eq!(l.ratio(1.2, 1.0), 1.);
    }

    fn solve_rows(l: &Limits, motor: i32) -> [[f32; 24]; 6] {
        let mut data = [[0.; 24]; 6];
        let p = data.as_mut_ptr().cast::<f32>();
        let info = Rows {
            fps: 120.,
            erp: 0.25,
            stride: 24,
            linear_a: p,
            angular_a: p.wrapping_add(4),
            linear_b: p.wrapping_add(8),
            angular_b: p.wrapping_add(12),
            error: p.wrapping_add(16),
            cfm: p.wrapping_add(17),
            lower: p.wrapping_add(18),
            upper: p.wrapping_add(19),
            iterations: MaybeUninit::new(10),
            damping: MaybeUninit::new(1.),
        };
        let params = Params {
            flags: 7,
            motor,
            bias: 0.25,
            relax: 0.5,
            lin_cfm: 0.125,
            lin_erp: 0.5,
            ang_cfm: 0.0625,
            max_impulse: 4.,
        };
        let a = identity();
        let b = Transform {
            origin: Vector::new(X),
            ..a
        };
        lich_cone_rows(
            &info,
            l,
            &params,
            &a,
            &b,
            &a,
            &a,
            Some(&Vector::new(Y)),
            Some(&Vector::new(X)),
            0.25,
            0.5,
        );
        data
    }

    #[test]
    fn fixed_swing_uses_two_bilateral_rows_before_the_locked_twist() {
        let l = limits(0., 0., 0.);
        assert_eq!(lich_cone_count(&l, true, true), 6);
        let data = solve_rows(&l, 0);
        assert_eq!(data[0][16], 60.);
        assert_eq!(data[0][17], 0.125);
        assert_eq!(&data[3][4..7], &Y);
        assert_eq!(&data[4][4..7], &Z);
        assert_eq!(&data[3][16..20], &[60., 0., -f32::MAX, f32::MAX]);
        assert_eq!(&data[4][16..20], &[0., 0., -f32::MAX, f32::MAX]);
        assert_eq!(&data[5][16..20], &[15., 0.0625, -f32::MAX, f32::MAX]);
    }

    #[test]
    fn powered_swing_has_an_impulse_cap_and_twist_is_unilateral() {
        let l = limits(0.9, 0.7, 0.4);
        assert_eq!(lich_cone_count(&l, true, true), 5);
        assert_eq!(lich_cone_count(&l, false, false), 3);
        let data = solve_rows(&l, 1);
        assert_eq!(&data[3][4..7], &[0., 0.25, 0.]);
        assert_eq!(&data[3][16..20], &[7.5, 0.0625, 0., 4.]);
        assert_eq!(&data[4][16..20], &[15., 0.0625, 0., f32::MAX]);
        assert_eq!(data[5], [0.; 24]);
    }
}
#[path = "cone_api.rs"]
pub(super) mod api;
