//! Object identifiers are allocated in description order. A group's children
//! and links must agree on the entire translation before any object is made.
// SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
use std::collections::{BTreeMap, BTreeSet};

/// The host preserves just-restored IDs. Reserve every such ID before
/// choosing fresh ones, even when a restored child follows a new object.
pub(super) fn host(
    ids: &[i32],
    removed: &BTreeSet<i32>,
    occupied: impl Fn(i32) -> bool,
) -> BTreeMap<i32, i32> {
    let mut map: BTreeMap<_, _> = ids
        .iter()
        .copied()
        .filter(|&id| removed.contains(&id) && !occupied(id))
        .map(|id| (id, id))
        .collect();
    let mut next = (1..).filter(|id| !map.contains_key(id) && !occupied(*id));
    let mut fresh = BTreeMap::new();
    for &id in ids {
        if !map.contains_key(&id) {
            fresh
                .entry(id)
                .or_insert_with(|| next.next().expect("available scene ID"));
        }
    }
    map.append(&mut fresh);
    map
}

/// A guest must not give a colliding object the ID of a later object in
/// this same description. Existing links outside the group stay online IDs.
pub(super) fn guest(ids: &[i32], occupied: impl Fn(i32) -> bool) -> BTreeMap<i32, i32> {
    let reserved = ids.iter().copied().collect::<BTreeSet<_>>();
    let mut next = (1..).filter(|id| !reserved.contains(id) && !occupied(*id));
    let mut map = BTreeMap::new();
    for &id in ids {
        map.entry(id).or_insert_with(|| {
            if occupied(id) {
                next.next().expect("available scene ID")
            } else {
                id
            }
        });
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restore_and_reparent_reserve_child_ids_first() {
        let removed = BTreeSet::from([2, 5]);
        let map = host(&[77, 2, 9, 5, 9], &removed, |id| matches!(id, 1 | 5));
        assert_eq!(map, BTreeMap::from([(77, 3), (2, 2), (9, 4), (5, 6)]));
    }
    #[test]
    fn guest_conflicts_do_not_steal_child_ids() {
        let map = guest(&[29, 2, 9, 4, 29], |id| matches!(id, 1 | 9 | 29));
        assert_eq!(map, BTreeMap::from([(29, 3), (2, 2), (9, 5), (4, 4)]));
    }
    #[test]
    fn allocation_matches_first_free_search_on_groups() {
        for n in 0..39 {
            let ids: Vec<_> = (0..n).map(|i| 1 + (i * 17) % 47).collect();
            let removed: BTreeSet<_> = ids.iter().copied().filter(|i| i % 3 == 0).collect();
            let occupied = |id| id % 5 == 2;
            for is_host in [true, false] {
                let mut expected = BTreeMap::new();
                let mut reserved = BTreeSet::new();
                for &id in &ids {
                    if !is_host || removed.contains(&id) {
                        reserved.insert(id);
                    }
                    if (!is_host || removed.contains(&id)) && !occupied(id) {
                        expected.insert(id, id);
                    }
                }
                if is_host {
                    reserved.retain(|&i| !occupied(i));
                }
                for &id in &ids {
                    expected.entry(id).or_insert_with(|| {
                        let free = (1..)
                            .find(|i| !occupied(*i) && !reserved.contains(i))
                            .unwrap();
                        reserved.insert(free);
                        free
                    });
                }
                let got = if is_host {
                    host(&ids, &removed, occupied)
                } else {
                    guest(&ids, occupied)
                };
                assert_eq!(got, expected);
            }
        }
    }
}
