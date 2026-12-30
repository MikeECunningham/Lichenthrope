//! The Bevy scene system lends the view for exactly one tick. Script
//! adapters only see copies from that view, not pointers into the world.
#![forbid(unsafe_code)]
use crate::ActorMotion;
use std::cell::{Cell, RefCell};

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Posture {
    pub facing: [f32; 3],
    pub state: i32,
    pub knocked_out: i32,
    pub grounded: bool,
    pub target: i32,
    pub chase: i32,
    pub goal: i32,
}

/// Scene IDs often form a tight range, even when a level has thousands
/// of earlier static objects. Index just that range. An edited map can use
/// arbitrary signed IDs, so fall back to an ordered lookup when sparse.
#[derive(Default)]
pub(super) struct ActorSlots {
    first: i32,
    slots: Vec<u32>,
}

impl ActorSlots {
    pub(super) fn build<T>(&mut self, rows: &[T], id: impl Fn(&T) -> i32) -> bool {
        self.slots.clear();
        if rows.len() < 4 {
            return false;
        }
        let mut first = i32::MAX;
        let mut last = i32::MIN;
        for row in rows {
            let value = id(row);
            first = first.min(value);
            last = last.max(value);
        }
        let width = first.abs_diff(last) as usize;
        if width >= rows.len().saturating_mul(4) || rows.len() > u32::MAX as usize {
            return false;
        }
        self.first = first;
        self.slots.resize(width + 1, u32::MAX);
        for (at, row) in rows.iter().enumerate() {
            let slot = &mut self.slots[id(row).wrapping_sub(first) as usize];
            if *slot != u32::MAX {
                // Preserve binary-search behavior during a transient
                // duplicate ID rather than picking an arbitrary generation.
                self.slots.clear();
                return false;
            }
            *slot = at as u32;
        }
        true
    }

    #[inline]
    pub(super) fn find<'a, T>(
        &self,
        rows: &'a [T],
        key: i32,
        id: impl Fn(&T) -> i32,
    ) -> Option<&'a T> {
        if self.slots.is_empty() {
            return rows.get(rows.binary_search_by_key(&key, id).ok()?);
        }
        let offset = key.wrapping_sub(self.first) as usize;
        rows.get(*self.slots.get(offset)? as usize)
    }
}

/// Snapshot owned by the simulation world. It contains no live scene
/// pointers. Generation keys are for local identity checks only.
#[derive(Default, bevy_ecs::prelude::Resource)]
pub struct Perception {
    pub(super) rows: Vec<ActorMotion>,
    slots: ActorSlots,
}

thread_local! {
    static CURRENT: RefCell<Perception> = RefCell::default();
    static RETIRE: Cell<bool> = const { Cell::new(false) };
}

// No scene pointer or Rust borrow lives across an SDK call. Limit reads
// to one scene update, and restore the previous view even on unwinding.
struct Borrowed<'a>(&'a mut Perception, bool);
impl Drop for Borrowed<'_> {
    fn drop(&mut self) {
        RETIRE.set(self.1);
        CURRENT.with_borrow_mut(|view| std::mem::swap(view, self.0));
    }
}

impl Perception {
    pub fn clear(&mut self) {
        self.rows.clear();
        self.slots.slots.clear();
    }

    pub fn index(&mut self) {
        if !self.slots.build(&self.rows, |row| row.id) {
            self.rows.sort_unstable_by_key(|row| row.id);
        }
    }

    pub fn during<T>(&mut self, retire: bool, run: impl FnOnce() -> T) -> T {
        CURRENT.with_borrow_mut(|view| std::mem::swap(view, self));
        let _guard = Borrowed(self, RETIRE.replace(retire));
        run()
    }
}

// The graph can clear an ID before running the destructor. Use the
// address only as a local lookup key into the rows captured this tick.
// Remove the row before any callback may construct its replacement.
pub(crate) fn retire(generation: usize) {
    if !RETIRE.try_with(Cell::get).unwrap_or(false) {
        return;
    }
    CURRENT.with_borrow_mut(|view| {
        let Some(at) = view.rows.iter().position(|row| row.generation == generation) else {
            return;
        };
        let id = view.rows.remove(at).id;
        view.index();
        for row in &mut view.rows {
            if let Some(state) = &mut row.posture {
                if state.target == id {
                    state.target = -1;
                }
                if state.chase == id {
                    state.chase = -1;
                }
            }
        }
        super::reports::retire(id);
    });
}

pub(crate) fn observed(id: i32, generation: usize) -> Option<ActorMotion> {
    CURRENT.with_borrow(|view| {
        let row = view.slots.find(&view.rows, id, |row| row.id)?;
        (row.generation == generation).then_some(*row)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn publish(rows: Vec<ActorMotion>) -> Perception {
        let mut read = Perception { rows, ..Default::default() };
        read.index();
        read
    }

    #[test]
    fn dense_sparse_and_reused_ids_match_a_fresh_search() {
        let mut slots = ActorSlots::default();
        for base in [i32::MIN, -81, 0, 300000, i32::MAX - 9] {
            let ids = [5, 9, 0, 3, 4].map(|delta| base + delta);
            assert!(slots.build(&ids, |id| *id));
            for k in -1..=10 {
                let key = base.wrapping_add(k);
                assert_eq!(slots.find(&ids, key, |id| *id), ids.iter().find(|n| **n == key));
            }
            let sparse = [i32::MIN, -99, 0, i32::MAX];
            assert!(!slots.build(&sparse, |id| *id));
            assert_eq!(slots.find(&sparse, -99, |id| *id), Some(&-99));
            assert!(!slots.build(&[1, 1, 4, 3], |id| *id));
        }
    }

    #[test]
    fn all_observers_share_a_view_and_new_actors_cannot_borrow_an_old_identity() {
        let row = ActorMotion {
            id: 14,
            generation: 27,
            position: [1., 2., 3.],
            velocity: [4., 5., 6.],
            posture: Some(Posture {
                target: 91,
                ..Default::default()
            }),
        };
        let mut read = publish(vec![row]);
        read.during(true, || {
            let got = observed(14, 27).unwrap();
            assert_eq!((got.position, got.velocity), (row.position, row.velocity));
            assert_eq!(got.posture.unwrap().target, 91);
            assert!(observed(14, 28).is_none());
            assert!(observed(11, 27).is_none());
            Perception::default().during(true, || {
                assert!(observed(14, 27).is_none())
            });
            assert_eq!(observed(14, 27).unwrap().position, row.position);
        });
        assert!(observed(14, 27).is_none());
    }

    #[test]
    fn an_id_and_address_reused_together_do_not_restore_the_old_actor() {
        use super::super::reports::{self, Report, Reports};
        let actor = |id| ActorMotion {
            id,
            generation: 400 + id as usize,
            position: [1., 2., 3.],
            velocity: [4., 5., 6.],
            posture: Some(Posture {
                target: 2,
                chase: 2,
                ..Default::default()
            }),
        };
        let mut rows = publish(vec![actor(5), actor(3), actor(1), actor(2), actor(4)]);
        let mut reports = Reports::default();
        for row in &rows.rows {
            reports.add(
                Report {
                    id: row.id,
                    generation: row.generation,
                    focus: 2,
                    escort: 2,
                    ..Default::default()
                },
                [2, 8, 2, 12].into_iter(),
            );
        }
        reports.index();
        let before = reports.checksum_bytes();
        reports.during(|| {
            rows.during(false, || {
                retire(402);
                assert!(observed(2, 402).is_some());
                assert!(reports::summary(2, 402).is_some());
            });
            rows.during(true, || {
                retire(999);
                assert!(observed(2, 402).is_some());
                retire(402);
                retire(402);
                assert!(observed(2, 402).is_none());
                assert!(reports::summary(2, 402).is_none());
                for id in [1, 3] {
                    let addr = 400 + id as usize;
                    let state = observed(id, addr).unwrap().posture.unwrap();
                    assert_eq!((state.target, state.chase), (-1, -1));
                    assert_eq!(reports::summary(id, addr), Some([0, -1, -1, 2]));
                    assert_eq!(
                        [0, 1, 2].map(|i| reports::contact(id, addr, i)),
                        [8, 12, -1]
                    );
                }
            });
        });
        assert_eq!(reports.checksum_bytes(), before);
        let mut next_tick = publish(vec![actor(2)]);
        next_tick.during(true, || {
            assert!(observed(2, 402).is_some());
        });
    }
}
