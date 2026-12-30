//! Control when a cycle can produce observable gameplay. Rendering and
//! archive reconstruction allocate at different rates on each client. A
//! collector's incremental cursor therefore cannot be a simulation clock.
use super::{Ptr, gc, lifetime, object, sdk::*};
use std::cell::Cell;

thread_local! {
    static DETERMINISTIC: Cell<bool> = const { Cell::new(false) };
}

pub fn begin_step(enable: bool) {
    DETERMINISTIC.set(enable);
}

pub(super) unsafe fn deferred(engine: Ptr) -> bool {
    object::restoring() || (DETERMINISTIC.get() && unsafe { gc::Collector::may_finalize(engine) })
}

/// Retain the engine and nothing in its scene. No references to a script,
/// actor, level or iteration cursor may span a call to a destructor.
pub struct Scheduled(Ptr);

impl Scheduled {
    /// # Safety
    /// A non-null pointer must refer to an initialized engine owned by this
    /// thread. No engine shutdown may race the retained reference.
    pub unsafe fn acquire(engine: Ptr) -> Option<Self> {
        unsafe {
            if engine.is_null()
                || !gc::Collector::may_finalize(engine)
                || !field::<bool>(engine, GARBAGE_COLLECT)
            {
                return None;
            }
            lifetime::retain_engine(engine);
            Some(Self(engine))
        }
    }
}

impl Drop for Scheduled {
    fn drop(&mut self) {
        unsafe {
            lifetime::release_engine(self.0);
        }
    }
}

pub fn finalize_step(gather: impl FnOnce(&mut Vec<Scheduled>)) {
    if DETERMINISTIC.get() {
        let mut pending = Vec::new();
        gather(&mut pending);
        for entry in pending {
            unsafe {
                gc::collect(entry.0.add(COLLECTOR), GC_FULL, 1);
            }
        }
        DETERMINISTIC.set(false);
    }
}
