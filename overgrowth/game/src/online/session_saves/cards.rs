//! Only slot zero belongs to the simulation and travels through rollback.
//! Manual saves use sparse, host-local IDs, independent of the number of cards.
use crate::{OnceValue, Ptr, json::jsoncpp::Value, text};
use std::{
    collections::BTreeSet,
    sync::{
        Mutex,
        atomic::{AtomicU32, Ordering::Relaxed},
    },
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Stage {
    #[default]
    Idle,
    OpenLobby,
    WaitingForStart,
    LoadWorld,
}

// Retain one phase per process, including during a host lobby transition.
// Scene ownership and synchronization are separate from this phase flag.
static PHASE: AtomicU32 = AtomicU32::new(Stage::Idle as u32);
pub(super) fn in_stage(expected: Stage) -> bool {
    PHASE.load(Relaxed) == expected as u32
}
pub(super) fn enter(next: Stage) {
    PHASE.store(next as u32, Relaxed);
}

#[derive(Default)]
pub(super) struct Requests(Mutex<BTreeSet<i32>>);
pub(super) static REQUESTS: Requests = Requests(Mutex::new(BTreeSet::new()));

impl Requests {
    fn pending(&self) -> std::sync::MutexGuard<'_, BTreeSet<i32>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(super) fn set(&self, slot: i32, enable: bool) {
        if slot < 0 {
            return;
        }
        let mut slots = self.pending();
        if enable {
            slots.insert(slot);
        } else {
            slots.remove(&slot);
        }
    }

    pub(super) fn contains(&self, slot: i32) -> bool {
        self.pending().contains(&slot)
    }
    pub(super) fn automatic(&self) -> bool {
        self.contains(0)
    }
    pub(super) fn is_empty(&self) -> bool {
        self.pending().is_empty()
    }
    pub(super) fn clear(&self) {
        self.pending().clear();
    }

    // Never hold the lock through callbacks or disk writes. New requests
    // stay queued for the next confirmed frame, with the autosave first.
    pub(super) fn take(&self) -> impl Iterator<Item = i32> + use<> {
        std::mem::take(&mut *self.pending()).into_iter()
    }
}

// JSON nodes must keep a stable address across script callbacks. Keep the
// owners together and only lend the addressed field, never a reference to
// the complete set while an operation might call back into the engine.
#[derive(Default)]
struct Records {
    pending: Value,
    arena_points: Value,
    arena_restore: Value,
    arena_state: Value,
    campaign_transition: Value,
}

unsafe fn records() -> *mut Records {
    unsafe extern "C" fn destroy(dst: Ptr) {
        unsafe { dst.cast::<Records>().drop_in_place() }
    }
    static RECORDS: OnceValue<{ size_of::<Records>() }> = OnceValue::new(Some(destroy));
    unsafe {
        RECORDS
            .get(|dst| dst.cast::<Records>().write(Records::default()))
            .cast()
    }
}

pub(super) unsafe fn pending() -> Ptr {
    unsafe { (&raw mut (*records()).pending).cast() }
}
pub(super) unsafe fn arena_points() -> Ptr {
    unsafe { (&raw mut (*records()).arena_points).cast() }
}
pub(super) unsafe fn arena_restore() -> Ptr {
    unsafe { (&raw mut (*records()).arena_restore).cast() }
}
pub(super) unsafe fn arena_state() -> Ptr {
    unsafe { (&raw mut (*records()).arena_state).cast() }
}
pub(super) unsafe fn campaign_transition() -> Ptr {
    unsafe { (&raw mut (*records()).campaign_transition).cast() }
}
pub(super) unsafe fn status() -> Ptr {
    static STATUS: OnceValue<32> = OnceValue::new(Some(text::destroy));
    unsafe { STATUS.get(|dst| text::empty(dst)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rollback_updates_only_the_autosave() {
        let requests = Requests::default();
        for slot in [6, -1, 1, 1, 7, i32::MAX, 0] {
            requests.set(slot, true);
        }
        assert!(requests.automatic());
        requests.set(0, false);
        assert!(!requests.automatic());
        assert_eq!(requests.take().collect::<Vec<_>>(), [1, 6, 7, i32::MAX]);
        assert!(requests.is_empty());
    }

    #[test]
    fn a_later_click_survives_in_flight_writes() {
        let requests = Requests::default();
        requests.set(3, true);
        requests.set(0, true);
        let current = requests.take();
        requests.set(3, true);
        assert_eq!(current.collect::<Vec<_>>(), [0, 3]);
        assert_eq!(requests.take().collect::<Vec<_>>(), [3]);
        requests.set(5, true);
        requests.clear();
        assert_eq!(requests.take().next(), None);
    }
}
