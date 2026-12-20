// SPDX-License-Identifier: Apache-2.0
//! Record IDs that lost their object during this fixed step. Local addresses
//! are only a fast-path check. A delete followed by a spawn can recycle
//! both the ID and the allocation. Such an ID cannot be the subject of
//! pending work collected before the delete.
use std::{cell::RefCell, collections::BTreeSet};

pub struct Removals {
    ids: BTreeSet<i32>,
    discard: fn(i32),
}
thread_local! {
    static THIS_STEP: RefCell<Option<Removals>> = const { RefCell::new(None) };
}

struct Restore(Option<Removals>);
impl Drop for Restore {
    fn drop(&mut self) {
        THIS_STEP.set(self.0.take());
    }
}

impl Removals {
    /// Only the Bevy thread that owns the scene can detach an object.
    /// The scope is also used on rollback, never shared across two ticks.
    pub fn during<T>(discard: fn(i32), step: impl FnOnce() -> T) -> T {
        let _guard = Restore(THIS_STEP.replace(Some(Self {
            ids: BTreeSet::new(),
            discard,
        })));
        step()
    }

    pub fn contains(id: i32) -> bool {
        THIS_STEP.with_borrow(|step| step.as_ref().is_some_and(|s| s.ids.contains(&id)))
    }

    pub(super) fn unlink(id: i32, address: usize) {
        if id < 0 {
            return;
        }
        let discard = THIS_STEP.with_borrow_mut(|slot| {
            let step = slot.as_mut()?;
            step.ids.insert(id);
            Some(step.discard)
        });
        if let Some(discard) = discard {
            // A second occupant of the ID can itself take damage and be
            // removed again. Discard each time, even on a repeated ID.
            discard(id);
            crate::main::perception::retire(address);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    thread_local! { static DISCARDED: Cell<usize> = const { Cell::new(0) }; }
    fn discard(id: i32) {
        assert!(Removals::contains(id));
        DISCARDED.set(DISCARDED.get() + 1);
    }
    #[test]
    fn a_recycled_id_stays_ineligible_only_for_the_current_tick() {
        DISCARDED.set(0);
        Removals::unlink(4, 10);
        Removals::during(discard, || {
            assert!(!Removals::contains(4));
            Removals::unlink(-1, 10);
            Removals::unlink(4, 10);
            Removals::unlink(4, 10);
            assert!(Removals::contains(4));
            assert!(!Removals::contains(5));
            Removals::during(discard, || {
                assert!(!Removals::contains(4));
                Removals::unlink(5, 11);
            });
            assert!(Removals::contains(4));
            assert!(!Removals::contains(5));
        });
        assert_eq!(DISCARDED.get(), 3);
        Removals::during(discard, || assert!(!Removals::contains(4)));
    }
}
