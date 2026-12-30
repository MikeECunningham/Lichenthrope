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
#[repr(C)]
pub(super) struct Size {
    pub(super) rows: i32,
    pub(super) free: MaybeUninit<i32>,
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

pub(super) unsafe fn joint_rows(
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

pub(super) unsafe fn write_joints(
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

pub(super) unsafe fn write_bodies(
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
