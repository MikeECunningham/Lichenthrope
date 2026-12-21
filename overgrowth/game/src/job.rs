//! Bevy tasks for independent inputs and deterministic simulation work.
//! Only a level loader may share the owner's pool. It can submit work on
//! its own inputs but cannot take part in gameplay submissions.
#![forbid(unsafe_code)]

mod marker;
mod pool;
pub use marker::{enter, inside};
pub use pool::workers;
pub(crate) use pool::{
    busy_ms, chunks, ordered, prepare_loader, schedule, shutdown, simulation, start,
};
use std::{
    collections::BTreeSet,
    marker::PhantomData,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicI32, Ordering::Relaxed},
    },
};

thread_local! {
    static PRESENTATION:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
}

#[inline]
pub fn presenting() -> bool {
    PRESENTATION.get()
}

/// This scope is local to the graphics, decoder or mixer thread. The host
/// propagates it explicitly to borrowed worker threads during rendering.
#[must_use]
pub struct Presentation(Option<bool>, PhantomData<*mut ()>);
pub fn presentation(on: bool) -> Presentation {
    Presentation(Some(PRESENTATION.replace(on)), PhantomData)
}
impl Presentation {
    fn restore(&mut self) -> bool {
        self.0
            .take()
            .is_some_and(|previous| PRESENTATION.replace(previous) && !previous)
    }
}
impl Drop for Presentation {
    fn drop(&mut self) {
        if self.restore() {
            crate::rounding();
        }
    }
}

// Timing is optional. Avoid two clock reads and a shared counter update
// in every worker of every batch when the profiler is closed.
static MEASURE: AtomicBool = AtomicBool::new(false);
pub fn measuring() -> bool {
    MEASURE.load(Relaxed)
}

pub(crate) fn set_measuring(on: bool) {
    if MEASURE.swap(on, Relaxed) != on {
        // Don't charge any pending time from a previous profiling window.
        busy_ms();
    }
}

static VIOLATIONS: AtomicI32 = AtomicI32::new(0);
pub(crate) fn violations() -> i32 {
    VIOLATIONS.load(Relaxed)
}

/// Diagnostics only. The call site is a literal owned by the game and
/// never needs to be copied or passed through a C string.
pub(crate) fn check(site: &'static str) {
    if inside() {
        static SITES: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
        VIOLATIONS.fetch_add(1, Relaxed);
        if SITES.lock().unwrap().insert(site) {
            let thread = std::thread::current();
            eprintln!(
                "Jobs: {site} inside a job (thread {}): not thread-safe",
                thread.name().unwrap_or("unnamed")
            );
        }
    }
}

/// Level manifests, content scans and checkpoint compression share a bounded IO pool. These
/// workers only receive owned bytes or immutable, sorted asset descriptions.
pub fn data_pool() -> &'static bevy_tasks::IoTaskPool {
    use bevy_tasks::{IoTaskPool, TaskPoolBuilder};
    IoTaskPool::get_or_init(|| {
        TaskPoolBuilder::new()
            .thread_name("Lichenthrope data".into())
            .num_threads(
                std::thread::available_parallelism()
                    .map_or(1, |n| n.get())
                    .min(4),
            )
            .build()
    })
}
