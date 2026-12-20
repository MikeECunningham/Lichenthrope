//! The simulation always uses the same world and island solver. Disabling
//! the pool serializes job dispatch without swapping out the solver.
use super::{Body, Run, Scheduler, This, activate, deactivate, hint, method};
use std::sync::OnceLock;
use std::sync::atomic::{
    AtomicBool,
    Ordering::{Acquire, Release},
};

/// Each submission borrows a scoped Rust callback. The host does not
/// receive the solver's opaque object or a pointer into its stack.
pub struct Workers {
    pub count: fn() -> i32,
    pub schedule: fn(i32, i32, &(dyn Fn(i32, i32) + Sync)),
}
static HOST: OnceLock<Workers> = OnceLock::new();

/// Set the host services once, before the engine installs its task scheduler.
///
/// # Safety
/// The host must cover 0..n exactly once, in disjoint ranges with grain
/// boundaries except at n, and join all callbacks before returning. There
/// must be at most 63 helpers plus the submitting thread.
pub unsafe fn configure_workers(workers: Workers) {
    assert!(
        HOST.set(workers).is_ok(),
        "physics workers already configured"
    );
}

static ENABLED: AtomicBool = AtomicBool::new(true);
static INSTALLED: AtomicBool = AtomicBool::new(false);
bt_table!("17BevyTaskScheduler","16btITaskScheduler";
    noop,noop,capacity,count,thread_count,run,sum,hint,activate,deactivate);
static mut SCHEDULER: Scheduler = Scheduler {
    table: VIRTUALS,
    name: c"Bevy".as_ptr(),
    saved: 0,
    active: false,
};

extern "C" fn noop(_s: This) {}
extern "C" fn thread_count(_s: This, _new: i32) {}
extern "C" fn capacity(_s: This) -> i32 {
    HOST.get().map_or(1, |workers| (workers.count)() + 1)
}
extern "C" fn count(s: This) -> i32 {
    if ENABLED.load(Acquire) {
        capacity(s)
    } else {
        1
    }
}

struct Work {
    base: i32,
    body: Body,
    invoke: Run,
}
// SAFETY: Work is created only inside run for a live Bullet body whose
// parallel operator accepts simultaneous calls on disjoint ranges. The
// scheduler registration contract supplies exactly that partition.
unsafe impl Sync for Work {}
impl Work {
    fn process(&self, first: i32, last: i32) {
        // SAFETY: The caller of run owns the parallel body through join.
        unsafe { (self.invoke)(self.body, first + self.base, last + self.base) }
    }
}
unsafe extern "C" fn run(s: This, begin: i32, end: i32, grain: i32, body: Body) {
    if end <= begin {
        return;
    }
    let invoke = unsafe { method::<Run>(body, 2) };
    if count(s) == 1 {
        unsafe { invoke(body, begin, end) }
    } else {
        let work = Work {
            base: begin,
            body,
            invoke,
        };
        // The host table cannot be removed while jobs are outstanding.
        let pool = HOST.get().expect("multi-threaded host");
        (pool.schedule)(end - begin, grain, &|a, b| work.process(a, b))
    }
}
extern "C" fn sum(_s: This, first: i32, last: i32, grain: i32, body: Body) -> f32 {
    super::sum(first, last, grain, body)
}

/// Reserve index zero before initializing the engine or its worker pool.
pub fn claim_main_thread() {
    super::index();
}

/// # Safety
/// Only the main simulation thread may change the installed scheduler.
/// There must be no in-flight parallel physics work at the call boundary.
pub unsafe fn install_worker_pool(enabled: bool) -> bool {
    if super::index() != 0 {
        eprintln!("Bullet's threads: main thread was not registered first");
        return false;
    }
    let scheduler = &raw mut SCHEDULER;
    ENABLED.store(enabled && HOST.get().is_some(), Release);
    unsafe { super::set(scheduler) };
    let ok = super::current() == scheduler;
    INSTALLED.store(ok, Release);
    eprintln!(
        "Bullet's threads: {} workers on the Bevy task pool",
        count(scheduler) - 1
    );
    ok
}
pub fn worker_pool_installed() -> bool {
    INSTALLED.load(Acquire)
}
