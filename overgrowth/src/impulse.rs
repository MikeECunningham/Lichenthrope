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

//! Altered Rust implementation of Bullet 2.89's sequential impulse solver.
//! Bullet owns the pools, the original rigid bodies and the island scheduler.
//! Native adapters verify the layouts used here. The single-precision Linux
//! build selects the scalar kernels, including when SOLVER_SIMD is requested.
//! Keep the multiply/add sequence and the double-precision residual conversion.

#[path = "impulse_api.rs"]
pub(super) mod api;
#[path = "impulse_batches.rs"]
mod batches;
#[path = "impulse_joints.rs"]
mod joints;
#[path = "impulse_mt.rs"]
mod parallel;
#[path = "impulse_setup.rs"]
mod setup;

use super::dynamics;
use crate::collision::{cross, dot, sub};
use std::{
    array::from_fn,
    ffi::{c_ulong, c_void},
    mem::MaybeUninit,
    ptr,
    sync::atomic::{AtomicI32, Ordering},
};

type V = [f32; 3];
type Tensor = [Vector; 3];
const ZERO: V = [0.; 3];

fn add(a: V, b: V) -> V {
    from_fn(|i| a[i] + b[i])
}
fn negative(a: V) -> V {
    a.map(|v| -v)
}
fn scale(a: V, s: f32) -> V {
    a.map(|v| v * s)
}
fn product(a: V, b: V) -> V {
    from_fn(|i| a[i] * b[i])
}
fn transform(m: &Tensor, v: V) -> V {
    from_fn(|i| dot(m[i].0, v))
}
fn transpose_transform(m: &Tensor, v: V) -> V {
    from_fn(|i| m[0].0[i] * v[0] + m[1].0[i] * v[1] + m[2].0[i] * v[2])
}

// Bullet's fourth lane is unused by scalar math and can be uninitialized.
#[repr(C)]
#[derive(Clone, Copy)]
struct Vector(V, MaybeUninit<f32>);

impl From<V> for Vector {
    fn from(v: V) -> Self {
        Self(v, MaybeUninit::new(0.))
    }
}
impl Default for Vector {
    fn default() -> Self {
        ZERO.into()
    }
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Velocity {
    linear: Vector,
    angular: Vector,
}

#[repr(C)]
struct Body {
    transform: MaybeUninit<dynamics::Transform>,
    delta: Velocity,
    angular_factor: Vector,
    linear_factor: Vector,
    inv_mass: Vector,
    push: Velocity,
    velocity: Velocity,
    external: Velocity,
    original: *mut c_void,
}

#[repr(C)]
#[derive(Debug, PartialEq)]
struct BodySlot {
    index: i32,
    action: i32,
}

const EXISTING: i32 = 0;
const DYNAMIC: i32 = 1;
const KINEMATIC: i32 = 2;
const FIXED: i32 = 3;
const DETACHED: i32 = 4;

/// Dynamic bodies belong to one island and can hold a companion index.
/// Moving platforms keep their velocities, but every island needs its own
/// solver copy. Other static objects share one zero-velocity placeholder.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_impulse_body_slot(
    rigid: *mut c_void,
    flags: i32,
    companion: i32,
    world_id: i32,
    fixed: i32,
    kinematic: *const i32,
    slots: i32,
    bodies: *const Body,
    count: i32,
) -> BodySlot {
    const STATIC_FLAG: i32 = 1;
    const KINEMATIC_FLAG: i32 = 2;
    let (action, previous) = if rigid.is_null() {
        (FIXED, fixed)
    } else if flags & KINEMATIC_FLAG != 0 {
        // Kinematic objects can have both collision flags set. A joint can
        // also reference a body that has not been added to a world yet.
        if world_id < 0 {
            let found = (0..count)
                .find(|&i| unsafe { (*bodies.add(i as usize)).original == rigid })
                .unwrap_or(-1);
            (DETACHED, found)
        } else if world_id < slots {
            (KINEMATIC, unsafe { *kinematic.add(world_id as usize) })
        } else {
            (KINEMATIC, -1)
        }
    } else if flags & STATIC_FLAG != 0 {
        (FIXED, fixed)
    } else {
        (DYNAMIC, companion)
    };
    let expected = if action == FIXED {
        ptr::null_mut()
    } else {
        rigid
    };
    // A cached companion can belong to an old pool checkout. Only reuse an
    // entry whose current owner agrees with the requested object.
    if (0..count).contains(&previous)
        && unsafe { (*bodies.add(previous as usize)).original == expected }
    {
        BodySlot {
            index: previous,
            action: EXISTING,
        }
    } else {
        BodySlot {
            index: count,
            action,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Axis {
    torque: Vector,
    normal: Vector,
}

impl Axis {
    fn project(self, v: Velocity) -> f32 {
        dot(self.normal.0, v.linear.0) + dot(self.torque.0, v.angular.0)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Kernel {
    axis: [Axis; 2],
    angular: [Vector; 2],
    applied_push: f32,
    applied: f32,
    friction: f32,
    inverse: f32,
    rhs: f32,
    cfm: f32,
    lower: f32,
    upper: f32,
    penetration: f32,
}

// The trailing metadata depends on the pool. Only access the fields defined
// for the current kind of constraint (e.g. joint iteration limits).
#[repr(C)]
struct Row {
    kernel: Kernel,
    source: *mut c_void,
    iterations: i32,
    friction_index: i32,
    ids: [i32; 2],
}

const _: () = {
    assert!(size_of::<Body>() == 248);
    assert!(size_of::<Row>() == 160);
    assert!(size_of::<Kernel>() == 132);
};

// A fixed body may be shared by workers. Only acquire mutable access to a
// non-fixed body, and only for one application at a time. This also permits
// two endpoints to refer to the same body.
unsafe fn apply(body: *mut Body, normal: V, angular: V, impulse: f32, split: bool) {
    unsafe {
        // Multiple batches can read the same infinite-mass platform. A zero
        // delta is still a conflicting write. Fully locked translations can
        // still rotate, hence the additional angular test.
        if (*body).original.is_null() || ((*body).inv_mass.0 == ZERO && angular == ZERO) {
            return;
        }
        let linear = product(normal, (*body).inv_mass.0);
        let dv = product(scale(linear, impulse), (*body).linear_factor.0);
        let dw = product(angular, scale((*body).angular_factor.0, impulse));
        let change = if split {
            &mut (*body).push
        } else {
            &mut (*body).delta
        };
        change.linear.0 = add(change.linear.0, dv);
        change.angular.0 = add(change.angular.0, dw);
    }
}

const GENERIC: i32 = 0;
const LOWER: i32 = 1;
const SPLIT: i32 = 2;

#[inline]
unsafe fn resolve(
    a: *mut Body,
    b: *mut Body,
    row: &mut Kernel,
    kind: i32,
    recoveries: &AtomicI32,
) -> f32 {
    let split = kind == SPLIT;
    let mut delta = 0.;
    if !split || row.penetration != 0. {
        let (rhs, applied) = if split {
            recoveries.fetch_add(1, Ordering::Relaxed);
            (row.penetration, &mut row.applied_push)
        } else {
            (row.rhs, &mut row.applied)
        };
        delta = rhs - *applied * row.cfm;
        // Both projections must see the velocities before either update.
        for (i, body) in [a, b].into_iter().enumerate() {
            let v = unsafe { if split { (*body).push } else { (*body).delta } };
            delta -= row.axis[i].project(v) * row.inverse;
        }
        let sum = *applied + delta;
        if sum < row.lower {
            delta = row.lower - *applied;
            *applied = row.lower;
        } else if kind == GENERIC && sum > row.upper {
            delta = row.upper - *applied;
            *applied = row.upper;
        } else {
            *applied = sum;
        }
        for (i, body) in [a, b].into_iter().enumerate() {
            unsafe {
                apply(body, row.axis[i].normal.0, row.angular[i].0, delta, split);
            }
        }
    }
    (f64::from(delta) * (1. / f64::from(row.inverse))) as f32
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_impulse_row(
    a: *mut Body,
    b: *mut Body,
    row: *mut Row,
    kind: i32,
    recoveries: &AtomicI32,
) -> f32 {
    unsafe { resolve(a, b, &mut (*row).kernel, kind, recoveries) }
}

fn random(seed: &mut c_ulong) -> u32 {
    let value = (*seed as u32)
        .wrapping_mul(1664525)
        .wrapping_add(1013904223);
    *seed = value.into();
    value
}

#[unsafe(no_mangle)]
extern "C" fn lich_impulse_random(seed: &mut c_ulong, n: u32) -> u32 {
    let mut r = random(seed);
    if n == 0 {
        return r;
    }
    for shift in [16, 8, 4, 2, 1] {
        if n > (1 << shift) {
            break;
        }
        r ^= r >> shift;
    }
    r % n
}

#[repr(C)]
struct RowOrder {
    indices: *mut i32,
    count: i32,
}

impl RowOrder {
    unsafe fn shuffle(&self, seed: &mut c_ulong) {
        for i in 0..self.count {
            let other = lich_impulse_random(seed, i as u32 + 1);
            unsafe {
                ptr::swap(
                    self.indices.add(i as usize),
                    self.indices.add(other as usize),
                );
            }
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_impulse_prepare(orders: &[RowOrder; 3]) {
    for order in orders {
        // The pooled arrays can have a different size or shuffle each time.
        // Initialize every reserved row, including the dual-friction tail.
        for i in 0..order.count {
            unsafe { order.indices.add(i as usize).write(i) };
        }
    }
}

type CustomRow = unsafe extern "C" fn(*mut Body, *mut Body, *mut Row) -> f32;

#[repr(C)]
struct Pools {
    bodies: *mut Body,
    joints: *mut Row,
    contacts: *mut Row,
    friction: *mut Row,
    rolling: *mut Row,
    rolling_count: i32,
    generic: Option<CustomRow>,
    lower: Option<CustomRow>,
    recoveries: *const AtomicI32,
}

const JOINTS: i32 = 0;
const CONTACTS: i32 = 1;
const FRICTION: i32 = 2;
const ROLLING: i32 = 3;
const INTERLEAVED: i32 = 4;
const PUSH: i32 = 5;

/// Run one sequential iteration. The native callback handles only Bullet's
/// obsolete virtual constraint interface and refreshes pool pointers if a
/// callback caused a solver body allocation.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_impulse_step(
    pools: &mut Pools,
    orders: &[RowOrder; 3],
    seed: *mut c_ulong,
    iteration: i32,
    iterations: i32,
    mode: i32,
    context: *mut c_void,
    obsolete: Option<unsafe extern "C" fn(*mut c_void, *mut Pools)>,
) -> f32 {
    const RANDOMIZE: i32 = 1;
    const TWO_AXES: i32 = 16;
    const INTERLEAVE: i32 = 512;
    let [joints, contacts, friction] = orders;
    let collisions = iteration < iterations;
    let directions = if mode & TWO_AXES != 0 { 2 } else { 1 };
    let interleaved = mode & INTERLEAVE != 0;
    let none = ptr::null();
    // SAFETY: the caller supplies initialized row indices for each pool.
    // Only indices, counts and the seed are shared across iteration phases.
    unsafe {
        if mode & RANDOMIZE != 0 {
            joints.shuffle(&mut *seed);
            if collisions {
                contacts.shuffle(&mut *seed);
                friction.shuffle(&mut *seed);
            }
        }
        let mut residual = lich_impulse_batch(
            pools,
            JOINTS,
            joints.indices,
            joints.count,
            iteration,
            0,
            none,
            none,
            0,
            0.,
        );
        if !collisions {
            return residual;
        }
        if let Some(solve) = obsolete {
            solve(context, pools);
        }
        let pass = if interleaved { INTERLEAVED } else { CONTACTS };
        residual = lich_impulse_batch(
            pools,
            pass,
            contacts.indices,
            contacts.count,
            iteration,
            directions,
            friction.indices,
            none,
            0,
            residual,
        );
        if !interleaved {
            residual = lich_impulse_batch(
                pools,
                FRICTION,
                friction.indices,
                friction.count,
                iteration,
                directions,
                none,
                none,
                0,
                residual,
            );
        }
        lich_impulse_batch(
            pools,
            ROLLING,
            none,
            pools.rolling_count,
            iteration,
            directions,
            none,
            none,
            0,
            residual,
        )
    }
}

struct Batch<'a> {
    pools: &'a Pools,
    parallel: bool,
    residual: f32,
}

impl Batch<'_> {
    unsafe fn solve(&mut self, row: *mut Row, kind: i32) {
        let p = self.pools;
        let solver = match kind {
            GENERIC => p.generic,
            LOWER => p.lower,
            _ => None,
        };
        let residual = unsafe {
            let [ia, ib] = (*row).ids;
            let a = p.bodies.add(ia as usize);
            let b = p.bodies.add(ib as usize);
            if let Some(custom) = solver {
                custom(a, b, row)
            } else {
                resolve(a, b, &mut (*row).kernel, kind, &*p.recoveries)
            }
        };
        let squared = residual * residual;
        // The serial solver takes the largest squared residual. The parallel
        // solver sums them in deterministic batch order.
        if self.parallel {
            self.residual += squared;
        } else {
            self.residual = if self.residual > squared {
                self.residual
            } else {
                squared
            };
        }
    }

    unsafe fn friction(&mut self, row: *mut Row, impulse: f32, rolling: bool) {
        if impulse > 0. {
            unsafe {
                let k = &mut (*row).kernel;
                let mut magnitude = k.friction * impulse;
                if rolling && magnitude > k.friction {
                    magnitude = k.friction;
                }
                k.lower = -magnitude;
                k.upper = magnitude;
                self.solve(row, GENERIC);
            }
        }
    }

    // Only the optional large-island MT solver has a per-contact rolling
    // lookup table. Its rolling rows are contiguous in groups of up to three.
    unsafe fn rolling_group(&mut self, index: usize, start: i32, impulse: f32) {
        if start < 0 || impulse <= 0. {
            return;
        }
        let p = self.pools;
        for i in start..(start + 3).min(p.rolling_count) {
            unsafe {
                let row = p.rolling.add(i as usize);
                if (*row).friction_index != index as i32 {
                    break;
                }
                self.friction(row, impulse, true);
            }
        }
    }
}

// All pool pointers and order tables are borrowed from the native solver.
// Only the rows selected by this batch can be modified. No mutable slices
// span parallel batches. The scheduler separates writable bodies per phase.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_impulse_batch(
    pools: &Pools,
    op: i32,
    indices: *const i32,
    count: i32,
    iteration: i32,
    directions: i32,
    friction_order: *const i32,
    rolling_table: *const i32,
    parallel: i32,
    initial: f32,
) -> f32 {
    let mt = parallel != 0;
    let mut batch = Batch {
        pools,
        parallel: mt,
        residual: initial,
    };
    for j in 0..count as usize {
        unsafe {
            let index = if indices.is_null() {
                j
            } else {
                *indices.add(j) as usize
            };
            match op {
                JOINTS => {
                    let row = pools.joints.add(index);
                    if iteration < (*row).iterations {
                        batch.solve(row, GENERIC);
                    }
                }
                CONTACTS | PUSH => {
                    let kind = if op == PUSH { SPLIT } else { LOWER };
                    batch.solve(pools.contacts.add(index), kind);
                }
                FRICTION | ROLLING if !mt => {
                    let rolling = op == ROLLING;
                    let row = if rolling {
                        pools.rolling
                    } else {
                        pools.friction
                    }
                    .add(index);
                    let impulse = (*pools.contacts.add((*row).friction_index as usize))
                        .kernel
                        .applied;
                    batch.friction(row, impulse, rolling);
                }
                FRICTION | ROLLING | INTERLEAVED => {
                    let contact = pools.contacts.add(index);
                    if op == INTERLEAVED {
                        batch.solve(contact, LOWER);
                    }
                    let impulse = (*contact).kernel.applied;
                    if impulse > 0. && op != ROLLING {
                        let base = if mt { index } else { j } * directions as usize;
                        // In Bullet 2.89's non-interleaved MT path iFriction
                        // increments both in the subscript and in the loop.
                        let step = if mt && op == FRICTION { 2 } else { 1 };
                        for dir in (0..directions as usize).step_by(step) {
                            let item = if mt {
                                base + dir
                            } else {
                                *friction_order.add(base + dir) as usize
                            };
                            batch.friction(pools.friction.add(item), impulse, false);
                        }
                    }
                    if mt && op != FRICTION && !rolling_table.is_null() {
                        batch.rolling_group(index, *rolling_table.add(index), impulse);
                    }
                }
                _ => {}
            }
        }
    }
    batch.residual
}

/// One value per batch, in phase order. Adding partial sums from worker
/// ranges changes the rounding at a solver's early-exit threshold.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_impulse_residual(values: *const f32, count: i32) -> f32 {
    if count <= 0 {
        return 0.;
    }
    // SAFETY: the parallel-for join completed all writes to this phase.
    let values = unsafe { std::slice::from_raw_parts(values, count as usize) };
    values.iter().fold(0., |acc, &value| acc + value)
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_impulse_split_passes(
    pools: &Pools,
    order: *const i32,
    count: i32,
    iterations: i32,
    threshold: f32,
) {
    for _ in 0..iterations {
        let residual = unsafe {
            lich_impulse_batch(
                pools,
                PUSH,
                order,
                count,
                0,
                0,
                ptr::null(),
                ptr::null(),
                0,
                0.,
            )
        };
        if residual <= threshold {
            break;
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_impulse_iterations(
    context: *mut c_void,
    iterate: unsafe extern "C" fn(*mut c_void, i32) -> f32,
    steps: i32,
    overrides: i32,
    threshold: f32,
) -> i32 {
    let limit = steps.max(overrides);
    for step in 0..limit {
        let residual = unsafe { iterate(context, step) };
        if residual <= threshold {
            return step + 1;
        }
    }
    limit.max(0)
}

// The rigid bodies can be static, dynamic or kinematic. Their public Bullet
// getters are not ABI-stable, so the adapter supplies only the properties
// needed for the Jacobian and passes a null tensor for the shared fixed body.
#[repr(C)]
struct Endpoint<'a> {
    body: *mut Body,
    tensor: Option<&'a Tensor>,
    factor: Option<&'a V>,
    linear: Option<&'a V>,
    angular: Option<&'a V>,
    inv_mass: f32,
}

impl Endpoint<'_> {
    fn inertia(&self, torque: V) -> V {
        self.tensor.map_or(ZERO, |m| transform(m, torque))
    }
    fn angular_component(&self, torque: V) -> V {
        self.factor
            .map_or(ZERO, |factor| product(self.inertia(torque), *factor))
    }
    fn local_velocity(&self, relative: V) -> V {
        match (self.linear, self.angular) {
            (Some(linear), Some(angular)) => add(*linear, cross(*angular, relative)),
            _ => ZERO,
        }
    }
    unsafe fn projection(&self, axis: Axis, joint: bool, friction: bool) -> f32 {
        let body = unsafe { &*self.body };
        let active = !body.original.is_null();
        let mut v = body.velocity;
        if joint {
            v.linear.0 = self.linear.copied().unwrap_or(ZERO);
            v.angular.0 = self.angular.copied().unwrap_or(ZERO);
        }
        v.linear.0 = add(
            v.linear.0,
            if active { body.external.linear.0 } else { ZERO },
        );
        if !friction {
            v.angular.0 = add(
                v.angular.0,
                if active {
                    body.external.angular.0
                } else {
                    ZERO
                },
            );
        } else if !active {
            v = Velocity::default();
        }
        axis.project(v)
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_impulse_init(
    endpoint: &Endpoint<'_>,
    original: *mut c_void,
    linear_factor: Option<&V>,
    force: Option<&V>,
    torque: Option<&V>,
    dt: f32,
) {
    let factor = linear_factor.copied().unwrap_or([1.; 3]);
    let angular = endpoint.factor.copied().unwrap_or([1.; 3]);
    let acceleration = scale(force.copied().unwrap_or(ZERO), endpoint.inv_mass);
    let spin = match (endpoint.tensor, torque) {
        (Some(m), Some(v)) => transpose_transform(m, *v),
        _ => ZERO,
    };
    let state = Body {
        transform: MaybeUninit::uninit(),
        delta: Velocity::default(),
        push: Velocity::default(),
        linear_factor: factor.into(),
        angular_factor: angular.into(),
        inv_mass: scale(factor, endpoint.inv_mass).into(),
        velocity: Velocity {
            linear: endpoint.linear.copied().unwrap_or(ZERO).into(),
            angular: endpoint.angular.copied().unwrap_or(ZERO).into(),
        },
        external: Velocity {
            linear: scale(acceleration, dt).into(),
            angular: scale(spin, dt).into(),
        },
        original,
    };
    // Bullet copies the world transform immediately after this call.
    unsafe {
        endpoint.body.write(state);
    }
}

#[repr(C)]
#[derive(Default)]
struct Contact {
    distance: f32,
    friction: f32,
    restitution: f32,
    previous: f32,
    cfm: f32,
    erp: f32,
    flags: i32,
}

#[repr(C)]
#[derive(Default)]
struct Settings {
    dt: f32,
    relaxation: f32,
    cfm: f32,
    erp: f32,
    slop: f32,
    warm_factor: f32,
    split_threshold: f32,
    speed_threshold: f32,
    warm: i32,
    split: i32,
}

fn compliance(cp: &Contact, settings: &Settings) -> (f32, f32) {
    let (mut cfm, mut erp) = (settings.cfm, settings.erp);
    if cp.flags & (2 | 4) != 0 {
        if cp.flags & 2 != 0 {
            cfm = cp.cfm;
        }
        if cp.flags & 4 != 0 {
            erp = cp.erp;
        }
    } else if cp.flags & 8 != 0 {
        // Bullet stores stiffness in the CFM union, damping in the ERP union.
        let stiffness = settings.dt * cp.cfm;
        let mut denominator = stiffness + cp.erp;
        if denominator < f32::EPSILON {
            denominator = f32::EPSILON;
        }
        cfm = 1. / denominator;
        erp = stiffness / denominator;
    }
    (cfm * (1. / settings.dt), erp)
}

#[unsafe(no_mangle)]
extern "C" fn lich_impulse_restitution(speed: f32, factor: f32, threshold: f32) -> f32 {
    if speed.abs() < threshold {
        0.
    } else {
        factor * -speed
    }
}

fn linear_row(
    ends: &[Endpoint<'_>; 2],
    normal: V,
    relative: [V; 2],
    friction: bool,
) -> (Kernel, f32) {
    let mut k = Kernel::default();
    let mut denom = [0.; 2];
    for i in 0..2 {
        if ends[i].tensor.is_none() {
            continue;
        }
        let axis = if i == 0 { normal } else { negative(normal) };
        let torque = if i == 1 && !friction {
            negative(cross(relative[i], normal))
        } else {
            cross(relative[i], axis)
        };
        let angular = ends[i].angular_component(torque);
        k.axis[i] = Axis {
            torque: torque.into(),
            normal: axis.into(),
        };
        k.angular[i] = angular.into();
        let local = if i == 0 { angular } else { negative(angular) };
        denom[i] = ends[i].inv_mass + dot(normal, cross(local, relative[i]));
    }
    (k, denom[0] + denom[1])
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_impulse_contact(
    row: *mut Row,
    ends: &[Endpoint<'_>; 2],
    normal: &V,
    a: &V,
    b: &V,
    cp: &Contact,
    settings: &Settings,
) {
    let dt_inv = 1. / settings.dt;
    let (cfm, erp) = compliance(cp, settings);
    let (mut k, denom) = linear_row(ends, *normal, [*a, *b], false);
    k.inverse = settings.relaxation / (denom + cfm);
    k.friction = cp.friction;
    let speed = dot(
        *normal,
        sub(ends[0].local_velocity(*a), ends[1].local_velocity(*b)),
    );
    let mut bounce = lich_impulse_restitution(speed, cp.restitution, settings.speed_threshold);
    if bounce <= 0. {
        bounce = 0.;
    }
    if settings.warm != 0 {
        k.applied = cp.previous * settings.warm_factor;
        unsafe {
            apply(
                ends[0].body,
                k.axis[0].normal.0,
                k.angular[0].0,
                k.applied,
                false,
            );
            apply(
                ends[1].body,
                negative(k.axis[1].normal.0),
                negative(k.angular[1].0),
                -k.applied,
                false,
            );
        }
    }
    let projected = unsafe {
        ends[0].projection(k.axis[0], false, false) + ends[1].projection(k.axis[1], false, false)
    };
    let penetration = cp.distance + settings.slop;
    let mut speed_error = bounce - projected;
    let position_error = if penetration > 0. {
        speed_error -= penetration * dt_inv;
        0.
    } else {
        -penetration * erp * dt_inv
    };
    let push = position_error * k.inverse;
    let velocity = speed_error * k.inverse;
    if settings.split == 0 || penetration > settings.split_threshold {
        k.rhs = push + velocity;
    } else {
        k.rhs = velocity;
        k.penetration = push;
    }
    k.cfm = cfm * k.inverse;
    k.upper = 1e10;
    unsafe {
        ptr::addr_of_mut!((*row).kernel).write(k);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_impulse_friction(
    row: *mut Row,
    ends: &[Endpoint<'_>; 2],
    axis: &V,
    a: &V,
    b: &V,
    relaxation: f32,
    desired: f32,
    slip: f32,
    friction: f32,
    anchor_a: Option<&V>,
    anchor_b: Option<&V>,
    erp: f32,
    dt: f32,
    torsion: i32,
) {
    let mut k = if torsion != 0 {
        // The angular factors affect each component but not the denominator.
        let mut k = Kernel::default();
        k.axis[1].normal = negative(ZERO).into();
        let mut denom = 0.;
        for (i, end) in ends.iter().enumerate() {
            let torque = if i == 0 { negative(*axis) } else { *axis };
            k.axis[i].torque = torque.into();
            k.angular[i] = end.angular_component(torque).into();
            denom += dot(end.inertia(torque), torque);
        }
        k.inverse = 1. / denom;
        k
    } else {
        let (mut k, denom) = linear_row(ends, *axis, [*a, *b], true);
        k.inverse = relaxation / denom;
        k
    };
    let projected = unsafe {
        ends[0].projection(k.axis[0], false, true) + ends[1].projection(k.axis[1], false, true)
    };
    let velocity = (desired - projected) * k.inverse;
    k.rhs = if torsion != 0 {
        velocity
    } else {
        let push = if let (Some(x), Some(y)) = (anchor_a, anchor_b) {
            let distance = dot(sub(*x, *y), *axis);
            (-distance * erp / dt) * k.inverse
        } else {
            0.
        };
        push + velocity
    };
    k.cfm = slip;
    k.friction = friction;
    k.lower = -friction;
    k.upper = friction;
    unsafe {
        ptr::addr_of_mut!((*row).kernel).write(k);
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_impulse_anisotropy(direction: &mut V, basis: &Tensor, factors: &V) {
    let local = product(transpose_transform(basis, *direction), *factors);
    *direction = transform(basis, local);
}

// Native joint implementations fill the axis, error, CFM and bounds through
// getInfo2 between these two passes. Other columns start at zero.
unsafe fn lich_impulse_begin_joint(
    rows: *mut Row,
    count: i32,
    a: i32,
    b: i32,
    requested: i32,
    standard: i32,
    maximum: &AtomicI32,
) {
    let steps = if requested > 0 { requested } else { standard };
    maximum.fetch_max(steps, Ordering::Relaxed);
    for i in 0..count {
        unsafe {
            let row = rows.add(i as usize);
            row.write_bytes(0, 1);
            (*row).kernel.lower = -f32::MAX;
            (*row).kernel.upper = f32::MAX;
            (*row).ids = [a, b];
            (*row).iterations = steps;
        }
    }
}

unsafe fn lich_impulse_joint(
    rows: *mut Row,
    count: i32,
    ends: &[Endpoint<'_>; 2],
    joint: *mut c_void,
    breaking: f32,
    damping: f32,
) {
    for i in 0..count {
        let row = unsafe { &mut *rows.add(i as usize) };
        row.source = joint;
        let k = &mut row.kernel;
        if k.upper >= breaking {
            k.upper = breaking;
        }
        if k.lower <= -breaking {
            k.lower = -breaking;
        }
        let [a, b] = k.axis;
        let inertia_a = ends[0].inertia(a.torque.0);
        let inertia_b = ends[1].inertia(b.torque.0);
        k.angular[0] = ends[0].angular_component(a.torque.0).into();
        k.angular[1] = ends[1].angular_component(b.torque.0).into();
        let mut diagonal = dot(scale(a.normal.0, ends[0].inv_mass), a.normal.0);
        diagonal += dot(inertia_a, a.torque.0);
        diagonal += dot(scale(b.normal.0, ends[1].inv_mass), b.normal.0);
        diagonal += dot(inertia_b, b.torque.0);
        k.inverse = if diagonal.abs() > f32::EPSILON {
            1. / diagonal
        } else {
            0.
        };
        let speed =
            unsafe { ends[0].projection(a, true, false) + ends[1].projection(b, true, false) };
        let error = 0. - speed * damping;
        k.rhs = k.rhs * k.inverse + error * k.inverse;
        k.applied = 0.;
    }
}

#[allow(clippy::too_many_arguments)]
fn lich_impulse_feedback(
    row: &Row,
    feedback: Option<&mut [Velocity; 2]>,
    linear_a: &V,
    angular_a: &V,
    linear_b: &V,
    angular_b: &V,
    dt: f32,
    threshold: f32,
) -> i32 {
    let k = &row.kernel;
    if let Some(out) = feedback {
        let factors = [(linear_a, angular_a), (linear_b, angular_b)];
        for (i, (linear, angular)) in factors.into_iter().enumerate() {
            let force = product(scale(k.axis[i].normal.0, k.applied), *linear);
            let torque = scale(product(k.axis[i].torque.0, *angular), k.applied);
            out[i].linear.0 = add(out[i].linear.0, scale(force, 1. / dt));
            out[i].angular.0 = add(out[i].angular.0, scale(torque, 1. / dt));
        }
    }
    i32::from(k.applied.abs() >= threshold)
}

// Partial view of the manifold point. The cache must persist across time
// steps. When only one tangent is used, leave the second cache entry alone.
#[repr(C)]
struct ContactCache {
    prefix: MaybeUninit<[u8; 132]>,
    normal: f32,
    prev_rhs: MaybeUninit<f32>,
    lateral: [f32; 2],
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_impulse_cache(
    contacts: *const Row,
    friction: *const Row,
    begin: i32,
    end: i32,
    two: i32,
) {
    for i in begin..end {
        unsafe {
            let row = contacts.add(i as usize);
            let point = (*row).source.cast::<ContactCache>();
            let tangent = friction.add((*row).friction_index as usize);
            (*point).normal = (*row).kernel.applied;
            (*point).lateral[0] = (*tangent).kernel.applied;
            if two != 0 {
                (*point).lateral[1] = (*tangent.add(1)).kernel.applied;
            }
        }
    }
}

fn lich_impulse_finish_body(
    body: &mut Body,
    result: &mut [Vector; 2],
    split: i32,
    erp: f32,
    dt: f32,
) {
    body.velocity.linear.0 = add(body.velocity.linear.0, body.delta.linear.0);
    body.velocity.angular.0 = add(body.velocity.angular.0, body.delta.angular.0);
    result[0] = add(body.velocity.linear.0, body.external.linear.0).into();
    result[1] = add(body.velocity.angular.0, body.external.angular.0).into();
    let correct = split != 0 && (body.push.linear.0 != ZERO || body.push.angular.0 != ZERO);
    if correct {
        // The native solver copies the original transform into every body
        // immediately after allocation, before performing any solver pass.
        let current = unsafe { body.transform.assume_init_read() };
        let angular = scale(body.push.angular.0, erp);
        body.transform.write(dynamics::integrate(
            current,
            body.push.linear.0,
            angular,
            dt,
        ));
    }
}

// A tangent pair spans the plane normal to the contact. Preserve the two
// branches in btPlaneSpace1 to avoid division by a small projected vector.
fn plane_space([x, y, z]: V) -> [V; 2] {
    if z.abs() > std::f32::consts::FRAC_1_SQRT_2 {
        let length2 = y * y + z * z;
        let k = 1. / length2.sqrt();
        let p = [0., -z * k, y * k];
        [p, [length2 * k, -x * p[2], x * p[1]]]
    } else {
        let length2 = x * x + y * y;
        let k = 1. / length2.sqrt();
        let p = [-y * k, x * k, 0.];
        [p, [-z * p[1], z * p[0], length2 * k]]
    }
}

fn normalized(v: V) -> V {
    scale(v, 1. / dot(v, v).sqrt())
}

#[repr(C)]
struct Surface<'a> {
    basis: Option<&'a Tensor>,
    factors: Option<&'a V>,
}

fn anisotropic(surfaces: &[Surface<'_>; 2], mut v: V) -> V {
    for surface in surfaces {
        if let (Some(basis), Some(factors)) = (surface.basis, surface.factors) {
            lich_impulse_anisotropy(&mut v, basis, factors);
        }
    }
    v
}

fn local_motion(body: &Body, relative: V) -> V {
    if body.original.is_null() {
        return ZERO;
    }
    let linear = add(body.velocity.linear.0, body.external.linear.0);
    let angular = add(body.velocity.angular.0, body.external.angular.0);
    add(linear, cross(angular, relative))
}

const TWO_TANGENTS: i32 = 16;
const CACHE: i32 = 32;
const FIXED_TANGENTS: i32 = 64;
const INITIALIZED: i32 = 1;

#[allow(clippy::too_many_arguments)]
unsafe fn lich_impulse_tangents(
    a: &Body,
    b: &Body,
    relative_a: &V,
    relative_b: &V,
    normal: &V,
    surfaces: &[Surface<'_>; 2],
    mode: i32,
    flags: &mut i32,
    first: *mut Vector,
    second: *mut Vector,
) -> i32 {
    if mode & CACHE != 0 && *flags & INITIALIZED != 0 {
        return 1;
    }
    let velocity = sub(local_motion(a, *relative_a), local_motion(b, *relative_b));
    let projected = sub(velocity, scale(*normal, dot(*normal, velocity)));
    let two = mode & TWO_TANGENTS != 0;
    let fixed = mode & FIXED_TANGENTS != 0;
    if !fixed && dot(projected, projected) > f32::EPSILON {
        // Derive the second tangent from the already-scaled first tangent.
        let tangent = anisotropic(surfaces, normalized(projected));
        unsafe {
            first.write(tangent.into());
        }
        if two {
            let other = anisotropic(surfaces, normalized(cross(tangent, *normal)));
            unsafe {
                second.write(other.into());
            }
        }
    } else {
        let [x, y] = plane_space(*normal);
        unsafe {
            first.write(anisotropic(surfaces, x).into());
            second.write(if two { anisotropic(surfaces, y) } else { y }.into());
        }
        if two && fixed {
            *flags |= INITIALIZED;
        }
    }
    0
}

unsafe fn lich_impulse_rolling_axes(
    normal: &V,
    surfaces: &[Surface<'_>; 2],
    parallel: i32,
    out: *mut Vector,
) -> i32 {
    let mut axes = plane_space(*normal).map(|v| anisotropic(surfaces, normalized(v)));
    if parallel != 0 && dot(axes[1], axes[1]) > dot(axes[0], axes[0]) {
        axes.swap(0, 1);
    }
    let mut mask = 0;
    for (i, v) in axes.into_iter().enumerate() {
        unsafe {
            out.add(i).write(v.into());
        }
        let length = dot(v, v).sqrt();
        // The serial comparison uses an unsuffixed (double) literal.
        if if parallel != 0 {
            length > 0.001
        } else {
            f64::from(length) > 0.001
        } {
            mask |= 1 << i;
        }
    }
    mask
}

unsafe fn solver_for(
    first: i32,
    end: i32,
    grain: i32,
    job: *const c_void,
    work: unsafe extern "C" fn(*const c_void, i32, i32),
) {
    unsafe {
        if !api::mt::NESTED.load(crate::physics::tuning::ORDER) && super::bullet_threads::running()
        {
            work(job, first, end)
        } else {
            super::bullet_threads::ranges(first, end, grain, job, work)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const X: V = [1., 0., 0.];
    const Y: V = [0., 1., 0.];
    const Z: V = [0., 0., 1.];

    fn body(active: bool) -> Body {
        Body {
            transform: MaybeUninit::uninit(),
            delta: Velocity::default(),
            push: Velocity::default(),
            velocity: Velocity::default(),
            external: Velocity::default(),
            inv_mass: [1.; 3].into(),
            angular_factor: [1.; 3].into(),
            linear_factor: [1.; 3].into(),
            // Only the null/non-null test is used by the row kernels.
            original: if active {
                ptr::dangling_mut()
            } else {
                ptr::null_mut()
            },
        }
    }

    fn row(rhs: f32) -> Row {
        let mut kernel = Kernel {
            lower: 0.,
            upper: 1.,
            inverse: 0.5,
            rhs,
            friction: 0.25,
            ..Kernel::default()
        };
        kernel.axis[0].normal = X.into();
        kernel.axis[1].normal = negative(X).into();
        Row {
            kernel,
            source: ptr::null_mut(),
            iterations: 1,
            friction_index: 0,
            ids: [0, 1],
        }
    }

    #[test]
    fn kinematic_and_dynamic_indices_use_separate_caches() {
        let mut owners = [1_i32, 2, 3];
        let [a, b, detached] = owners.each_mut().map(|p| ptr::from_mut(p).cast::<c_void>());
        let mut bodies = [body(true), body(true), body(false)];
        bodies[0].original = a;
        bodies[1].original = b;
        let table = [-1, 1];
        let lookup = |rigid, flags, companion, world_id| unsafe {
            lich_impulse_body_slot(
                rigid,
                flags,
                companion,
                world_id,
                2,
                table.as_ptr(),
                2,
                bodies.as_ptr(),
                3,
            )
        };
        // The platform carries both flags. Its companion belongs to another
        // island and cannot be used to index this solver.
        assert_eq!(
            lookup(b, 3, 0, 1),
            BodySlot {
                index: 1,
                action: EXISTING
            }
        );
        assert_eq!(
            lookup(b, 2, 0, 8),
            BodySlot {
                index: 3,
                action: KINEMATIC
            }
        );
        assert_eq!(lookup(b, 2, 0, -1).index, 1);
        assert_eq!(lookup(detached, 2, 0, -1).action, DETACHED);
        assert_eq!(lookup(a, 0, 0, 1).index, 0);
        assert_eq!(lookup(a, 0, 1, 1).action, DYNAMIC);
        assert_eq!(lookup(a, 1, 0, 1).index, 2);
    }

    #[test]
    fn phase_residual_rounds_after_each_batch_in_index_order() {
        let batches = [16_777_216., 1., 1.];
        let sum = unsafe { lich_impulse_residual(batches.as_ptr(), 3) };
        assert_eq!(sum, batches[0]);
        assert_ne!(sum, batches[0] + (batches[1] + batches[2]));
        assert_eq!(unsafe { lich_impulse_residual(ptr::null(), 0) }, 0.);
    }

    #[test]
    fn shared_platform_avoids_even_zero_writes_but_locked_translation_can_rotate() {
        let mut platform = body(true);
        platform.inv_mass = ZERO.into();
        // A write of +0.0 would remove the sign, proving the shared velocity
        // was mutated by a worker despite having no physical response.
        platform.delta.linear.0 = [-0.; 3];
        unsafe { apply(&mut platform, X, ZERO, 3., false) };
        assert_eq!(platform.delta.linear.0[0].to_bits(), (-0_f32).to_bits());
        unsafe { apply(&mut platform, X, Y, 3., true) };
        assert_eq!(platform.push.angular.0, scale(Y, 3.));
        assert_eq!(platform.push.linear.0, ZERO);
    }

    #[test]
    fn equality_and_unilateral_rows_apply_different_limits() {
        let recoveries = AtomicI32::new(0);
        for (kind, expected) in [(GENERIC, 1.), (LOWER, 3.)] {
            let (mut a, mut b) = (body(true), body(true));
            let mut r = row(3.);
            let residual = unsafe { resolve(&mut a, &mut b, &mut r.kernel, kind, &recoveries) };
            assert_eq!(residual, 2. * expected);
            assert_eq!(r.kernel.applied, expected);
            assert_eq!(a.delta.linear.0, scale(X, expected));
            assert_eq!(b.delta.linear.0, scale(X, -expected));
            r.kernel.rhs = -9.;
            unsafe {
                resolve(&mut a, &mut b, &mut r.kernel, kind, &recoveries);
            }
            assert_eq!(r.kernel.applied, 0.);
            assert_eq!(a.delta.linear.0, ZERO);
        }
    }

    #[test]
    fn push_only_recovers_penetration_and_skips_fixed_body() {
        let recoveries = AtomicI32::new(0);
        let (mut a, mut b) = (body(true), body(false));
        let mut r = row(3.);
        r.kernel.angular[0] = Y.into();
        a.angular_factor = [0.5; 3].into();
        let empty = unsafe { resolve(&mut a, &mut b, &mut r.kernel, SPLIT, &recoveries) };
        assert_eq!(empty, 0.);
        r.kernel.penetration = 2.;
        unsafe {
            resolve(&mut a, &mut b, &mut r.kernel, SPLIT, &recoveries);
        }
        assert_eq!(recoveries.load(Ordering::Relaxed), 1);
        assert_eq!(a.push.linear.0, scale(X, 2.));
        assert_eq!(a.push.angular.0, Y);
        assert_eq!(a.delta.linear.0, ZERO);
        assert_eq!(b.push.linear.0, ZERO);
        assert_eq!(r.kernel.applied, 0.);
    }

    #[test]
    fn both_endpoints_can_reference_the_same_body() {
        let mut a = body(true);
        let pointer = ptr::from_mut(&mut a);
        let mut r = row(1.);
        let residual =
            unsafe { resolve(pointer, pointer, &mut r.kernel, LOWER, &AtomicI32::new(0)) };
        assert_eq!(residual, 2.);
        assert_eq!(a.delta.linear.0, ZERO);
    }

    #[test]
    fn contact_override_precedes_combined_stiffness_and_damping() {
        let settings = Settings {
            dt: 0.25,
            cfm: 0.125,
            erp: 0.5,
            ..Settings::default()
        };
        let mut cp = Contact {
            cfm: 8.,
            erp: 2.,
            flags: 8,
            ..Contact::default()
        };
        assert_eq!(compliance(&cp, &settings), (1., 0.5));
        cp.flags |= 2;
        assert_eq!(compliance(&cp, &settings), (32., 0.5));
        cp.flags = 4;
        assert_eq!(compliance(&cp, &settings), (0.5, 2.));
        cp.flags = 8;
        cp.cfm = 0.;
        cp.erp = 0.;
        assert_eq!(compliance(&cp, &settings), (4. / f32::EPSILON, 0.));
    }

    #[test]
    fn contact_warm_start_and_split_recovery_are_independent() {
        let mut a = body(true);
        let mut b = body(false);
        let basis = [X.into(), Y.into(), Z.into()];
        let ends = [
            Endpoint {
                body: &mut a,
                tensor: Some(&basis),
                factor: Some(&[1.; 3]),
                linear: Some(&[-2., 0., 0.]),
                angular: Some(&ZERO),
                inv_mass: 1.,
            },
            Endpoint {
                body: &mut b,
                tensor: None,
                factor: None,
                linear: None,
                angular: None,
                inv_mass: 0.,
            },
        ];
        let mut result = row(0.);
        let cp = Contact {
            distance: -0.25,
            restitution: 0.5,
            previous: 4.,
            ..Contact::default()
        };
        let settings = Settings {
            dt: 0.125,
            relaxation: 1.,
            warm: 1,
            warm_factor: 0.75,
            split: 1,
            split_threshold: -0.25,
            erp: 0.5,
            ..Settings::default()
        };
        unsafe {
            lich_impulse_contact(&mut result, &ends, &X, &ZERO, &ZERO, &cp, &settings);
        }
        assert_eq!(a.delta.linear.0, scale(X, 3.));
        assert_eq!(b.delta.linear.0, ZERO);
        assert_eq!(result.kernel.applied, 3.);
        assert_eq!(result.kernel.rhs, 1.);
        assert_eq!(result.kernel.penetration, 1.);
    }

    #[test]
    fn tangent_cache_preserves_conveyor_direction() {
        let a = body(true);
        let b = body(false);
        let surfaces = [
            Surface {
                basis: None,
                factors: None,
            },
            Surface {
                basis: None,
                factors: None,
            },
        ];
        let mut first = Vector::default();
        let mut second = Vector::default();
        let mut flags = 0;
        let mode = CACHE | TWO_TANGENTS | FIXED_TANGENTS;
        let result = unsafe {
            lich_impulse_tangents(
                &a,
                &b,
                &ZERO,
                &ZERO,
                &Z,
                &surfaces,
                mode,
                &mut flags,
                &mut first,
                &mut second,
            )
        };
        assert_eq!(result, 0);
        assert_eq!(flags, INITIALIZED);
        assert_eq!(first.0, negative(Y));
        assert_eq!(second.0, X);
        first = Y.into();
        let result = unsafe {
            lich_impulse_tangents(
                &a,
                &b,
                &ZERO,
                &ZERO,
                &Z,
                &surfaces,
                mode,
                &mut flags,
                &mut first,
                &mut second,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(first.0, Y);
    }

    #[test]
    fn serial_and_mt_rolling_thresholds_preserve_literal_precision() {
        let basis = [X.into(), Y.into(), Z.into()];
        let surfaces = [
            Surface {
                basis: Some(&basis),
                factors: Some(&[2., 0.001, 1.]),
            },
            Surface {
                basis: None,
                factors: None,
            },
        ];
        let mut out = [Vector::default(); 2];
        let mask = unsafe { lich_impulse_rolling_axes(&Z, &surfaces, 0, out.as_mut_ptr()) };
        assert_eq!(mask, 3);
        assert_eq!(out[0].0, scale(Y, -0.001));
        let mask = unsafe { lich_impulse_rolling_axes(&Z, &surfaces, 1, out.as_mut_ptr()) };
        assert_eq!(mask, 1);
        assert_eq!(out[0].0, scale(X, 2.));
    }

    #[test]
    fn residual_reduction_is_max_for_serial_and_sum_for_parallel_batches() {
        let counter = AtomicI32::new(0);
        for (parallel, expected) in [(0, 36.), (1, 52.)] {
            let mut bodies = [body(false), body(false)];
            let mut rows = [row(2.), row(3.)];
            let pools = Pools {
                bodies: bodies.as_mut_ptr(),
                contacts: rows.as_mut_ptr(),
                joints: ptr::null_mut(),
                friction: ptr::null_mut(),
                rolling: ptr::null_mut(),
                rolling_count: 0,
                generic: None,
                lower: None,
                recoveries: &counter,
            };
            let total = unsafe {
                lich_impulse_batch(
                    &pools,
                    CONTACTS,
                    ptr::null(),
                    2,
                    0,
                    0,
                    ptr::null(),
                    ptr::null(),
                    parallel,
                    0.,
                )
            };
            assert_eq!(total, expected);
        }
    }

    #[test]
    fn rolling_friction_saturates_at_the_material_coefficient() {
        let counter = AtomicI32::new(0);
        let mut bodies = [body(true), body(false)];
        let mut contact = row(0.);
        contact.kernel.applied = 4.;
        let mut torque = row(2.);
        let pools = Pools {
            bodies: bodies.as_mut_ptr(),
            contacts: &mut contact,
            joints: ptr::null_mut(),
            friction: ptr::null_mut(),
            rolling: &mut torque,
            rolling_count: 1,
            generic: None,
            lower: None,
            recoveries: &counter,
        };
        unsafe {
            lich_impulse_batch(
                &pools,
                ROLLING,
                ptr::null(),
                1,
                0,
                0,
                ptr::null(),
                ptr::null(),
                0,
                0.,
            );
        }
        assert_eq!(torque.kernel.applied, 0.25);
        assert_eq!(torque.kernel.lower, -0.25);
        assert_eq!(torque.kernel.upper, 0.25);
    }

    #[test]
    fn random_order_uses_bullet_seed_and_fold_boundaries() {
        let mut seed = 0;
        let values =
            [1, 2, 4, 7, 16, 17, 256, 257, 65536, 65537].map(|n| lich_impulse_random(&mut seed, n));
        assert_eq!(values, [0, 0, 2, 3, 11, 16, 232, 172, 16154, 6698]);
        assert_eq!(seed, 2498801434);
    }

    #[test]
    fn early_exit_respects_threshold_and_joint_override() {
        unsafe extern "C" fn sample(_: *mut c_void, step: i32) -> f32 {
            4. - step as f32
        }
        let pass = |threshold| unsafe {
            lich_impulse_iterations(ptr::null_mut(), sample, 2, 6, threshold)
        };
        assert_eq!(pass(1.), 4);
        assert_eq!(pass(-2.), 6);
        assert_eq!(pass(4.), 1);
    }
}
