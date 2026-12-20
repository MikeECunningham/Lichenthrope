//! Escort selection for co-op slots. Port of Online/bot_follow_assignments.h.
//! The AI may change goals (and the chapter may replace every scene object)
//! without changing which logical seat a companion is protecting.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque, btree_map::Entry};

type Seat = u32;
pub(crate) type Assignments = BTreeMap<Seat, Seat>;
pub(crate) const NONE: Seat = Seat::MAX;

#[derive(Default)]
struct State {
    assignments: Assignments,
    next_ms: f64,
}

// All dispatch is on the simulation thread. Keep transient wall-clock
// scheduling separate from the deterministic session and its checkpoints.
thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

pub(crate) fn due(tick: Option<u64>, now: f64) -> bool {
    if let Some(tick) = tick {
        return tick == 1 || tick.is_multiple_of(60);
    }
    STATE.with_borrow_mut(|state| {
        if now < state.next_ms {
            return false;
        }
        state.next_ms = now + 500.0;
        true
    })
}

pub(crate) fn reset() {
    STATE.set(State::default());
}
pub(crate) fn snapshot() -> Assignments {
    STATE.with_borrow(|state| state.assignments.clone())
}
pub(crate) fn publish(assignments: Assignments) {
    STATE.with_borrow_mut(|state| state.assignments = assignments);
}

pub(crate) struct Follower {
    pub bot: Seat,
    pub previous: Seat,
    pub candidates: Vec<(Seat, f64)>,
}

struct Path {
    gap: usize,
    moves: Vec<(usize, Seat)>,
    churn: i32,
    distance: f64,
}

impl Path {
    fn better_than(&self, prior: &Self) -> bool {
        use std::cmp::Ordering;
        self.gap
            .cmp(&prior.gap)
            .then(prior.moves.len().cmp(&self.moves.len()))
            .then(prior.churn.cmp(&self.churn))
            .then_with(|| {
                prior
                    .distance
                    .partial_cmp(&self.distance)
                    .unwrap_or(Ordering::Equal)
            })
            .is_gt()
    }
}

/// First keep previous links and place new bots with the least busy friend.
/// If friendship is asymmetric a single move may be impossible. Search for
/// chains that transfer one assignment to a less busy leader. Each move of a
/// chain preserves intermediate loads, strictly decreasing sum(load²).
pub(crate) fn assign(mut followers: Vec<Follower>) -> Assignments {
    followers.sort_by_key(|bot| bot.bot);
    let mut loads = BTreeMap::<Seat, usize>::new();
    let mut eligible = Vec::with_capacity(followers.len());
    let mut assigned = vec![NONE; followers.len()];
    for (i, bot) in followers.iter().enumerate() {
        let mut friends = BTreeMap::<Seat, f64>::new();
        for &(leader, distance) in &bot.candidates {
            if leader == NONE {
                continue;
            }
            let d = if distance.is_finite() {
                if distance > 0.0 { distance } else { 0.0 }
            } else {
                1e30
            };
            friends
                .entry(leader)
                .and_modify(|x| *x = x.min(d))
                .or_insert(d);
            loads.entry(leader).or_default();
        }
        if friends.contains_key(&bot.previous) {
            assigned[i] = bot.previous;
            *loads.get_mut(&bot.previous).unwrap() += 1;
        }
        eligible.push(friends);
    }
    for (i, friends) in eligible.iter().enumerate() {
        if assigned[i] == NONE
            && let Some((&leader, _)) = friends
                .iter()
                .min_by(|(a, d), (b, e)| loads[*a].cmp(&loads[*b]).then_with(|| d.total_cmp(e)))
        {
            assigned[i] = leader;
            *loads.get_mut(&leader).unwrap() += 1;
        }
    }
    while let Some(&minimum) = loads.values().min() {
        let mut best = None::<Path>;
        for (&start, &load) in &loads {
            if load < minimum + 2 {
                continue;
            }
            let mut parent = BTreeMap::from([(start, (start, followers.len()))]);
            let mut queue = VecDeque::from([start]);
            while let Some(from) = queue.pop_front() {
                // Visit new relationships before established ones, then by seat.
                for retained in [false, true] {
                    for (i, &leader) in assigned.iter().enumerate() {
                        if leader != from || (leader == followers[i].previous) != retained {
                            continue;
                        }
                        for &to in eligible[i].keys() {
                            if let Entry::Vacant(entry) = parent.entry(to) {
                                entry.insert((from, i));
                                queue.push_back(to);
                            }
                        }
                    }
                }
            }
            for &end in parent.keys() {
                let gap = load.saturating_sub(loads[&end]);
                if gap < 2 {
                    continue;
                }
                let mut path = Path {
                    gap,
                    moves: Vec::new(),
                    churn: 0,
                    distance: 0.,
                };
                let mut at = end;
                // Accumulate in reverse path order, including the distance tie break.
                while at != start {
                    let (from, i) = parent[&at];
                    path.moves.push((i, at));
                    path.churn += i32::from(at != followers[i].previous)
                        - i32::from(from != followers[i].previous);
                    path.distance += eligible[i][&at] - eligible[i][&from];
                    at = from;
                }
                if best
                    .as_ref()
                    .is_none_or(|current| path.better_than(current))
                {
                    best = Some(path);
                }
            }
        }
        let Some(path) = best else { break };
        for (i, leader) in path.moves {
            *loads.get_mut(&assigned[i]).unwrap() -= 1;
            assigned[i] = leader;
            *loads.get_mut(&leader).unwrap() += 1;
        }
    }
    followers
        .iter()
        .zip(assigned)
        .filter_map(|(bot, leader)| (leader != NONE).then_some((bot.bot, leader)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bot(id: Seat, previous: Seat, candidates: &[(Seat, f64)]) -> Follower {
        Follower {
            bot: id,
            previous,
            candidates: candidates.to_vec(),
        }
    }

    #[test]
    fn balance_through_an_intermediate_friend() {
        let mut followers = vec![
            bot(10, 1, &[(1, 0.0)]),
            bot(12, 2, &[(3, 1.0), (2, 0.0)]),
            bot(11, 1, &[(1, 0.0), (2, 1.0)]),
        ];
        followers.reverse();
        assert_eq!(
            assign(followers),
            BTreeMap::from([(10, 1), (11, 2), (12, 3)])
        );
    }

    #[test]
    fn preserve_old_buddies_and_resolve_invalid_candidates_by_seat() {
        let friends = [(2, 1.0), (1, 0.0)];
        assert_eq!(
            assign(vec![
                bot(
                    14,
                    NONE,
                    &[(3, f64::NAN), (4, f64::INFINITY), (4, -1.0), (NONE, 0.)]
                ),
                bot(10, NONE, &[]),
                bot(11, 2, &friends),
                bot(12, 1, &friends),
                bot(13, 9, &[(9, 1.0)]),
            ]),
            BTreeMap::from([(11, 2), (12, 1), (13, 9), (14, 4)])
        );
    }

    #[test]
    fn rollback_clock_never_depends_on_last_real_time_refresh() {
        reset();
        assert!(due(None, 1e9));
        assert!(!due(None, 1e9 + 200.0));
        assert!(due(Some(1), 0.0));
        assert!(!due(Some(59), 1e15));
        assert!(due(Some(60), 0.0));
        publish(BTreeMap::from([(7, 4)]));
        let save = snapshot();
        publish(BTreeMap::from([(7, 2)]));
        publish(save);
        assert_eq!(snapshot()[&7], 4);
        reset();
        assert!(snapshot().is_empty());
        assert!(due(None, 0.0));
    }
}
