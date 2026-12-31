//! Verification for a new guest who has no copy of the initial game.
//! Boot from installed rules. A fresh setup may contain provider versions,
//! empty publications and the opaque award deduplication nonce. Never send
//! checkpoint bytes, private mod state or a player's campaign save.
use super::{Header, Point, Transfer};
use lichenthrope_game::timeline::PROGRESSION_RUN_VERSION;
use serde_json::{Value, json};

fn run_nonce(value: &str, scope: Transfer) -> bool {
    // Local matches use a timestamp and sequence. Both are machine-generated
    // integers, never profile names or bindings.
    if let Some(id) = value.strip_prefix("commands-") {
        return blake3::Hash::from_hex(id).is_ok();
    }
    scope != Transfer::Initial
        && value.split_once('-').is_some_and(|(stamp, serial)| {
            let decimal =
                |s: &str| s.bytes().all(|b| b.is_ascii_digit()) && s.parse::<u64>().is_ok();
            decimal(stamp) && decimal(serial)
        })
}

fn neutral(provider: &str, publication: &Value, scope: Transfer) -> bool {
    let Some(version) = publication["version"].as_str() else {
        return false;
    };
    if version.len() > 128 || version.chars().any(char::is_control) {
        return false;
    }
    let mut expected = json!({"version":version,"data":{}});
    if let Some(state) = publication.get("runtime") {
        expected["runtime"] = match provider {
            "og-online-scaling" => json!({
                "combat_serial":0, "completions":[], "encounter":"", "encounters":{},
                "foes":[], "level":"", "loop":0, "pressure":0,"seconds":0,
                "version":2, "wipe_latched":false, "wipe_serial":0, "wipes":[]
            }),
            "og-online-progression" => {
                let Some(id) = state["profile_run"].as_str() else {
                    return false;
                };
                if !run_nonce(id, scope) {
                    return false;
                }
                // Progression starts at zero. NewWorld runs ResetAttempt
                // once if enabled, before the initial commands are captured.
                let Some(attempt @ 0..=1) = state["attempt"].as_u64() else {
                    return false;
                };
                json!({
                    "attempt":attempt, "checkpoints":[], "completed_rounds":0, "final":false,
                    "loop":false, "match_completed":false, "ms_left":-1, "open":false,
                    "players":[], "profile_completion":0, "profile_event":"",
                    "profile_run":id, "ready":[], "reward_generation":0,
                    "round_completed":false, "shop":0, "teams":[],
                    "v":PROGRESSION_RUN_VERSION, "xp_scales":[]
                })
            }
            _ => return false,
        };
    }
    *publication == expected
}

// A campaign playing through a lobby owns an isolated progress file. Only
// built-in session providers may carry state to the next map. The engine
// validates their complete schemas against the mounted rules before launch.
fn shared(provider: &str, publication: &Value, scope: Transfer) -> bool {
    let Some(state) = publication.get("runtime") else {
        return neutral(provider, publication, scope);
    };
    if publication
        .as_object()
        .is_none_or(|fields| fields.len() != 3)
        || !neutral(
            provider,
            &json!({"version":publication["version"], "data":publication["data"]}),
            scope,
        )
    {
        return false;
    }
    match provider {
        "og-online-scaling" => state["version"] == 2,
        "og-online-progression" => {
            state["v"] == PROGRESSION_RUN_VERSION
                && state["profile_run"]
                    .as_str()
                    .is_some_and(|s| run_nonce(s, scope))
        }
        _ => false,
    }
}

pub(super) fn validate(point: Point, header: &Header, scope: Transfer) -> Result<(), String> {
    const LOCAL: &str = "This chapter has prior campaign or mod progress. Join from a computer with the matching replay.";
    header.validate()?;
    let bytes = rmp_serde::to_vec(header).map_err(|e| e.to_string())?;
    if *blake3::hash(&bytes).as_bytes() != point.header || header.environment.is_none() {
        return Err("The host changed the recorded setup.".into());
    }
    let entry = header.entry.as_ref().ok_or(LOCAL)?;
    let room = entry.room.as_ref().ok_or(LOCAL)?;
    if !header.level_history.is_empty()
        || room.humans > point.players
        || point.players > 32
        || room.honour
        || room.teams
        || !room.settings.is_empty()
        || (scope == Transfer::Initial
            && (room.slots["allow_latecomers"] != false || room.slots["auto_admit"] != false))
    {
        return Err(LOCAL.into());
    }
    let (rules, mods, initial) = entry.public_start();
    super::Invite::validate_rules(rules)?;
    let chapter = scope == Transfer::Live && !initial && entry.shared_chapter();
    let allowed = if chapter { shared } else { neutral };
    if !initial && !chapter {
        return Err(LOCAL.into());
    }
    for (provider, state) in mods.as_object().ok_or(LOCAL)? {
        if !allowed(provider, state, scope) {
            return Err(format!(
                "Cannot share the initial state of {provider}. {LOCAL}"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_nonces_are_limited_to_a_running_host_opening_a_game() {
        assert!(run_nonce("12345678-1", Transfer::OpenLocal));
        assert!(run_nonce("12345678-1", Transfer::Live));
        assert!(!run_nonce("12345678-1", Transfer::Initial));
        assert!(!run_nonce("name-1", Transfer::Live));
        assert!(!run_nonce("100-200-3", Transfer::Live));
    }
    #[test]
    fn a_fresh_progression_world_is_shareable_before_and_after_setup() {
        let provider = "og-online-progression";
        let mut entry = json!({
            "data":{}, "version":"12",
            "runtime":{
                "attempt":0, "checkpoints":[], "completed_rounds":0, "final":false,
                "loop":false, "match_completed":false, "ms_left":-1, "open":false,
                "players":[], "profile_completion":0, "profile_event":"",
                "profile_run":format!("commands-{}", "a".repeat(64)), "ready":[],
                "reward_generation":0, "round_completed":false, "shop":0, "teams":[],
                "v":PROGRESSION_RUN_VERSION, "xp_scales":[]
            }
        });
        for scope in [Transfer::Live, Transfer::Initial, Transfer::OpenLocal] {
            for attempt in [0, 1, 2] {
                entry["runtime"]["attempt"] = json!(attempt);
                assert_eq!(neutral(provider, &entry, scope), attempt < 2);
            }
        }
        entry["runtime"]["attempt"] = json!(1);
        entry["runtime"]["players"] = json!([{"coins": 500}]);
        assert!(!neutral(provider, &entry, Transfer::Live));
    }

    #[test]
    fn providers_cannot_publish_arbitrary_runtime_state_to_new_guests() {
        let mut entry = json!({"data":{},"version":"1"});
        assert!(neutral("custom", &entry, Transfer::Initial));
        entry["data"]["secret"] = json!("saved");
        assert!(!neutral("custom", &entry, Transfer::Initial));
        entry["data"] = json!({});
        entry["runtime"] = json!({});
        assert!(!neutral("custom", &entry, Transfer::Initial));
        assert!(!neutral("og-online-scaling", &entry, Transfer::Initial));
        assert!(!neutral("og-online-progression", &entry, Transfer::Initial));
        assert!(!shared("custom", &entry, Transfer::Initial));
        entry["runtime"] = json!({"version":2,"completions":["one"]});
        assert!(!neutral("og-online-scaling", &entry, Transfer::Initial));
        assert!(shared("og-online-scaling", &entry, Transfer::Live));
        entry["data"] = json!({"profile":"private"});
        assert!(!shared("og-online-scaling", &entry, Transfer::Live));
    }
}
