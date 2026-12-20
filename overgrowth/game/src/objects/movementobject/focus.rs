//! Assignment, engagement limits and target ranking from lobby_pvp_ai.as.
//! Candidate legality (team, line of sight, escort orders, recent damage)
//! stays with the script. Decisions use the same frame as the squad reports.
use super::{MOVEMENT_OBJECT_POSITION, Ptr, ffi, observation};
use crate::view::Components;

type Point = Components<3>;

unsafe fn position(actor: Ptr) -> Point {
    // A newly spawned actor need not have been present for the snapshot.
    unsafe {
        observation(actor)
            .map(|v| Components(v.position))
            .unwrap_or_else(|| Point::load(actor.add(MOVEMENT_OBJECT_POSITION)))
    }
}

fn can_pursue(from: Point, to: Point, range: f32, leash: f32, base: Point) -> bool {
    let radius = range.clamp(2.0, 40.0);
    from.sub(to).length_squared() <= radius * radius
        && (leash <= 0.0 || base.sub(to).length_squared() <= leash * leash)
}

pub(super) unsafe extern "C" fn in_range(
    viewer: Ptr,
    opponent: Ptr,
    range: f32,
    leash: f32,
    base: Ptr,
) -> bool {
    if viewer.is_null() || opponent.is_null() || base.is_null() {
        return false;
    }
    unsafe {
        can_pursue(
            position(viewer),
            position(opponent),
            range,
            leash,
            Point::load(base),
        )
    }
}

pub(super) unsafe extern "C" fn in_support(ally: Ptr, opponent: Ptr) -> bool {
    if ally.is_null() || opponent.is_null() {
        return false;
    }
    unsafe { position(ally).sub(position(opponent)).length_squared() <= 36.0 }
}

// These bindings accept only const array<int> arguments and make no calls
// into script during the borrow. Never expose that slice to a later tick.
unsafe fn ids<T>(array: Ptr, f: impl FnOnce(&[i32]) -> T) -> T {
    let n = if array.is_null() {
        0
    } else {
        unsafe { ffi::c_script_array_get_size(array) }
    };
    if n == 0 {
        return f(&[]);
    }
    unsafe {
        let first = ffi::c_script_array_at(array, 0);
        f(std::slice::from_raw_parts(first.cast(), n as usize))
    }
}

fn leader(id: i32, bots: &[i32], humans: &[i32]) -> i32 {
    let Ok(at) = bots.binary_search(&id) else {
        return -1;
    };
    // First escort individual humans. Pair off any remaining bots.
    humans
        .get(at)
        .copied()
        .unwrap_or_else(|| bots[at - (at - humans.len()) % 2])
}

pub(super) unsafe extern "C" fn patrol(id: i32, bots: Ptr, humans: Ptr) -> i32 {
    unsafe { ids(bots, |bots| ids(humans, |humans| leader(id, bots, humans))) }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Rank {
    score: f32,
    id: i32,
}

impl Rank {
    fn evaluate(
        id: i32,
        distance: f32,
        focus: i32,
        priority: i32,
        targets: &[i32],
        weights: &[i32],
    ) -> Self {
        let mut support = 0_i32;
        for (&target, &weight) in targets.iter().zip(weights) {
            if target == id {
                support = support.saturating_add(weight);
            }
        }
        let mut score = distance - support.min(18) as f32;
        if id == focus {
            score -= 2.5;
        }
        if id == priority {
            score -= 45.0;
        }
        Self { score, id }
    }

    fn beats(self, other: Self) -> bool {
        self.score < other.score || (self.score == other.score && self.id < other.id)
    }
}

pub(super) unsafe extern "C" fn consider(
    viewer: Ptr,
    opponent: Ptr,
    focus: i32,
    priority: i32,
    targets: Ptr,
    weights: Ptr,
    best: Ptr,
    next: Ptr,
) {
    if viewer.is_null() || opponent.is_null() || best.is_null() || next.is_null() {
        return;
    }
    unsafe {
        let distance = position(viewer)
            .sub(position(opponent))
            .length_squared()
            .sqrt();
        let id = ffi::object_get_id(opponent);
        let rank = ids(targets, |targets| {
            ids(weights, |weights| {
                Rank::evaluate(id, distance, focus, priority, targets, weights)
            })
        });
        let prior = Rank {
            score: best.cast::<f32>().read_unaligned(),
            id: next.cast::<i32>().read_unaligned(),
        };
        let wins = rank.beats(prior);
        crate::main::reports::considered(wins);
        if wins {
            best.cast::<f32>().write_unaligned(rank.score);
            next.cast::<i32>().write_unaligned(rank.id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Reports;

    #[test]
    fn focus_is_scoped_and_replay_versions_cannot_leak_into_each_other() {
        let mut old = Reports::default();
        let mut new = Reports::default();
        new.set_focus(true);
        new.during(|| {
            assert!(crate::main::reports::planning());
            old.during(|| assert!(!crate::main::reports::planning()));
            assert!(crate::main::reports::planning());
        });
        assert!(!crate::main::reports::planning());
        new.clear();
        new.during(|| assert!(!crate::main::reports::planning()));
    }

    #[test]
    fn patrol_assigns_escorts_before_forming_pairs() {
        let humans = [5, 10];
        let bots = [1, 2, 4, 7, 12, 15, 18];
        assert_eq!(
            bots.map(|id| leader(id, &bots, &humans)),
            [5, 10, 4, 4, 12, 12, 18]
        );
        assert_eq!(leader(5, &bots, &humans), -1);
        assert_eq!(leader(1, &bots, &[]), 1);
        assert_eq!(leader(15, &bots, &[]), 12);
    }

    #[test]
    fn both_range_and_leash_must_allow_pursuit() {
        let at = |x| Components([x, 0., 0.]);
        assert!(can_pursue(at(3.), at(5.), 1., 5., at(0.)));
        assert!(!can_pursue(at(3.), at(5.), 28., 4.9, at(0.)));
        assert!(!can_pursue(at(5.), at(45.5), 80., 0., at(0.)));
        assert!(can_pursue(at(5.), at(45.), 80., 0., at(0.)));
    }

    #[test]
    fn target_rank_ignores_contact_order_and_preserves_assignment_bias() {
        let rows = [
            Rank::evaluate(7, 23., 1, -1, &[7, 7], &[11, 11]),
            Rank::evaluate(4, 5., 1, -1, &[], &[]),
            Rank::evaluate(9, 9., 1, -1, &[9], &[4]),
        ];
        let pick = |a: Rank, b: Rank| if b.beats(a) { b } else { a };
        assert_eq!(rows[0].score, 5.);
        for start in 0..3 {
            let mut order = rows;
            order.rotate_right(start);
            assert_eq!(order.into_iter().reduce(pick), Some(rows[1]));
            assert_eq!(order.into_iter().rev().reduce(pick), Some(rows[1]));
        }
        assert!(Rank::evaluate(7, 7., 7, 0, &[], &[]).beats(rows[1]));
        assert!(Rank::evaluate(9, 40., -1, 9, &[], &[]).beats(rows[1]));
        let a = Rank::evaluate(4, 18., -1, -1, &[7, 4, 4], &[11, 4, 11]);
        let b = Rank::evaluate(4, 18., -1, -1, &[4, 4, 7], &[11, 4, 11]);
        assert_eq!(a, b);
        assert_eq!(b.score, 3.);
    }
}
