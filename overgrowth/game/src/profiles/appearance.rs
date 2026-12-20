//! A player's outfit can reload a rig even when its visible mesh is a
//! variation of the default. Rebuilding that rig from the viewer's profile
//! changes the physics state on the first tick. Record only public cosmetic
//! choices by seat. Never restore, name, or change a local profile.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Appearance(BTreeMap<u32, Look>);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Look {
    guest: bool,
    selected: BTreeMap<String, String>,
}

fn valid(key: &str, choice: &str) -> bool {
    let identifier = |s: &str| {
        !s.is_empty()
            && s.len() <= 128
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c))
    };
    if let Some(species) = key.strip_prefix("outfit.") {
        return !choice.is_empty() && rewards::outfit(species, choice).is_some();
    }
    // Only an opaque ID reaches the skin catalog, never an asset path.
    key.strip_prefix("weapon.").is_some_and(identifier) && identifier(choice)
}

impl Look {
    fn new(guest: bool, selections: &J) -> Self {
        let selected = entries(selections)
            .filter(|(key, value)| valid(key, text(value)))
            .map(|(key, value)| (key.clone(), text(value).to_owned()))
            .collect();
        Self { guest, selected }
    }
}

impl Appearance {
    fn from_public(players: &J) -> Self {
        let mut slots = BTreeMap::new();
        for (id, p) in entries(players) {
            if let Ok(slot) = id.parse::<u32>() {
                slots.insert(slot, Look::new(p["guest"] != false, &p["selected"]));
            }
        }
        Self(slots)
    }

    fn from_solo(store: &Store, slot: u32, context: &J) -> Self {
        let Some((guest, record)) = store.solo_record() else {
            return Self::default();
        };
        let look = Look::new(guest, &store.layer(context).get(record)["selected"]);
        Self(BTreeMap::from([(slot, look)]))
    }

    pub fn capture(solo: Option<(u32, J)>) -> Self {
        let mut profiles = PROFILES.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((slot, context)) = solo {
            // Generated locally by the normal outfit lookup. The context,
            // including the local archive path, never enters the header.
            profiles.ensure(text(&context["file"]));
            Self::from_solo(&profiles, slot, &context)
        } else {
            Self::from_public(&profiles.remote["players"])
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self
            .0
            .values()
            .any(|p| p.selected.iter().any(|(k, v)| !valid(k, v)))
        {
            return Err("Invalid appearance in timeline".into());
        }
        Ok(())
    }

    pub(super) fn lookup(&self, op: &str, args: &J) -> Option<String> {
        let player = self.0.get(&num(&args["id"]))?;
        let key = text(&args["key"]);
        if op == "skin" {
            return player.selected.get(&format!("weapon.{key}")).cloned();
        }
        let selected = player.selected.get(&format!("outfit.{key}"));
        if player.guest && selected.is_none() {
            return None;
        }
        rewards::outfit(key, selected.map(String::as_str).unwrap_or_default())
    }
}

/// Called when installing a recording, branching, or restoring the menu.
pub fn playback(appearance: Option<&Appearance>) {
    PROFILES.lock().unwrap_or_else(|e| e.into_inner()).playback = appearance.cloned();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn solo_outfit_and_late_join_use_the_chosen_seat_not_the_primary() {
        let mut store = Store::new();
        store.archive = json!({"primary":"private-primary","profiles":{
            "one":{"id":"private-primary","base":{"selected":{}}},
            "two":{"id":"private-choice","base":{"selected":{"outfit.rabbit":"civ"}}}
        }});
        let a = json!({"key":"rabbit", "solo":true, "id":255});
        for guest in [false, true] {
            let mut seat = Seat::default();
            if guest {
                seat.temporary = json!({"base":{"selected":{"outfit.rabbit":"civ"}}});
            } else {
                seat.profile = "private-choice".to_owned();
            }
            store.solo = Some(seat);
            let saved = Appearance::from_solo(&store, 255, &a);
            assert_eq!(saved.0[&255].guest, guest);
            assert_eq!(saved.0[&255].selected["outfit.rabbit"], "civ");
            assert!(!serde_json::to_string(&saved).unwrap().contains("private"));
            assert_eq!(saved.lookup("outfit", &a), store.dispatch("outfit", &a));
            store.dispatch("reset", &J::Null).unwrap();
            store.dispatch("use_primary", &a).unwrap();
            let s = &store.seats[&255];
            assert_eq!(s.profile, if guest { "" } else { "private-choice" });
            if guest {
                assert_eq!(s.temporary["base"]["selected"]["outfit.rabbit"], "civ");
            }
        }
    }

    #[test]
    fn plain_single_player_records_its_starting_look_without_a_lobby() {
        let mut store = Store::new();
        assert_eq!(
            Appearance::from_solo(&store, 255, &J::Null),
            Appearance::default()
        );
        store.archive = json!({"primary":"private-id","profiles":{"private-name":{
            "id":"private-id","base":{"selected":{"outfit.rabbit":"civ"}}}}});
        let context = json!({"file":"private-path","key":"rabbit","id":255,"solo":true});
        let appearance = Appearance::from_solo(&store, 255, &context);
        assert!(
            !serde_json::to_string(&appearance)
                .unwrap()
                .contains("private")
        );
        let mut request = context.clone();
        request["file"] = J::Null;
        assert_eq!(
            appearance.lookup("outfit", &context),
            store.dispatch("outfit", &request)
        );
        let mut viewer = Store::new();
        viewer.playback = Some(appearance);
        assert_eq!(
            viewer.dispatch("outfit", &context),
            rewards::outfit("rabbit", "civ")
        );
        assert!(viewer.path.is_none());
    }

    #[test]
    fn playback_overrides_only_the_public_cosmetic_requests() {
        let state = json!({"1":{"guest":false,"name":"private","tokens":12,"profile":"private",
                    "selected":{"weapon.knife":"spike","outfit.rabbit":"guard","other":"private"}},
                    "4":{"guest":true}, "7":{"guest":false}});
        let view = Appearance::from_public(&state);
        view.validate().unwrap();
        let data = serde_json::to_string(&view).unwrap();
        assert!(!data.contains("private") && !data.contains("tokens"));
        let mut store = Store::new();
        store.remote = json!({"players":{"1":{"guest":true}}});
        let args = json!({"id":1,"key":"rabbit"});
        assert_eq!(store.dispatch("outfit", &args), None);
        store.playback = Some(view);
        assert_eq!(
            store.dispatch("outfit", &args),
            rewards::outfit("rabbit", "guard")
        );
        assert_eq!(
            store
                .dispatch("skin", &json!({"id":1,"key":"knife"}))
                .as_deref(),
            Some("spike")
        );
        assert_eq!(
            store.dispatch("outfit", &json!({"id":4,"key":"rabbit"})),
            None
        );
        assert_eq!(
            store.dispatch("outfit", &json!({"id":7,"key":"rabbit"})),
            rewards::outfit("rabbit", "")
        );
        store.playback = None;
        assert_eq!(store.dispatch("outfit", &args), None);
        assert!(!valid("outfit.rabbit", "Data/Characters/other.xml"));
        assert!(!valid("weapon.knife", "../bad"));
    }
}
