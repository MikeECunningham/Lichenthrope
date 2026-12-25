//! Idle Survival companions evaluate reachability in their own script
//! contexts, then compete on the same terms for the finite set of items.
//! Only stable IDs, travel costs and the match clock enter the assignment.
#![forbid(unsafe_code)]

// A generation is only compared to a live object's address by the scene.
// A grant never converts it back into an object pointer.
type Generation = usize;
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet},
};

type Key = (u32, u64);
type Id = i32;
type Costs = BTreeMap<(Id, Id), i128>;

fn cost((seed, tick): Key, agent: Id, item: Id, d2: f32) -> Option<i128> {
    if agent < 0 || item < 0 || !d2.is_finite() || !(0.0..=24.0 * 24.0).contains(&d2) {
        return None;
    }
    // Round to millimetres. A stable draw only breaks ties. Leave room for
    // all the draws in an assignment to sum to less than one millimetre.
    let mm = libm::roundf(d2.sqrt() * 1000.) as i128;
    let mut h = blake3::Hasher::new();
    h.update(b"lich/floor/1");
    h.update(&seed.to_le_bytes());
    h.update(&tick.to_le_bytes());
    h.update(&agent.to_le_bytes());
    h.update(&item.to_le_bytes());
    let draw = u32::from_le_bytes(h.finalize().as_bytes()[..4].try_into().unwrap());
    Some((mm << 64) + i128::from(draw))
}

/// Shortest augmenting paths. An open item ends a path. An occupied one
/// costs the proposed distance minus its existing owner's travel, and that
/// owner must be offered another item. This maximizes the number equipped
/// before minimizing the total distance. No assumption that all items are
/// reachable, or that agents and items are equal in number.
fn assign(edges: &Costs) -> BTreeMap<Id, Id> {
    let mut free: BTreeSet<_> = edges.keys().map(|&(a, _)| a).collect();
    let mut held: BTreeMap<Id, (Id, i128)> = BTreeMap::new();
    while !free.is_empty() {
        let mut route: BTreeMap<Id, (i128, Option<(Id, Id)>)> =
            free.iter().map(|&id| (id, (0, None))).collect();
        let mut end = None;
        // Reverse edges can have negative cost. A shortest path never
        // needs to reassign the same current owner twice.
        for _ in 0..=held.len() {
            let mut changed = false;
            for (&(actor, item), &price) in edges {
                let Some(&(dist, _)) = route.get(&actor) else {
                    continue;
                };
                let bid = dist + price;
                if let Some(&(owner, old)) = held.get(&item) {
                    let next = bid - old;
                    if owner != actor && route.get(&owner).is_none_or(|&(known, _)| next < known) {
                        route.insert(owner, (next, Some((actor, item))));
                        changed = true;
                    }
                } else {
                    let available = (bid, actor, item);
                    if end.is_none_or(|prev| available < prev) {
                        end = Some(available)
                    }
                }
            }
            if !changed {
                break;
            }
        }
        let Some((_, mut who, mut item)) = end else {
            break;
        };
        loop {
            held.insert(item, (who, edges[&(who, item)]));
            match route[&who].1 {
                Some(step) => (who, item) = step,
                None => {
                    free.remove(&who);
                    break;
                }
            }
        }
    }
    held.into_iter()
        .map(|(item, (owner, _))| (owner, item))
        .collect()
}

struct Requests {
    key: Key,
    actors: BTreeMap<Id, Generation>,
    costs: Costs,
}
thread_local! {
    static PENDING:RefCell<Option<Requests>>=const{RefCell::new(None)};
    static GRANT:Cell<Option<(Generation,Id)>>=const{Cell::new(None)};
}
pub(super) struct Batch(Option<Requests>);
impl Drop for Batch {
    fn drop(&mut self) {
        PENDING.set(self.0.take());
    }
}
pub(crate) extern "C" fn gathering() -> bool {
    PENDING.with_borrow(Option::is_some)
}
pub(crate) fn offer(actor: Generation, id: Id, item: Id, distance: f32) {
    if actor == 0 {
        return;
    }
    PENDING.with_borrow_mut(|batch| {
        let Some(requests) = batch else { return };
        let Some(bid) = cost(requests.key, id, item, distance) else {
            return;
        };
        let generation = requests.actors.entry(id).or_insert(actor);
        if *generation != actor {
            // Reused slot inside the scene pass. Neither incarnation can
            // inherit the other one's proposal.
            *generation = 0;
        }
        requests
            .costs
            .entry((id, item))
            .and_modify(|old| *old = (*old).min(bid))
            .or_insert(bid);
    });
}
pub(crate) extern "C" fn granted(actor: *mut u8) -> i32 {
    if let Some((recipient, item)) = GRANT.get()
        && actor.addr() == recipient
    {
        GRANT.set(None);
        return item;
    }
    -1
}
struct Restore(Option<(Generation, Id)>);
impl Drop for Restore {
    fn drop(&mut self) {
        GRANT.set(self.0);
    }
}
impl Batch {
    pub(super) fn begin(key: Option<Key>) -> Self {
        Self(PENDING.replace(key.map(|key| Requests {
            key,
            actors: BTreeMap::new(),
            costs: Costs::new(),
        })))
    }
    pub(super) fn finish(
        self,
        present: impl Fn(Id, Generation) -> bool,
        mut deliver: impl FnMut(Id, Generation),
    ) {
        let Some(mut requests) = PENDING.take() else {
            return;
        };
        if requests.costs.is_empty() {
            return;
        }
        requests.costs.retain(|&(id, item), _| {
            !crate::Removals::contains(item) && present(id, requests.actors[&id])
        });
        let assignments = assign(&requests.costs);
        if std::env::var_os("LICH_TRACE_GEAR").is_some() {
            eprintln!(
                "Idle gear tick {}: {} choices, assignments {:?}",
                requests.key.1,
                requests.costs.len(),
                assignments
            );
        }
        for (id, item) in assignments {
            let actor = requests.actors[&id];
            if crate::Removals::contains(item) || !present(id, actor) {
                continue;
            }
            let _restore = Restore(GRANT.replace(Some((actor, item))));
            crate::random::grant(id, || deliver(id, actor));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flexible_bot_takes_a_detour_to_leave_the_only_reachable_item_for_its_ally() {
        let bids = Costs::from([((51, 1), 1), ((51, 2), 10), ((52, 1), 3)]);
        assert_eq!(assign(&bids), BTreeMap::from([(51, 2), (52, 1)]));
    }
    #[test]
    fn all_three_by_three_reachability_graphs_match_an_exhaustive_oracle() {
        fn exhaustive(edges: &Costs, who: i32, held: u32) -> (usize, i128) {
            if who == 3 {
                return (0, 0);
            }
            let mut best = exhaustive(edges, who + 1, held);
            for item in 0..3 {
                if held & (1 << item) == 0
                    && let Some(&price) = edges.get(&(who, item))
                {
                    let (n, value) = exhaustive(edges, who + 1, held | (1 << item));
                    best = best.max((n + 1, value - price));
                }
            }
            best
        }
        for mask in 0u32..512 {
            for seed in [0, 1, 7, 99] {
                let mut edges = Costs::new();
                for i in 0..9 {
                    if mask & (1 << i) != 0 {
                        let price = if seed == 0 {
                            0
                        } else {
                            cost(
                                (seed, 131),
                                i / 3,
                                i % 3,
                                ((i * 13 + mask as i32 * 5) % 17) as f32,
                            )
                            .unwrap()
                        };
                        edges.insert((i / 3, i % 3), price);
                    }
                }
                let assigned = assign(&edges);
                assert_eq!(
                    assigned.len(),
                    assigned.values().collect::<BTreeSet<_>>().len()
                );
                let sum = assigned.iter().map(|(&a, &i)| -edges[&(a, i)]).sum();
                assert_eq!(
                    (assigned.len(), sum),
                    exhaustive(&edges, 0, 0),
                    "mask {mask}, seed {seed}"
                );
            }
        }
    }
    #[test]
    fn same_tick_claims_ignore_callback_order_and_choose_the_closest() {
        let choose = |seed, order: &[(i32, f32)]| {
            let _scope = Batch::begin(Some((seed, 300)));
            for &(actor, d2) in order {
                offer(1, actor, 10, d2);
            }
            let batch = PENDING.take().unwrap();
            *assign(&batch.costs).keys().next().unwrap()
        };
        let mut winners = BTreeSet::new();
        for seed in 0..25 {
            let a = choose(seed, &[(2, 1.), (1, 1.), (1, 1.)]);
            assert_eq!(a, choose(seed, &[(1, 1.), (2, 1.)]));
            winners.insert(a);
            assert_eq!(choose(seed, &[(1, 1.05), (2, 1.), (3, f32::NAN)]), 2);
        }
        assert_eq!(winners, BTreeSet::from([1, 2]));
    }
    #[test]
    fn changed_incarnations_cannot_inherit_assignments() {
        let claims = Batch::begin(Some((11, 7)));
        offer(9, 1, 30, 1.);
        offer(10, 1, 30, 2.);
        offer(10, 1, 30, 2.);
        offer(12, 2, 40, 1.);
        let mut got = vec![];
        claims.finish(
            |id, tag| matches!((id, tag), (1, 10) | (2, 12)),
            |id, tag| {
                got.push((id, tag));
            },
        );
        assert_eq!(got, [(2, 12)]);
    }

    #[test]
    fn grant_is_consumed_once_by_the_intended_recipient() {
        let p = std::ptr::dangling_mut::<u8>();
        GRANT.set(Some((p.addr(), 300)));
        assert_eq!(granted(std::ptr::null_mut()), -1);
        assert_eq!(granted(p), 300);
        assert_eq!(granted(p), -1);
        assert!(!gathering());
        let _batch = Batch::begin(Some((55, 121)));
        {
            let _preview = Batch::begin(None);
            assert!(!gathering());
        }
        assert!(gathering());
    }
}
