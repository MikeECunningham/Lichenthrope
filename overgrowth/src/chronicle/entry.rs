//! Re-create the original route to a level. Campaign scripts must be
//! initialized before the level script. A raw level load omits these hooks.
use crate::profiles::appearance::Appearance;
use lichenthrope_game::timeline;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Entry {
    campaign: String,
    mode: Option<String>,
    layout: u32,
    rules: Value,
    mods: Value,
    history: Vec<u8>,
    pub room: Option<super::match_setup::Room>,
    // The compact MessagePack representation is positional. Always write
    // the escort field when another field follows it.
    companions: timeline::Escorts,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<Appearance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upgrades: Option<crate::profiles::UpgradePool>,
}

fn payload(bytes: &[u8]) -> Result<Value, String> {
    serde_json::from_slice(bytes).map_err(|e| e.to_string())
}

impl Entry {
    pub(super) fn custom(
        campaign: String,
        mode: String,
        layout: u32,
        rules: Value,
        room: super::match_setup::Room,
    ) -> Self {
        Self {
            campaign,
            mode: Some(mode),
            layout,
            rules,
            room: Some(room),
            mods: Value::Null,
            companions: Default::default(),
            appearance: None,
            upgrades: None,
            history: Vec::new(),
        }
    }

    pub(super) fn story(id: String) -> Self {
        Self {
            campaign: id.clone(),
            mode: Some(id),
            layout: 0,
            rules: Value::Null,
            mods: Value::Null,
            companions: Default::default(),
            appearance: None,
            upgrades: None,
            history: Vec::new(),
            room: None,
        }
    }

    pub(super) fn lobby(options: &super::match_setup::Options, campaign: Option<&String>) -> Self {
        Self {
            campaign: campaign.cloned().unwrap_or_default(),
            mode: options.mode.clone(),
            layout: options.layout.unwrap_or(0),
            room: Some(options.room(options.players.unwrap_or(1))),
            rules: Value::Null,
            mods: Value::Null,
            companions: Default::default(),
            appearance: None,
            upgrades: None,
            history: vec![],
        }
    }
    pub(super) fn capture() -> Result<Option<Self>, String> {
        let Some(data) = timeline::take_entry()? else {
            return Ok(None);
        };
        let entry = Self {
            campaign: data.campaign,
            mode: data.mode,
            layout: data.layout,
            rules: payload(&data.rules)?,
            mods: payload(&data.mods)?,
            companions: data.companions,
            upgrades: data.upgrades,
            appearance: if matches!(timeline::access(), timeline::Access::Live) {
                Some(Appearance::capture(data.solo_profile))
            } else {
                None
            },
            history: data.history,
            room: data
                .roster
                .map(|(n, s)| super::match_setup::Room::capture(n, &s))
                .transpose()?,
        };
        entry.validate()?;
        Ok(Some(entry))
    }

    pub(super) fn mode_label(&self) -> &str {
        if !self.campaign.is_empty() {
            return "Campaign";
        }
        let mode = self.mode.as_deref().unwrap_or_default();
        lichenthrope_game::timeline::mode_title(mode).unwrap_or(mode)
    }

    pub(super) fn profile_run(&self) -> Option<&str> {
        self.mods["og-online-progression"]["runtime"]["profile_run"]
            .as_str()
            .filter(|id| !id.is_empty())
    }

    pub(super) fn public_start(&self) -> (&Value, &Value, bool) {
        (
            &self.rules,
            &self.mods,
            self.history.is_empty()
                || lichenthrope_game::campaign_saves::new_campaign(&self.history, &self.campaign),
        )
    }
    pub(super) fn shared_chapter(&self) -> bool {
        lichenthrope_game::campaign_saves::shared_chapter(&self.history, &self.campaign)
    }
    pub(super) fn validate(&self) -> Result<(), String> {
        if self
            .upgrades
            .as_ref()
            .is_some_and(|u| !u.valid() || self.appearance.is_none())
        {
            return Err("Invalid shared upgrade pool.".into());
        }
        if let Some(appearance) = &self.appearance {
            appearance.validate()?;
        }
        if !timeline::valid_companions(&self.companions)
            || (self.room.is_none() && !self.companions.is_empty())
        {
            return Err("Invalid recorded escort assignments".into());
        }
        if let Some(room) = &self.room {
            room.validate()?;
            if self.mode.is_none() {
                return Err("Missing match mode".into());
            }
        }
        let id = |s: &str| {
            !s.is_empty()
                && s.len() <= 128
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        };
        if (!self.history.is_empty()
            && !lichenthrope_game::campaign_saves::campaign_archive(&self.history, &self.campaign))
            || self.layout > 3
            || self.mode.as_deref().is_some_and(|m| !id(m))
            || (!self.campaign.is_empty() && !id(&self.campaign))
            || (self.campaign.is_empty() && self.mode.is_none())
            || (!self.rules.is_null() && (!self.rules.is_object() || self.rules["build"] != false))
            || (!self.mods.is_null() && !self.mods.is_object())
        {
            return Err("Invalid campaign or game mode in timeline".into());
        }
        Ok(())
    }

    pub(super) fn start(&self, level: &str, run: Option<&str>) -> Result<(), String> {
        self.validate()?;
        // Do not pass through arbitrary keys from a save file or recording.
        let route = json!({
            "campaign":self.campaign, "map":level, "mode":self.mode,
            "layout":self.layout, "single_player":self.mode.is_some() && self.room.is_none(),
            "slots":self.room.as_ref().map(|r| &r.slots),
            "rules":self.rules, "session_mods":self.mods,
        });
        let bytes = serde_json::to_vec(&route).map_err(|e| e.to_string())?;
        // SAFETY: mounted() runs on the engine thread after the mod registry.
        unsafe {
            timeline::prepare(
                level,
                bytes,
                &self.history,
                self.room.as_ref().map(|r| r.native(self.layout, run)),
                self.companions.clone(),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chapter_transition_preserves_the_encounter_clock() {
        // The game's JSON writer uses 17 significant digits. Rounding this
        // clock a second time used to change the very first checksum.
        let mut story = Entry::story("com-wolfire-lugaru-campaign".into());
        story.mods = payload(br#"{"scaling":{"seconds":1.7416666666666729}}"#).unwrap();
        let header = rmp_serde::to_vec(&story).unwrap();
        let play: Entry = rmp_serde::from_slice(&header).unwrap();
        let route = serde_json::to_vec(&play.mods).unwrap();
        let seconds = payload(&route).unwrap()["scaling"]["seconds"]
            .as_f64()
            .unwrap();
        assert_eq!(seconds.to_bits(), 0x3ffb_dddd_dddd_ddfa);
    }

    #[test]
    fn campaign_entry_is_data_only() {
        let mut story = Entry::story("com-wolfire-overgrowth-campaign".into());
        story.validate().unwrap();
        story.rules = json!({"build":true});
        assert!(story.validate().is_err());
        story.rules = Value::Null;
        story.mode = Some("map\nset_campaign other".into());
        assert!(story.validate().is_err());
        story.mode = None;
        story.campaign.clear();
        assert!(story.validate().is_err());
    }
}
