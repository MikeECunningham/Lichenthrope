//! Low-latency health updates for the original snapshot protocol. A hit on one
//! character should not advance every other character's animation send clock.
//! Damage processing and pose capture both run on the simulation thread.
use std::{cell::RefCell, collections::BTreeSet};

thread_local! {
    static PENDING: RefCell<Option<BTreeSet<i32>>> = const { RefCell::new(None) };
}

pub(super) fn reset() {
    PENDING.set(None);
}

/// Register substantial vitals changes, including small finishing blows.
/// Passive regeneration and negligible wound increments use normal cadence.
pub(crate) fn note(id: i32, before: f32, after: f32) {
    if id < 0 || !before.is_finite() || !after.is_finite() {
        return;
    }
    if (before - after).abs() < 0.01 && (before > 0.) == (after > 0.) {
        return;
    }
    PENDING.with_borrow_mut(|batch| {
        if let Some(ids) = batch {
            ids.insert(id);
        }
    });
}

/// Only arm the queue for an actual streaming session. New levels start empty.
/// Taking the set before capture leaves reentrant changes for the next pass.
pub(super) fn take() -> BTreeSet<i32> {
    PENDING.with_borrow_mut(|batch| batch.replace(BTreeSet::new()).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coalesces_actor_hits_and_drops_events_across_sessions() {
        reset();
        note(11, 0.8, 0.4);
        assert!(take().is_empty());
        note(7, 0.8, 0.78);
        note(7, 0.78, 0.3);
        note(4, 0.002, 0.);
        note(2, 0.3, 0.299);
        note(-1, 1., 0.);
        note(3, f32::NAN, 0.);
        assert_eq!(take(), [4, 7].into_iter().collect());
        assert!(take().is_empty());
        note(5, 0.9, 0.1);
        reset();
        assert!(take().is_empty());
        reset();
    }
}
