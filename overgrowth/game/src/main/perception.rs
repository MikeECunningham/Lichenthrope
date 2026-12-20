//! The Bevy scene system lends the view for exactly one tick. Script
//! adapters only see copies from that view, not pointers into the world.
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

thread_local! {
    static CURRENT: RefCell<Vec<ActorMotion>> = const { RefCell::new(Vec::new()) };
    static RETIRE: Cell<bool> = const { Cell::new(false) };
}

// No scene pointer or Rust borrow lives across an SDK call. Limit reads
// to one scene update, and restore the previous view even on unwinding.
struct Borrowed<'a>(&'a mut Vec<ActorMotion>, bool);
impl Drop for Borrowed<'_> {
    fn drop(&mut self) {
        RETIRE.set(self.1);
        CURRENT.with_borrow_mut(|view| std::mem::swap(view, self.0));
    }
}

impl ActorMotion {
    pub fn with_view<T>(rows: &mut Vec<Self>, retire: bool, run: impl FnOnce() -> T) -> T {
        CURRENT.with_borrow_mut(|view| std::mem::swap(view, rows));
        let _guard = Borrowed(rows, RETIRE.replace(retire));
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
        let Some(at) = view.iter().position(|row| row.generation == generation) else {
            return;
        };
        let id = view.remove(at).id;
        for row in view {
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
        let row = view[view.binary_search_by_key(&id, |row| row.id).ok()?];
        (row.generation == generation).then_some(row)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let mut read = vec![row];
        ActorMotion::with_view(&mut read, true, || {
            let got = observed(14, 27).unwrap();
            assert_eq!((got.position, got.velocity), (row.position, row.velocity));
            assert_eq!(got.posture.unwrap().target, 91);
            assert!(observed(14, 28).is_none());
            assert!(observed(11, 27).is_none());
            ActorMotion::with_view(&mut Vec::new(), true, || {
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
        let mut rows = vec![actor(1), actor(2), actor(3)];
        let mut reports = Reports::default();
        for row in &rows {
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
        let before = reports.checksum_bytes().to_vec();
        reports.during(|| {
            ActorMotion::with_view(&mut rows, false, || {
                retire(402);
                assert!(observed(2, 402).is_some());
                assert!(reports::summary(2, 402).is_some());
            });
            ActorMotion::with_view(&mut rows, true, || {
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
        let mut next_tick = vec![actor(2)];
        ActorMotion::with_view(&mut next_tick, true, || {
            assert!(observed(2, 402).is_some());
        });
    }
}
