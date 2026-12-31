// SPDX-License-Identifier: Apache-2.0
//! Version-one roster codec and transactional save-to-live seat binding.
use super::*;
use serde_json::{Value as J, json};

#[derive(Clone, Debug, Default, PartialEq)]
struct Slot {
    id: u32,
    order: u32,
    team: i32,
    next_team: i32,
    difficulty: i32,
    style: i32,
    reserved: bool,
    bot: bool,
    uid: String,
    name: String,
}
impl Slot {
    fn view(&self) -> SlotView<'_> {
        SlotView {
            id: self.id,
            order: self.order,
            team: self.team,
            next_team: self.next_team,
            difficulty: self.difficulty,
            style: self.style,
            reserved: self.reserved,
            bot: self.bot,
            uid: self.uid.as_str().into(),
            name: self.name.as_str().into(),
        }
    }
    fn encode(&self) -> J {
        let mut v = json!({"id":self.id,"order":self.order,"uid":self.uid,"name":self.name,"team":self.team,
            "kind":if self.bot{"bot"}else{"player"}});
        if self.style != 0 {
            v["bot_ai"] = json!(self.style);
        }
        if self.difficulty != 0 {
            v["bot_difficulty"] = json!(self.difficulty);
        }
        if self.reserved {
            v["team_reserved"] = json!(true);
        }
        if self.next_team != 0 {
            v["next_team"] = json!(self.next_team);
        }
        v
    }
}

fn u32_value(v: &J) -> Option<u32> {
    u32::try_from(v.as_u64()?).ok()
}
fn bounded(v: &J, key: &str, min: i32, max: i32, default: i32) -> Option<i32> {
    let Some(n) = v.get(key) else {
        return Some(default);
    };
    let n = i32::try_from(n.as_i64()?).ok()?;
    (min..=max).contains(&n).then_some(n)
}
fn valid_uid(s: &str) -> bool {
    (1..=96).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub(super) struct Meta {
    host: u32,
    next: u32,
    style: i32,
    automatic: bool,
    late: bool,
}
#[derive(Debug)]
struct Saved {
    meta: Meta,
    slots: BTreeMap<u32, Slot>,
}

impl Saved {
    fn parse(v: &J) -> Option<Self> {
        if v["version"] != 1 {
            return None;
        }
        let mut meta = Meta {
            host: u32_value(&v["host_slot"])?,
            next: u32_value(&v["next_slot_id"])?,
            style: bounded(v, "ai_style", 1, 3, 1)?,
            automatic: v["auto_admit"].as_bool()?,
            late: v.get("allow_latecomers").map_or(Some(true), J::as_bool)?,
        };
        if meta.next < 256 || meta.next == INVALID {
            return None;
        }
        let list = v["slots"].as_array()?;
        if list.is_empty() || list.len() > MAX_SLOTS {
            return None;
        }
        let mut slots = BTreeMap::new();
        let mut identities = BTreeSet::new();
        let mut profiles = BTreeSet::new();
        let mut orders = BTreeSet::new();
        for row in list {
            let id = u32_value(&row["id"])?;
            let order = u32_value(&row["order"])?;
            let name = row["name"].as_str()?;
            let uid = row["uid"].as_str()?;
            let bot = match row["kind"].as_str()? {
                "bot" => true,
                "player" => false,
                _ => return None,
            };
            if id >= INVALID - 1
                || order == 0
                || order == INVALID
                || !orders.insert(order)
                || !valid_uid(uid)
                || !identities.insert(uid)
                || !valid_name(name)
            {
                return None;
            }
            if let Some(profile) = row.get("profile") {
                let p = profile.as_str()?;
                if bot || p.is_empty() || p.len() > 96 || !profiles.insert(p) {
                    return None;
                }
            }
            let team = bounded(row, "team", 1, 4096, 0)?;
            if team == 0 {
                return None;
            }
            let slot = Slot {
                id,
                order,
                team,
                bot,
                uid: uid.into(),
                name: name.into(),
                next_team: bounded(row, "next_team", 1, 4096, 0)?,
                style: bounded(row, "bot_ai", 0, 3, 0)?,
                difficulty: bounded(row, "bot_difficulty", 0, 5, 0)?,
                reserved: row.get("team_reserved").map_or(Some(false), J::as_bool)?,
            };
            if slots.insert(id, slot).is_some() {
                return None;
            }
            meta.next = meta.next.max(id + 1);
        }
        if slots.get(&meta.host)?.bot {
            return None;
        }
        Some(Self { meta, slots })
    }
    fn read(bytes: Text) -> Option<Self> {
        Self::parse(&serde_json::from_slice(bytes.slice()).ok()?)
    }
    fn write(&self) -> J {
        let mut v = json!({"version":1,"auto_admit":self.meta.automatic,"allow_latecomers":self.meta.late,
            "host_slot":self.meta.host,"next_slot_id":self.meta.next});
        if self.meta.style != 1 {
            v["ai_style"] = json!(self.meta.style);
        }
        v["slots"] = J::Array(self.sorted().into_iter().map(Slot::encode).collect());
        v
    }
    fn sorted(&self) -> Vec<&Slot> {
        let mut rows = self.slots.values().collect::<Vec<_>>();
        rows.sort_unstable_by_key(|s| (s.order, s.id));
        rows
    }
    fn accepts(&self, humans: usize) -> bool {
        let free = self.slots.values().filter(|s| !s.bot).count();
        humans <= free || (self.meta.automatic && humans - free <= MAX_SLOTS - self.slots.len())
    }
    fn merge(roster: Roster, meta: Meta, sync: bool) -> Self {
        let mut slots = BTreeMap::new();
        let mut order = 0;
        for s in roster.slots.slice() {
            order = order.max(s.order);
            slots.insert(
                s.id,
                Slot {
                    id: s.id,
                    order: s.order,
                    team: s.team,
                    next_team: s.next_team,
                    difficulty: s.difficulty,
                    style: s.style,
                    reserved: s.reserved,
                    bot: s.bot,
                    uid: s.uid.read().to_owned(),
                    name: s.name.read().to_owned(),
                },
            );
        }
        let mut players = roster.players.slice().iter().collect::<Vec<_>>();
        // A native unordered_map can iterate seats in different orders. New
        // seats get stable display order without reordering existing slots.
        players.sort_unstable_by_key(|p| (p.peer != SERVER, p.peer, p.local, p.id));
        for player in players {
            let slot = slots.entry(player.id).or_default();
            slot.id = player.id;
            slot.name = player.name.read().into();
            slot.team = player.team;
            slot.bot = player.bot;
            if sync {
                if slot.uid.is_empty() {
                    slot.uid = uid(player.id);
                }
                if slot.order == 0 {
                    order = order.wrapping_add(1);
                    slot.order = order;
                }
            }
        }
        Self { meta, slots }
    }

    fn stage(
        &mut self,
        roster: Roster,
        old: &Authority,
    ) -> Option<(BTreeMap<u32, u32>, Authority)> {
        let mut humans = roster
            .players
            .slice()
            .iter()
            .filter(|p| !p.bot)
            .collect::<Vec<_>>();
        if humans.is_empty() || !self.accepts(humans.len()) {
            return None;
        }
        humans.sort_unstable_by_key(|p| (p.id != old.host, p.peer, p.local, p.id));
        let old_ids = roster
            .slots
            .slice()
            .iter()
            .map(|s| (s.id, s.uid.read()))
            .collect::<BTreeMap<_, _>>();
        let mut identities = self
            .slots
            .values()
            .map(|s| s.uid.clone())
            .collect::<BTreeSet<_>>();
        let targets = self
            .slots
            .values()
            .filter(|s| !s.bot)
            .map(|s| (s.uid.clone(), s.id))
            .collect::<BTreeMap<_, _>>();
        let mut free = targets.values().copied().collect::<BTreeSet<_>>();
        let mut order = self.slots.values().map(|s| s.order).max().unwrap_or(0);
        let mut bindings = BTreeMap::new();
        let mut seats = Vec::new();
        let mut authority = Authority::new(self.meta.host);
        for (i, human) in humans.iter().enumerate() {
            let old_uid = old_ids.get(&human.id).copied();
            let matched = old_uid
                .and_then(|u| targets.get(u))
                .copied()
                .filter(|id| free.contains(id));
            let target = if i == 0 {
                self.meta.host
            } else if let Some(id) =
                matched.or_else(|| free.iter().min_by_key(|id| self.slots[id].order).copied())
            {
                id
            } else {
                if self.meta.next >= INVALID - 1 || order >= INVALID - 1 {
                    return None;
                }
                let id = self.meta.next;
                self.meta.next += 1;
                order += 1;
                let mut key = old_uid.map_or_else(|| format!("restored-{id}"), str::to_owned);
                if !valid_uid(&key) || !identities.insert(key.clone()) {
                    key = format!("{key}-{id}");
                    if !valid_uid(&key) || !identities.insert(key.clone()) {
                        // A previously migrated unit may already have this
                        // suffix. Keep every generated UID unique and valid.
                        let mut suffix = 0;
                        loop {
                            key = format!("restored-{id}-{suffix}");
                            if identities.insert(key.clone()) {
                                break;
                            }
                            suffix += 1;
                        }
                    }
                }
                self.slots.insert(
                    id,
                    Slot {
                        id,
                        order,
                        team: human.team,
                        uid: key,
                        name: human.name.read().into(),
                        ..Default::default()
                    },
                );
                id
            };
            free.remove(&target);
            bindings.insert(target, human.id);
            seats.push((target, human.peer, human.local));
            if old.leaders[human.peer as usize] == human.id {
                authority.leaders[human.peer as usize] = target;
            }
        }
        authority.refresh(seats);
        Some((bindings, authority))
    }
}

pub(super) type Emit = extern "C" fn(Raw, &SlotView, u32);
pub(super) fn sync(roster: Roster, meta: Meta, sync: bool, ctx: Raw, emit: Emit) {
    let saved = Saved::merge(roster, meta, sync);
    for slot in saved.sorted() {
        emit(ctx, &slot.view(), INVALID);
    }
}
pub(super) fn save(roster: Roster, meta: Meta, out: Sink) {
    out.put(&Saved::merge(roster, meta, false).write().to_string());
}
pub(super) fn decode(data: Text, next: &mut u32, ctx: Raw, emit: Emit) -> i32 {
    let Some(saved) = Saved::read(data) else {
        return 0;
    };
    *next = saved.meta.next;
    for s in saved.slots.values() {
        emit(ctx, &s.view(), INVALID);
    }
    1
}
pub(super) fn accepts(data: Text, humans: usize) -> i32 {
    i32::from(Saved::read(data).is_some_and(|s| s.accepts(humans.max(1))))
}
pub(super) fn stage(
    data: Text,
    roster: Roster,
    authority: &mut Authority,
    next: &mut u32,
    ctx: Raw,
    emit: Emit,
) -> i32 {
    let Some(mut saved) = Saved::read(data) else {
        return 0;
    };
    let Some((bindings, staged)) = saved.stage(roster, authority) else {
        return 0;
    };
    *authority = staged;
    *next = saved.meta.next;
    for s in saved.slots.values() {
        emit(
            ctx,
            &s.view(),
            bindings.get(&s.id).copied().unwrap_or(INVALID),
        );
    }
    1
}

// Reuse the lobby's strict slot codec and emit only public, typed fields.
// Profiles and unknown keys must never be interpreted by a playback host.
pub fn timeline_slots(document: &J, humans: u32) -> Result<J, String> {
    let saved = Saved::parse(document).ok_or("Malformed match slots")?;
    if !(1..=32).contains(&humans)
        || saved.slots.len() > 96
        || saved.slots.values().filter(|s| !s.bot).count() < humans as usize
    {
        return Err("Incorrect number of players for this roster".into());
    }
    Ok(saved.write())
}

/// Recreate only the occupied seats. Virtual local controllers are assigned
/// to the host, then to the remaining humans by slot order. A placeholder
/// must never steal a guest's team or its unit. Keep all companion IDs.
pub fn occupied_slots(document: &J, ids: &[u32]) -> Result<J, String> {
    let mut saved = Saved::parse(document).ok_or("Invalid lobby roster")?;
    let order: BTreeMap<_, _> = ids.iter().copied().zip(1u32..).collect();
    if ids.first() != Some(&saved.meta.host)
        || ids.len() != order.len()
        || ids
            .iter()
            .any(|id| saved.slots.get(id).is_none_or(|seat| seat.bot))
    {
        return Err("The lobby's player assignments changed. Try starting again.".into());
    }
    saved
        .slots
        .retain(|id, slot| slot.bot || order.contains_key(id));
    // Preserve the bot positions in the roster. Permute only the existing
    // human ranks, in the exact order their commands arrive on the timeline.
    let ranks: Vec<_> = saved
        .sorted()
        .into_iter()
        .filter(|s| !s.bot)
        .map(|s| s.order)
        .collect();
    for (id, n) in order {
        saved.slots.get_mut(&id).unwrap().order = ranks[(n - 1) as usize];
    }
    saved.meta.automatic = false;
    saved.meta.late = false;
    Ok(saved.write())
}

/// Resolve admission before the first simulation tick. Existing player
/// placeholders (including reserved teams) are filled before automatic seats.
/// Generate session-local IDs so a guest never sees private profile bindings
/// or mistakes a similarly named seat from an earlier lobby for its own.
pub fn command_slots(document: &J, humans: u32, team_game: bool) -> Result<J, String> {
    let mut saved = Saved::parse(document).ok_or("Invalid host roster")?;
    if !(1..=32).contains(&humans) || !saved.accepts(humans as usize) {
        return Err("Open enough player slots for every guest, including split screens.".into());
    }
    let existing = saved.slots.values().filter(|s| !s.bot).count() as u32;
    let mut order = saved
        .slots
        .values()
        .map(|s| s.order)
        .max()
        .unwrap_or_default();
    let mut counts = BTreeMap::from([(1, 0usize)]);
    if team_game {
        counts.insert(2, 0);
    }
    for s in saved.slots.values_mut() {
        *counts.entry(s.team).or_default() += 1;
        s.uid = format!("link-{}", s.id);
    }
    for n in existing..humans {
        let id = saved.meta.next;
        if id >= INVALID - 1 || order >= INVALID - 1 {
            return Err("No slot identifiers left in this lobby".into());
        }
        saved.meta.next += 1;
        order += 1;
        let team = if team_game {
            let (team, count) = counts.iter_mut().min_by_key(|(k, n)| (**n, **k)).unwrap();
            *count += 1;
            *team
        } else {
            saved.slots[&saved.meta.host].team
        };
        saved.slots.insert(
            id,
            Slot {
                id,
                team,
                order,
                uid: format!("link-{id}"),
                name: format!("Player {}", n + 1),
                reserved: true,
                ..Slot::default()
            },
        );
    }
    saved.meta.automatic = false;
    saved.meta.late = false;
    timeline_slots(&saved.write(), humans)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> J {
        json!({
            "version":1,"host_slot":255,"next_slot_id":256,"auto_admit":false,
            "slots":[
                {"id":255,"order":1,"uid":"host","name":"Host","team":1,"kind":"player"},
                {"id":258,"order":2,"uid":"two","name":"Other","team":4,"kind":"player","team_reserved":true,"next_team":3},
                {"id":260,"order":3,"uid":"three","name":"Bot 1","team":9,"kind":"bot","bot_ai":3,"bot_difficulty":4}
            ]
        })
    }
    #[test]
    fn occupied_command_order_excludes_vacancies_and_preserves_team_and_bot_assignments() {
        let mut input = fixture();
        for (id, order) in [(261, 4), (262, 5)] {
            input["slots"].as_array_mut().unwrap().push(json!({
                "id":id,"uid":format!("party-{id}"),"order":order,
                "name":"Guest","team":order,"kind":"player"
            }));
        }
        let occupied = occupied_slots(&input, &[255, 262, 258]).unwrap();
        let active = command_slots(&occupied, 3, true).unwrap();
        let slots = active["slots"].as_array().unwrap();
        assert_eq!(
            slots
                .iter()
                .map(|v| v["id"].as_u64().unwrap())
                .collect::<Vec<_>>(),
            [255, 262, 260, 258]
        );
        assert_eq!(slots[1]["team"], 5);
        assert_eq!(slots[2]["bot_difficulty"], 4);
        assert_eq!(slots[3]["team"], 4);
        assert!(!active.to_string().contains("party-"));
        for wrong in [
            &[255, 258, 258][..],
            &[255, 260],
            &[255, 999],
            &[258, 255],
            &[],
        ] {
            assert!(occupied_slots(&input, wrong).is_err());
        }
    }

    #[test]
    fn linked_roster_fills_reserved_seats_then_balances_new_players() {
        let mut input = fixture();
        input["slots"][1]["profile"] = json!("private-id");
        assert!(command_slots(&input, 3, true).is_err());
        input["auto_admit"] = json!(true);
        let result = command_slots(&input, 4, true).unwrap();
        assert_eq!(result["slots"].as_array().unwrap().len(), 5);
        assert_eq!(result["slots"][1]["team"], 4);
        assert_eq!(result["slots"][2]["bot_difficulty"], 4);
        assert_eq!(result["slots"][3]["team"], 2);
        assert_eq!(result["slots"][4]["team"], 1);
        assert_eq!(result["allow_latecomers"], false);
        assert!(!result.to_string().contains("private-id"));
        assert_eq!(command_slots(&result, 4, true).unwrap(), result);
        assert!(command_slots(&input, 33, true).is_err());
    }

    #[test]
    fn version_one_retains_reserved_teams_bot_overrides_and_defaults() {
        let saved = Saved::parse(&fixture()).unwrap();
        assert_eq!(saved.meta.next, 261);
        assert!(saved.meta.late);
        assert_eq!(saved.meta.style, 1);
        let roundtrip = Saved::parse(&saved.write()).unwrap();
        assert_eq!(roundtrip.slots, saved.slots);
        assert_eq!(roundtrip.meta, saved.meta);
        assert!(!roundtrip.accepts(3));
    }
    #[test]
    fn invalid_definitions_and_duplicate_profiles_are_rejected() {
        for (key, value) in [
            ("id", json!(255)),
            ("order", json!(1)),
            ("team", json!(4097)),
            ("next_team", json!(0)),
            ("uid", json!("host")),
            ("bot_ai", json!(4)),
            ("bot_difficulty", json!(6)),
        ] {
            let mut data = fixture();
            data["slots"][1][key] = value;
            assert!(Saved::parse(&data).is_none(), "{key}");
        }
        let mut data = fixture();
        data["slots"][0]["profile"] = json!("A");
        data["slots"][1]["profile"] = json!("A");
        assert!(Saved::parse(&data).is_none());
        data["slots"][1]["profile"] = json!("B");
        data["host_slot"] = json!(260);
        assert!(Saved::parse(&data).is_none());
    }
    #[test]
    fn saved_host_and_profile_bindings_survive_reassignment() {
        let mut saved = Saved::parse(&fixture()).unwrap();
        let defs = [slot(8, "two"), slot(9, "extra")];
        let people = [seat(8, 1, 0), seat(9, 1, 1), seat(23, 255, 0)];
        let live = Roster {
            slots: defs.as_slice().into(),
            players: people.as_slice().into(),
        };
        let mut old = Authority::new(23);
        old.leaders[1] = 9;
        assert!(saved.stage(live, &old).is_none());
        saved.meta.automatic = true;
        let (matched, roles) = saved.stage(live, &old).unwrap();
        assert_eq!(matched, BTreeMap::from([(255, 23), (258, 8), (261, 9)]));
        assert_eq!(roles.leaders[1], 261);
        assert_eq!(roles.host, 255);
        assert_eq!(saved.slots[&261].uid, "extra");
        assert!(Saved::parse(&saved.write()).is_some());
    }
}
