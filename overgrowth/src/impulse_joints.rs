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
//! Altered joint measurement, ordered body assignment and solver writeback
//! from Bullet 2.89's sequential and multithreaded constraint solvers.

use super::*;

type Object = *mut c_void;
type Job = unsafe extern "C" fn(*const c_void, i32, i32);
type Schedule = extern "C" fn(i32, i32, i32, *const c_void, Job);

#[repr(C)]
pub(super) struct Size {
    pub(super) rows: i32,
    pub(super) free: MaybeUninit<i32>,
}

#[repr(C)]
pub(super) struct Access {
    pub(super) enabled: extern "C" fn(Object) -> bool,
    pub(super) build: extern "C" fn(Object),
    pub(super) feedback: extern "C" fn(Object) -> *mut [Velocity; 2],
    pub(super) measure: extern "C" fn(Object, *mut Size),
}

#[repr(C)]
pub(super) struct Joints<'a> {
    pub(super) objects: *const Object,
    pub(super) sizes: *mut Size,
    pub(super) api: &'a Access,
}

impl Joints<'_> {
    unsafe fn measure(&self, begin: i32, end: i32, parallel: bool) {
        // Serial Bullet builds *all* Jacobians before enumerating rows.
        // The parallel path prepares only enabled constraints, individually.
        if !parallel {
            for i in begin..end {
                (self.api.build)(unsafe { *self.objects.add(i as usize) });
            }
        }
        for i in begin..end {
            let object = unsafe { *self.objects.add(i as usize) };
            let size = unsafe { self.sizes.add(i as usize) };
            let enabled = (self.api.enabled)(object);
            if !parallel || enabled {
                if parallel {
                    (self.api.build)(object);
                }
                let feedback = (self.api.feedback)(object);
                if !feedback.is_null() {
                    unsafe { feedback.write([Velocity::default(); 2]) };
                }
            }
            if enabled {
                (self.api.measure)(object, size);
            } else {
                unsafe { size.write_bytes(0, 1) };
            }
        }
    }
}

unsafe extern "C" fn measure_range(ctx: *const c_void, first: i32, end: i32) {
    let joints = unsafe { &*ctx.cast::<Joints>() };
    unsafe { joints.measure(first, end, true) };
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Plan {
    first: i32,
    a: i32,
    b: i32,
}

#[repr(C)]
pub(super) struct Convert {
    pub(super) ctx: Object,
    pub(super) reserve: extern "C" fn(Object, i32),
    pub(super) body: extern "C" fn(Object, Object, bool) -> i32,
    pub(super) emit: extern "C" fn(Object, i32, i32, i32, i32),
}

struct Emit<'a> {
    convert: &'a Convert,
    plan: &'a [Plan],
}

unsafe extern "C" fn emit_range(ctx: *const c_void, first: i32, end: i32) {
    let task = unsafe { &*ctx.cast::<Emit>() };
    for i in first..end {
        let plan = task.plan[i as usize];
        if plan.first >= 0 {
            (task.convert.emit)(task.convert.ctx, i, plan.first, plan.a, plan.b);
        }
    }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_solver_joints(
    joints: &Joints<'_>,
    count: i32,
    convert: &Convert,
    schedule: Option<Schedule>,
) {
    if let Some(run) = schedule {
        run(0, count, 40, ptr::from_ref(joints).cast(), measure_range);
    } else {
        unsafe { joints.measure(0, count, false) };
    }
    let rows = |i: i32| unsafe { (*joints.sizes.add(i as usize)).rows };
    let get = |i: i32, first: i32| {
        let joint = unsafe { *joints.objects.add(i as usize) };
        Plan {
            first,
            a: (convert.body)(convert.ctx, joint, false),
            b: (convert.body)(convert.ctx, joint, true),
        }
    };
    // Body IDs are assigned by first use. Allocation must occur before
    // launching conversion jobs and must never depend on their dispatch order.
    let mut total = 0;
    if let Some(run) = schedule {
        let mut plan = Vec::with_capacity(count as usize);
        for i in 0..count {
            let n = rows(i);
            plan.push(if n > 0 {
                get(i, total)
            } else {
                Plan {
                    first: -1,
                    a: 0,
                    b: 0,
                }
            });
            total += n;
        }
        (convert.reserve)(convert.ctx, total);
        let task = Emit {
            convert,
            plan: &plan,
        };
        run(0, count, 20, (&raw const task).cast(), emit_range);
    } else {
        for i in 0..count {
            total += rows(i);
        }
        (convert.reserve)(convert.ctx, total);
        let mut first = 0;
        for i in 0..count {
            let n = rows(i);
            if n > 0 {
                let p = get(i, first);
                (convert.emit)(convert.ctx, i, first, p.a, p.b);
            }
            first += n;
        }
    }
}

#[repr(C)]
pub(super) struct RowInfo {
    fps: f32,
    erp: f32,
    linear_a: *mut f32,
    angular_a: *mut f32,
    linear_b: *mut f32,
    angular_b: *mut f32,
    skip: i32,
    rhs: *mut f32,
    cfm: *mut f32,
    lower: *mut f32,
    upper: *mut f32,
    iterations: i32,
    damping: f32,
}

const _: () = {
    assert!(size_of::<Size>() == 8);
    assert!(size_of::<RowInfo>() == 88);
};

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_solver_joint_rows(
    rows: *mut Row,
    n: i32,
    a: i32,
    b: i32,
    requested: i32,
    standard: i32,
    maximum: &AtomicI32,
    dt: f32,
    erp: f32,
    cfm: f32,
    damping: f32,
    joint: Object,
    fill: extern "C" fn(Object, &mut RowInfo),
    ends: &[Endpoint<'_>; 2],
    breaking: extern "C" fn(Object) -> f32,
) {
    if n <= 0 {
        return;
    }
    unsafe {
        lich_impulse_begin_joint(rows, n, a, b, requested, standard, maximum);
        // Native joint implementations write directly into strided fields.
        // Only row zero receives the global CFM before virtual getInfo2.
        let k = &raw mut (*rows).kernel;
        (*k).cfm = cfm;
        let mut info = RowInfo {
            fps: 1. / dt,
            erp,
            linear_a: (&raw mut (*k).axis[0].normal).cast(),
            angular_a: (&raw mut (*k).axis[0].torque).cast(),
            linear_b: (&raw mut (*k).axis[1].normal).cast(),
            angular_b: (&raw mut (*k).axis[1].torque).cast(),
            skip: (size_of::<Row>() / size_of::<f32>()) as i32,
            rhs: &raw mut (*k).rhs,
            cfm: &raw mut (*k).cfm,
            lower: &raw mut (*k).lower,
            upper: &raw mut (*k).upper,
            iterations: standard,
            damping,
        };
        fill(joint, &mut info);
        lich_impulse_joint(rows, n, ends, joint, breaking(joint), info.damping);
    }
}

#[repr(C)]
pub(super) struct Feedback {
    pub(super) storage: *mut [Velocity; 2],
    pub(super) factors: [*const V; 4],
    pub(super) threshold: f32,
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_solver_write_joints(
    rows: *const Row,
    begin: i32,
    end: i32,
    dt: f32,
    read: extern "C" fn(Object) -> Feedback,
    set: extern "C" fn(Object, f32, bool),
) {
    // Adjacent rows can share a feedback buffer and the final applied
    // impulse is the last row. Never split a joint across workers.
    for i in begin..end {
        unsafe {
            let row = &*rows.add(i as usize);
            let feedback = read(row.source);
            let [la, aa, lb, ab] = feedback.factors;
            let broken = lich_impulse_feedback(
                row,
                feedback.storage.as_mut(),
                &*la,
                &*aa,
                &*lb,
                &*ab,
                dt,
                feedback.threshold,
            );
            set(row.source, row.kernel.applied, broken != 0);
        }
    }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_solver_write_bodies(
    bodies: *mut Body,
    begin: i32,
    end: i32,
    split: i32,
    erp: f32,
    dt: f32,
    flags: extern "C" fn(Object) -> i32,
    set: extern "C" fn(Object, &[Vector; 2], *const dynamics::Transform),
) {
    for i in begin..end {
        let slot = unsafe { bodies.add(i as usize) };
        let object = unsafe { (*slot).original };
        // Static and moving platforms are shared across islands. Writing
        // even numerically identical data changes their revision counters.
        if object.is_null() || flags(object) & 3 != 0 {
            continue;
        }
        let mut velocity = [Vector::default(); 2];
        let body = unsafe { &mut *slot };
        lich_impulse_finish_body(body, &mut velocity, split, erp, dt);
        let transform = if split != 0 {
            body.transform.as_ptr()
        } else {
            ptr::null()
        };
        set(object, &velocity, transform);
    }
}
