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
//! Altered Bullet 2.89 btSequentialImpulseConstraintSolverMt. Allocate row
//! ranges in dispatcher order, then let workers initialize disjoint ranges.
//! Contacts and joints use the same solver kernels as the serial backend.

use super::{
    Batch, CONTACTS, FRICTION, INTERLEAVED, JOINTS, PUSH, Pools, ROLLING, Row, batches::Range,
    lich_impulse_batch, lich_impulse_residual,
};
use std::{ffi::c_void, mem::MaybeUninit, ptr};

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct Manifold {
    count: i32,
    ids: [i32; 2],
    contact: i32,
    rolling: i32,
    has_rolling: [bool; 4],
    points: [*mut c_void; 4],
}

#[repr(C, align(8))]
pub(super) struct Point {
    coordinates: MaybeUninit<[u8; 80]>,
    distance: f32,
    friction: MaybeUninit<f32>,
    rolling: f32,
    other: MaybeUninit<[u8; 116]>,
}

const _: () = {
    assert!(size_of::<Manifold>() == 56);
    assert!(size_of::<Point>() == 208);
};

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_mt_collect(
    out: &mut MaybeUninit<Manifold>,
    a: i32,
    b: i32,
    points: *mut Point,
    count: i32,
    threshold: f32,
) {
    let mut group = Manifold {
        ids: [a, b],
        ..Default::default()
    };
    for i in 0..count.clamp(0, 4) as usize {
        // Read only the active Bullet manifold slots and only the fields
        // needed by this pass. Keep the original addresses for warm starting.
        unsafe {
            let point = points.add(i);
            if (*point).distance <= threshold {
                let slot = group.count as usize;
                group.points[slot] = point.cast();
                group.has_rolling[slot] = (*point).rolling > 0.;
                group.count += 1;
            }
        }
    }
    out.write(group);
}

#[repr(C)]
#[derive(Default, Debug, PartialEq)]
pub(super) struct RowCounts {
    pub(super) contacts: i32,
    pub(super) rolling: i32,
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_mt_offsets(groups: *mut Manifold, count: i32) -> RowCounts {
    let mut total = RowCounts::default();
    for i in 0..count as usize {
        let group = unsafe { &mut *groups.add(i) };
        group.contact = total.contacts;
        group.rolling = total.rolling;
        total.contacts += group.count;
        for &rolling in &group.has_rolling[..group.count as usize] {
            if rolling {
                total.rolling += 3;
            }
        }
    }
    total
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_mt_allocate(
    groups: *const Manifold,
    count: i32,
    directions: i32,
    contacts: *mut Row,
    friction: *mut Row,
    rolling: *mut Row,
    table: *mut i32,
) {
    // No allocations (or references to the not-yet-initialized kernels)
    // during this pass. Across tasks the offset ranges cannot overlap.
    unsafe {
        for i in 0..count as usize {
            let group = &*groups.add(i);
            let mut torque = group.rolling;
            for j in 0..group.count as usize {
                let id = group.contact + j as i32;
                let row = contacts.add(id as usize);
                (*row).ids = group.ids;
                (*row).source = group.points[j];
                let tangent = id * directions;
                (*row).friction_index = tangent;
                for axis in 0..directions {
                    (*friction.add((tangent + axis) as usize)).friction_index = id;
                }
                let start = if group.has_rolling[j] {
                    let first = torque;
                    for _ in 0..3 {
                        (*rolling.add(torque as usize)).friction_index = id;
                        torque += 1;
                    }
                    first
                } else {
                    -1
                };
                table.add(id as usize).write(start);
            }
        }
    }
}

type For =
    extern "C" fn(i32, i32, i32, *const c_void, unsafe extern "C" fn(*const c_void, i32, i32));
#[repr(C)]
pub(super) struct Schedule {
    pub(super) indices: *const i32,
    pub(super) batches: *const Range,
    pub(super) order: *const i32,
    pub(super) phases: *const Range,
    pub(super) grain: *const u8,
    pub(super) count: i32,
    pub(super) contacts: i32,
    pub(super) torques: *const i32,
    pub(super) directions: i32,
    pub(super) parallel: For,
}

struct Task<'a> {
    schedule: &'a Schedule,
    pools: &'a Pools,
    base: i32,
    op: i32,
    iteration: i32,
    results: *mut f32,
}

unsafe extern "C" fn run(raw: *const c_void, first: i32, end: i32) {
    // Each task owns a separate result slot per batch and every mutable
    // body participates in at most one batch of this phase.
    unsafe {
        let job = &*raw.cast::<Task>();
        let schedule = job.schedule;
        for i in first..end {
            let range = *schedule.batches.add(i as usize);
            let value = lich_impulse_batch(
                job.pools,
                job.op,
                schedule.indices.add(range.begin as usize),
                range.size(),
                job.iteration,
                schedule.directions,
                ptr::null(),
                schedule.torques,
                1,
                0.,
            );
            job.results.add((i - job.base) as usize).write(value);
        }
    }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_mt_phases(
    schedule: &Schedule,
    pools: &Pools,
    op: i32,
    iteration: i32,
) -> f32 {
    // A sparse rolling pool is solved linearly, even in shuffled mode.
    if op == ROLLING && pools.rolling_count < schedule.contacts {
        let mut batch = Batch {
            pools,
            parallel: true,
            residual: 0.,
        };
        unsafe {
            for i in 0..pools.rolling_count as usize {
                let row = pools.rolling.add(i);
                let index = (*row).friction_index;
                if index >= 0 {
                    let impulse = (*pools.contacts.add(index as usize)).kernel.applied;
                    batch.friction(row, impulse, true);
                }
            }
        }
        return batch.residual;
    }
    let mut total = 0.;
    let mut results = [0.; 128];
    for i in 0..schedule.count as usize {
        let phase = unsafe { *schedule.order.add(i) } as usize;
        let range = unsafe { *schedule.phases.add(phase) };
        let grain = match op {
            CONTACTS | FRICTION | PUSH => i32::from(unsafe { *schedule.grain.add(phase) }),
            JOINTS | INTERLEAVED | ROLLING => 1,
            _ => unreachable!(),
        };
        let count = range.size();
        // A 2x2x2 spatial color has at most 128 chunks. A client-supplied
        // batch table can exceed this, so allow a wider temporary buffer.
        let mut extended;
        let slots = if count as usize > results.len() {
            extended = vec![0.; count as usize];
            extended.as_mut_ptr()
        } else {
            results.as_mut_ptr()
        };
        let task = Task {
            schedule,
            pools,
            base: range.begin,
            op,
            iteration,
            results: slots,
        };
        (schedule.parallel)(range.begin, range.end, grain, (&raw const task).cast(), run);
        total += unsafe { lich_impulse_residual(slots, count) };
    }
    // In 2.89 these paths accumulate into a shadowed phase-local variable.
    // The outer iteration sees zero even though the rows were solved.
    if matches!(op, ROLLING | PUSH) {
        0.
    } else {
        total
    }
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_mt_split(
    context: *mut c_void,
    passes: i32,
    threshold: f32,
    step: extern "C" fn(*mut c_void) -> f32,
) {
    for _ in 0..passes {
        if step(context) <= threshold {
            break;
        }
    }
}

// Warm starting changes per-body velocities even before the first solver
// iteration. Reuse the coloring order, with a barrier after each phase.
struct Warm<'a> {
    schedule: &'a Schedule,
    ctx: *mut c_void,
    init: extern "C" fn(*mut c_void, i32),
}

unsafe extern "C" fn warm_range(raw: *const c_void, first: i32, end: i32) {
    let job = unsafe { &*raw.cast::<Warm>() };
    for i in first..end {
        let range = unsafe { *job.schedule.batches.add(i as usize) };
        for j in range.begin..range.end {
            let index = unsafe { *job.schedule.indices.add(j as usize) };
            (job.init)(job.ctx, index);
        }
    }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_mt_contact_setup(
    schedule: &Schedule,
    batched: bool,
    ctx: *mut c_void,
    init: extern "C" fn(*mut c_void, i32),
) {
    if !batched {
        for i in 0..schedule.contacts {
            init(ctx, i);
        }
        return;
    }
    let job = Warm {
        schedule,
        ctx,
        init,
    };
    for i in 0..schedule.count as usize {
        let phase = unsafe { *schedule.order.add(i) } as usize;
        let range = unsafe { *schedule.phases.add(phase) };
        (schedule.parallel)(
            range.begin,
            range.end,
            1,
            (&raw const job).cast(),
            warm_range,
        );
    }
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_mt_iteration(
    ctx: *mut c_void,
    run: extern "C" fn(*mut c_void, i32) -> f32,
    iteration: i32,
    steps: i32,
    mode: i32,
    obsolete: bool,
) -> f32 {
    const SHUFFLE: i32 = -1;
    const LEGACY: i32 = -2;
    if mode & 1 != 0 {
        run(ctx, SHUFFLE);
    }
    let mut residual = 0.;
    residual += run(ctx, JOINTS);
    // Joint overrides may extend the solve beyond the contact iteration cap.
    if iteration < steps {
        if obsolete {
            run(ctx, LEGACY);
        }
        if mode & 512 != 0 {
            residual += run(ctx, INTERLEAVED);
        } else {
            for op in [CONTACTS, FRICTION, ROLLING] {
                residual += run(ctx, op);
            }
        }
    }
    residual
}

type CommitRange = extern "C" fn(*mut c_void, i32, i32, i32);

struct Commit {
    ctx: *mut c_void,
    emit: CommitRange,
    group: i32,
}

unsafe extern "C" fn commit_range(raw: *const c_void, first: i32, end: i32) {
    let task = unsafe { &*raw.cast::<Commit>() };
    (task.emit)(task.ctx, task.group, first, end);
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_solver_commit(
    ctx: *mut c_void,
    emit: CommitRange,
    parallel: Option<For>,
    contacts: i32,
    joints: i32,
    bodies: i32,
    warm: bool,
) {
    let write = |group, count, grain| {
        if let Some(run) = parallel {
            let task = Commit { ctx, emit, group };
            run(0, count, grain, (&raw const task).cast(), commit_range);
        } else {
            emit(ctx, group, 0, count);
        }
    };
    if warm {
        write(CONTACTS, contacts, 500);
    }
    // A multi-row joint has a single feedback buffer, including when a
    // row lands exactly on a task boundary. Accumulate in input order.
    emit(ctx, JOINTS, 0, joints);
    write(2, bodies, 100);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtered_manifolds_assign_disjoint_contact_friction_and_torque_rows() {
        let point = |distance, rolling| Point {
            coordinates: MaybeUninit::uninit(),
            distance,
            friction: MaybeUninit::uninit(),
            rolling,
            other: MaybeUninit::uninit(),
        };
        let mut points = [
            point(0.1, 0.5),
            point(0.2, 0.5),
            point(-1., 0.),
            point(f32::NAN, 1.),
        ];
        let mut cache = MaybeUninit::uninit();
        unsafe {
            lich_mt_collect(&mut cache, 4, 5, points.as_mut_ptr(), 4, 0.1);
            let mut groups = [
                cache.assume_init(),
                Manifold::default(),
                cache.assume_init(),
            ];
            assert_eq!(groups[0].count, 2);
            let total = lich_mt_offsets(groups.as_mut_ptr(), 3);
            assert_eq!(
                total,
                RowCounts {
                    contacts: 4,
                    rolling: 6
                }
            );
            let mut contacts = [const { MaybeUninit::<Row>::uninit() }; 4];
            let mut friction = [const { MaybeUninit::<Row>::uninit() }; 8];
            let mut rolling = [const { MaybeUninit::<Row>::uninit() }; 6];
            let mut table = [-2; 4];
            for group in groups.iter().rev() {
                lich_mt_allocate(
                    group,
                    1,
                    2,
                    contacts.as_mut_ptr().cast(),
                    friction.as_mut_ptr().cast(),
                    rolling.as_mut_ptr().cast(),
                    table.as_mut_ptr(),
                );
            }
            assert_eq!(table, [0, -1, 3, -1]);
            for (index, row) in contacts.iter().enumerate() {
                assert_eq!((*row.as_ptr()).ids, [4, 5]);
                assert_eq!(
                    (*row.as_ptr()).source,
                    points.as_mut_ptr().add((index % 2) * 2).cast()
                );
                assert_eq!((*row.as_ptr()).friction_index, index as i32 * 2);
            }
            for (index, row) in friction.iter().enumerate() {
                assert_eq!((*row.as_ptr()).friction_index, index as i32 / 2);
            }
            for (index, row) in rolling.iter().enumerate() {
                assert_eq!((*row.as_ptr()).friction_index, index as i32 / 3 * 2);
            }
        }
    }
}
