//! Local command match builder. A roster in a command tape has neutral,
//! reproducible identity. It never includes persistent profile keys.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Options {
    pub mode: Option<String>,
    pub players: Option<u32>,
    pub bots: Option<u32>,
    pub teams: Option<u32>,
    pub layout: Option<u32>,
    pub settings: BTreeMap<String, i32>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Room {
    pub slots: Value,
    pub humans: u32,
    #[serde(default)]
    pub honour: bool,
    pub teams: bool,
    pub settings: BTreeMap<String, i32>,
}

impl Options {
    pub fn setting(&mut self, arg: &str) -> Result<(), String> {
        let (name, value) = arg
            .split_once('=')
            .ok_or("Expected a mode setting KEY=INTEGER")?;
        let value = value
            .parse()
            .map_err(|_| "Expected an integer mode setting")?;
        if self.settings.insert(name.into(), value).is_some() {
            return Err(format!("Repeated mode setting {name}"));
        }
        Ok(())
    }
    pub fn validate(&self, linked: bool, replay: bool) -> Result<(), String> {
        if self.mode.is_none() {
            if self.players.is_some()
                || self.bots.is_some()
                || self.teams.is_some()
                || self.layout.is_some()
                || !self.settings.is_empty()
            {
                return Err("Match options require --match MODE".into());
            }
        } else if replay || (linked && self.players.is_some()) {
            return Err("The recording or command link already defines the players".into());
        }
        if self.bots.is_some_and(|n| n > 64)
            || self.players.is_some_and(|n| !(1..=32).contains(&n))
            || self.teams.is_some_and(|n| !(1..=32).contains(&n))
        {
            return Err("Use 1..=32 players, 0..=64 bots and 1..=32 teams".into());
        }
        Ok(())
    }
    pub fn room(&self, humans: u32) -> Room {
        let count = self.bots.unwrap_or(0) + humans;
        let teams = self.teams.unwrap_or_else(|| {
            if matches!(
                self.mode.as_deref(),
                Some("survival" | "wolfire_survivors" | "sandbox" | "freeplay")
            ) || self
                .mode
                .as_deref()
                .is_some_and(|m| m.ends_with("-campaign"))
            {
                1
            } else {
                2
            }
        });
        let mut rows = Vec::new();
        for i in 0..count {
            let (kind, name) = if i < humans {
                ("player", format!("Player {}", i + 1))
            } else {
                ("bot", format!("Bot {}", i + 1 - humans))
            };
            let id = if i == 0 { 255 } else { i };
            rows.push(json!({"id":id, "uid":format!("match-{id}"),"order":i+1,
                "team":1+i%teams, "kind":kind,"name":name,"team_reserved":true}));
        }
        Room {
            humans,
            honour: false,
            slots: json!({"version":1,"host_slot":255,"next_slot_id":256,"auto_admit":false,
                "allow_latecomers":false,"slots":rows}),
            teams: teams > 1,
            settings: self.settings.clone(),
        }
    }
}
impl Room {
    pub fn capture(humans: u32, document: &[u8]) -> Result<Self, String> {
        let slots = crate::lobby::timeline_slots(
            &serde_json::from_slice(document).map_err(|e| e.to_string())?,
            humans,
        )?;
        Ok(Self {
            humans,
            honour: false,
            slots,
            teams: false,
            settings: BTreeMap::new(),
        })
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.settings.len() > 512
            || self.settings.keys().any(|name| {
                name.is_empty()
                    || name.len() > 128
                    || !name
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_@.-".contains(&b))
            })
        {
            return Err("Invalid match option".into());
        }
        if crate::lobby::timeline_slots(&self.slots, self.humans)? != self.slots {
            return Err("Unexpected match slot data".into());
        }
        Ok(())
    }
    pub fn native(&self, layout: u32, run: Option<&str>) -> lichenthrope_game::timeline::Room {
        lichenthrope_game::timeline::Room {
            profile_run: run.map(|s| std::ffi::CString::new(s).expect("ASCII run ID")),
            humans: self.humans,
            honour: self.honour,
            teams: self.teams,
            layout: layout as i32,
            options: self
                .settings
                .iter()
                .map(|(name, value)| (std::ffi::CString::new(name.as_str()).unwrap(), *value))
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn room_accepts_team_and_ai_options_but_not_private_profile_ids() {
        let mut recipe = Options {
            mode: Some("deathmatch".into()),
            bots: Some(3),
            ..Options::default()
        };
        recipe.setting("og-online-deathmatch.ffa=1").unwrap();
        let mut room = recipe.room(2);
        room.validate().unwrap();
        room.slots["slots"][0]["profile"] = json!("profile-123");
        assert!(room.validate().is_err());
        let public = Room::capture(2, &serde_json::to_vec(&room.slots).unwrap()).unwrap();
        public.validate().unwrap();
        assert!(public.slots["slots"][0].get("profile").is_none());
        room.slots["slots"][1]["id"] = json!(255);
        assert!(room.validate().is_err());
    }
}
