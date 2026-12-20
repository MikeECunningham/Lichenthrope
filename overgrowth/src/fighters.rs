//! Gameplay components for the live scene. The bridge maps legacy instance
//! handles to Bevy entities. A handle is an opaque lookup key only, never
//! part of simulation ordering, a checkpoint, a packet, or a random seed.
//! The loader and scene threads can create and retire entities independently.
use crate::{
    file_hash::djb2,
    host_abi::{Handle, Text},
};
use bevy_ecs::prelude::{Component, Entity, World};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    sync::{LazyLock, Mutex},
};

#[derive(Default)]
struct Actors {
    world: World,
    handles: BTreeMap<usize, Entity>,
}
static SCENE: LazyLock<Mutex<Actors>> = LazyLock::new(Default::default);

fn with_history<T>(id: Handle, f: impl FnOnce(&mut AttackHistory) -> T) -> T {
    let mut scene = SCENE.lock().expect("fighter state");
    let Actors { world, handles } = &mut *scene;
    let entity = *handles
        .entry(id as usize)
        .or_insert_with(|| world.spawn(AttackHistory::default()).id());
    f(&mut world
        .get_mut::<AttackHistory>(entity)
        .expect("live fighter"))
}
#[unsafe(no_mangle)]
extern "C" fn lich_forget_fighter(id: Handle) {
    let mut scene = SCENE.lock().expect("fighter state");
    if let Some(entity) = scene.handles.remove(&(id as usize)) {
        scene.world.despawn(entity);
    }
}

// AttackHistory, ported from Source/Objects/movementobject.cpp.
// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize, Component)]
pub(crate) struct AttackHistory {
    last: Option<(f32, Attack)>,
    // The original inner map compares AssetRef by address. Resolve the
    // canonical asset path once and sum weights in that path order instead.
    transitions: BTreeMap<u64, BTreeMap<Vec<u8>, f32>>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Attack {
    name: Vec<u8>,
    height: i32,
    direction: i32,
}
impl Attack {
    fn new(path: &[u8], height: i32, direction: i32, mirror: bool) -> Self {
        let direction = match (direction, mirror) {
            (0, true) => 2,
            (2, true) => 0,
            (n, _) => n,
        };
        Self {
            name: path.to_vec(),
            height,
            direction,
        }
    }
}
impl AttackHistory {
    fn add(&mut self, time: f32, attack: Attack) {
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
            *self
                .transitions
                .entry(djb2(&prev.name))
                .or_default()
                .entry(attack.name.clone())
                .or_default() += 1.;
        }
        self.last = Some((time, attack));
    }
    fn check(&self, time: f32, attack: &Attack) -> f32 {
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
        if prev.name == attack.name {
            similarity += 0.15
        } else {
            similarity -= 0.15
        }
        if *at > time - 2.0
            && let Some(row) = self.transitions.get(&djb2(&prev.name))
            && let Some(&weight) = row.get(&attack.name)
        {
            let total: f32 = row.values().copied().sum();
            similarity += (1. - similarity) * (weight / total);
        }
        similarity
    }
}
pub(crate) fn capture(handle: Handle) -> AttackHistory {
    let scene = SCENE.lock().expect("fighter state");
    scene
        .handles
        .get(&(handle as usize))
        .and_then(|&e| scene.world.get::<AttackHistory>(e))
        .cloned()
        .unwrap_or_default()
}
pub(crate) fn replace(handle: Handle, state: AttackHistory) {
    if state.last.is_none() {
        lich_forget_fighter(handle)
    } else {
        with_history(handle, |history| *history = state)
    }
}
#[unsafe(no_mangle)]
extern "C" fn lich_attack_recorded(id: Handle) -> bool {
    SCENE
        .lock()
        .expect("fighter state")
        .handles
        .contains_key(&(id as usize))
}
#[unsafe(no_mangle)]
extern "C" fn lich_attack_history(
    id: Handle,
    add: bool,
    time: f32,
    path: &Text,
    height: i32,
    direction: i32,
    mirror: bool,
) -> f32 {
    let attack = Attack::new(path.bytes(), height, direction, mirror);
    with_history(id, |state| {
        if add {
            state.add(time, attack);
            0.
        } else {
            state.check(time, &attack)
        }
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn similarity_matches_original_mirror_height_and_time_boundary() {
        let mut h = AttackHistory::default();
        let x = Attack::new(b"a", 0, 0, false);
        let y = Attack::new(b"b", 2, 0, true);
        assert_eq!(h.check(0., &x), 0.5);
        h.add(0., x.clone());
        let unlikely = h.check(1., &y);
        assert!((unlikely - 0.05).abs() < 1e-6);
        assert_eq!(h.check(1., &x).to_bits(), 0.9499999f32.to_bits());
        h.add(1., y.clone());
        h.add(1.75, x);
        assert_eq!(h.check(3.749, &y), 1.);
        assert_eq!(h.check(3.75, &y), unlikely);
    }
    #[test]
    fn sequences_survive_restore_and_actor_address_reuse() {
        let mut a = 0u64;
        let id = std::ptr::from_mut(&mut a).cast();
        let first = Attack::new(b"right", 1, 0, false);
        let second = Attack::new(b"left", 1, 2, false);
        with_history(id, |history| {
            for i in 0..45 {
                history.add(
                    i as f32,
                    if i % 2 == 0 {
                        first.clone()
                    } else {
                        second.clone()
                    },
                );
            }
        });
        let saved = rmp_serde::to_vec(&capture(id)).unwrap();
        lich_forget_fighter(id);
        assert_eq!(capture(id).last, None);
        replace(id, rmp_serde::from_slice(&saved).unwrap());
        assert_eq!(capture(id).check(45., &second), 1.);
        lich_forget_fighter(id);
        assert!(!lich_attack_recorded(id));
    }
}
