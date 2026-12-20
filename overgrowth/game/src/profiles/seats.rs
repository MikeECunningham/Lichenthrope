// SPDX-License-Identifier: Apache-2.0
//! Lobby seats retain a stable profile ID through renames. Guest state lives
//! solely in this session and is deliberately omitted from the save binding.
use super::*;

#[derive(Clone, Default)]
pub(super) struct Seat {
    pub(super) profile: String,
    guest: String,
    pub(super) temporary: J,
    pub(super) win: J,
}

fn editable(a: &J) -> bool {
    let t = &a["target"];
    let actor = &a["actor"];
    flag(&a["waiting"])
        && !flag(&a["migrating"])
        && flag(&t["connected"])
        && !flag(&t["bot"])
        && flag(&actor["connected"])
        && !flag(&actor["bot"])
        && actor["peer"] == t["peer"]
        && (flag(&a["leader"]) || flag(&actor["host"]))
}
fn assignable(a: &J, guest: bool) -> bool {
    let t = &a["target"];
    let actor = &a["actor"];
    guest
        && flag(&a["active"])
        && !flag(&a["migrating"])
        && flag(&t["connected"])
        && !flag(&t["bot"])
        && actor.is_object()
        && (flag(&actor["host"]) || (flag(&a["leader"]) && actor["peer"] == t["peer"]))
}

fn guest_name(start: usize, used: &BTreeSet<String>) -> String {
    let choices = [
        "Turner", "Drika", "Cobus", "Ferdi", "Jairo", "Gunk", "Bijou", "Donatas",
    ];
    for i in 0..=used.len() {
        let mut name = choices[(start + i) % choices.len()].to_string();
        if i >= choices.len() {
            name.push_str(&format!(" {}", 1 + i / choices.len()));
        }
        if !used.contains(&name) {
            return name;
        }
    }
    unreachable!("n+1 distinct names cannot all be used by n players")
}

impl Store {
    fn can_assign(&self, a: &J) -> bool {
        let id = num(&a["id"]);
        let guest = if flag(&a["hosting"]) {
            self.seats.get(&id).is_some_and(|s| s.profile.is_empty())
        } else {
            flag(&self.remote["players"][id.to_string()]["guest"])
        };
        assignable(a, guest)
    }
    pub(super) fn sync(&mut self, a: &J) -> J {
        let mut people = rows(&a["players"]).iter().collect::<Vec<_>>();
        people.sort_unstable_by_key(|p| num(&p["id"]));
        let mut used = entries(self.records())
            .map(|(k, _)| k.clone())
            .collect::<BTreeSet<_>>();
        used.extend(people.iter().map(|p| text(&p["name"]).to_owned()));
        let mut keep = rows(&a["slots"]).iter().map(num).collect::<BTreeSet<_>>();
        let mut names = json!({});
        for p in people {
            let id = num(&p["id"]);
            if flag(&p["bot"]) {
                self.seats.remove(&id);
                continue;
            }
            keep.insert(id);
            let mut seat = self.seats.remove(&id).unwrap_or_else(|| {
                let mut s = Seat::default();
                if flag(&p["host"]) {
                    s.profile = text(&self.archive["primary"]).into();
                }
                s
            });
            let name = self.name(&seat.profile);
            if !name.is_empty() {
                names[id.to_string()] = json!(name);
            } else {
                if !seat.profile.is_empty() {
                    // A deleted profile can outlive its archive in a save.
                    // Drop the binding and keep the public seat name.
                    seat = Seat {
                        guest: seat.guest,
                        ..Seat::default()
                    };
                }
                if seat.guest.is_empty() {
                    seat.guest = guest_name(self.draws.next() as usize % 8, &used);
                }
                used.insert(seat.guest.clone());
                names[id.to_string()] = json!(seat.guest);
            }
            self.seats.insert(id, seat);
        }
        self.seats.retain(|id, _| keep.contains(id));
        names
    }
    pub(super) fn public(&self, a: &J) -> J {
        let waiting = flag(&a["waiting"]);
        let mut needs_names = waiting;
        let layer = self.layer(a);
        let mut state = json!({"meta":layer.meta(),"players":{}});
        let cats = if waiting { catalog(a) } else { vec![] };
        for id in rows(&a["occupied"]).iter().map(num) {
            let Some(seat) = self.seats.get(&id) else {
                continue;
            };
            let name = self.name(&seat.profile);
            needs_names |= name.is_empty();
            let record = self.records().get(name).unwrap_or(&seat.temporary);
            let mut row = self.projection(name, record, &layer);
            if waiting {
                self.controls(a, &mut row, record, &cats);
                row["win"] = seat.win.clone();
            } else if let Some(fields) = row.as_object_mut() {
                fields.remove("unlocked");
                fields.remove("tokens");
            }
            state["players"][id.to_string()] = row;
        }
        if needs_names {
            state["names"] = self.names();
        }
        state
    }
    pub(super) fn receive(&mut self, next: J) {
        if self.remote != next {
            self.remote = next;
            self.bump();
        }
    }
    fn lobby_view(&self, a: &J, id: u32) -> J {
        let mut out = self.remote["players"][id.to_string()].clone();
        if !out.is_object() {
            out = json!({});
        }
        if let Some(serial) = self.rejections.get(&id) {
            out["error"] = json!({"serial":serial,"message":"Profile change declined. Check the name, availability and unlocks."});
        }
        out["names"] = self.remote["names"].clone();
        out["categories"] = J::Array(catalog(a));
        out["can_edit"] = json!(editable(&a["permission"]));
        out["can_assign"] = json!(self.can_assign(&a["permission"]));
        out
    }
    fn change(&mut self, a: &J, id: u32) -> Option<String> {
        let action = text(&a["action"]);
        let key = text(&a["key"]);
        let value = text(&a["value"]);
        let seat = self.seats.entry(id).or_default();
        if !flag(&a["waiting"])
            && (action != "select" || value.is_empty() || !seat.profile.is_empty())
        {
            return None;
        }
        if matches!(action, "create" | "select") {
            if value.is_empty() {
                if action == "create" {
                    return None;
                }
                if seat.profile.is_empty() {
                    return success();
                }
                *seat = Seat::default();
            } else {
                if action == "create" {
                    self.edit(a, value)?;
                }
                let selected = self.records()[value]["id"].as_str()?.to_owned();
                if rows(&a["occupied"]).iter().map(num).any(|other| {
                    other != id
                        && self
                            .seats
                            .get(&other)
                            .is_some_and(|s| s.profile == selected)
                }) {
                    return None;
                }
                // Disconnected reservations become guests once their profile
                // has been claimed by a live seat.
                for (&other, s) in &mut self.seats {
                    if other != id && s.profile == selected {
                        *s = Seat::default();
                    }
                }
                self.seats.insert(
                    id,
                    Seat {
                        profile: selected,
                        ..Seat::default()
                    },
                );
            }
        } else {
            let name = self.name(&self.seats.get(&id)?.profile).to_owned();
            if matches!(action, "roll" | "roll_upgrade") {
                return self.spend(a, &name, Some(id));
            }
            if action != "set" {
                return None;
            }
            if !name.is_empty() {
                return self.edit(a, &name);
            }
            let mut record = self.seats.get(&id)?.temporary.clone();
            let layer = self.layer(a);
            if !rewards::allowed(&catalog(a), layer.get(&record), key, value, layer.meta()) {
                return None;
            }
            layer.set(&mut record, key, value);
            self.seats.get_mut(&id)?.temporary = record;
        }
        self.bump();
        success()
    }
    fn outfit(&self, a: &J, id: u32) -> Option<String> {
        let species = text(&a["key"]);
        let key = format!("outfit.{species}");
        let choice = if flag(&a["solo"]) {
            let (guest, record) = self.solo_record()?;
            let selected = text(&self.layer(a).get(record)["selected"][key]);
            if guest && selected.is_empty() {
                return None;
            }
            selected
        } else {
            let p = &self.remote["players"][id.to_string()];
            let selected = text(&p["selected"][key]);
            if !p.is_object() || (selected.is_empty() && p["guest"] != false) {
                return None;
            }
            selected
        };
        rewards::outfit(species, choice)
    }
    pub(super) fn bindings(&self) -> J {
        let mut mapped = json!({});
        for (id, seat) in &self.seats {
            if !seat.profile.is_empty() {
                mapped[id.to_string()] = J::from(seat.profile.as_str());
            }
        }
        mapped
    }

    pub(super) fn lobby(&mut self, op: &str, a: &J) -> Option<String> {
        let id = num(&a["id"]);
        match op {
            "reset" => {
                self.seats.clear();
                self.rejections.clear();
                self.remote = J::Null;
                self.bump();
            }
            "sync" => return Some(self.sync(a).to_string()),
            "guest" => {
                let seat = self.seats.entry(id).or_default();
                if seat.profile.is_empty() {
                    seat.guest = text(&a["name"]).into();
                }
            }
            "swap" => {
                let other = num(&a["other"]);
                if id != other {
                    let first = self.seats.remove(&id).unwrap_or_default();
                    let second = self.seats.insert(other, first).unwrap_or_default();
                    self.seats.insert(id, second);
                }
                self.bump();
            }
            "bindings" => return Some(self.bindings().to_string()),
            "load" => {
                self.seats.clear();
                for s in rows(&a["slots"]) {
                    if s["kind"] == "player" {
                        self.seats.insert(
                            num(&s["id"]),
                            Seat {
                                profile: text(&s["profile"]).into(),
                                guest: text(&s["name"]).into(),
                                ..Seat::default()
                            },
                        );
                    }
                }
                self.bump();
            }
            "public" => {
                let next = self.public(a);
                self.receive(next);
                return Some(self.remote.to_string());
            }
            "receive" => self.receive(a["state"].clone()),
            "reject" => {
                self.serial = self.serial.wrapping_add(1);
                self.rejections.insert(id, self.serial);
                self.bump();
            }
            "can_assign" => return self.can_assign(a).then(String::new),
            "can_edit" => return editable(a).then(String::new),
            "lobby" => return Some(self.lobby_view(a, id).to_string()),
            "change" => return self.change(a, id),
            "skin" => {
                return self.remote["players"][id.to_string()]["selected"]
                    [format!("weapon.{}", text(&a["key"]))]
                .as_str()
                .map(str::to_owned);
            }
            "outfit" => return self.outfit(a, id),
            _ => return None,
        }
        success()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn host_can_assign_a_remote_guest_but_cannot_edit_that_players_cosmetics() {
        let mut a = json!({"actor":{"host":true,"connected":true,"peer":255},"target":{"connected":true,"peer":1},"waiting":true,"active":true,"leader":true});
        assert!(!editable(&a));
        assert!(assignable(&a, true));
        assert!(!assignable(&a, false));
        a["actor"]["host"] = json!(false);
        assert!(!assignable(&a, true));
        a["actor"]["peer"] = json!(1);
        assert!(editable(&a) && assignable(&a, true));
        a["waiting"] = json!(false);
        assert!(!editable(&a) && assignable(&a, true));
        a["migrating"] = json!(true);
        assert!(!editable(&a) && !assignable(&a, true));
    }
    #[test]
    fn seat_guest_can_pick_an_outfit_without_creating_a_profile() {
        let mut store = Store::new();
        store
            .dispatch("sync", &json!({"players":[{"id":8,"host":true}]}))
            .unwrap();
        let command =
            json!({"action":"set","id":8,"waiting":true,"key":"outfit.rabbit","value":"civ"});
        store.dispatch("change", &command).unwrap();
        store.dispatch("public", &json!({"occupied":[8]})).unwrap();
        let args = json!({"id":8,"key":"rabbit"});
        assert_eq!(
            store.dispatch("outfit", &args).unwrap(),
            "Data/Characters/civ.xml"
        );
        assert_eq!(store.archive, archive());
        store.dispatch("reset", &J::Null).unwrap();
        assert!(store.dispatch("outfit", &args).is_none());
    }
    #[test]
    fn saved_name_survives_missing_local_profile() {
        let mut store = Store::new();
        let slots =
            json!({"slots":[{"kind":"player","id":255,"name":"Raider","profile":"missing"}]});
        store.dispatch("load", &slots).unwrap();
        let names = store.sync(&json!({"players":[{"id":255,"name":"Raider"}]}));
        assert_eq!(names["255"], "Raider");
        assert!(store.seats[&255].profile.is_empty());
        assert_eq!(store.archive, archive());
    }
    #[test]
    fn generated_guest_names_continue_after_the_eight_campaign_names() {
        let mut used = BTreeSet::new();
        for _ in 0..100 {
            let name = guest_name(0, &used);
            assert!(name_ok(&name) && used.insert(name));
        }
        assert!(used.contains("Turner 2"));
    }
}
