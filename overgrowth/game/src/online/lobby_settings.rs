//! Online/lobby_settings from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/lobby_settings.rs"]
mod ffi;
mod catalog;
mod store;
use crate::json::jsoncpp::{Value, writer};
use crate::{Ptr, calls::with_text, text, view};

const LOBBY_SETTING_KEY: usize = 0;
const LOBBY_SETTING_MODES: usize = 96;
const LOBBY_SETTING_PLACEMENT: usize = 160;
const LOBBY_SETTING_CHOICES: usize = 192;
const LOBBY_SETTING_ALL_MODE_CHOICES: usize = 216;
const LOBBY_SETTING_DEFAULT_VALUE: usize = 224;
const LOBBY_SETTING_EVEN_TEAM_DEFAULT: usize = 228;
const LOBBY_SETTING_LIVE: usize = 232;
const MOD_INSTANCE_SESSION: usize = 0;
const SESSION_CONTRACT_LOBBY_SETTINGS: usize = 120;
const ONLINE_MODE_SETTINGS: usize = 5832;
const ONLINE_LOBBY_BUILD: usize = 6816;
const ONLINE_LOBBY_MODE: usize = 6824;
const PAIR_SECOND: usize = 32;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND_2: usize = 32;
const PAIR_FIRST_2: usize = 0;
const ONLINE_LOBBY_VARIANTS: usize = 5880;
const PAIR_SECOND_3: usize = 32;
const SELECTED_VARIANT_NAME: usize = 0;
const PAIR_FIRST_3: usize = 0;
const SELECTED_VARIANT_DESCRIPTION: usize = 32;

pub(super) const REROLL_WAVES: &str = "og-online-survival.randomize_retries";
const SURVIVAL: &[u8] = b"survival";
const SURVIVORS: &[u8] = b"wolfire_survivors";
const ARENA: &[u8] = b"com-wolfire-arena";
const LEGACY_FFA: &[u8] = b"og-online-deathmatch.ffa";
const TEAM_RULE: &[u8] = b"pvp.deathmatch.teams";

unsafe fn mode_key<'a>(online: Ptr) -> &'a [u8] {
    unsafe {
        if online.add(ONLINE_LOBBY_BUILD).cast::<bool>().read() {
            b"build"
        } else {
            text::bytes(online.add(ONLINE_LOBBY_MODE))
        }
    }
}

unsafe fn available(online: Ptr, modes: &[u8]) -> bool {
    unsafe {
        let mode = text::bytes(online.add(ONLINE_LOBBY_MODE));
        if online.add(ONLINE_LOBBY_BUILD).cast::<bool>().read() || mode.is_empty() {
            return false;
        }
        if modes.is_empty() {
            return true;
        }
        if ffi::online_is_competitive(online) {
            return catalog::includes(modes, mode, true);
        }
        let kind: &[u8] = if ffi::online_is_ctf(online) {
            b"ctf"
        } else if ffi::online_is_deathmatch(online) {
            b"deathmatch"
        } else if ffi::online_is_survival_mode(online) {
            let specific: &[u8] = if mode == SURVIVORS { SURVIVORS } else { b"survival_waves" };
            return catalog::includes(modes, SURVIVAL, false) || catalog::includes(modes, specific, false);
        } else if mode == ARENA {
            b"arena"
        } else if online_is_campaign_play_mode(online) {
            b"campaign"
        } else {
            b"sandbox"
        };
        catalog::includes(modes, kind, false)
    }
}

// Legacy saves may contain co-op settings in PvP. Keep them readable
// without applying their scaling or shop rules. Levels work in all play modes.
unsafe fn blocked(online: Ptr, key: &[u8]) -> bool {
    unsafe {
        catalog::cooperative(key)
            && !online_is_campaign_play_mode(online)
            && !ffi::online_is_survival_mode(online)
            && text::bytes(ffi::online_lobby_mode(online)) != ARENA
    }
}

// Convert legacy global switches only when no per-mode choice was saved.
unsafe fn initial_choice(key: &[u8], fallback: i32) -> i32 {
    use crate::internal::config::lookup;
    unsafe {
        match key {
            b"challenge_party" if !lookup::boolean("campaign_mp_scaling") => 0,
            b"challenge_armor" if !lookup::boolean("campaign_armor_scaling") => 0,
            b"challenge_weapons" if !lookup::boolean("campaign_weapon_scaling") => 0,
            b"challenge_ai" => {
                if lookup::boolean("campaign_ai_scaling") {
                    lookup::integer("campaign_ai_scaling_rate").clamp(0, 4)
                } else {
                    0
                }
            }
            _ => fallback,
        }
    }
}

pub(super) unsafe fn director_rates(online: Ptr) -> i32 {
    use crate::director::rates;
    let keys: [&[u8]; 8] = [
        b"challenge_ai",
        b"challenge_stats",
        b"challenge_armor",
        b"challenge_weapons",
        b"challenge_count",
        b"challenge_species",
        b"challenge_party",
        b"challenge_archetype",
    ];
    let mut curves = keys.map(|key| unsafe { get(online, key) });
    if unsafe { get(online, b"challenge_dynamic_archetype") } == 0 {
        curves[rates::ARCHETYPE] = 0;
    }
    rates::pack(curves)
}

pub(crate) unsafe fn get(online: Ptr, key: &[u8]) -> i32 {
    unsafe {
        if key == b"og-online-survival.continuous" {
            return i32::from(mode_key(online) == SURVIVORS);
        }
        if blocked(online, key) {
            return 0;
        }
        let Some(rule) = catalog::find(key) else {
            return 0;
        };
        let mode = mode_key(online);
        if key == b"progression_shop_anytime" && mode == SURVIVORS {
            return 1;
        }
        let optional = key == b"progression" && mode != ARENA
            && !ffi::online_is_survival_mode(online) && !online_is_campaign_play_mode(online);
        store::read(online, mode, key)
            .filter(|&value| rule.valid(value, mode))
            .unwrap_or_else(|| if optional { 0 } else { initial_choice(key, rule.fallback()) })
    }
}

pub(crate) unsafe fn change(online: Ptr, key: &[u8], value: i32, actor: u32) -> bool {
    unsafe {
        if blocked(online, key) {
            return false;
        }
        let actor = ffi::online_resolve_lobby_actor(online, actor);
        let Some(rule) = catalog::find(key) else {
            return false;
        };
        let mode = mode_key(online);
        if (!ffi::online_is_active(online) && !ffi::online_single_player_setup(online))
            || ffi::online_lobby_migration_busy(online)
            || !ffi::online_is_lobby_host(online, actor)
            || !rule.valid(value, mode)
            || !available(online, rule.modes)
            || (!ffi::online_lobby_waiting(online)
                && !ffi::online_single_player_setup(online)
                && !rule.live)
        {
            return false;
        }
        if ffi::online_is_client(online) {
            let mut request = Value::object();
            *request.member(b"action") = Value::string(b"mode_setting");
            *request.member(b"actor") = Value::unsigned(actor.into());
            *request.member(b"key") = Value::string(key);
            *request.member(b"value") = Value::integer(value);
            with_text(&writer::encode(&request, false), |payload| {
                ffi::online_submit_lobby_request(online, payload)
            });
            return true;
        }

        let conflicting = if key == TEAM_RULE {
            Some(LEGACY_FFA)
        } else if key == LEGACY_FFA {
            Some(TEAM_RULE)
        } else {
            None
        };
        if conflicting.is_none() && get(online, key) == value {
            return true;
        }
        if rule.placement == b"difficulty" {
            ffi::online_before_challenge_rate_change(online);
        }
        store::write(online, mode, key, value, conflicting);
        store::select(online, mode, b"Custom", b"");
        ffi::online_broadcast_lobby(online);
        true
    }
}

// Online::NewLobbySeed
pub(crate) unsafe extern "C" fn online_new_lobby_seed(previous: i32) -> i32 {
    crate::random::games::lobby_seed(previous)
}

pub(super) unsafe fn roll_survival_seed(online: Ptr, retry: bool) -> bool {
    unsafe {
        if !ffi::online_is_hosting(online)
            || !ffi::online_is_survival_mode(online)
            || get(online, REROLL_WAVES.as_bytes()) == 0
        {
            return false;
        }
        // A linked retry has a recorded command. Returning to the lobby
        // always draws from the host's separate lobby stream.
        let previous = get(online, b"survival_seed");
        let recorded = if retry {
            crate::timeline::retry::wave_seed(previous)
        } else {
            None
        };
        let seed = recorded.unwrap_or_else(|| online_new_lobby_seed(previous));
        store::write(online, mode_key(online), b"survival_seed", seed, None);
        true
    }
}

pub(crate) unsafe extern "C" fn online_roll_survival_retry_seed(online: Ptr) {
    unsafe {
        if roll_survival_seed(online, true) {
            ffi::online_broadcast_lobby(online);
        }
    }
}

// Online::InitializeLobbySeeds
pub(crate) unsafe extern "C" fn online_initialize_lobby_seeds(online: Ptr) {
    unsafe {
        let mode = mode_key(online);
        // Declaration order is observable here. Draw exactly once for each
        // missing seed, even if two providers name the same setting.
        for rule in catalog::seed_keys() {
            if available(online, rule.modes) && store::read(online, mode, rule.key).is_none() {
                store::write(online, mode, rule.key, online_new_lobby_seed(-1), None);
            }
        }
    }
}

// Online::IsCampaignPlayMode
pub(crate) unsafe extern "C" fn online_is_campaign_play_mode(online: Ptr) -> bool {
    unsafe {
        let campaign = text::bytes(ffi::online_lobby_campaign(online));
        let mode = text::bytes(ffi::online_lobby_mode(online));
        !campaign.is_empty()
            && mode != ARENA
            && mode != b"sandbox"
            && campaign != b"com-wolfire-sandbox-levels"
            && !ffi::online_lobby_build(online)
    }
}

// Online::ModeSettingsKey
pub(crate) unsafe extern "C" fn online_mode_settings_key(output: Ptr, online: Ptr) -> Ptr {
    unsafe {
        let mode = mode_key(online);
        text::from_bytes(output, mode.as_ptr().cast_mut(), mode.len() as u64);
    }
    output
}

// Online::ModeSettingAvailable
pub(crate) unsafe extern "C" fn online_mode_setting_available(online: Ptr, modes: Ptr) -> bool {
    unsafe { available(online, text::bytes(modes)) }
}

// Online::LobbyModeSettings
pub(crate) unsafe fn online_lobby_mode_settings(online: Ptr) -> Value {
    // SAFETY: the lobby owner holds the two settings maps for this call.
    unsafe { store::snapshot(online) }
}

// Online::ReceiveLobbyModeSettings
pub(crate) unsafe extern "C" fn online_receive_lobby_mode_settings(
    online: Ptr,
    modes: Ptr,
    validate_only: bool,
) -> bool {
    unsafe { store::receive(online, &*modes.cast::<Value>(), validate_only) }
}

// Online::ModeSetting
pub(crate) unsafe extern "C" fn online_mode_setting(online: Ptr, key: Ptr) -> i32 {
    unsafe { get(online, text::bytes(key)) }
}

// Online::SetModeSetting
pub(crate) unsafe extern "C" fn online_set_mode_setting(
    online: Ptr,
    key: Ptr,
    value: i32,
    actor: u32,
) -> bool {
    unsafe { change(online, text::bytes(key), value, actor) }
}

// Mods may append Survival-only choices after the general set.
pub(crate) unsafe extern "C" fn choice_count(this: Ptr, survival: bool) -> u64 {
    unsafe {
        if survival {
            view::elements::<32>(this.add(LOBBY_SETTING_CHOICES)).len()
        } else {
            this.add(LOBBY_SETTING_ALL_MODE_CHOICES)
                .cast::<u64>()
                .read_unaligned()
        }
    }
}
