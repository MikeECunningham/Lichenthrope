//! Overhaul tuning belongs to the host and to the recorded simulation.
//! Keep this order stable for checkpoints. Exclude diagnostic settings.
//! SPDX-License-Identifier: Apache-2.0
use std::ffi::CStr;

pub const FLAGS: [&CStr; 32] = [
    c"aio_personality",
    c"aio_adapt",
    c"aio_tempo",
    c"aio_breath",
    c"aio_momentum",
    c"aio_footwork",
    c"aio_combat_sense",
    c"aio_bind_attack",
    c"aio_judge_exchange",
    c"aio_weapon_sense",
    c"aio_weapon_judgment",
    c"aio_exit_judgment",
    c"aio_learn_habits",
    c"aio_condition",
    c"aio_standing_kicks",
    c"aio_air_judgment",
    c"aio_chaser_kick",
    c"aio_bait",
    c"aio_hop_pursuit",
    c"aio_rolls",
    c"aio_fast_getup",
    c"aio_escape_jumps",
    c"aio_terrain",
    c"aio_crouch",
    c"aio_wall_moves",
    c"aio_ledges",
    c"aio_group_tactics",
    c"aio_team",
    c"aio_team_roles",
    c"aio_cohesion",
    c"aio_morale",
    c"aio_ally_cries",
];
pub const SCALES: [&CStr; 5] = [
    c"aio_skill_spread",
    c"aio_jump_kicks",
    c"aio_air_combat",
    c"aio_throwing",
    c"aio_feints",
];

pub(crate) fn keys() -> impl Iterator<Item = &'static CStr> {
    [c"insane_ai"].into_iter().chain(FLAGS).chain(SCALES)
}

pub(crate) fn contains(key: &[u8]) -> bool {
    key == b"insane_ai" || key.starts_with(b"aio_") && keys().any(|k| k.to_bytes() == key)
}

pub fn ceiling(key: &[u8]) -> Option<f32> {
    SCALES
        .iter()
        .position(|k| k.to_bytes() == key)
        .map(|pos| if pos == 0 { 1.0 } else { 2.0 })
}

use crate::{Ptr, calls::with_text, objects::movementobject as actor};

/// Read and update only the variables installed by the stock character.
/// Custom Workshop controller scripts need not expose these hooks.
///
/// Safety: the caller holds a live MovementObject with a bound script context
/// on the simulation thread. The temporary name never escapes the call.
pub(crate) unsafe fn read(body: Ptr, name: &[u8]) -> Option<i32> {
    unsafe {
        with_text(name, |key| {
            actor::movement_object_as_has_var(body, key)
                .then(|| actor::movement_object_as_get_int_var(body, key))
        })
    }
}

pub(crate) unsafe fn install(body: Ptr, name: &[u8], value: i32) {
    unsafe {
        with_text(name, |key| {
            if actor::movement_object_as_has_var(body, key)
                && actor::movement_object_as_get_int_var(body, key) != value
            {
                actor::movement_object_as_set_int_var(body, key, value);
            }
        });
    }
}
