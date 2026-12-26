//! Version 2 challenge documents for lobbies and manual game saves.
//! Parse a complete replacement first. In particular, validating a remote
//! save must never partially update local rewards, attempts or enemy stats.
use super::*;
use crate::json::jsoncpp::{Value, reader, writer};
use crate::online::challenge_scaling::{self as scaling, Encounter, Run, Settings};
use crate::view::tree;
use std::collections::{BTreeMap, BTreeSet};

const MAX_PAYLOAD: usize = 512 * 1024;

#[derive(Default)]
struct Snapshot<'a> {
    run: Run,
    lap: u32,
    level: &'a [u8],
    encounter: &'a [u8],
    enemy: Sample,
    enemy_level: &'a [u8],
    wipe_serial: u64,
    combat_serial: u64,
    latched: bool,
    foes: Vec<i32>,
    completions: BTreeSet<&'a [u8]>,
    wipes: BTreeSet<&'a [u8]>,
    records: BTreeMap<&'a [u8], Encounter>,
}

fn name(value: &Value) -> Option<&[u8]> {
    value
        .bytes()
        .filter(|bytes| bytes.len() <= scaling::MAX_KEY)
}

fn identifiers(array: &Value) -> Option<BTreeSet<&[u8]>> {
    let mut ids = BTreeSet::new();
    for element in array.elements()? {
        let key = element.bytes()?;
        if !scaling::key(key.len()) {
            return None;
        }
        ids.insert(key);
        if ids.len() > scaling::LIMIT {
            return None;
        }
    }
    Some(ids)
}

use crate::director::rates as policy;

fn difficulty(e: &Value) -> Option<(Sample, &[u8])> {
    if e.null() {
        return Some((Sample::default(), &[]));
    }
    let level = name(e.field(b"level"))?;
    let pressure = e.field(b"pressure").number()?;
    let base = e.field(b"base").number()? as f32;
    let humans = e.field(b"humans").int()?;
    let bots = e.field(b"bots").int()?;
    let ai_rate = match e.lookup(b"ai_rate") {
        None => 2,
        Some(rate) => rate.int()?,
    };
    if humans < 1
        || bots < 0
        || !(0..=4).contains(&ai_rate)
        || !(-scaling::RELIEF..=scaling::CAP).contains(&pressure)
        || (base != -1.0 && !(0.0..=1.0).contains(&base))
    {
        return None;
    }
    let mut sample = Sample {
        humans,
        bots,
        pressure: pressure as f32,
        base,
        ..Default::default()
    };
    let stats = e.field(b"stats").boolean_value()?;
    let ai = e.field(b"ai").boolean_value()?;
    let armor = e.field(b"armor").boolean_value()?;
    let weapons = e.field(b"weapons").boolean_value()?;
    if let Some(word) = e.lookup(b"rates") {
        let word = word.int()?;
        if !policy::valid(word) {
            return None;
        }
        sample.set_rates(word);
        if (
            sample.stats,
            sample.ai,
            sample.armor,
            sample.weapons,
            sample.rate(policy::AI),
        ) != (stats, ai, armor, weapons, ai_rate)
        {
            return None;
        }
    } else {
        let party = if stats { 2 } else { 0 };
        sample.set_rates(policy::pack([
            if ai { ai_rate } else { 0 },
            party,
            if armor { 2 } else { 0 },
            if weapons { 2 } else { 0 },
            party,
            2,
            party,
            0,
        ]));
    }
    Some((sample, level))
}

impl<'a> Snapshot<'a> {
    fn parse(root: &'a Value, settings: &Settings) -> Option<Self> {
        let run = Run {
            elapsed: root.field(b"seconds").number()?,
            pressure: root.field(b"pressure").number()?,
        };
        let completions = identifiers(root.field(b"completions"))?;
        let wipes = identifiers(root.field(b"wipes"))?;
        let encounters = root.field(b"encounters");
        let mut remaining = wipes.len() as u64;
        let wipe_serial = root.field(b"wipe_serial").uint64()?;
        if wipe_serial < remaining
            || !encounters.is_object()
            || !scaling::valid_counts(
                run.elapsed,
                run.pressure,
                completions.len(),
                wipes.len(),
                encounters.size() as usize,
            )
        {
            return None;
        }
        let mut records = BTreeMap::new();
        for (id, row) in encounters.entries() {
            let record = Encounter {
                wipes: row.field(b"wipes").uint()?,
                relief: row.field(b"relief").number()?,
                won: row.field(b"won").boolean_value()?,
                award: row.field(b"award").number()?,
            };
            if !scaling::valid_event(settings, id.len(), Some(&record), &mut remaining) {
                return None;
            }
            records.insert(id, record);
        }
        let (enemy, enemy_level) = difficulty(root.field(b"enemy_difficulty"))?;
        let ids = root.field(b"foes").elements()?;
        if ids.len() > scaling::LIMIT {
            return None;
        }
        // Earlier builds could leave deleted objects in the saved list.
        let foes = ids.filter_map(Value::int).filter(|i| *i >= 0).collect();
        Some(Self {
            run,
            enemy,
            enemy_level,
            records,
            completions,
            wipes,
            wipe_serial,
            foes,
            lap: root.field(b"loop").uint().unwrap_or(0),
            level: name(root.field(b"level"))?,
            encounter: name(root.field(b"encounter"))?,
            latched: root.field(b"wipe_latched").boolean_value()?,
            combat_serial: root.field(b"combat_serial").uint64()?,
        })
    }

    // Borrow string storage only within a synchronous save on the
    // simulation thread. No actor, script or lobby updates during encoding.
    unsafe fn capture(online: Ptr, state: Ptr) -> Self {
        unsafe {
            let snapshot = state.add(CHALLENGE_RUNTIME_STATE_PROGRESS);
            let mut foes = Vec::new();
            tree::visit(state.add(CHALLENGE_RUNTIME_STATE_FOES), |id| {
                foes.push(ffi::online_get_original_id(online, id.cast::<i32>().read()));
            });
            tree::visit(state.add(CHALLENGE_RUNTIME_STATE_RESTORED_FOES), |id| {
                foes.push(id.cast::<i32>().read());
            });
            let names = |offset| {
                let mut ids = BTreeSet::new();
                tree::visit(snapshot.add(offset), |item| {
                    ids.insert(text::bytes(item));
                });
                ids
            };
            let mut records = BTreeMap::new();
            tree::visit(snapshot.add(SNAPSHOT_ENCOUNTERS), |entry| {
                records.insert(
                    text::bytes(entry.add(PAIR_FIRST_2)),
                    entry.add(PAIR_SECOND_2).cast::<Encounter>().read(),
                );
            });
            Self {
                run: snapshot.cast::<Run>().read(),
                lap: state
                    .add(CHALLENGE_RUNTIME_STATE_CAMPAIGN_LOOP)
                    .cast::<u32>()
                    .read(),
                level: text::bytes(state.add(CHALLENGE_RUNTIME_STATE_LEVEL)),
                encounter: text::bytes(state.add(CHALLENGE_RUNTIME_STATE_ENCOUNTER)),
                enemy: state
                    .add(CHALLENGE_RUNTIME_STATE_ENEMY)
                    .cast::<Sample>()
                    .read(),
                enemy_level: text::bytes(state.add(CHALLENGE_RUNTIME_STATE_ENEMY_LEVEL)),
                wipe_serial: state
                    .add(CHALLENGE_RUNTIME_STATE_WIPE_SERIAL)
                    .cast::<u64>()
                    .read(),
                combat_serial: state
                    .add(CHALLENGE_RUNTIME_STATE_COMBAT_SERIAL)
                    .cast::<u64>()
                    .read(),
                latched: state
                    .add(CHALLENGE_RUNTIME_STATE_WIPE_TRACKER)
                    .add(WIPE_TRACKER_LATCHED)
                    .cast::<bool>()
                    .read(),
                completions: names(SNAPSHOT_COMPLETIONS),
                wipes: names(SNAPSHOT_WIPES),
                records,
                foes,
            }
        }
    }

    fn write(&self, root: &mut Value) {
        *root.member(b"seconds") = Value::real(self.run.elapsed);
        *root.member(b"pressure") = Value::real(self.run.pressure);
        *root.member(b"loop") = Value::unsigned(self.lap.into());
        *root.member(b"encounter") = Value::string(self.encounter);
        *root.member(b"level") = Value::string(self.level);
        *root.member(b"wipe_serial") = Value::unsigned(self.wipe_serial);
        *root.member(b"combat_serial") = Value::unsigned(self.combat_serial);
        *root.member(b"wipe_latched") = Value::boolean(self.latched);
        let enemy = self.enemy;
        if enemy.humans != 0 && !self.enemy_level.is_empty() {
            let e = root.member(b"enemy_difficulty");
            *e.member(b"level") = Value::string(self.enemy_level);
            *e.member(b"base") = Value::real(enemy.base.into());
            *e.member(b"pressure") = Value::real(enemy.pressure.into());
            *e.member(b"humans") = Value::integer(enemy.humans);
            *e.member(b"bots") = Value::integer(enemy.bots);
            *e.member(b"ai_rate") = Value::integer(enemy.rate(policy::AI));
            *e.member(b"rates") = Value::integer(enemy.rates);
            *e.member(b"ai") = Value::boolean(enemy.ai);
            *e.member(b"stats") = Value::boolean(enemy.stats);
            *e.member(b"armor") = Value::boolean(enemy.armor);
            *e.member(b"weapons") = Value::boolean(enemy.weapons);
        }
        let mut foes = Value::array();
        for &id in &self.foes {
            foes.push(Value::integer(id));
        }
        *root.member(b"foes") = foes;
        for (key, names) in [
            (b"completions".as_slice(), &self.completions),
            (b"wipes", &self.wipes),
        ] {
            let mut array = Value::array();
            for id in names {
                array.push(Value::string(id));
            }
            *root.member(key) = array;
        }
        let mut records = Value::object();
        for (id, entry) in &self.records {
            let row = records.member(id);
            *row.member(b"wipes") = Value::unsigned(entry.wipes.into());
            *row.member(b"relief") = Value::real(entry.relief);
            *row.member(b"won") = Value::boolean(entry.won);
            *row.member(b"award") = Value::real(entry.award);
        }
        *root.member(b"encounters") = records;
    }

    unsafe fn commit(&self, state: Ptr) {
        unsafe {
            scaling::replace(
                state.add(CHALLENGE_RUNTIME_STATE_PROGRESS),
                self.run,
                &self.completions,
                &self.wipes,
                &self.records,
            );
            state
                .add(CHALLENGE_RUNTIME_STATE_ENEMY)
                .cast::<Sample>()
                .write(self.enemy);
            let store = |offset, bytes: &[u8]| {
                text::assign_n(
                    state.add(offset),
                    bytes.as_ptr().cast_mut(),
                    bytes.len() as u64,
                );
            };
            store(CHALLENGE_RUNTIME_STATE_ENEMY_LEVEL, self.enemy_level);
            store(CHALLENGE_RUNTIME_STATE_LEVEL, self.level);
            store(CHALLENGE_RUNTIME_STATE_ENCOUNTER, self.encounter);
            state
                .add(CHALLENGE_RUNTIME_STATE_CAMPAIGN_LOOP)
                .cast::<u32>()
                .write(self.lap);
            state
                .add(CHALLENGE_RUNTIME_STATE_WIPE_SERIAL)
                .cast::<u64>()
                .write(self.wipe_serial);
            state
                .add(CHALLENGE_RUNTIME_STATE_COMBAT_SERIAL)
                .cast::<u64>()
                .write(self.combat_serial);
            let tracker = state.add(CHALLENGE_RUNTIME_STATE_WIPE_TRACKER);
            tracker
                .add(WIPE_TRACKER_LATCHED)
                .cast::<bool>()
                .write(self.latched);
            tracker
                .add(WIPE_TRACKER_ALL_AWAKE_SINCE)
                .cast::<f64>()
                .write(0.);
            ffi::set_clear(state.add(CHALLENGE_RUNTIME_STATE_FOES));
            let restored = state.add(CHALLENGE_RUNTIME_STATE_RESTORED_FOES);
            ffi::set_clear(restored);
            for &id in &self.foes {
                tick::insert(restored, id);
            }
        }
    }
}

fn document(snapshot: Option<&Snapshot<'_>>) -> Vec<u8> {
    let mut root = Value::object();
    *root.member(b"version") = Value::integer(2);
    if let Some(state) = snapshot {
        state.write(&mut root);
    }
    writer::encode(&root, false)
}

pub(super) unsafe fn save(online: Ptr) -> Vec<u8> {
    unsafe {
        let state = ffi::shared_ptr_access_get(online.add(ONLINE_MODE_CHALLENGE_STATE));
        let data = (!state.is_null()).then(|| Snapshot::capture(online, state));
        document(data.as_ref())
    }
}

fn decode(bytes: &[u8]) -> Option<Value> {
    if bytes.len() > MAX_PAYLOAD {
        return None;
    }
    let mut root = Value::default();
    reader::decode(bytes, &mut root, false).ok()?;
    (root.field(b"version").int()? == 2).then_some(root)
}

pub(super) unsafe fn receive(online: Ptr, payload: Ptr, validate_only: bool) -> bool {
    unsafe {
        let Some(root) = decode(text::bytes(payload)) else {
            return false;
        };
        if root.field(b"pressure").null() {
            if !validate_only {
                ffi::shared_ptr_reset(online.add(ONLINE_MODE_CHALLENGE_STATE));
            }
            return true;
        }
        let Some(state) = Snapshot::parse(&root, &sampling::rates(online)) else {
            return false;
        };
        if !validate_only {
            state.commit(encounters::ensure(online));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canonical(input: &[u8]) -> Option<Vec<u8>> {
        let settings = Settings {
            retry_relief: 0.1,
            win_gain: 0.05,
            forced_win_gain: 0.1,
            ..Settings::default()
        };
        let root = decode(input)?;
        if root.field(b"pressure").null() {
            return Some(document(None));
        }
        let mut snapshot = Snapshot::parse(&root, &settings)?;
        // Pending IDs commit to the session's ordered set.
        snapshot.foes.sort_unstable();
        snapshot.foes.dedup();
        Some(document(Some(&snapshot)))
    }

    #[test]
    fn reference_documents() {
        assert_eq!(
            canonical(br#"{"version":2}"#).unwrap(),
            b"{\"version\":2}\n"
        );
        assert!(canonical(br#"{"version":2,"pressure":0}"#).is_none());
        assert!(canonical(br#"{"version":2.5}"#).is_none());
        assert!(canonical(&vec![b' '; MAX_PAYLOAD + 1]).is_none());

        // checks/scaling_documents.py supplies cases from the Overdone
        // implementation when the reference checkout is available.
        if let Some(file) = std::env::var_os("LICH_SCALING_CASES") {
            let cases = std::fs::read(file).unwrap();
            for (i, row) in cases
                .split(|&b| b == b'\n')
                .filter(|r| !r.is_empty())
                .enumerate()
            {
                let index = row.iter().position(|&b| b == b'\t').unwrap();
                let (input, expected) = row.split_at(index);
                let actual = canonical(input).unwrap_or_else(|| b"-\n".to_vec());
                assert_eq!(
                    String::from_utf8_lossy(actual.strip_suffix(b"\n").unwrap()),
                    String::from_utf8_lossy(&expected[1..]),
                    "case {i} from {}",
                    String::from_utf8_lossy(input)
                );
            }
        }
    }

    #[test]
    fn preserve_frozen_enemy_policy_and_validate_before_commit() {
        let snapshot = Snapshot {
            run: Run {
                pressure: 0.875,
                elapsed: 284.125,
            },
            lap: 2,
            level: b"river",
            encounter: b"river|combat:6",
            enemy: Sample {
                humans: 3,
                bots: 2,
                pressure: -0.125,
                ai: true,
                rates: policy::pack([4, 3, 0, 0, 1, 4, 3, 2]),
                stats: true,
                ..Sample::default()
            },
            enemy_level: b"river",
            wipe_serial: u64::MAX,
            combat_serial: 6,
            latched: true,
            completions: BTreeSet::from([b"river|checkpoint:1".as_slice()]),
            wipes: BTreeSet::from([b"wipe:2".as_slice()]),
            records: BTreeMap::from([(
                b"river|combat:6".as_slice(),
                Encounter {
                    wipes: 1,
                    relief: 0.125,
                    ..Encounter::default()
                },
            )]),
            foes: vec![104, 219],
        };
        let payload = document(Some(&snapshot));
        assert_eq!(canonical(&payload).as_ref(), Some(&payload));
        let mut root = decode(&payload).unwrap();
        let sample = root.member(b"enemy_difficulty");
        assert_eq!(difficulty(sample).unwrap().0.rates, snapshot.enemy.rates);
        for bad in [-1, 0, 1 << 24, 5 << 21, 5 << 12] {
            *sample.member(b"rates") = Value::integer(bad);
            assert!(difficulty(sample).is_none());
        }
        sample.remove_key(b"rates");
        sample.remove_key(b"ai_rate");
        assert_eq!(difficulty(sample).unwrap().0.rate(policy::AI), 2);
        *sample.member(b"ai_rate") = Value::integer(5);
        assert!(canonical(&writer::encode(&root, false)).is_none());
        *root.member(b"enemy_difficulty") = Value::default();
        *root.member(b"wipe_serial") = Value::unsigned(0);
        assert!(canonical(&writer::encode(&root, false)).is_none());
        *root.member(b"wipe_serial") = Value::unsigned(1);
        let record = root.member(b"encounters").member(b"river|combat:6");
        *record.member(b"wipes") = Value::unsigned(2);
        assert!(canonical(&writer::encode(&root, false)).is_none());
    }
}
