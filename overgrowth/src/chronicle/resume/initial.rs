//! Verification for a new guest who has no copy of the initial game.
//! Boot from installed rules. A fresh setup may contain provider versions,
//! empty publications and the opaque award deduplication nonce. Never send
//! checkpoint bytes, private mod state or a player's campaign save.
use super::{Header, Point};
use lichenthrope_game::timeline::PROGRESSION_RUN_VERSION;
use serde_json::{Value, json};

fn neutral(provider: &str, publication: &Value) -> bool {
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
                if !id
                    .strip_prefix("commands-")
                    .is_some_and(|n| blake3::Hash::from_hex(n).is_ok())
                {
                    return false;
                }
                json!({
                    "attempt":0, "checkpoints":[], "completed_rounds":0, "final":false,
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

pub(super) fn validate(point: Point, header: &Header) -> Result<(), String> {
    const LOCAL: &str = "This chapter has prior campaign or mod progress. Join from a computer with the matching recording.";
    header.validate()?;
    let bytes = rmp_serde::to_vec(header).map_err(|e| e.to_string())?;
    if *blake3::hash(&bytes).as_bytes() != point.header || header.environment.is_none() {
        return Err("The host changed the recorded setup.".into());
    }
    let entry = header.entry.as_ref().ok_or(LOCAL)?;
    let room = entry.room.as_ref().ok_or(LOCAL)?;
    if !header.level_history.is_empty()
        || room.humans != point.players
        || room.honour
        || room.teams
        || !room.settings.is_empty()
        || room.slots["allow_latecomers"] != false
        || room.slots["auto_admit"] != false
    {
        return Err(LOCAL.into());
    }
    let (rules, mods, initial) = entry.public_start();
    super::Invite::validate_rules(rules)?;
    if !initial
        || !mods
            .as_object()
            .is_some_and(|items| items.iter().all(|(k, v)| neutral(k, v)))
    {
        return Err(LOCAL.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn providers_cannot_publish_arbitrary_runtime_state_to_new_guests() {
        let mut entry = json!({"data":{},"version":"1"});
        assert!(neutral("custom", &entry));
        entry["data"]["secret"] = json!("saved");
        assert!(!neutral("custom", &entry));
        entry["data"] = json!({});
        entry["runtime"] = json!({});
        assert!(!neutral("custom", &entry));
        assert!(!neutral("og-online-scaling", &entry));
        assert!(!neutral("og-online-progression", &entry));
    }
}
