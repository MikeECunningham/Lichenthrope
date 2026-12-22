//! Network lobby description. A host supplies a choice of installed map,
//! roster and rules. In contrast to an on-disk recording, an invitation
//! cannot supply campaign history, mod payloads, or local profile bindings.
use super::{Header, entry::Entry, match_setup::Room, tape};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Invite {
    level: String,
    layout: u32,
    mode: String,
    campaign: String,
    rules: Value,
    slots: Value,
    honour: bool,
    no_dialogues: bool,
}

impl Invite {
    pub fn from_menu(level: &str) -> Result<(Self, u8), String> {
        // SAFETY: the UI polls or starts a room only at the menu barrier.
        let (level, draft, honour) = unsafe { lichenthrope_game::timeline::invite(level)? };
        let (local, roster) = draft.roster.ok_or("This lobby has no local players.")?;
        let roster = Room::capture(local, &roster)?;
        let data = Self {
            level,
            layout: draft.layout,
            mode: draft.mode.ok_or("Select a game mode.")?,
            campaign: draft.campaign,
            rules: serde_json::from_slice(&draft.rules).map_err(|e| e.to_string())?,
            slots: roster.slots,
            honour,
            no_dialogues: super::environment::no_dialogues(),
        };
        data.validate()?;
        Ok((
            data,
            u8::try_from(local).map_err(|_| "Too many local players")?,
        ))
    }

    pub fn with_party(mut self, total: u32) -> Result<Self, String> {
        let teams = self.campaign.is_empty()
            && !matches!(
                self.mode.as_str(),
                "survival" | "sandbox" | "freeplay" | "arena" | "local"
            );
        self.slots = crate::lobby::command_slots(&self.slots, total, teams)?;
        if self.level.starts_with("@generate:") {
            let seats = self.slots["slots"]
                .as_array()
                .ok_or("Missing party slots")?;
            let sides = seats
                .iter()
                .filter_map(|r| r["team"].as_u64())
                .collect::<std::collections::BTreeSet<_>>();
            self.level =
                lichenthrope_game::timeline::generate_map(&self.level, seats.len(), sides.len())?;
        }
        Ok(self)
    }

    fn validate(&self) -> Result<(), String> {
        Self::validate_rules(&self.rules)
    }
    pub(super) fn validate_rules(value: &Value) -> Result<(), String> {
        // The game validates each configured value against the locally
        // registered schema before a room can be opened. Bound the document
        // and reject extra fields even earlier, on the transport worker.
        let Some(rules) = value.as_object() else {
            return Err("Invalid lobby options".into());
        };
        if rules.keys().any(|k| {
            !matches!(
                k.as_str(),
                "match"
                    | "preset"
                    | "join_character"
                    | "allow_pause"
                    | "force_teams"
                    | "host_teams"
                    | "build"
                    | "mode_settings"
            )
        }) || value["build"] != false
            || !value["match"].is_object()
            || !matches!(value["mode_settings"], Value::Null | Value::Object(_))
            || value["preset"]
                .as_str()
                .is_none_or(|p| p.len() > 128 || p.chars().any(char::is_control))
        {
            return Err("The host sent unsupported lobby options.".into());
        }
        Ok(())
    }

    pub fn header(self, humans: u32, seed: u32) -> Result<Header, String> {
        self.validate()?;
        if self.slots["allow_latecomers"] != false || self.slots["auto_admit"] != false {
            return Err("Command sessions require a fixed roster.".into());
        }
        let room = Room {
            humans,
            slots: self.slots,
            teams: false,
            settings: BTreeMap::new(),
            honour: self.honour,
        };
        let h = Header {
            level: self.level,
            seed,
            entry: Some(Entry::custom(
                self.campaign,
                self.mode,
                self.layout,
                self.rules,
                room,
            )),
            environment: None,
            level_history: Default::default(),
            witness: tape::WITNESS,
            no_dialogues: self.no_dialogues,
        };
        h.validate()?;
        Ok(h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn draft() -> Invite {
        let room = super::super::match_setup::Options::default().room(2);
        Invite {
            level: "Data/Levels/Test/A.xml".into(),
            mode: "survival".into(),
            layout: 1,
            campaign: String::new(),
            slots: room.slots,
            rules: json!({"build":false,"match":{},"preset":"Custom","mode_settings":{}}),
            honour: false,
            no_dialogues: false,
        }
    }
    #[test]
    fn command_invites_cannot_supply_history_profiles_or_asset_traversal() {
        let invite = draft();
        invite.clone().header(2, 4).unwrap();
        let mut data = serde_json::to_value(&invite).unwrap();
        data["session_mods"] = json!({});
        assert!(serde_json::from_value::<Invite>(data).is_err());
        let mut invalid = invite.clone();
        invalid.slots["slots"][0]["profile"] = json!("local-id");
        assert!(invalid.header(2, 4).is_err());
        let mut invalid = invite.clone();
        invalid.level = "Data/Levels/../secret.xml".into();
        assert!(invalid.header(2, 4).is_err());
        let mut invalid = invite.clone();
        invalid.rules["build"] = json!(true);
        assert!(invalid.header(2, 4).is_err());
        assert!(invite.header(3, 4).is_err());
    }
}
