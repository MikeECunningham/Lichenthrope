//! Runtime PvP rules from Overdone's Online/pvp_rules.cpp (Apache-2.0).
//! Lobby seats persist across loads. Object IDs are only valid during one map.
//! No engine callback may run with the state lock held.
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, MutexGuard},
};

#[derive(Clone, Default, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Layers {
    roles: Arc<[String]>,
    spawn: f32,
    until: f32,
    power: Arc<str>,
}

fn seconds(v: &Value) -> Option<f32> {
    let n = v.as_f64()?;
    (0.0..=86400.0).contains(&n).then_some(n as f32)
}

impl Layers {
    fn timers(&self, now: f32) -> Value {
        json!({"spawn":(self.spawn-now).max(0.),"duration":(self.until-now).max(0.),"power":self.power.as_ref()})
    }

    fn parse(row: &Value, now: f32) -> Option<Self> {
        let power = row["power"].as_str()?;
        if !matches!(power, "" | "guard" | "haste" | "custom") {
            return None;
        }
        Some(Self {
            spawn: now + seconds(&row["spawn"])?,
            until: now + seconds(&row["duration"])?,
            power: power.into(),
            roles: Arc::default(),
        })
    }

    // The team's conversion policy overrides faction traits. Last survivor
    // protection can override this again, before the active powerup applies.
    fn resolve(&self, now: f32, base: i32, policy: i32, mut get: impl FnMut(&str) -> i32) -> i32 {
        let mut value = base;
        let mut apply = |layer: &str, value: &mut i32| {
            let choice = get(layer);
            if choice != i32::MIN {
                *value = choice;
            }
        };
        if now < self.spawn {
            apply("respawn", &mut value)
        }
        let mut last = false;
        for role in self.roles.iter() {
            if role == "last" {
                last = true;
            } else {
                apply(role, &mut value)
            }
        }
        if policy > 0 {
            value = policy - 1;
        }
        if last {
            apply("last", &mut value)
        }
        if now < self.until && !self.power.is_empty() {
            apply(&self.power, &mut value)
        }
        value
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Runtime {
    actors: BTreeMap<i32, Layers>,
    betrayals: BTreeMap<i32, u32>,
    pads: BTreeMap<i32, f32>,
    next_pickup: f32,
    dirty: bool,
    filtered: bool,
    refresh: f32,
}

static STATE: Mutex<Runtime> = Mutex::new(Runtime {
    actors: BTreeMap::new(),
    betrayals: BTreeMap::new(),
    pads: BTreeMap::new(),
    next_pickup: 0.,
    dirty: false,
    filtered: false,
    refresh: 0.,
});
pub(super) fn state() -> MutexGuard<'static, Runtime> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub(super) struct Seat {
    pub(super) actor: i32,
    pub(super) player: i32,
    pub(super) slot: String,
}

impl Runtime {
    pub(super) fn export(&self, now: f32, seats: &[Seat], wire: bool) -> Value {
        if wire {
            let rows: Vec<_> = seats
                .iter()
                .filter_map(|seat| {
                    let layer = self.actors.get(&seat.actor)?;
                    let mut row = layer.timers(now);
                    row["id"] = seat.actor.into();
                    if !layer.roles.is_empty() {
                        row["roles"] = json!(&*layer.roles);
                    }
                    Some(row)
                })
                .collect();
            return json!({"action":"pvp_traits","actors":rows});
        }
        let mut actors = serde_json::Map::new();
        for seat in seats {
            let Some(layer) = self.actors.get(&seat.actor) else {
                continue;
            };
            let mut row = layer.timers(now);
            row["betrayals"] = self
                .betrayals
                .get(&seat.player)
                .copied()
                .unwrap_or(0)
                .into();
            actors.insert(seat.slot.clone(), row);
        }
        let pads: Vec<_> = self
            .pads
            .iter()
            .filter(|&(_, t)| *t > now)
            .map(|(id, t)| json!([id, t - now]))
            .collect();
        json!({"actors":actors,"pads":pads})
    }

    pub(super) fn restore(&mut self, now: f32, data: &Value, seats: &[Seat]) -> Option<()> {
        if data.is_null() {
            return Some(());
        }
        let actors = data["actors"].as_object()?;
        let pads = data["pads"].as_array()?;
        if actors.len() > 4096 || pads.len() > 4096 {
            return None;
        }
        let mut timers = BTreeMap::new();
        for (key, row) in actors {
            let count = row["betrayals"].as_u64()?;
            if count > 100_000 {
                return None;
            }
            timers.insert(key.as_str(), (Layers::parse(row, now)?, count as u32));
        }
        let mut restored = Vec::with_capacity(pads.len());
        for row in pads {
            let pair = row.as_array()?;
            if pair.len() != 2 {
                return None;
            }
            restored.push((
                i32::try_from(pair[0].as_i64()?).ok()?,
                now + seconds(&pair[1])?,
            ));
        }
        // Validation above is all-or-nothing. Preserve the current roles
        // assigned by the round script when loading saved durations.
        for seat in seats {
            if let Some((timer, count)) = timers.get(seat.slot.as_str()) {
                let layer = self.actors.entry(seat.actor).or_default();
                layer.spawn = timer.spawn;
                layer.until = timer.until;
                layer.power = timer.power.clone();
                self.betrayals.insert(seat.player, *count);
            }
        }
        self.pads.extend(restored);
        self.dirty = true;
        Some(())
    }
    pub(super) fn receive(&mut self, now: f32, data: &Value) -> Option<()> {
        let rows = data.as_array()?;
        if rows.len() > 4096 {
            return None;
        }
        let mut next = BTreeMap::<i32, Layers>::new();
        for row in rows {
            let id = i32::try_from(row["id"].as_i64()?).ok()?;
            let mut state = Layers::parse(row, now)?;
            if let Some(roles) = row["roles"].as_array() {
                state.roles = roles
                    .iter()
                    .filter_map(Value::as_str)
                    .map(String::from)
                    .collect();
            }
            next.insert(id, state);
        }
        self.actors = next;
        Some(())
    }
    pub(super) fn roles(&mut self, id: i32, names: &str) {
        let state = self.actors.entry(id).or_default();
        let entries = names.split(',').filter(|s| !s.is_empty());
        if entries.clone().ne(state.roles.iter().map(String::as_str)) {
            state.roles = entries.map(String::from).collect();
            self.dirty = true;
        }
    }
    pub(super) fn due(&mut self, now: f32) -> bool {
        if !self.dirty && now < self.refresh {
            return false;
        }
        self.refresh = now + 2.;
        self.dirty = false;
        true
    }
    pub(super) fn grant(&mut self, id: i32, power: &str, until: f32) {
        if !matches!(power, "custom" | "guard" | "haste") {
            return;
        }
        let entry = self.actors.entry(id).or_default();
        entry.power = power.into();
        entry.until = until;
        self.dirty = true;
    }
    pub(super) fn respawn(&mut self, id: i32, until: f32) {
        let entry = self.actors.entry(id).or_default();
        entry.spawn = until;
        entry.power = Arc::default();
        entry.until = 0.;
        self.dirty = true;
    }
    fn pickup_checks(&mut self, now: f32) -> Vec<(i32, bool)> {
        if self.pads.is_empty() || now < self.next_pickup {
            return Vec::new();
        }
        self.next_pickup = now + 0.08;
        self.pads
            .iter()
            .filter(|&(_, at)| *at <= now)
            .map(|(&id, &at)| (id, at > 0.))
            .collect()
    }
}

/// Serialize common actor IDs and simulation deadlines, never live handles.
pub fn with_traits<T>(visit: impl FnOnce(&mut Runtime) -> T) -> T {
    visit(&mut state())
}

pub(super) fn reset() {
    *state() = Runtime::default()
}

pub(super) fn forget(id: i32) {
    let mut run = state();
    run.dirty |= run.actors.remove(&id).is_some();
}

pub(super) fn betrayal(player: i32) -> bool {
    let mut run = state();
    let count = run.betrayals.entry(player).or_default();
    *count = count.saturating_add(1);
    *count == 3
}

pub(crate) fn resolve(
    id: i32,
    now: f32,
    base: i32,
    policy: i32,
    get: impl FnMut(&str) -> i32,
) -> i32 {
    let layers = state().actors.get(&id).cloned().unwrap_or_default();
    layers.resolve(now, base, policy, get)
}

pub(super) fn filter_map() -> bool {
    !std::mem::replace(&mut state().filtered, true)
}

pub(super) fn inactive(id: i32, now: f32) -> bool {
    *state().pads.entry(id).or_default() > now
}

// The scene adapter returns a negative value if the object is missing or
// unusable, zero for a re-enabled pad, and the cooldown on a successful claim.
pub(super) fn pickups(now: f32, mut check: impl FnMut(i32, bool) -> f32) {
    let pads = state().pickup_checks(now);
    for (id, enable) in pads {
        let cooldown = check(id, enable);
        if cooldown >= 0.
            && let Some(at) = state().pads.get_mut(&id)
        {
            *at = if cooldown > 0. {
                now + cooldown.clamp(1., 86400.)
            } else {
                0.
            };
        }
    }
}
pub(super) fn weapon(filter: i32, category: i32, eligible: bool) -> bool {
    eligible
        && (filter == 1
            || filter.checked_sub(1) == Some(category)
            || (filter < 0 && filter.checked_neg() != Some(category)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seat(actor: i32, player: i32, slot: &'static str) -> Seat {
        Seat {
            actor,
            player,
            slot: slot.into(),
        }
    }

    #[test]
    fn precedence_is_base_spawn_roles_conversion_policy_last_powerup() {
        let mut runtime = Runtime::default();
        runtime.respawn(15, 4.);
        runtime.roles(15, ",zombie,last,alpha,,");
        runtime.grant(15, "guard", 3.);
        let l = &runtime.actors[&15];
        let get = |name: &str| match name {
            "respawn" => 10,
            "zombie" => 20,
            "alpha" => i32::MIN,
            "last" => 30,
            "guard" => 40,
            _ => unreachable!(),
        };
        assert_eq!(l.resolve(2., 1, 2, get), 40);
        assert_eq!(l.resolve(3., 1, 2, get), 30);
        assert_eq!(l.resolve(4., 1, 2, |_| i32::MIN), 1);
        runtime.roles(15, "zombie,alpha");
        let l = &runtime.actors[&15];
        assert_eq!(l.resolve(4., 1, 0, get), 20);
        assert_eq!(l.resolve(4., 1, 1, get), 0);
        runtime.roles(15, "");
        let l = &runtime.actors[&15];
        assert_eq!(l.resolve(3., 1, 0, get), 10);
        assert_eq!(l.resolve(4., 1, 0, get), 1);
    }
    #[test]
    fn save_restore_by_slot_rebases_timers_and_keeps_new_roles() {
        let mut run = Runtime::default();
        run.respawn(10, 12.);
        run.grant(10, "haste", 16.25);
        run.roles(10, "human");
        run.betrayals.insert(4, 2);
        run.pads.extend([(3, 7.), (4, 19.)]);
        let save = run.export(10., &[seat(10, 4, "abc")], false);
        assert_eq!(save["pads"], json!([[4, 9.]]));
        let mut fresh = Runtime::default();
        fresh.roles(20, "leader");
        fresh.restore(1., &save, &[seat(20, 6, "abc")]).unwrap();
        assert_eq!(fresh.betrayals[&6], 2);
        assert_eq!(fresh.actors[&20].spawn, 3.);
        assert_eq!(fresh.actors[&20].until, 7.25);
        assert_eq!(&*fresh.actors[&20].roles, ["leader"]);
        assert_eq!(fresh.pads[&4], 10.);
        assert!(!fresh.actors.contains_key(&10));
    }
    #[test]
    fn bad_card_has_no_partial_effect() {
        let mut run = Runtime::default();
        run.respawn(10, 12.);
        let seats = [seat(10, 4, "abc")];
        let mut doc = run.export(10., &seats, false);
        doc["pads"] = json!([[2, 10], [4, 100000]]);
        assert!(run.restore(24., &doc, &seats).is_none());
        assert_eq!(run.actors[&10].spawn, 12.);
        assert!(run.pads.is_empty());
    }
    #[test]
    fn incoming_snapshot_commits_once_and_expires_removed_avatars() {
        let mut host = Runtime::default();
        host.respawn(1, 15.);
        host.roles(1, "carrier,jug");
        assert!(host.due(11.));
        assert!(!host.due(12.));
        host.roles(1, "carrier,,jug");
        assert!(!host.due(12.));
        assert!(host.due(13.));
        let wire = host.export(13., &[seat(1, 7, "")], true);
        let mut client = Runtime::default();
        client.respawn(5, 90.);
        let mut bad = wire["actors"].clone();
        bad.as_array_mut().unwrap().push(json!({}));
        assert!(client.receive(0., &bad).is_none());
        assert!(client.actors.contains_key(&5));
        client.receive(0., &wire["actors"]).unwrap();
        assert!(!client.actors.contains_key(&5));
        assert_eq!(client.actors[&1].spawn, 2.);
        assert_eq!(&*client.actors[&1].roles, ["carrier", "jug"]);
    }
    #[test]
    fn pickups_poll_in_marker_order_and_respect_cooldown() {
        let mut run = Runtime::default();
        run.pads.extend([(13, 3.), (4, 0.), (2, 2.)]);
        assert_eq!(run.pickup_checks(2.), [(2, true), (4, false)]);
        assert!(run.pickup_checks(2.07).is_empty());
        assert_eq!(run.pickup_checks(3.), [(2, true), (4, false), (13, true)]);
        run.grant(4, "custom", 6.);
        run.respawn(4, 4.);
        assert_eq!(run.actors[&4].until, 0.);
        assert!(run.actors[&4].power.is_empty());
    }
    #[test]
    fn map_loadout_modes_filter_catalogue_without_changing_order() {
        let candidates = |filter| {
            (1..=5)
                .filter(|&c| weapon(filter, c, c != 3))
                .collect::<Vec<_>>()
        };
        assert_eq!(candidates(1), [1, 2, 4, 5]);
        assert_eq!(candidates(5), [4]);
        assert_eq!(candidates(-4), [1, 2, 5]);
        assert!(candidates(0).is_empty());
    }
}
