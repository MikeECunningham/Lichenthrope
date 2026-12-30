// Altered Rust port of btThreads.cpp (Bullet 2.89).
// Copyright Erwin Coumans and contributors, see ../BULLET-LICENSE.txt.
//! C++ comparison adapter only. The client uses bullet_jobs.rs directly.
pub(super) use super::bullet_shared::{index, lock, try_lock, unlock};
use super::{
    bullet_array::method,
    bullet_shared::{Floating, NEXT, Work},
    bullet_world::lich_bt_parallel_sum,
};
use std::{
    ffi::c_char,
    ptr,
    sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, AtomicU32, Ordering::*},
};
type Body = *const std::ffi::c_void;
type Run = unsafe extern "C" fn(Body, i32, i32);
type This = *mut Scheduler;
type Sum = unsafe extern "C" fn(Body, i32, i32) -> f32;
#[repr(C)]
pub(crate) struct Scheduler {
    prefix: lichenthrope_storage::Metadata<2>,
    saved: AtomicU32,
    active: AtomicBool,
}
impl Scheduler {
    const fn new(table: *const (), name: *const c_char) -> Self {
        Self {
            prefix: lichenthrope_storage::Metadata([table, name.cast()]),
            saved: AtomicU32::new(0),
            active: AtomicBool::new(false),
        }
    }
}
// The native scheduler can also be embedded as the first base subobject
// in an SDK implementation. Its name and vptr never change after construction.
const _: () = {
    assert!(size_of::<Scheduler>() == 24);
    assert!(std::mem::offset_of!(Scheduler, saved) == 16);
    assert!(std::mem::offset_of!(Scheduler, active) == 20);
};

static CURRENT: AtomicPtr<Scheduler> = AtomicPtr::new(ptr::null_mut());
static BUSY: AtomicI32 = AtomicI32::new(0);
#[unsafe(export_name = "_Z14btIsMainThreadv")]
extern "C" fn main_thread() -> bool {
    index() == 0
}
#[unsafe(export_name = "_Z25btResetThreadIndexCounterv")]
extern "C" fn reset_index() {
    NEXT.store(0, Relaxed)
}
#[unsafe(export_name = "_Z19btThreadsAreRunningv")]
pub(super) extern "C" fn running() -> bool {
    BUSY.load(Acquire) != 0
}
#[unsafe(export_name = "_Z23btPushThreadsAreRunningv")]
extern "C" fn enter() {
    BUSY.fetch_add(1, AcqRel);
}
#[unsafe(export_name = "_Z22btPopThreadsAreRunningv")]
extern "C" fn leave() {
    BUSY.fetch_sub(1, AcqRel);
}
mod abstract_class {
    use super::*;
    const EMPTY: *const () = ptr::null();
    bt_table!("16btITaskScheduler";EMPTY,EMPTY,
        lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,
        lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,hint,activate,deactivate);
}
#[unsafe(export_name = "_ZN16btITaskSchedulerC1EPKc")]
unsafe extern "C" fn construct(out: This, name: *const c_char) {
    unsafe { out.write(Scheduler::new(abstract_class::VIRTUALS, name)) }
}
#[unsafe(export_name = "_ZN16btITaskSchedulerC2EPKc")]
unsafe extern "C" fn construct_base(out: This, name: *const c_char) {
    unsafe { construct(out, name) }
}
#[unsafe(export_name = "_ZN16btITaskScheduler8activateEv")]
pub(crate) extern "C" fn activate(s: &Scheduler) {
    // Only the main thread switches schedulers, with no tasks in flight.
    if !s.active.load(Relaxed) {
        NEXT.store(s.saved.load(Relaxed), Relaxed);
        s.active.store(true, Relaxed)
    }
}
#[unsafe(export_name = "_ZN16btITaskScheduler10deactivateEv")]
pub(crate) extern "C" fn deactivate(s: &Scheduler) {
    if s.active.load(Relaxed) {
        s.saved.store(NEXT.load(Relaxed), Relaxed);
        s.active.store(false, Relaxed)
    }
}
pub(crate) extern "C" fn hint(_s: This) {}
#[unsafe(export_name = "_Z18btGetTaskSchedulerv")]
pub(crate) extern "C" fn current() -> This {
    CURRENT.load(Acquire)
}
#[unsafe(export_name = "_Z18btSetTaskSchedulerP16btITaskScheduler")]
pub(crate) unsafe extern "C" fn set(scheduler: This) {
    if !main_thread() {
        return;
    }
    let old = current();
    unsafe {
        if !old.is_null() {
            method::<extern "C" fn(This)>(old.cast(), 9)(old)
        }
        CURRENT.store(scheduler, Release);
        if !scheduler.is_null() {
            method::<extern "C" fn(This)>(scheduler.cast(), 8)(scheduler)
        }
    }
}

mod serial {
    use super::*;
    bt_table!("25btTaskSchedulerSequential", super::abstract_class::INFO;drop_in_place,destroy,one,one,workers,run,sum,hint,activate,deactivate);
    extern "C" fn drop_in_place(_s: This) {}
    unsafe extern "C" fn destroy(s: This) {
        unsafe { bt_abi::delete(s.cast(), size_of::<Scheduler>()) }
    }
    extern "C" fn one(_s: This) -> i32 {
        1
    }
    extern "C" fn workers(_s: This, _value: i32) {}
    unsafe extern "C" fn run(_s: This, start: i32, end: i32, _grain: i32, body: Body) {
        unsafe { method::<Run>(body, 2)(body, start, end) }
    }
    unsafe extern "C" fn sum(_s: This, start: i32, end: i32, _grain: i32, body: Body) -> f32 {
        unsafe { method::<Sum>(body, 2)(body, start, end) }
    }
}
#[unsafe(export_name = "_Z28btGetSequentialTaskSchedulerv")]
extern "C" fn sequential() -> This {
    static SERIAL: Scheduler = Scheduler::new(serial::VIRTUALS, c"Sequential".as_ptr());
    (&raw const SERIAL).cast_mut()
}
// These backends are not part of this build of Bullet.
#[unsafe(export_name = "_Z21btGetPPLTaskSchedulerv")]
extern "C" fn ppl() -> This {
    ptr::null_mut()
}
#[unsafe(export_name = "_Z21btGetTBBTaskSchedulerv")]
extern "C" fn tbb() -> This {
    ptr::null_mut()
}
#[unsafe(export_name = "_Z24btGetOpenMPTaskSchedulerv")]
extern "C" fn omp() -> This {
    ptr::null_mut()
}

#[repr(C)]
struct Dispatch {
    table: *const (),
    body: Body,
    loop_fn: Run,
}
mod worker {
    use super::*;
    bt_table!("18LichPhysicsForBody", super::super::bullet_callbacks::parallel_body::INFO;destroy,destroy,execute);
    extern "C" fn destroy(_worker: Body) {}
    unsafe extern "C" fn execute(w: &Dispatch, a: i32, b: i32) {
        let _env = Floating::canonical();
        unsafe { (w.loop_fn)(w.body, a, b) }
    }
}
unsafe fn dispatch(start: i32, end: i32, grain: i32, body: Body, loop_fn: Run) {
    let work = Dispatch {
        table: worker::VIRTUALS,
        body,
        loop_fn,
    };
    let scheduler = current();
    if scheduler.is_null() {
        unsafe { loop_fn(body, start, end) };
    } else {
        type For = extern "C" fn(This, i32, i32, i32, &Dispatch);
        unsafe { method::<For>(scheduler.cast(), 5)(scheduler, start, end, grain, &work) }
    }
}
#[unsafe(export_name = "_Z13btParallelForiiiRK18btIParallelForBody")]
pub(crate) unsafe extern "C" fn parallel(start: i32, end: i32, grain: i32, body: Body) {
    let _env = Floating::canonical();
    unsafe { dispatch(start, end, grain, body, method::<Run>(body, 2)) }
}
struct Reduction {
    body: Body,
    run: Sum,
    first: i32,
    last: i32,
    width: i32,
    values: *mut f32,
}
unsafe extern "C" fn reduce(ctx: Body, begin: i32, end: i32) {
    let r = unsafe { &*ctx.cast::<Reduction>() };
    for i in begin..end {
        let from = r.first + i * r.width;
        // Work can finish out of order. Each range owns one output slot.
        unsafe {
            r.values.add(i as usize).write((r.run)(
                r.body,
                from,
                from.saturating_add(r.width).min(r.last),
            ))
        }
    }
}
extern "C" fn evaluate(
    body: Body,
    first: i32,
    last: i32,
    width: i32,
    count: i32,
    values: *mut f32,
) {
    let state = Reduction {
        body,
        run: unsafe { method(body, 2) },
        first,
        last,
        width,
        values,
    };
    unsafe { dispatch(0, count, 1, (&raw const state).cast(), reduce) }
}
#[unsafe(export_name = "_Z13btParallelSumiiiRK18btIParallelSumBody")]
pub(crate) extern "C" fn sum(start: i32, end: i32, grain: i32, body: Body) -> f32 {
    let _env = Floating::canonical();
    lich_bt_parallel_sum(body, start, end, grain, evaluate)
}

pub(super) fn thread_count() -> i32 {
    let s = current();
    if s.is_null() {
        1
    } else {
        unsafe { method::<extern "C" fn(This) -> i32>(s.cast(), 3)(s) }
    }
}
/// The native comparison scheduler borrows this callback only until join.
/// Its intervals have the same disjointness contract as the game dispatcher.
pub(super) unsafe fn ranges<F: Fn(i32, i32)>(start: i32, end: i32, grain: i32, run: F) {
    unsafe extern "C" fn invoke<F: Fn(i32, i32)>(raw: Body, a: i32, b: i32) {
        unsafe { (&*raw.cast::<F>())(a, b) }
    }
    let _env = Floating::canonical();
    unsafe { dispatch(start, end, grain, ptr::from_ref(&run).cast(), invoke::<F>) }
}

#[path = "bullet_default.rs"]
mod default_pool;
