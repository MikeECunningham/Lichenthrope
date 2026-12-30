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

// Expert and Insane have the same numeric difficulty. Use the host's
// recorded switch, never an enemy's scaled difficulty, on the game thread.
pub(crate) unsafe fn enabled() -> bool {
    unsafe { crate::internal::config::lookup::boolean("insane_ai") }
}

/// Dynamic archetype is a host mode rule. Only the simulation thread
/// consults it. Planning itself stays independent of the engine.
pub(crate) unsafe extern "C" fn director_ceiling() -> i32 {
    unsafe {
        let online = crate::services::online_instance();
        if !crate::online::challenge_runtime::online_difficulty_scaling_enabled(online)
            || crate::online::lobby_settings::get(online, b"challenge_dynamic_archetype") == 0
        {
            return crate::director::FIXED;
        }
        let preset = crate::internal::config::lookup::float("game_difficulty");
        if enabled() {
            crate::director::INSANE
        } else if preset >= 1.0 {
            2
        } else if preset >= 0.5 {
            1
        } else {
            0
        }
    }
}

pub(crate) unsafe fn world_speed(configured: f32) -> f32 {
    if configured == 0.8 && unsafe { director_ceiling() } == 0 {
        1.0
    } else {
        configured
    }
}

pub(crate) unsafe extern "C" fn director_options() -> i32 {
    let mask = crate::director::allowed_options(unsafe { enabled() });
    if unsafe { director_ceiling() } > 0 {
        mask | (1 << crate::director::ARCHETYPE)
    } else {
        mask
    }
}

pub(crate) unsafe extern "C" fn active_plan(plan: i64) -> i64 {
    unsafe { crate::director::constrain(plan, director_ceiling(), enabled()) }
}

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
