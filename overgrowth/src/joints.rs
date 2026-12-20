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

//! Altered version of Bullet 2.89's btPoint2PointConstraint, btTypedConstraint,
//! btGeneric6DofConstraint (including Francisco León's refactoring) and
//! btHingeConstraint. These functions produce the original solver rows directly.

#[path = "joints_six.rs"]
pub(super) mod six;

use super::dynamics::{
    Basis, Matrix, Quaternion, Transform, V, Vector, add, apply, compose, conjugate, inverse,
    multiply, normalize, orientation, rotate, rows, scale, skew, transpose,
};
use super::scalar;
use crate::collision::{cross, dot, sub};
use std::{
    array::from_fn,
    f32::consts::{FRAC_PI_2, PI, TAU},
    mem::MaybeUninit,
};

fn neg(v: V) -> V {
    v.map(|x| -x)
}
fn unit(v: V) -> V {
    scale(v, 1.0 / dot(v, v).sqrt())
}
fn column(t: &Transform, i: usize) -> V {
    from_fn(|j| t.basis[j].xyz[i])
}
pub(super) fn frame(body: &Transform, local: &Transform) -> Transform {
    let basis = rows(&body.basis);
    Transform {
        basis: multiply(basis, rows(&local.basis)).map(Vector::new),
        origin: Vector::new(add(apply(basis, local.origin.xyz), body.origin.xyz)),
    }
}

// btConstraintInfo2 is checked against this layout in each native adapter.
// The pointers address separate fields of each interleaved solver constraint.
// The native solver supplies zeroed Jacobians and default limits and CFM.
// Write just the fields defined for each type of joint and each active row.
#[repr(C)]
pub(super) struct Rows {
    pub(super) fps: f32,
    pub(super) erp: f32,
    pub(super) linear_a: *mut f32,
    pub(super) angular_a: *mut f32,
    pub(super) linear_b: *mut f32,
    pub(super) angular_b: *mut f32,
    pub(super) stride: i32,
    pub(super) error: *mut f32,
    pub(super) cfm: *mut f32,
    pub(super) lower: *mut f32,
    pub(super) upper: *mut f32,
    pub(super) iterations: MaybeUninit<i32>,
    pub(super) damping: MaybeUninit<f32>,
}

impl Rows {
    pub(super) fn scalar(&self, dst: *mut f32, row: usize, value: f32) {
        // SAFETY: Bullet allocates the active rows counted in getInfo1. The
        // stride is measured in scalars and all writes stay in their field.
        unsafe {
            dst.add(row * self.stride as usize).write(value);
        }
    }
    fn vector(&self, dst: *mut f32, row: usize, v: V) {
        // SAFETY: the solver has three writable consecutive coordinates at
        // this row's axis pointer, with the same scalar stride as above.
        unsafe {
            dst.add(row * self.stride as usize).cast::<V>().write(v);
        }
    }
    pub(super) fn axes(&self, row: usize, angular: bool, axis: V) {
        let (a, b) = if angular {
            (self.angular_a, self.angular_b)
        } else {
            (self.linear_a, self.linear_b)
        };
        self.vector(a, row, axis);
        self.vector(b, row, neg(axis));
    }
    pub(super) fn pivot(&self, a: V, b: V, linear: bool) {
        let sa = skew(neg(a));
        let sb = skew(b);
        for i in 0..3 {
            if linear {
                self.scalar(self.linear_a.wrapping_add(i), i, 1.0);
                self.scalar(self.linear_b.wrapping_add(i), i, -1.0);
            }
            self.vector(self.angular_a, i, sa[i]);
            self.vector(self.angular_b, i, sb[i]);
            // getSkewSymmetricMatrix uses btVector3::setValue, clearing w.
            if self.stride >= 4 {
                self.scalar(self.angular_a.wrapping_add(3), i, 0.0);
                self.scalar(self.angular_b.wrapping_add(3), i, 0.0);
            }
        }
    }
    pub(super) fn bounds(&self, row: usize, lo: f32, hi: f32) {
        self.scalar(self.lower, row, lo);
        self.scalar(self.upper, row, hi);
    }
    fn limit_bounds(&self, row: usize, locked: bool, limit: i32) {
        // SIMD_INFINITY is FLT_MAX in Bullet.
        let (lo, hi) = if locked {
            (-f32::MAX, f32::MAX)
        } else if limit == 1 {
            (0.0, f32::MAX)
        } else {
            (-f32::MAX, 0.0)
        };
        self.bounds(row, lo, hi);
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_joint_count(
    obsolete: bool,
    active: i32,
    count: &mut MaybeUninit<i32>,
    free: &mut MaybeUninit<i32>,
) {
    count.write(if obsolete { 0 } else { active });
    free.write(if obsolete { 0 } else { 6 - active });
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_point(
    info: &mut Rows,
    body_a: &Transform,
    body_b: &Transform,
    pivot_a: &V,
    pivot_b: &V,
    flags: i32,
    erp: f32,
    cfm: f32,
    clamp: f32,
    damping: f32,
) {
    let a = apply(rows(&body_a.basis), *pivot_a);
    let b = apply(rows(&body_b.basis), *pivot_b);
    info.pivot(a, b, true);
    let k = info.fps * if flags & 1 != 0 { erp } else { info.erp };
    for i in 0..3 {
        info.scalar(
            info.error,
            i,
            k * (b[i] + body_b.origin.xyz[i] - a[i] - body_a.origin.xyz[i]),
        );
        if flags & 2 != 0 {
            info.scalar(info.cfm, i, cfm);
        }
        if clamp > 0.0 {
            info.bounds(i, -clamp, clamp);
        }
    }
    info.damping.write(damping);
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_motor_factor(
    pos: f32,
    low: f32,
    high: f32,
    velocity: f32,
    time_factor: f32,
) -> f32 {
    if low > high {
        return 1.0;
    }
    if low == high {
        return 0.0;
    }
    let delta = velocity / time_factor;
    if delta < 0.0 {
        if pos >= low && pos < low - delta {
            (low - pos) / delta
        } else if pos < low {
            0.0
        } else {
            1.0
        }
    } else if delta > 0.0 {
        if pos <= high && pos > high - delta {
            (high - pos) / delta
        } else if pos > high {
            0.0
        } else {
            1.0
        }
    } else {
        0.0
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_wrap(angle: f32) -> f32 {
    let a = scalar::fmod(angle, TAU);
    if a < -PI {
        a + TAU
    } else if a > PI {
        a - TAU
    } else {
        a
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_adjust_angle(angle: f32, low: f32, high: f32) -> f32 {
    if low >= high {
        return angle;
    }
    if angle < low {
        if lich_bt_wrap(low - angle).abs() < lich_bt_wrap(high - angle).abs() {
            angle
        } else {
            angle + TAU
        }
    } else if angle > high && lich_bt_wrap(angle - low).abs() < lich_bt_wrap(angle - high).abs() {
        angle - TAU
    } else {
        angle
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_angular_range(low: f32, high: f32, center: &mut f32, half: &mut f32) {
    *half = (high - low) / 2.0;
    *center = lich_bt_wrap(low + *half);
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_angular_test(
    angle: f32,
    center: f32,
    half: f32,
    correction: &mut f32,
    sign: &mut f32,
) -> i32 {
    *correction = 0.0;
    *sign = 0.0;
    if half >= 0.0 {
        let deviation = lich_bt_wrap(angle - center);
        if deviation < -half {
            *correction = -(deviation + half);
            *sign = 1.0;
        } else if deviation > half {
            *correction = half - deviation;
            *sign = -1.0;
        }
    }
    i32::from(*sign != 0.0)
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_angular_fit(angle: f32, center: f32, half: f32) -> f32 {
    if half > 0.0 {
        let relative = lich_bt_wrap(angle - center);
        if !(-half..=half).contains(&relative) {
            return lich_bt_wrap(if relative > 0.0 {
                center + half
            } else {
                center - half
            });
        }
    }
    angle
}

fn bounce(error: f32, limit: i32, amount: f32, velocity: f32) -> f32 {
    let rebounding = -amount * velocity;
    if (limit == 1 && velocity < 0.0 && rebounding > error)
        || (limit != 1 && velocity > 0.0 && rebounding < error)
    {
        rebounding
    } else {
        error
    }
}

// Return integer flags to native code. SIMD comparisons can otherwise
// return a full 0xff mask that C++ would store as an invalid bool.
fn weights(a: f32, b: f32) -> (f32, f32, bool) {
    let sum = a + b;
    let weight = if sum > 0.0 { b / sum } else { 0.5 };
    (weight, 1.0 - weight, a < f32::EPSILON || b < f32::EPSILON)
}

fn project_offset(frame: &Transform, body: &Transform, axis: V) -> (V, V) {
    let offset = sub(frame.origin.xyz, body.origin.xyz);
    let projection = scale(axis, dot(offset, axis));
    (projection, sub(offset, projection))
}

// Six-axis constraint frame construction and linear / rotational limit motors.

#[unsafe(no_mangle)]
extern "C" fn lich_bt_frame(body: &Transform, local: &Transform, out: &mut MaybeUninit<Transform>) {
    out.write(frame(body, local));
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_weights(
    a: f32,
    b: f32,
    fa: &mut MaybeUninit<f32>,
    fb: &mut MaybeUninit<f32>,
) -> i32 {
    let (x, y, fixed) = weights(a, b);
    fa.write(x);
    fb.write(y);
    i32::from(fixed)
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_anchor(a: &V, b: &V, inv_a: f32, inv_b: f32, out: &mut MaybeUninit<Vector>) {
    let factor = if inv_b == 0.0 {
        1.0
    } else {
        inv_a / (inv_a + inv_b)
    };
    out.write(Vector::new(add(scale(*a, factor), scale(*b, 1.0 - factor))));
}

fn euler(m: Matrix) -> (V, bool) {
    let y = m[2][0];
    if y < 1.0 {
        if y > -1.0 {
            (
                [
                    scalar::atan2(-m[2][1], m[2][2]),
                    scalar::asin(y),
                    scalar::atan2(-m[1][0], m[0][0]),
                ],
                true,
            )
        } else {
            ([-scalar::atan2(m[0][1], m[1][1]), -FRAC_PI_2, 0.0], false)
        }
    } else {
        ([scalar::atan2(m[0][1], m[1][1]), FRAC_PI_2, 0.0], false)
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_euler(basis: &Basis, out: &mut MaybeUninit<V>) -> i32 {
    let (angles, unique) = euler(rows(basis));
    out.write(angles);
    i32::from(unique)
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_six_angles(
    a: &Transform,
    b: &Transform,
    diff: &mut MaybeUninit<V>,
    axes: &mut MaybeUninit<Basis>,
) {
    let relative = multiply(inverse(rows(&a.basis)), rows(&b.basis));
    diff.write(euler(relative).0);
    let x = column(b, 0);
    let z = column(a, 2);
    let y = cross(z, x);
    axes.write([cross(y, z), y, cross(x, y)].map(unit).map(Vector::new));
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_six_linear(a: &Transform, b: &Transform, diff: &mut MaybeUninit<Vector>) {
    let delta = apply(inverse(rows(&a.basis)), sub(b.origin.xyz, a.origin.xyz));
    diff.write(Vector::new(delta));
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_six_limit(
    angle: bool,
    value: f32,
    lo: f32,
    hi: f32,
    error: &mut MaybeUninit<f32>,
) -> i32 {
    // Linear and angular limits use opposite encodings for the active side.
    // The rotational motor retains its previous error when no limit is active.
    let (kind, mut delta) = if lo > hi {
        (0, 0.0)
    } else if value < lo {
        (if angle { 1 } else { 2 }, value - lo)
    } else if value > hi {
        (if angle { 2 } else { 1 }, value - hi)
    } else {
        (0, 0.0)
    };
    if angle {
        if kind == 0 {
            return 0;
        }
        if delta > PI {
            delta -= TAU;
        } else if delta < -PI {
            delta += TAU;
        }
    }
    error.write(delta);
    kind
}

#[repr(C)]
struct Motor {
    lo: f32,
    hi: f32,
    position: f32,
    error: f32,
    target: f32,
    max_force: f32,
    bounce: f32,
    normal_cfm: f32,
    stop_cfm: f32,
    stop_erp: f32,
    limit: i32,
    enabled: bool,
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_six_motor(
    info: &mut Rows,
    row: i32,
    motor: &Motor,
    axis: &V,
    angular: bool,
    body_a: &Transform,
    body_b: &Transform,
    frame_a: &Transform,
    frame_b: &Transform,
    velocity_a: &V,
    velocity_b: &V,
    offset: bool,
    fixed: bool,
    rotation_allowed: bool,
    fa: f32,
    fb: f32,
) -> i32 {
    let limit = motor.limit;
    if !motor.enabled && limit == 0 {
        return 0;
    }
    let row = row as usize;
    let axis = *axis;
    info.axes(row, angular, axis);
    if !angular {
        let (mut ta, mut tb) = if offset {
            let (pa, oa) = project_offset(frame_a, body_a, axis);
            let (pb, ob) = project_offset(frame_b, body_b, axis);
            let distance = sub(add(pa, scale(axis, motor.position - motor.error)), pb);
            let ra = add(oa, scale(distance, fa));
            let rb = sub(ob, scale(distance, fb));
            (cross(ra, axis), cross(rb, axis))
        } else {
            (
                cross(sub(frame_b.origin.xyz, body_a.origin.xyz), axis),
                cross(sub(frame_b.origin.xyz, body_b.origin.xyz), axis),
            )
        };
        if offset && fixed && !rotation_allowed {
            ta = scale(ta, fa);
            tb = scale(tb, fb);
        }
        info.vector(info.angular_a, row, ta);
        info.vector(info.angular_b, row, neg(tb));
    }
    let locked = motor.lo == motor.hi;
    let mut error = 0.0;
    let k = info.fps * motor.stop_erp;
    if limit == 0 {
        info.scalar(info.cfm, row, motor.normal_cfm);
        let target = if angular { motor.target } else { -motor.target };
        error += lich_bt_motor_factor(motor.position, motor.lo, motor.hi, target, k) * motor.target;
        info.bounds(row, -motor.max_force / info.fps, motor.max_force / info.fps);
    } else {
        error += (if angular { -k } else { k }) * motor.error;
        info.scalar(info.cfm, row, motor.stop_cfm);
        info.limit_bounds(row, locked, limit);
        if !locked && motor.bounce > 0.0 {
            error = bounce(
                error,
                limit,
                motor.bounce,
                dot(*velocity_a, axis) - dot(*velocity_b, axis),
            );
        }
    }
    info.scalar(info.error, row, error);
    1
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_six_axes(
    a: &Transform,
    b: &Transform,
    axis1: &V,
    axis2: &V,
    frame_a: &mut Transform,
    frame_b: &mut Transform,
) {
    let z = unit(*axis1);
    let y = unit(*axis2);
    let world = Transform {
        basis: transpose([cross(y, z), y, z]).map(Vector::new),
        origin: Vector::new([0.0; 3]),
    };
    for (body, out) in [(a, frame_a), (b, frame_b)] {
        let basis = transpose(rows(&body.basis));
        let inv = Transform {
            basis: basis.map(Vector::new),
            origin: Vector::new(apply(basis, neg(body.origin.xyz))),
        };
        *out = frame(&inv, &world);
    }
}

// Hinge angles, targets and both solver frame conventions.

#[unsafe(no_mangle)]
extern "C" fn lich_bt_accumulate(previous: f32, current: f32) -> f32 {
    let positive = |a: f32| scalar::fmod(scalar::fmod(a, TAU) + TAU, TAU);
    let delta = lich_bt_wrap(positive(positive(current) - positive(previous)));
    if delta.abs() > 0.3 {
        current
    } else {
        previous + delta
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_hinge_angle(
    a: &Transform,
    b: &Transform,
    fa: &Transform,
    fb: &Transform,
    sign: f32,
) -> f32 {
    let ref_x = apply(rows(&a.basis), column(fa, 0));
    let ref_y = apply(rows(&a.basis), column(fa, 1));
    let swing = apply(rows(&b.basis), column(fb, 1));
    sign * scalar::atan2(dot(swing, ref_x), dot(swing, ref_y))
}

pub(super) fn plane([x, y, z]: V) -> (V, V) {
    if z.abs() > std::f32::consts::FRAC_1_SQRT_2 {
        let a = y * y + z * z;
        let k = 1.0 / a.sqrt();
        let p = [0.0, -z * k, y * k];
        (p, [a * k, -x * p[2], x * p[1]])
    } else {
        let a = x * x + y * y;
        let k = 1.0 / a.sqrt();
        let p = [-y * k, x * k, 0.0];
        (p, [-z * p[1], z * p[0], a * k])
    }
}

pub(super) fn shortest_arc(a: V, b: V) -> Quaternion {
    let d = dot(a, b);
    if d < -1.0 + f32::EPSILON {
        let [x, y, z] = plane(a).0;
        [x, y, z, 0.0]
    } else {
        let s = ((1.0 + d) * 2.0).sqrt();
        let [x, y, z] = scale(cross(a, b), 1.0 / s);
        [x, y, z, s * 0.5]
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_hinge_frames(
    body: &Transform,
    pivot_a: &Vector,
    axis_a: &V,
    pivot_b: Option<&Vector>,
    axis_b: Option<&V>,
    frame_a: &mut MaybeUninit<Transform>,
    frame_b: &mut MaybeUninit<Transform>,
) {
    let z = *axis_a;
    let (x, y) = if axis_b.is_none() {
        plane(z)
    } else {
        let primary = column(body, 0);
        let projection = dot(z, primary);
        if projection >= 1.0 - f32::EPSILON {
            (neg(column(body, 2)), column(body, 1))
        } else if projection <= -1.0 + f32::EPSILON {
            (column(body, 2), column(body, 1))
        } else {
            let y = cross(z, primary);
            (cross(y, z), y)
        }
    };
    let other = axis_b
        .copied()
        .unwrap_or_else(|| apply(rows(&body.basis), z));
    let other_x = rotate(shortest_arc(z, other), x);
    frame_a.write(Transform {
        basis: transpose([x, y, z]).map(Vector::new),
        origin: *pivot_a,
    });
    frame_b.write(Transform {
        basis: transpose([other_x, cross(other, other_x), other]).map(Vector::new),
        origin: pivot_b.copied().unwrap_or_else(|| {
            Vector::new(add(apply(rows(&body.basis), pivot_a.xyz), body.origin.xyz))
        }),
    });
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_hinge_target(a: &Basis, b: &Basis, target: &Quaternion) -> f32 {
    let q = normalize(compose(
        compose(conjugate(orientation(rows(b))), *target),
        orientation(rows(a)),
    ));
    let axis = [0.0, 0.0, 1.0];
    let swing = shortest_arc(axis, unit(rotate(q, axis)));
    let mut hinge = normalize(compose(conjugate(swing), q));
    let mut angle = 2.0 * scalar::acos(hinge[3].clamp(-1.0, 1.0));
    if angle > PI {
        hinge = hinge.map(|x| -x);
        angle = 2.0 * scalar::acos(hinge[3].clamp(-1.0, 1.0));
    }
    if hinge[2] < 0.0 { -angle } else { angle }
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_hinge_velocity(target: f32, current: f32, dt: f32) -> f32 {
    (target - current) / dt
}

#[repr(C)]
struct Hinge {
    inv_a: f32,
    inv_b: f32,
    reference: f32,
    angle: f32,
    lo: f32,
    hi: f32,
    target: f32,
    impulse: f32,
    correction: f32,
    bounce: f32,
    bias: f32,
    normal_cfm: f32,
    normal_erp: f32,
    stop_cfm: f32,
    stop_erp: f32,
    flags: i32,
    offset: bool,
    angular_only: bool,
    powered: bool,
    limited: bool,
}

fn hinge_motor(info: &Rows, joint: &Hinge, axis: V, vel_a: V, vel_b: V, erp: f32) {
    if !joint.limited && !joint.powered {
        return;
    }
    let locked = joint.lo == joint.hi;
    let k = info.fps
        * if joint.flags & 2 != 0 {
            joint.stop_erp
        } else {
            erp
        };
    let mut error = 0.0;
    info.axes(5, true, axis);
    if joint.powered && !(joint.limited && locked) {
        if joint.flags & 4 != 0 {
            info.scalar(info.cfm, 5, joint.normal_cfm);
        }
        let factor = lich_bt_motor_factor(joint.angle, joint.lo, joint.hi, joint.target, k);
        error += factor * joint.target * joint.reference;
        info.bounds(5, -joint.impulse, joint.impulse);
    }
    if joint.limited {
        let correction = joint.correction * joint.reference;
        let side = if correction > 0.0 { 1 } else { 2 };
        error += k * correction;
        if joint.flags & 1 != 0 {
            info.scalar(info.cfm, 5, joint.stop_cfm);
        }
        info.limit_bounds(5, locked, side);
        if joint.bounce > 0.0 {
            error = bounce(
                error,
                side,
                joint.bounce,
                dot(vel_a, axis) - dot(vel_b, axis),
            );
        }
        error *= joint.bias;
    }
    info.scalar(info.error, 5, error);
}

fn hinge_offset(
    info: &Rows,
    joint: &Hinge,
    bodies: [&Transform; 2],
    frames: [&Transform; 2],
    k: f32,
) -> [V; 3] {
    let [a, b] = frames;
    let (mut fa, mut fb, fixed) = weights(joint.inv_a, joint.inv_b);
    let za = column(a, 2);
    let zb = column(b, 2);
    let mut axis = add(scale(za, fa), scale(zb, fb));
    if dot(axis, axis) < f32::EPSILON {
        fa = 0.0;
        fb = 1.0;
        axis = add(scale(za, fa), scale(zb, fb));
    }
    axis = unit(axis);
    let (pa, oa) = project_offset(a, bodies[0], axis);
    let (pb, ob) = project_offset(b, bodies[1], axis);
    let distance = sub(pa, pb);
    let ra = add(oa, scale(distance, fa));
    let rb = sub(ob, scale(distance, fb));
    let mut p = add(scale(ob, fa), scale(oa, fb));
    p = if dot(p, p) > f32::EPSILON {
        unit(p)
    } else {
        column(a, 1)
    };
    let basis = [p, cross(axis, p), axis];
    let delta = sub(b.origin.xyz, a.origin.xyz);
    for (row, v) in basis.into_iter().enumerate() {
        let mut ta = cross(ra, v);
        let mut tb = cross(rb, v);
        if fixed && (row == 2 || (row == 1 && joint.limited)) {
            ta = scale(ta, fa);
            tb = scale(tb, fb);
        }
        info.vector(info.angular_a, row, ta);
        info.vector(info.angular_b, row, neg(tb));
        if !joint.angular_only {
            info.axes(row, false, v);
            info.scalar(info.error, row, k * dot(v, delta));
        }
    }
    basis
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_hinge(
    info: &mut Rows,
    joint: &Hinge,
    body_a: &Transform,
    body_b: &Transform,
    frame_a: &Transform,
    frame_b: &Transform,
    velocity_a: &V,
    velocity_b: &V,
) {
    let a = frame(body_a, frame_a);
    let b = frame(body_b, frame_b);
    let erp = if joint.flags & 8 != 0 {
        joint.normal_erp
    } else {
        info.erp
    };
    let k = info.fps * erp;
    let [p, q, axis] = if joint.offset {
        hinge_offset(info, joint, [body_a, body_b], [&a, &b], k)
    } else {
        info.pivot(
            sub(a.origin.xyz, body_a.origin.xyz),
            sub(b.origin.xyz, body_b.origin.xyz),
            !joint.angular_only,
        );
        if !joint.angular_only {
            for i in 0..3 {
                info.scalar(info.error, i, k * (b.origin.xyz[i] - a.origin.xyz[i]));
            }
        }
        transpose(rows(&a.basis))
    };
    let misalignment = cross(column(&a, 2), column(&b, 2));
    for (row, v) in [(3, p), (4, q)] {
        info.axes(row, true, v);
        info.scalar(info.error, row, k * dot(misalignment, v));
    }
    hinge_motor(info, joint, axis, *velocity_a, *velocity_b, erp);
}

#[cfg(test)]
mod tests {
    use super::*;

    const ZERO: V = [0.0; 3];
    const X: V = [1.0, 0.0, 0.0];
    const Y: V = [0.0, 1.0, 0.0];
    const Z: V = [0.0, 0.0, 1.0];

    fn translated(origin: V) -> Transform {
        Transform {
            basis: [X, Y, Z].map(Vector::new),
            origin: Vector::new(origin),
        }
    }

    fn buffer(data: &mut [[f32; 24]; 6]) -> Rows {
        let p = data.as_mut_ptr().cast::<f32>();
        Rows {
            fps: 120.0,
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
            damping: MaybeUninit::new(1.0),
        }
    }

    #[test]
    fn point_pivots_write_strided_rows_with_clamped_impulses() {
        let mut data = [[0.0; 24]; 6];
        let mut info = buffer(&mut data);
        lich_bt_point(
            &mut info,
            &translated(ZERO),
            &translated(Z),
            &X,
            &Y,
            3,
            0.5,
            0.02,
            4.5,
            0.3,
        );
        assert_eq!(&data[0][0..3], &X);
        assert_eq!(&data[1][8..11], &neg(Y));
        assert_eq!(&data[1][4..7], &Z);
        assert_eq!(&data[2][12..15], &neg(X));
        assert_eq!(&data[0][16..20], &[-60.0, 0.02, -4.5, 4.5]);
        assert_eq!(data[2][16], 60.0);
        assert_eq!(data[3], [0.0; 24]);
    }

    #[test]
    fn static_body_and_two_locked_axes_zero_the_moving_side_torque() {
        let mut data = [[0.0; 24]; 6];
        let mut info = buffer(&mut data);
        let mut fa = MaybeUninit::uninit();
        let mut fb = MaybeUninit::uninit();
        assert_eq!(lich_bt_weights(0.0, 0.5, &mut fa, &mut fb), 1);
        // SAFETY: lich_bt_weights always writes both factors.
        let (fa, fb) = unsafe { (fa.assume_init(), fb.assume_init()) };
        assert_eq!((fa, fb), (1.0, 0.0));
        let motor = Motor {
            lo: 0.0,
            hi: 0.0,
            position: 0.5,
            error: 0.5,
            target: 1.0,
            max_force: 1.0,
            bounce: 0.0,
            normal_cfm: 0.1,
            stop_cfm: 0.2,
            stop_erp: 0.25,
            limit: 1,
            enabled: true,
        };
        let origin = translated(ZERO);
        assert_eq!(
            lich_bt_six_motor(
                &mut info,
                3,
                &motor,
                &X,
                false,
                &origin,
                &origin,
                &translated(Z),
                &translated(Y),
                &ZERO,
                &ZERO,
                true,
                true,
                false,
                fa,
                fb
            ),
            1
        );
        assert_eq!(&data[3][4..7], &Y);
        assert_eq!(&data[3][12..15], &ZERO);
        assert_eq!(&data[3][16..20], &[15.0, 0.2, -f32::MAX, f32::MAX]);
    }

    #[test]
    fn angular_and_linear_stops_have_opposite_signs() {
        let mut error = MaybeUninit::uninit();
        assert_eq!(lich_bt_six_limit(false, -2.0, -1.0, 1.0, &mut error), 2);
        assert_eq!(lich_bt_six_limit(true, -2.0, -1.0, 1.0, &mut error), 1);
        assert_eq!(lich_bt_six_limit(true, 0.0, -1.0, 1.0, &mut error), 0);
        // SAFETY: both active limit calls set the retained rotational error.
        assert_eq!(unsafe { error.assume_init() }, -1.0);
        assert_eq!(lich_bt_six_limit(false, 0.0, 1.0, -1.0, &mut error), 0);
        // SAFETY: free linear axes clear the error.
        assert_eq!(unsafe { error.assume_init() }, 0.0);
        assert_eq!(bounce(2.0, 1, 0.5, -5.0), 2.5);
        assert_eq!(bounce(-2.0, 2, 0.5, -5.0), -2.0);
    }

    #[test]
    fn half_turns_wrap_to_the_nearest_limit() {
        assert_eq!(lich_bt_adjust_angle(-3.0, 2.0, 3.0), TAU - 3.0);
        assert_eq!(lich_bt_adjust_angle(3.0, -3.0, -2.0), 3.0 - TAU);
        assert_eq!(lich_bt_wrap(-PI), -PI);
        assert_eq!(lich_bt_wrap(PI), PI);
        assert_eq!(lich_bt_angular_fit(2.0, 0.0, 1.0), 1.0);
        assert_eq!(lich_bt_angular_fit(-2.0, 0.0, 1.0), -1.0);
        assert!((lich_bt_accumulate(PI - 0.1, -PI + 0.1) - (PI + 0.1)).abs() < 1e-6);
        assert_eq!(lich_bt_accumulate(PI, 0.0), 0.0);
    }

    #[test]
    fn missing_euler_degree_and_opposite_axes_have_defined_fallbacks() {
        let (angles, unique) = euler([Z, Y, neg(X)]);
        assert!(!unique);
        assert_eq!(angles, [0.0, -FRAC_PI_2, 0.0]);
        let arc = shortest_arc(Z, neg(Z));
        assert_eq!(rotate(arc, Z), neg(Z));
        assert_eq!(lich_bt_motor_factor(0.875, 0.0, 1.0, 5.0, 20.0), 0.5);
        assert_eq!(lich_bt_motor_factor(1.0, 0.0, 0.0, -2.0, 10.0), 0.0);
    }

    #[test]
    fn centered_hinge_adds_the_motor_to_the_sixth_row() {
        let mut data = [[0.0; 24]; 6];
        let mut info = buffer(&mut data);
        let h = Hinge {
            inv_a: 1.0,
            inv_b: 1.0,
            reference: -1.0,
            angle: 0.0,
            lo: -1.0,
            hi: 1.0,
            target: 3.0,
            impulse: 4.0,
            correction: 0.0,
            bounce: 1.0,
            bias: 0.3,
            normal_cfm: 0.1,
            normal_erp: 0.25,
            stop_cfm: 0.2,
            stop_erp: 0.1,
            flags: 4,
            offset: true,
            angular_only: false,
            powered: true,
            limited: false,
        };
        let t = translated(ZERO);
        lich_bt_hinge(&mut info, &h, &t, &t, &t, &t, &ZERO, &ZERO);
        assert_eq!(&data[0][..3], &Y);
        assert_eq!(&data[1][..3], &neg(X));
        assert_eq!(&data[2][..3], &Z);
        assert_eq!(&data[5][4..7], &Z);
        assert_eq!(&data[5][16..20], &[-3.0, 0.1, -4.0, 4.0]);
    }
}
#[path = "joint_api.rs"]
pub(super) mod api;
