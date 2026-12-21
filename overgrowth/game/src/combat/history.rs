// SPDX-License-Identifier: Apache-2.0
//! AttackHistory from Source/Objects/movementobject.cpp, Wolfire Games LLC.
//! One actor owns its memory. An attack query just borrows the asset path,
//! including when checking a move the actor hasn't tried before.
#![forbid(unsafe_code)]

use crate::internal::name_hash::djb2;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct AttackHistory {
    last: Option<(f32, Attack)>,
    // Use canonical path order for floating-point sums. Asset addresses
    // change across loads and may differ between peers.
    transitions: BTreeMap<u64, BTreeMap<Vec<u8>, f32>>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Attack {
    name: Vec<u8>,
    height: i32,
    direction: i32,
}

#[derive(Clone, Copy)]
pub(crate) struct Move<'a> {
    path: &'a [u8],
    height: i32,
    direction: i32,
}

impl<'a> Move<'a> {
    pub(crate) fn new(path: &'a [u8], height: i32, direction: i32, mirror: bool) -> Self {
        let direction = match (direction, mirror) {
            (0, true) => 2,
            (2, true) => 0,
            (n, _) => n,
        };
        Self {
            path,
            height,
            direction,
        }
    }
}

impl AttackHistory {
    pub(crate) fn empty(&self) -> bool {
        self.last.is_none()
    }

    pub(crate) fn add(&mut self, time: f32, attack: Move<'_>) {
        if let Some((at, prev)) = &self.last
            && *at > time - 2.0
        {
            self.transitions.retain(|_, row| {
                row.retain(|_, weight| {
                    *weight = *weight * 0.9 - 0.05;
                    *weight > 0.
                });
                !row.is_empty()
            });
            let row = self.transitions.entry(djb2(&prev.name)).or_default();
            if let Some(weight) = row.get_mut(attack.path) {
                *weight += 1.;
            } else {
                row.insert(attack.path.to_vec(), 1.);
            }
        }
        let (at, last) = self.last.get_or_insert_with(|| {
            (
                time,
                Attack {
                    name: Vec::new(),
                    height: attack.height,
                    direction: attack.direction,
                },
            )
        });
        *at = time;
        last.name.clear();
        last.name.extend_from_slice(attack.path);
        last.height = attack.height;
        last.direction = attack.direction;
    }

    pub(crate) fn check(&self, time: f32, attack: Move<'_>) -> f32 {
        let Some((at, prev)) = &self.last else {
            return 0.5;
        };
        let mut similarity = 0.5;
        for (x, y) in [
            (prev.height, attack.height),
            (prev.direction, attack.direction),
        ] {
            if x == y {
                similarity += 0.15
            } else if matches!((x, y), (0, 2) | (2, 0)) {
                similarity -= 0.15
            }
        }
        if prev.name == attack.path {
            similarity += 0.15
        } else {
            similarity -= 0.15
        }
        if *at > time - 2.0
            && let Some(row) = self.transitions.get(&djb2(&prev.name))
            && let Some(&weight) = row.get(attack.path)
        {
            let total: f32 = row.values().copied().sum();
            similarity += (1. - similarity) * (weight / total);
        }
        similarity
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn similarity_matches_original_mirror_height_and_time_boundary() {
        let mut h = AttackHistory::default();
        let x = Move::new(b"a", 0, 0, false);
        let y = Move::new(b"b", 2, 0, true);
        assert_eq!(h.check(0., x), 0.5);
        h.add(0., x);
        let unlikely = h.check(1., y);
        assert!((unlikely - 0.05).abs() < 1e-6);
        assert_eq!(h.check(1., x).to_bits(), 0.9499999f32.to_bits());
        h.add(1., y);
        h.add(1.75, x);
        assert_eq!(h.check(3.749, y), 1.);
        assert_eq!(h.check(3.75, y), unlikely);
    }

    #[test]
    fn history_follows_the_actor_and_checks_cannot_train_it() {
        let mut history = AttackHistory::default();
        let first = Move::new(b"right", 1, 0, false);
        let second = Move::new(b"left", 1, 2, false);
        for i in 0..45 {
            history.add(i as f32, if i % 2 == 0 { first } else { second });
        }
        let saved = std::mem::take(&mut history);
        assert!(history.empty());
        assert_eq!(history.check(45., second), 0.5);
        assert_eq!(saved.check(45., second), 1.);
        assert_eq!(saved.check(45., second), 1.);
        assert_eq!(saved.transitions.len(), 2);
    }
}
