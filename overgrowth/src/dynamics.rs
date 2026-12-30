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
/*
Copyright (c) 2003-2006 Gino van den Bergen / Erwin Coumans  http://continuousphysics.com/Bullet/

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

//! Altered version of Bullet 2.89's btRigidBody.cpp, btRigidBody.h and
//! LinearMath routines, translated to Rust for the scalar btScalar=float build.
//! Keep the order of the original f32 operations, including reciprocal scaling.

use super::scalar;
use crate::collision::{cross, dot, sub};
use std::{array::from_fn, mem::MaybeUninit};

pub(crate) type V = [f32; 3];
pub(crate) type Matrix = [V; 3];
pub(crate) type Quaternion = [f32; 4];
const STATIC: i32 = 1;
const KINEMATIC: i32 = 2;

// btVector3's fourth slot is not a coordinate. Ordinary arithmetic produces
// a new vector with w = 0, while += and *= leave the extra slot untouched.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Vector {
    pub(crate) xyz: V,
    extra: MaybeUninit<f32>,
}

impl Vector {
    pub const fn new(xyz: V) -> Self {
        Self {
            xyz,
            extra: MaybeUninit::new(0.0),
        }
    }
}

pub(crate) type Basis = [Vector; 3];

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Transform {
    pub(crate) basis: Basis,
    pub(crate) origin: Vector,
}

const _: () = {
    assert!(size_of::<Vector>() == 16);
    assert!(size_of::<Basis>() == 48);
    assert!(size_of::<Transform>() == 64);
};

pub(crate) fn add(a: V, b: V) -> V {
    from_fn(|i| a[i] + b[i])
}
pub(crate) fn scale(v: V, s: f32) -> V {
    v.map(|x| x * s)
}
pub(crate) fn rows(basis: &Basis) -> Matrix {
    basis.map(|r| r.xyz)
}
pub(crate) fn transpose(m: Matrix) -> Matrix {
    from_fn(|i| from_fn(|j| m[j][i]))
}
pub(crate) fn apply(m: Matrix, v: V) -> V {
    m.map(|r| dot(r, v))
}

pub(crate) fn multiply(a: Matrix, b: Matrix) -> Matrix {
    let columns = transpose(b);
    a.map(|r| apply(columns, r))
}

pub(crate) fn inverse([a, b, c]: Matrix) -> Matrix {
    let first = cross(b, c);
    let reciprocal = 1.0 / dot(a, first);
    transpose([first, cross(c, a), cross(a, b)].map(|c| scale(c, reciprocal)))
}

// btMatrix3x3::getRotation, including its tie-breaking for half turns.
pub(crate) fn orientation(m: Matrix) -> Quaternion {
    let trace = m[0][0] + m[1][1] + m[2][2];
    if trace > 0.0 {
        let root = (trace + 1.0).sqrt();
        let s = 0.5 / root;
        [
            (m[2][1] - m[1][2]) * s,
            (m[0][2] - m[2][0]) * s,
            (m[1][0] - m[0][1]) * s,
            root * 0.5,
        ]
    } else {
        let mut i = usize::from(m[0][0] < m[1][1]);
        if m[i][i] < m[2][2] {
            i = 2;
        }
        let j = (i + 1) % 3;
        let k = (i + 2) % 3;
        let root = (m[i][i] - m[j][j] - m[k][k] + 1.0).sqrt();
        let s = 0.5 / root;
        let mut q = [0.0; 4];
        q[i] = root * 0.5;
        q[3] = (m[k][j] - m[j][k]) * s;
        q[j] = (m[j][i] + m[i][j]) * s;
        q[k] = (m[k][i] + m[i][k]) * s;
        q
    }
}

fn norm2([x, y, z, w]: Quaternion) -> f32 {
    x * x + y * y + z * z + w * w
}
pub(crate) fn normalize(q: Quaternion) -> Quaternion {
    let inv = 1.0 / norm2(q).sqrt();
    q.map(|v| v * inv)
}
pub(crate) fn conjugate([x, y, z, w]: Quaternion) -> Quaternion {
    [-x, -y, -z, w]
}

pub(crate) fn compose([x, y, z, w]: Quaternion, [a, b, c, d]: Quaternion) -> Quaternion {
    [
        w * a + x * d + y * c - z * b,
        w * b + y * d + z * a - x * c,
        w * c + z * d + x * b - y * a,
        w * d - x * a - y * b - z * c,
    ]
}

pub(crate) fn rotate(q: Quaternion, [a, b, c]: V) -> V {
    let [x, y, z, w] = q;
    let p = [
        w * a + y * c - z * b,
        w * b + z * a - x * c,
        w * c + x * b - y * a,
        -x * a - y * b - z * c,
    ];
    let [u, v, w, _] = compose(p, conjugate(q));
    [u, v, w]
}

pub(crate) fn rotation(q: Quaternion) -> Matrix {
    let [x, y, z, w] = q;
    let s = 2.0 / norm2(q);
    let [xs, ys, zs] = scale([x, y, z], s);
    [
        [1.0 - (y * ys + z * zs), x * ys - w * zs, x * zs + w * ys],
        [x * ys + w * zs, 1.0 - (x * xs + z * zs), y * zs - w * xs],
        [x * zs - w * ys, y * zs + w * xs, 1.0 - (x * xs + y * ys)],
    ]
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_orientation(basis: &Basis, out: &mut MaybeUninit<Quaternion>) {
    out.write(orientation(rows(basis)));
}

// btTransformUtil::integrateTransform. The angular cap limits the argument
// of the exponential map, leaving the supplied vector itself unchanged.
pub(super) fn integrate(current: Transform, linear: V, angular: V, dt: f32) -> Transform {
    let origin = Vector::new(add(current.origin.xyz, scale(linear, dt)));
    let speed2 = dot(angular, angular);
    let mut speed = if speed2 > f32::EPSILON {
        speed2.sqrt()
    } else {
        0.0
    };
    const LIMIT: f32 = std::f32::consts::FRAC_PI_4;
    if speed * dt > LIMIT {
        speed = LIMIT / dt;
    }
    let sinc = if speed < 0.001 {
        0.5 * dt - (dt * dt * dt) * (1.0 / 48.0) * speed * speed
    } else {
        scalar::sin(0.5 * speed * dt) / speed
    };
    let [x, y, z] = scale(angular, sinc);
    let delta = [x, y, z, scalar::cos(speed * dt * 0.5)];
    let mut predicted = compose(delta, orientation(rows(&current.basis)));
    if norm2(predicted) > f32::EPSILON {
        predicted = normalize(predicted);
    }
    let basis = if norm2(predicted) > f32::EPSILON {
        rotation(predicted).map(Vector::new)
    } else {
        current.basis
    };
    Transform { basis, origin }
}

/// # Safety
/// The input transform and velocities must be readable Bullet values, and
/// the destination must have room for one btTransform. In-place prediction
/// is allowed. The output need not have been initialized.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_bt_integrate_transform(
    current: *const Transform,
    linear: *const V,
    angular: *const V,
    dt: f32,
    out: *mut Transform,
) {
    // SAFETY: copy every input before writing the possibly aliased destination.
    unsafe {
        let next = integrate(current.read(), linear.read(), angular.read(), dt);
        out.write(next);
    }
}

// btTransformUtil::calculateVelocity uses a full inverse, as the incoming
// animated basis may include small deviations from an orthonormal matrix.
pub(super) fn kinematic_velocity(old: &Transform, current: &Transform, dt: f32) -> (V, V) {
    let inv_dt = 1.0 / dt;
    let linear = scale(sub(current.origin.xyz, old.origin.xyz), inv_dt);
    let (axis, angle) = angular_difference(old, current);
    (linear, scale(scale(axis, angle), inv_dt))
}

pub fn angular_difference(old: &Transform, current: &Transform) -> (V, f32) {
    let difference = multiply(rows(&current.basis), inverse(rows(&old.basis)));
    let [x, y, z, w] = normalize(orientation(difference));
    let angle = 2.0 * scalar::acos(w.clamp(-1.0, 1.0));
    let axis = [x, y, z];
    let len2 = dot(axis, axis);
    let axis = if len2 < f32::EPSILON * f32::EPSILON {
        [1.0, 0.0, 0.0]
    } else {
        scale(axis, 1.0 / len2.sqrt())
    };
    (axis, angle)
}

#[cfg(not(feature = "game"))]
#[unsafe(no_mangle)]
extern "C" fn lich_bt_diff_angle(
    old: &Transform,
    current: &Transform,
    axis: &mut MaybeUninit<Vector>,
) -> f32 {
    let (direction, angle) = angular_difference(old, current);
    axis.write(Vector::new(direction));
    angle
}

/// A convex cast expands its broadphase bounds by angular motion only.
/// Bullet converts the starting basis through a quaternion even if the
/// input already looks orthogonal. Skipping this changes marginal overlaps.
#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_bt_cast_envelope(
    from: &Transform,
    to: &Transform,
    orientation_only: &mut MaybeUninit<Transform>,
    angular: &mut MaybeUninit<Vector>,
) {
    let (_, omega) = kinematic_velocity(from, to, 1.);
    let basis = rotation(orientation(rows(&from.basis))).map(Vector::new);
    orientation_only.write(Transform {
        basis,
        origin: Vector::new([0.; 3]),
    });
    angular.write(Vector::new(omega));
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_kinematic(
    old: &mut Transform,
    current: &Transform,
    dt: f32,
    linear: &mut Vector,
    angular: &mut Vector,
    interp_linear: &mut Vector,
    interp_angular: &mut Vector,
) {
    if dt == 0.0 {
        return;
    }
    let (v, omega) = kinematic_velocity(old, current, dt);
    *linear = Vector::new(v);
    *angular = Vector::new(omega);
    *interp_linear = *linear;
    *interp_angular = *angular;
    *old = *current;
}

fn reciprocal(value: f32) -> f32 {
    if value == 0.0 { 0.0 } else { 1.0 / value }
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_mass(
    mass: f32,
    inertia: &V,
    factor: &V,
    acceleration: &V,
    flags: &mut i32,
    inv_mass: &mut MaybeUninit<f32>,
    inv_local: &mut MaybeUninit<Vector>,
    inv_axes: &mut MaybeUninit<Vector>,
    gravity: &mut MaybeUninit<Vector>,
) {
    if mass == 0.0 {
        *flags |= STATIC;
    } else {
        *flags &= !STATIC;
    }
    let inv = reciprocal(mass);
    inv_mass.write(inv);
    inv_local.write(Vector::new(inertia.map(reciprocal)));
    inv_axes.write(Vector::new(scale(*factor, inv)));
    gravity.write(Vector::new(scale(*acceleration, mass)));
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_set_gravity(inv_mass: f32, acceleration: &V, gravity: &mut Vector) {
    if inv_mass != 0.0 {
        *gravity = Vector::new(scale(*acceleration, 1.0 / inv_mass));
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_apply_gravity(
    flags: i32,
    clear: bool,
    gravity: &V,
    factor: &V,
    total: &mut V,
) {
    if flags & (STATIC | KINEMATIC) == 0 {
        for i in 0..3 {
            let g = if clear { -gravity[i] } else { gravity[i] };
            total[i] += g * factor[i];
        }
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_set_damping(
    linear: f32,
    angular: f32,
    lin_out: &mut MaybeUninit<f32>,
    ang_out: &mut MaybeUninit<f32>,
) {
    lin_out.write(linear.clamp(0.0, 1.0));
    ang_out.write(angular.clamp(0.0, 1.0));
}

fn damp_slow(velocity: &mut Vector, damping: f32) {
    let speed = dot(velocity.xyz, velocity.xyz).sqrt();
    if speed < damping {
        const STEP: f32 = 0.005;
        if speed > STEP {
            let dir = scale(velocity.xyz, 1.0 / speed);
            velocity.xyz = sub(velocity.xyz, scale(dir, STEP));
        } else {
            *velocity = Vector::new([0.0; 3]);
        }
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_damp(
    linear: &mut Vector,
    angular: &mut Vector,
    dt: f32,
    lin_damping: f32,
    ang_damping: f32,
    additional: bool,
    factor: f32,
    lin_threshold2: f32,
    ang_threshold2: f32,
) {
    linear.xyz = scale(linear.xyz, scalar::pow(1.0 - lin_damping, dt));
    angular.xyz = scale(angular.xyz, scalar::pow(1.0 - ang_damping, dt));
    if additional {
        // Bullet uses one common factor for both vectors. The separately
        // serialized additionalAngularDampingFactor is never applied here.
        if dot(angular.xyz, angular.xyz) < ang_threshold2
            && dot(linear.xyz, linear.xyz) < lin_threshold2
        {
            angular.xyz = scale(angular.xyz, factor);
            linear.xyz = scale(linear.xyz, factor);
        }
        damp_slow(linear, lin_damping);
        damp_slow(angular, ang_damping);
    }
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_bt_sleep(
    state: &mut i32,
    elapsed: &mut f32,
    linear: &V,
    angular: &V,
    lin_threshold: f32,
    ang_threshold: f32,
    dt: f32,
    timeout: f32,
    disabled: bool,
) -> bool {
    const SLEEPING: i32 = 2;
    const WANTS_DEACTIVATION: i32 = 3;
    const DISABLE_DEACTIVATION: i32 = 4;
    const DISABLE_SIMULATION: i32 = 5;
    // btRigidBody::updateDeactivation runs even when the global sleep
    // switch is off. setActivationState guards both disabled states.
    if !matches!(*state, SLEEPING | DISABLE_DEACTIVATION) {
        if dot(*linear, *linear) < lin_threshold * lin_threshold
            && dot(*angular, *angular) < ang_threshold * ang_threshold
        {
            *elapsed += dt;
        } else {
            *elapsed = 0.0;
            if *state != DISABLE_SIMULATION {
                *state = 0;
            }
        }
    }
    // btRigidBody::wantsSleeping checks the updated state and timer.
    *state != DISABLE_DEACTIVATION
        && !disabled
        && timeout != 0.0
        && (matches!(*state, SLEEPING | WANTS_DEACTIVATION) || *elapsed > timeout)
}

fn tensor(basis: Matrix, local: V) -> Matrix {
    let scaled = basis.map(|row| from_fn(|i| row[i] * local[i]));
    multiply(scaled, transpose(basis))
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_tensor(basis: &Basis, inv_local: &V, out: &mut MaybeUninit<Basis>) {
    out.write(tensor(rows(basis), *inv_local).map(Vector::new));
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_local_inertia(inv: &V, out: &mut MaybeUninit<Vector>) {
    out.write(Vector::new(inv.map(reciprocal)));
}

/// # Safety
/// world and previous point to distinct initialized btTransform members.
/// target is a readable transform that may alias either one. All remaining
/// references are disjoint velocity and inertia fields of this body.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_bt_center(
    flags: i32,
    world: *mut Transform,
    previous: *mut Transform,
    target: *const Transform,
    linear: &Vector,
    angular: &Vector,
    interp_linear: &mut Vector,
    interp_angular: &mut Vector,
    inv_local: &V,
    inv_world: &mut MaybeUninit<Basis>,
) {
    // SAFETY: keep the assignment order for a target that aliases previous.
    unsafe {
        let interp = if flags & KINEMATIC != 0 {
            world.read()
        } else {
            target.read()
        };
        previous.write(interp);
        *interp_linear = *linear;
        *interp_angular = *angular;
        let next = target.read();
        world.write(next);
        lich_bt_tensor(&next.basis, inv_local, inv_world);
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_velocities(
    flags: i32,
    linear: &mut V,
    angular: &mut V,
    force: &V,
    torque: &V,
    inv_mass: f32,
    inv_world: &Basis,
    dt: f32,
) {
    if flags & (STATIC | KINEMATIC) != 0 {
        return;
    }
    *linear = add(*linear, scale(*force, inv_mass * dt));
    *angular = add(*angular, scale(apply(rows(inv_world), *torque), dt));
    let speed = dot(*angular, *angular).sqrt();
    const LIMIT: f32 = std::f32::consts::FRAC_PI_2;
    if speed * dt > LIMIT {
        *angular = scale(*angular, (LIMIT / dt) / speed);
    }
}

// btMatrix3x3::solve33 (Erin Catto, Box2D). Below epsilon the original
// multiplies by the determinant itself, which matters for nearly fixed axes.
fn solve33(m: Matrix, rhs: V) -> V {
    let [a, b, c] = transpose(m);
    let bc = cross(b, c);
    let mut det = dot(a, bc);
    if det.abs() > f32::EPSILON {
        det = 1.0 / det;
    }
    [
        det * dot(rhs, bc),
        det * dot(a, cross(rhs, c)),
        det * dot(a, cross(b, rhs)),
    ]
}

pub(crate) fn skew([x, y, z]: V) -> Matrix {
    [[0.0, -z, y], [z, 0.0, -x], [-y, x, 0.0]]
}

fn gyro_jacobian(inertia: Matrix, omega: V, momentum: V, dt: f32) -> Matrix {
    let left = multiply(skew(omega), inertia);
    let right = skew(momentum);
    from_fn(|i| add(inertia[i], scale(sub(left[i], right[i]), dt)))
}

fn explicit_force(inertia: Matrix, omega: V, limit: f32) -> V {
    let force = cross(omega, apply(inertia, omega));
    let length2 = dot(force, force);
    if length2 > limit * limit {
        scale(force, (1.0 / length2.sqrt()) * limit)
    } else {
        force
    }
}

// One Newton step in body coordinates, then rotate back to the world.
fn body_impulse(basis: Matrix, [x, y, z]: V, omega: V, dt: f32) -> V {
    let q = orientation(basis);
    let local = rotate(conjugate(q), omega);
    let inertia = [[x, 0.0, 0.0], [0.0, y, 0.0], [0.0, 0.0, z]];
    let momentum = apply(inertia, local);
    let residual = scale(cross(local, momentum), dt);
    let delta = solve33(gyro_jacobian(inertia, local, momentum, dt), residual);
    sub(rotate(q, sub(local, delta)), omega)
}

fn world_impulse(inertia: Matrix, omega: V, dt: f32) -> V {
    let momentum = apply(inertia, omega);
    // Preserve the full Euler residual. Cancelling the two momentum terms
    // algebraically would change rounding at small timesteps.
    let residual = sub(
        add(momentum, scale(cross(omega, momentum), dt)),
        add(scale([0.0; 3], dt), momentum),
    );
    let delta = solve33(gyro_jacobian(inertia, omega, momentum, dt), residual);
    sub(sub(omega, delta), omega)
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_gyro(
    mode: i32,
    basis: &Basis,
    inv_local: &V,
    omega: &V,
    argument: f32,
    out: &mut MaybeUninit<Vector>,
) {
    // btRigidBodyFlags distinguishes the explicit force (argument = cap)
    // from the two implicit impulses (argument = timestep).
    let basis = rows(basis);
    let local = inv_local.map(reciprocal);
    let value = match mode {
        2 => explicit_force(tensor(basis, local), *omega, argument),
        4 => world_impulse(tensor(basis, local), *omega, argument),
        8 => body_impulse(basis, local, *omega, argument),
        _ => [0.0; 3],
    };
    out.write(Vector::new(value));
}

// Both solver implementations can combine multiple gyro models. Preserve
// the explicit force's row-vector multiply, and round after each impulse.
#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_solver_gyro(
    torque: &mut V,
    flags: i32,
    basis: &Basis,
    inv_local: &V,
    inv_world: &Basis,
    omega: &V,
    limit: f32,
    dt: f32,
) {
    let basis = rows(basis);
    let local = inv_local.map(reciprocal);
    if flags & 2 != 0 {
        let force = explicit_force(tensor(basis, local), *omega, limit);
        *torque = sub(*torque, scale(apply(transpose(rows(inv_world)), force), dt));
    }
    if flags & 4 != 0 {
        *torque = add(*torque, world_impulse(tensor(basis, local), *omega, dt));
    }
    if flags & 8 != 0 {
        *torque = add(*torque, body_impulse(basis, local, *omega, dt));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ZERO: V = [0.0; 3];
    const DT: f32 = 1.0 / 120.0;
    const LINEAR: V = [-1.75, 2.0, 0.25];
    const ANGULAR: V = [18.5, -0.36, 7.125];
    const INVERSE_INERTIA: V = [0.5, 1.0 / 3.0, 0.125];

    // All expected bit patterns below were captured by running this body
    // through unmodified Bullet 2.89 at the game's 120 Hz simulation rate.
    fn fixture() -> Transform {
        Transform {
            basis: [[0.36, 0.48, -0.8], [-0.8, 0.6, 0.0], [0.48, 0.64, 0.6]].map(Vector::new),
            origin: Vector::new([8.25, 3.15, -5.0]),
        }
    }

    fn basis_bits(transform: &Transform) -> [[u32; 3]; 3] {
        rows(&transform.basis).map(|row| row.map(f32::to_bits))
    }

    #[test]
    fn three_gyro_models_match_bullet_for_an_asymmetric_body() {
        for (mode, argument, expected) in [
            (2, 2.2, [0xbdd66d2a, 0x400a821a, 0x3ec32cf2]),
            (4, DT, [0xbdb8e400, 0xc0546218, 0xbebf4450]),
            (8, DT, [0xbdb8e600, 0xc0546214, 0xbebf4460]),
        ] {
            let mut out = MaybeUninit::uninit();
            lich_bt_gyro(
                mode,
                &fixture().basis,
                &INVERSE_INERTIA,
                &ANGULAR,
                argument,
                &mut out,
            );
            // SAFETY: every mode initializes the returned vector.
            let result = unsafe { out.assume_init() };
            assert_eq!(result.xyz.map(f32::to_bits), expected);
        }
    }

    #[test]
    fn asymmetric_body_matches_one_second_of_native_motion() {
        let mut transform = fixture();
        let mut linear = Vector::new(LINEAR);
        let mut angular = Vector::new(ANGULAR);
        let mut gravity = Vector::new(ZERO);
        lich_bt_set_gravity(0.25, &[0.0, -9.81, 0.2], &mut gravity);
        let mut force = ZERO;
        lich_bt_apply_gravity(0, false, &gravity.xyz, &[1.0; 3], &mut force);
        for frame in 0..120 {
            let mut inv = MaybeUninit::uninit();
            lich_bt_tensor(&transform.basis, &INVERSE_INERTIA, &mut inv);
            // SAFETY: lich_bt_tensor writes all three rows, including padding.
            let inv = unsafe { inv.assume_init() };
            lich_bt_damp(
                &mut linear,
                &mut angular,
                DT,
                0.12,
                0.31,
                false,
                0.005,
                0.01,
                0.01,
            );
            lich_bt_velocities(
                0,
                &mut linear.xyz,
                &mut angular.xyz,
                &force,
                &[1.25, 0.75, -0.4],
                0.25,
                &inv,
                DT,
            );
            transform = integrate(transform, linear.xyz, angular.xyz, DT);
            if frame == 0 {
                assert_eq!(
                    linear.xyz.map(f32::to_bits),
                    [0xbfdfc2f2, 0x3ff54370, 0x3e80b791]
                );
                assert_eq!(
                    angular.xyz.map(f32::to_bits),
                    [0x41938e42, 0xbeb67d5d, 0x40e34b68]
                );
                assert_eq!(
                    transform.origin.xyz.map(f32::to_bits),
                    [0x4103c455, 0x404a9f37, 0xc09feed6]
                );
                let (v, w) = kinematic_velocity(&fixture(), &transform, DT);
                assert_eq!(v.map(f32::to_bits), [0xbfdfc13f, 0x3ff5432f, 0x3e80baff]);
                assert_eq!(w.map(f32::to_bits), [0x41938df5, 0xbeb67b8f, 0x40e34b04]);
            }
        }
        assert_eq!(
            basis_bits(&transform),
            [
                [0x3ead0370, 0x3f61b9c3, 0xbea88782],
                [0x3f332b11, 0xbacf3800, 0x3f36d9ec],
                [0x3f21181d, 0xbef186d3, 0xbf1e1de0],
            ]
        );
        assert_eq!(
            transform.origin.xyz.map(f32::to_bits),
            [0x40d375ab, 0x3e90ec28, 0xc0956653]
        );
        assert_eq!(
            linear.xyz.map(f32::to_bits),
            [0xbfc51eac, 0xc0ee8539, 0x3ed0d0ef]
        );
        assert_eq!(
            angular.xyz.map(f32::to_bits),
            [0x4151bbf5, 0xbd51027d, 0x4099cc72]
        );
    }

    #[test]
    fn predict_supports_in_place_updates_and_new_output_storage() {
        let mut current = fixture();
        current.origin.extra = MaybeUninit::uninit();
        let mut out = MaybeUninit::<Transform>::uninit();
        let slow = [0.0003, 0.0004, -0.0007];
        let rapid = [0.0, 0.0, 340.0];
        let ptr = &raw mut current;
        // SAFETY: both output buffers have space for a complete transform.
        // The second prediction intentionally aliases its input transform.
        unsafe {
            lich_bt_integrate_transform(ptr, &ZERO, &slow, DT, out.as_mut_ptr());
            lich_bt_integrate_transform(ptr, &ZERO, &rapid, DT, ptr);
        }
        // SAFETY: the first call initializes the full transform.
        let slow_result = unsafe { out.assume_init() };
        assert_eq!(
            basis_bits(&slow_result),
            [
                [0x3eb85186, 0x3ef5c34c, 0xbf4cccac],
                [0xbf4ccd04, 0x3f199950, 0x36540000],
                [0x3ef5c225, 0x3f23d708, 0x3f1999c6],
            ]
        );
        assert_eq!(
            basis_bits(&current),
            [
                [0x3f1a2d5e, 0xbf3cda6a, 0x3e9c3404],
                [0x3f234c04, 0x3e5c1200, 0xbf3d52ab],
                [0x3ef5c28e, 0x3f23d709, 0x3f19999b],
            ]
        );
    }

    #[test]
    fn mass_changes_preserve_other_flags_and_locked_axes() {
        let mut flags = KINEMATIC | 8;
        let mut inv = MaybeUninit::uninit();
        let mut local = MaybeUninit::uninit();
        let mut axes = MaybeUninit::uninit();
        let mut gravity = MaybeUninit::uninit();
        for mass in [0.0, 4.0] {
            lich_bt_mass(
                mass,
                &[1.0, 0.0, 4.0],
                &[1.0, 0.0, 0.5],
                &[0.0, -10.0, 0.0],
                &mut flags,
                &mut inv,
                &mut local,
                &mut axes,
                &mut gravity,
            );
            // SAFETY: both branches initialize each mass property.
            let (inv, local, axes, gravity) = unsafe {
                (
                    inv.assume_init(),
                    local.assume_init(),
                    axes.assume_init(),
                    gravity.assume_init(),
                )
            };
            assert_eq!(flags, if mass == 0.0 { 11 } else { 10 });
            assert_eq!(inv, if mass == 0.0 { 0.0 } else { 0.25 });
            assert_eq!(axes.xyz, [inv, 0.0, 0.5 * inv]);
            assert_eq!(local.xyz, [1.0, 0.0, 0.25]);
            assert_eq!(gravity.xyz, [0.0, -10.0 * mass, 0.0]);
        }
    }

    #[test]
    fn additional_damping_uses_both_thresholds_and_stops_slow_motion() {
        let mut linear = Vector::new([0.02, 0.0, 0.0]);
        let mut angular = Vector::new([0.0, 0.01, 0.0]);
        linear.extra.write(42.0);
        angular.extra.write(17.0);
        lich_bt_damp(
            &mut linear,
            &mut angular,
            0.0,
            0.5,
            0.5,
            true,
            0.5,
            0.1,
            0.1,
        );
        assert_eq!(linear.xyz, [0.005, 0.0, 0.0]);
        assert_eq!(angular.xyz, ZERO);
        // SAFETY: both extra slots were initialized. Only setValue clears w.
        unsafe {
            assert_eq!(linear.extra.assume_init(), 42.0);
            assert_eq!(angular.extra.assume_init(), 0.0);
        }
        linear.xyz = [0.1, 0.0, 0.0];
        angular.xyz = [0.0, 1.0, 0.0];
        lich_bt_damp(
            &mut linear,
            &mut angular,
            0.0,
            0.0,
            0.0,
            true,
            0.05,
            0.5,
            1.0,
        );
        assert_eq!(linear.xyz, [0.1, 0.0, 0.0]);
    }

    #[test]
    fn static_and_kinematic_bodies_ignore_forces_and_velocity_clamping() {
        let mut force = ZERO;
        let mut linear = ZERO;
        let mut angular = [0.0, 0.0, 100.0];
        for flags in [STATIC, KINEMATIC, STATIC | KINEMATIC] {
            lich_bt_apply_gravity(flags, false, &[0.0, -40.0, 0.0], &[1.0; 3], &mut force);
            lich_bt_velocities(
                flags,
                &mut linear,
                &mut angular,
                &LINEAR,
                &ANGULAR,
                0.25,
                &fixture().basis,
                0.5,
            );
            assert_eq!(force, ZERO);
            assert_eq!(linear, ZERO);
            assert_eq!(angular, [0.0, 0.0, 100.0]);
        }
        lich_bt_apply_gravity(0, false, &[0.0, -40.0, 0.0], &[0.5; 3], &mut force);
        lich_bt_velocities(
            0,
            &mut linear,
            &mut angular,
            &force,
            &ZERO,
            0.25,
            &fixture().basis,
            0.5,
        );
        assert_eq!(linear, [0.0, -2.5, 0.0]);
        assert_eq!(angular, [0.0, 0.0, std::f32::consts::PI]);
        lich_bt_apply_gravity(0, true, &[0.0, -40.0, 0.0], &[0.5; 3], &mut force);
        assert_eq!(force, ZERO);
    }

    #[test]
    fn sleeping_respects_strict_thresholds_and_disabled_states() {
        let mut state = 1;
        let mut time = 1.5;
        let tick = |state: &mut i32, time: &mut f32, speed: f32, disabled: bool| {
            lich_bt_sleep(
                state,
                time,
                &[speed, 0.0, 0.0],
                &ZERO,
                0.8,
                1.0,
                0.5,
                2.0,
                disabled,
            )
        };
        assert!(!tick(&mut state, &mut time, 0.79, false));
        assert_eq!(time, 2.0);
        assert!(tick(&mut state, &mut time, 0.79, false));
        assert!(!tick(&mut state, &mut time, 0.8, false));
        assert_eq!((state, time), (0, 0.0));
        state = 3;
        assert!(tick(&mut state, &mut time, 0.0, false));
        assert!(!tick(&mut state, &mut time, 0.0, true));
        assert_eq!(time, 1.0);
        for (activation, wants, remaining) in [(2, true, 1.0), (4, false, 1.0), (5, false, 0.0)] {
            state = activation;
            assert_eq!(tick(&mut state, &mut time, 1.0, false), wants);
            assert_eq!((state, time), (activation, remaining));
        }
    }

    #[test]
    fn kinematic_center_keeps_last_world_transform_for_velocity_estimation() {
        let mut old = fixture();
        let mut world = fixture();
        let mut next = fixture();
        next.origin.xyz = [0.0, 0.0, 3.0];
        let mut lin = Vector::new(LINEAR);
        let mut ang = Vector::new(ANGULAR);
        let mut il = Vector::new(ZERO);
        let mut ia = Vector::new(ZERO);
        let mut tensor = MaybeUninit::uninit();
        // SAFETY: all transform and velocity members are disjoint.
        unsafe {
            lich_bt_center(
                KINEMATIC,
                &mut world,
                &mut old,
                &next,
                &lin,
                &ang,
                &mut il,
                &mut ia,
                &INVERSE_INERTIA,
                &mut tensor,
            );
        }
        assert_eq!(world.origin.xyz, next.origin.xyz);
        assert_eq!(old.origin.xyz, fixture().origin.xyz);
        assert_eq!((il.xyz, ia.xyz), (LINEAR, ANGULAR));
        lich_bt_kinematic(&mut old, &world, 0.0, &mut lin, &mut ang, &mut il, &mut ia);
        assert_eq!(old.origin.xyz, fixture().origin.xyz);
        lich_bt_kinematic(&mut old, &world, 0.5, &mut lin, &mut ang, &mut il, &mut ia);
        assert_eq!(lin.xyz, [-16.5, -6.3, 16.0]);
        assert_eq!((lin.xyz, ang.xyz), (il.xyz, ia.xyz));
        assert_eq!(old.origin.xyz, next.origin.xyz);
    }
}
#[path = "bodies.rs"]
pub(super) mod bodies;
