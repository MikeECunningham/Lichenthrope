// Altered Rust port of btThreads.cpp (Bullet 2.89).
// Copyright Erwin Coumans and contributors, see ../BULLET-LICENSE.txt.
//! A scheduler is switched only by the main simulation thread, outside a
//! parallel region. A borrowed external scheduler is also supported by the
//! standalone physics harness. No task may outlive its submission.
use super::{bullet_array::method, bullet_world::lich_bt_parallel_sum};
use std::{
    ffi::{c_char, c_void},
    mem::MaybeUninit,
    ptr,
    sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, AtomicU32, Ordering::*},
};
type Body = *const c_void;
type This = *mut Scheduler;
type Run = unsafe extern "C" fn(Body, i32, i32);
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

/// Borrowed only for the duration of a joined parallel-for. The constructor
/// and invocations are confined to the two scheduler adapters in this module.
struct Work {
    body: Body,
    invoke: Run,
}
// SAFETY: Bullet requires a live parallel body that tolerates concurrent
// calls on disjoint intervals. Neither scheduler can detach a submission
// or send the pointer to an unscoped queue.
unsafe impl Sync for Work {}
impl Work {
    /// The body must implement btIParallelForBody through the end of the join.
    unsafe fn borrow(body: Body) -> Self {
        Self {
            body,
            invoke: unsafe { method(body, 2) },
        }
    }
    /// Each subrange must belong to this submission and be executed once.
    unsafe fn process(&self, begin: i32, end: i32) {
        unsafe { (self.invoke)(self.body, begin, end) }
    }
}
static CURRENT: AtomicPtr<Scheduler> = AtomicPtr::new(ptr::null_mut());
static NEXT: AtomicU32 = AtomicU32::new(u32::MAX);
static BUSY: AtomicI32 = AtomicI32::new(0);
thread_local! {
    static INDEX:u32={
        let prior=NEXT.try_update(Relaxed,Relaxed,|x|Some(next(x))).unwrap();
        next(prior)
    };
}
const fn next(old: u32) -> u32 {
    let id = old.wrapping_add(1);
    if id >= 64 { 1 } else { id }
}
#[unsafe(export_name = "_Z23btGetCurrentThreadIndexv")]
pub(crate) extern "C" fn index() -> u32 {
    INDEX.with(|v| *v)
}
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
#[unsafe(export_name = "_ZN11btSpinMutex7tryLockEv")]
pub(super) extern "C" fn try_lock(word: &AtomicI32) -> bool {
    word.compare_exchange(0, 1, Acquire, Relaxed).is_ok()
}
#[unsafe(export_name = "_ZN11btSpinMutex4lockEv")]
pub(super) extern "C" fn lock(word: &AtomicI32) {
    while !try_lock(word) {
        while word.load(Relaxed) != 0 {
            std::hint::spin_loop()
        }
    }
}
#[unsafe(export_name = "_ZN11btSpinMutex6unlockEv")]
pub(super) extern "C" fn unlock(word: &AtomicI32) {
    word.store(0, Release)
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
    bt_table!("25btTaskSchedulerSequential","16btITaskScheduler";drop_in_place,destroy,one,one,workers,run,sum,hint,activate,deactivate);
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

// Reserve 28 bytes for the x87 environment and four for MXCSR. Set the
// environment on every worker as well as the submitting thread and restore
// the caller's sticky exceptions, rounding mode and MXCSR on return.
/// Captures and restores the current thread's floating-point environment.
/// Keep the guard on that thread. Moving it to a worker would restore the
/// wrong environment there and leak the simulation's state on the caller.
#[must_use = "hold the environment guard through the physics step"]
#[repr(C, align(16))]
pub struct Floating([MaybeUninit<u8>; 32], std::marker::PhantomData<*mut ()>);
#[cfg(unix)]
unsafe extern "C" {
    fn fegetenv(out: *mut Floating) -> i32;
    fn fesetenv(src: *const Floating) -> i32;
}
impl Floating {
    /// Enter the default x87 and SSE environment, preserving sticky flags
    /// and caller-specific rounding. Safe to nest inside a simulation tick.
    pub fn canonical() -> Self {
        let mut saved = Self([MaybeUninit::uninit(); 32], std::marker::PhantomData);
        // MinGW's fenv_t is a pair of CRT control words. It does not
        // reliably reset the SSE modes inherited from a Windows driver.
        // Save both units explicitly, including denormal and sticky flags.
        #[cfg(windows)]
        unsafe {
            // SAFETY: FNSTENV uses 28 bytes, STMXCSR the remaining four.
            // 0x1f80 is the architectural default, with all exceptions masked.
            core::arch::asm!(
                "fnstenv [{env}]",
                "stmxcsr [{env} + 28]",
                "fninit",
                "ldmxcsr [{control}]",
                env = in(reg) saved.0.as_mut_ptr(),
                control = in(reg) &0x1f80_u32,
                options(nostack, preserves_flags)
            );
        }
        #[cfg(unix)]
        unsafe {
            if fegetenv(&mut saved) != 0 || fesetenv(std::ptr::without_provenance(usize::MAX)) != 0
            {
                std::process::abort()
            }
        }
        saved
    }
}
impl Drop for Floating {
    fn drop(&mut self) {
        #[cfg(windows)]
        unsafe {
            // SAFETY: the environment was saved on this same thread.
            core::arch::asm!(
                "fldenv [{env}]",
                "ldmxcsr [{env} + 28]",
                env = in(reg) self.0.as_ptr(),
                options(nostack, preserves_flags, readonly)
            );
        }
        #[cfg(unix)]
        if unsafe { fesetenv(self) } != 0 {
            std::process::abort()
        }
    }
}
#[repr(C)]
struct Dispatch {
    table: *const (),
    body: Body,
    loop_fn: Run,
}
mod worker {
    use super::*;
    bt_table!("18LichPhysicsForBody","18btIParallelForBody";destroy,destroy,execute);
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

#[cfg(feature = "game")]
#[path = "bullet_jobs.rs"]
pub(super) mod pool;

pub(super) fn thread_count() -> i32 {
    let s = current();
    if s.is_null() {
        1
    } else {
        unsafe { method::<extern "C" fn(This) -> i32>(s.cast(), 3)(s) }
    }
}
pub(super) unsafe fn ranges(start: i32, end: i32, grain: i32, body: Body, callback: Run) {
    let _env = Floating::canonical();
    unsafe { dispatch(start, end, grain, body, callback) }
}

#[path = "bullet_default.rs"]
mod default_pool;

#[cfg(all(test, target_arch = "x86_64"))]
mod fp_checks {
    use super::Floating;
    #[cfg(unix)]
    unsafe extern "C" {
        fn fegetround() -> i32;
        fn fesetround(mode: i32) -> i32;
        fn nearbyintf(value: f32) -> f32;
    }

    // MSVCRT and UCRT MinGW distributions disagree on FE_* encodings.
    // Exercise the x87 and SSE units directly, using their two-bit modes.
    #[cfg(windows)]
    unsafe fn fegetround() -> i32 {
        let mut sse = 0u32;
        let mut x87 = 0u16;
        unsafe {
            core::arch::asm!("stmxcsr [{}]", "fnstcw [{}]", in(reg) &mut sse, in(reg) &mut x87,
                options(nostack, preserves_flags));
        }
        let mode = (sse >> 13) & 3;
        assert_eq!(mode, u32::from(x87 >> 10) & 3);
        mode as i32
    }

    #[cfg(windows)]
    unsafe fn fesetround(mode: i32) -> i32 {
        assert!((0..=3).contains(&mode));
        let sse = 0x1f80 | ((mode as u32) << 13);
        let x87 = 0x037f | ((mode as u16) << 10);
        unsafe {
            core::arch::asm!("ldmxcsr [{}]", "fldcw [{}]", in(reg) &sse, in(reg) &x87,
                options(nostack, preserves_flags, readonly));
        }
        0
    }

    #[cfg(windows)]
    unsafe fn nearbyintf(value: f32) -> f32 {
        let result: i32;
        unsafe {
            core::arch::asm!("cvtss2si {result:e}, {value}", value = in(xmm_reg) value,
                result = out(reg) result, options(nostack, preserves_flags));
        }
        result as f32
    }

    #[test]
    fn restores_nested_and_worker_rounding_after_simulation() {
        let downward = if cfg!(windows) { 1 } else { 0x400 };
        let values = [downward, 2 * downward, 3 * downward].map(|mode| {
            std::thread::spawn(move || {
                let initial = unsafe { fegetround() };
                {
                    let _outer = Floating::canonical();
                    assert_eq!(unsafe { fesetround(mode) }, 0);
                    let result = {
                        let _inner = Floating::canonical();
                        assert_eq!(unsafe { fegetround() }, 0);
                        unsafe { nearbyintf(std::hint::black_box(1.5)) }
                    };
                    assert_eq!(result, 2.);
                    assert_eq!(unsafe { fegetround() }, mode);
                }
                assert_eq!(unsafe { fegetround() }, initial);
            })
        });
        for job in values {
            job.join().unwrap();
        }
    }
}
