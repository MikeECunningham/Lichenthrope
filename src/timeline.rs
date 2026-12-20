//! Input t advances state t to t+1. Snapshots are post-commit. Long-term
//! records keep input changes and sparse checkpoints. Recent rollback anchors
//! are RAM-only and never go into a save or change a causal hash.
use crate::cosmetics::Wardrobe;
use crate::{FORMAT_VERSION, SIMULATION_VERSION, Simulation, model::*};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};
pub const PERIOD: Tick = 240;

/// Non-causal navigation metadata. One marker per resulting tick, with
/// match transitions taking precedence over a simultaneous elimination.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Cue {
    Finish,
    Chapter,
    Round,
    Battery,
    Capture,
    Elimination,
    Wave,
}

impl Cue {
    pub fn label(self) -> &'static str {
        match self {
            Self::Finish => "Match ended",
            Self::Chapter => "New encounter",
            Self::Round => "New round",
            Self::Battery => "New battery",
            Self::Wave => "New wave",
            Self::Capture => "Capture",
            Self::Elimination => "Elimination",
        }
    }
}
const MAGIC: &[u8; 8] = b"LICHENT2";
const MAX_SIZE: u64 = 256 << 20;
pub type Hash = [u8; 32];
pub fn hex(h: Hash) -> String {
    blake3::Hash::from(h).to_hex().to_string()
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CheckpointInfo {
    pub tick: Tick,
    pub hash: Hash,
}
#[derive(Clone, Serialize, Deserialize)]
struct Checkpoint {
    info: CheckpointInfo,
    body: State,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Recording {
    format: u32,
    simulation: u32,
    rules: Rules,
    chapters: Vec<crate::campaign::Chapter>,
    arena: Arena,
    keys: BTreeMap<Tick, Checkpoint>,
    inputs: BTreeMap<Tick, Commands>,
    end: Tick,
    final_hash: Option<Hash>,
    // Display-only annotation. Old recordings predate this trailing field.
    #[serde(default)]
    names: BTreeMap<Id, String>,
    #[serde(default)]
    cues: BTreeMap<Tick, Cue>,
    #[serde(default)]
    run: Option<[u8; 16]>,
    #[serde(default)]
    tints: BTreeMap<Id, [u8; 3]>,
    #[serde(default)]
    outfits: BTreeMap<Id, Wardrobe>,
    /// Human-controlled lobby seats at a handoff boundary. This belongs to
    /// the causal stream, unlike display names or machine addresses.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    controllers: BTreeMap<Tick, Vec<u32>>,
}
impl Recording {
    fn seats(&self) -> u32 {
        let Some(key) = self.keys.get(&0) else {
            return 0;
        };
        let genesis = &key.body;
        if genesis.game.campaign.is_some() {
            return u32::MAX;
        }
        genesis
            .actors
            .keys()
            .filter(|&&id| genesis.game.original_seat(id))
            .fold(0, |bits, &id| bits | (1 << (id - 1)))
    }
    fn advance(&self, sim: &mut Simulation) {
        sim.step(self.inputs_at(sim.state().tick));
        if let Some(changes) = self.controllers.get(&sim.state().tick) {
            let seats = self.seats();
            for &humans in changes {
                sim.controllers(humans, seats);
            }
        }
    }
    pub fn checkpoints(&self) -> impl Iterator<Item = &CheckpointInfo> {
        self.keys.values().map(|k| &k.info)
    }
    pub fn cues(&self) -> &BTreeMap<Tick, Cue> {
        &self.cues
    }
    pub fn changes(&self) -> usize {
        self.inputs.len()
    }
    pub fn end(&self) -> Tick {
        self.end
    }
    pub fn version(&self) -> u32 {
        self.simulation
    }
    fn state_at_key(&self, key: &Checkpoint) -> State {
        self.expand(&key.body)
    }
    fn expand(&self, body: &State) -> State {
        let mut s = body.clone();
        s.rules = self.rules.clone();
        s.arena = if let Some(c) = s.game.campaign.as_mut() {
            c.chapters = self.chapters.clone();
            c.chapters[c.index].arena.clone()
        } else {
            self.arena.clone()
        };
        s
    }
    fn inputs_at(&self, t: Tick) -> Commands {
        self.inputs
            .range(..=t)
            .next_back()
            .map(|(_, c)| c.clone())
            .unwrap_or_default()
    }
    pub fn read(path: &str) -> Result<Self, String> {
        let mut bytes = Vec::new();
        File::open(path)
            .and_then(|f| f.take(MAX_SIZE + 1).read_to_end(&mut bytes))
            .map_err(|e| e.to_string())?;
        Self::decode(&bytes)
    }
    fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < 40 || bytes.len() as u64 > MAX_SIZE || &bytes[..8] != MAGIC {
            return Err("invalid timeline header or size".into());
        }
        if blake3::hash(&bytes[40..]).as_bytes() != &bytes[8..40] {
            return Err("damaged timeline (file checksum)".into());
        }
        let r: Self = rmp_serde::from_slice(&bytes[40..]).map_err(|e| e.to_string())?;
        if r.format != FORMAT_VERSION || r.simulation != SIMULATION_VERSION {
            return Err(format!(
                "incompatible file format {} or simulation {}",
                r.format, r.simulation
            ));
        }
        if r.cues.keys().next_back().is_some_and(|&tick| tick > r.end)
            || r.final_hash.is_none()
            || r.end > 120 * 60 * 60 * 24 * 7
            || r.keys.len() as u64 != 1 + r.end / PERIOD
            || r.inputs.keys().next_back().is_some_and(|t| *t >= r.end)
        {
            return Err("invalid tick index".into());
        }
        if r.names.iter().any(|(&id, name)| {
            !(1..=32).contains(&id) || name.len() > 96 || name.chars().any(char::is_control)
        }) {
            return Err("invalid recorded display name".into());
        }
        if r.outfits
            .iter()
            .any(|(&id, choices)| !(1..=32).contains(&id) || !choices.valid())
        {
            return Err("invalid recorded wardrobe".into());
        }
        r.rules.validate()?;
        for (n, (&t, k)) in r.keys.iter().enumerate() {
            if t != n as Tick * PERIOD
                || k.info.tick != t
                || k.body.tick != t
                || !k.body.arena.blocks.is_empty()
            {
                return Err("bad checkpoint".into());
            }
            if k.body.rules != Rules::default() {
                return Err("unexpected rules in delta".into());
            }
            if let Some(c) = &k.body.game.campaign
                && (c.index >= r.chapters.len() || !c.chapters.is_empty())
            {
                return Err("bad chapter index".into());
            }
            if k.body.actors.len() > 4096 || k.body.game.options.hill_interval == 0 {
                return Err("unsupported simulation bounds".into());
            }
        }
        let seats = r.seats();
        if r.controllers.iter().any(|(&t, changes)| {
            t == 0
                || t > r.end
                || changes.is_empty()
                || changes.len() > 64
                || changes.iter().any(|&mask| mask == 0 || mask & !seats != 0)
        }) {
            return Err("Invalid controller assignment".into());
        }
        Ok(r)
    }
    fn write(&self, path: &str) -> Result<(), String> {
        let bytes = rmp_serde::to_vec(self).map_err(|e| e.to_string())?;
        if bytes.len() as u64 + 40 > MAX_SIZE {
            return Err("record exceeds 256 MiB".into());
        }
        let dest = Path::new(path);
        let tmp = dest.with_extension(format!("ltln-{}.tmp", std::process::id()));
        let mut f = File::create_new(&tmp).map_err(|e| e.to_string())?;
        let result = (|| -> std::io::Result<()> {
            f.write_all(MAGIC)?;
            f.write_all(blake3::hash(&bytes).as_bytes())?;
            f.write_all(&bytes)?;
            f.sync_all()?;
            drop(f);
            fs::rename(&tmp, dest)?;
            #[cfg(unix)]
            File::open(
                dest.parent()
                    .filter(|d| !d.as_os_str().is_empty())
                    .unwrap_or(Path::new(".")),
            )?
            .sync_all()?;
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result.map_err(|e| e.to_string())
    }
    /// Independently recompute every key from the initial state.
    pub fn verify(&self, parallel: bool) -> Result<Hash, String> {
        let mut sim = Simulation::with_parallel(self.state_at_key(&self.keys[&0]), parallel);
        for t in 0..=self.end {
            if let Some(k) = self.keys.get(&t)
                && (sim.state().hash() != k.info.hash || self.state_at_key(k).hash() != k.info.hash)
            {
                return Err(format!("divergence at checkpoint {t}"));
            }
            if t != self.end {
                self.advance(&mut sim);
            }
        }
        let h = sim.state().hash();
        if self.final_hash.is_some_and(|expected| h != expected) {
            return Err(format!("divergence at end {}", self.end));
        }
        Ok(h)
    }
}

pub struct Timeline {
    sim: Simulation,
    record: Recording,
    anchors: BTreeMap<Tick, State>,
    network: bool,
}
impl Timeline {
    pub fn new(s: State) -> Self {
        assert_eq!(
            s.tick, 0,
            "create a timeline at genesis, or load the existing record"
        );
        let mut sim = Simulation::new(s);
        let hash = sim.state().hash();
        let initial = Checkpoint {
            body: sim.snapshot(),
            info: CheckpointInfo { tick: 0, hash },
        };
        let record = Recording {
            format: FORMAT_VERSION,
            simulation: SIMULATION_VERSION,
            rules: sim.state().rules.clone(),
            chapters: sim
                .state()
                .game
                .campaign
                .as_ref()
                .map(|c| c.chapters.clone())
                .unwrap_or_default(),
            arena: if sim.state().game.campaign.is_some() {
                Arena::default()
            } else {
                sim.state().arena.clone()
            },
            keys: BTreeMap::from([(0, initial)]),
            inputs: BTreeMap::new(),
            end: 0,
            final_hash: Some(hash),
            names: BTreeMap::new(),
            cues: BTreeMap::new(),
            run: None,
            tints: BTreeMap::new(),
            outfits: BTreeMap::new(),
            controllers: BTreeMap::new(),
        };
        Self {
            sim,
            record,
            anchors: BTreeMap::new(),
            network: false,
        }
    }
    /// Freeze display names at the start. Profiles are never read on replay.
    pub fn with_seats(s: State, seats: &[crate::lobby::Seat]) -> Self {
        let mut t = Self::new(s);
        for (i, seat) in seats.iter().take(32).enumerate() {
            let id = i as Id + 1;
            let name = seat.profile.trim();
            if !name.is_empty()
                && name.len() <= 96
                && !name.chars().any(char::is_control)
                && t.state()
                    .actors
                    .get(&id)
                    .is_some_and(|a| a.bot != seat.human)
            {
                t.record.names.insert(id, name.to_owned());
            }
        }
        t
    }
    /// Presentation and reward attribution only. Neither value enters a state hash.
    pub fn annotate(&mut self, run: [u8; 16], tints: BTreeMap<Id, [u8; 3]>) {
        self.annotate_styles(run, tints, BTreeMap::new());
    }
    pub fn annotate_styles(
        &mut self,
        run: [u8; 16],
        tints: BTreeMap<Id, [u8; 3]>,
        mut outfits: BTreeMap<Id, Wardrobe>,
    ) {
        if self.state().tick == 0 && self.record.run.is_none() {
            outfits.retain(|id, w| (1..=32).contains(id) && w.valid());
            self.record.outfits = outfits;
            self.record.run = Some(run);
            self.record.tints = tints;
        }
    }
    pub fn costume(&self, id: Id, race: Race) -> Option<&'static str> {
        self.record.outfits.get(&id)?.costume(race)
    }
    /// A purchased finish follows its original serial through assignment,
    /// throwing, drops and pickups. Map pickups have serial zero.
    pub fn finish(&self, serial: u32) -> Option<&'static str> {
        let w = self
            .state()
            .progression
            .weapons
            .get(serial.checked_sub(1)? as usize)?;
        self.record.outfits.get(&w.buyer)?.finish(w.gear)
    }
    pub fn run(&self) -> Option<[u8; 16]> {
        self.record.run
    }
    pub fn tint(&self, id: Id) -> Option<[u8; 3]> {
        self.record.tints.get(&id).copied()
    }
    /// The newest fully confirmed snapshot, at most three ticks behind on a peer.
    pub fn stages(&self, confirmed: Tick) -> &BTreeMap<Id, u32> {
        if self.state().tick <= confirmed {
            &self.state().progression.stages
        } else if let Some((_, body)) = self.anchors.range(..=confirmed).next_back() {
            &body.progression.stages
        } else {
            &self
                .record
                .keys
                .range(..=confirmed)
                .next_back()
                .unwrap()
                .1
                .body
                .progression
                .stages
        }
    }
    pub fn profile(&self, id: Id) -> &str {
        self.record
            .names
            .get(&id)
            .map(String::as_str)
            .unwrap_or_default()
    }
    pub fn state(&self) -> &State {
        self.sim.state()
    }
    pub fn record(&self) -> &Recording {
        &self.record
    }
    pub fn end(&self) -> Tick {
        self.record.end
    }
    pub fn inputs_at(&self, t: Tick) -> Commands {
        self.record.inputs_at(t)
    }
    pub fn save(&self, path: &str) -> Result<(), String> {
        self.save_at(path, self.state().tick)
    }
    pub fn save_at(&self, path: &str, tick: Tick) -> Result<(), String> {
        if tick > self.end() {
            return Err("save beyond timeline".into());
        }
        self.prefix(tick).write(path)
    }
    pub(crate) fn copy_at(&self, tick: Tick) -> Result<Self, String> {
        if tick > self.end() {
            return Err("copy beyond timeline".into());
        }
        Self::restore(self.prefix(tick))
    }
    fn prefix(&self, tick: Tick) -> Recording {
        let mut out = self.record.clone();
        out.end = tick;
        out.inputs.split_off(&tick);
        out.keys.split_off(&(tick + 1));
        out.cues.split_off(&(tick + 1));
        out.controllers.split_off(&(tick + 1));
        out.final_hash = Some(if tick == self.state().tick {
            self.state().hash()
        } else {
            let key = out.keys.values().next_back().unwrap();
            let mut sim = Simulation::new(out.state_at_key(key));
            for _ in key.info.tick..tick {
                out.advance(&mut sim);
            }
            sim.state().hash()
        });
        out
    }
    // The lobby transfers the same validated format as a save. Network peers
    // never request named files or write into a receiving machine's save slots.
    pub(crate) fn freeze(&self) -> Result<Vec<u8>, String> {
        let mut bytes = vec![0; 40];
        rmp_serde::encode::write(&mut bytes, &self.prefix(self.state().tick))
            .map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_SIZE {
            return Err("record exceeds 256 MiB".into());
        }
        let checksum = blake3::hash(&bytes[40..]);
        bytes[..8].copy_from_slice(MAGIC);
        bytes[8..40].copy_from_slice(checksum.as_bytes());
        Ok(bytes)
    }
    pub(crate) fn thaw(bytes: &[u8]) -> Result<Self, String> {
        Self::restore(Recording::decode(bytes)?)
    }
    pub fn load(path: &str) -> Result<Self, String> {
        Self::restore(Recording::read(path)?)
    }
    fn restore(record: Recording) -> Result<Self, String> {
        let key = record.keys.values().next_back().unwrap();
        let s = record.state_at_key(key);
        if s.hash() != key.info.hash {
            return Err("checkpoint hash mismatch".into());
        }
        let mut t = Self {
            sim: Simulation::new(s),
            record,
            anchors: BTreeMap::new(),
            network: false,
        };
        t.seek(t.end())?;
        if Some(t.state().hash()) != t.record.final_hash {
            return Err("final state mismatch".into());
        }
        Ok(t)
    }
    pub fn seek(&mut self, to: Tick) -> Result<(), String> {
        if to > self.end() {
            return Err(format!("tick beyond end {}", self.end()));
        }
        let (&k, point) = self.record.keys.range(..=to).next_back().unwrap();
        let anchor = self.anchors.range(k..=to).next_back();
        let now = self.state().tick;
        if now > to || now < anchor.map_or(k, |(&at, _)| at) {
            let state = if let Some((_, body)) = anchor {
                self.record.expand(body)
            } else {
                let s = self.record.state_at_key(point);
                if s.hash() != point.info.hash {
                    return Err(format!("bad checkpoint at {k}"));
                }
                s
            };
            self.sim.restore(state);
        }
        while self.state().tick < to {
            self.record.advance(&mut self.sim);
        }
        Ok(())
    }
    pub fn playable(&self, id: Id) -> bool {
        (1..=32).contains(&id)
            && self.record.seats() & (1 << (id - 1)) != 0
            && self.state().actors.contains_key(&id)
    }
    pub fn free_story_seat(&self) -> Option<Id> {
        let s = self.state();
        if s.game.campaign.is_some()
            && crate::campaign::training::lesson(s).is_none()
            && s.actors.get(&1).is_some_and(Actor::alive)
        {
            (2..=32).find(|id| !s.actors.contains_key(id))
        } else {
            None
        }
    }
    /// Transfer existing lobby actors between people and bots on a local
    /// branch or in a stopped lobby. Never rewrite earlier commands or
    /// promote a newly spawned raider, companion or story NPC.
    pub fn assign_humans(&mut self, ids: &[Id]) -> Result<(), String> {
        if self.network || self.state().game.winner.is_some() || ids.is_empty() || ids.len() > 32 {
            return Err("Change seats only in a stopped, unfinished game".into());
        }
        let mut mask = 0;
        let mut new_seat = false;
        for &id in ids {
            if self.free_story_seat() == Some(id) {
                new_seat = true;
            } else if !self.playable(id) {
                return Err("Slot cannot be controlled".into());
            }
            if mask & (1 << (id - 1)) != 0 {
                return Err("Missing or duplicate player slot".into());
            }
            mask |= 1 << (id - 1);
        }
        if self.state().rules.host.is_some_and(|id| !ids.contains(&id)) {
            return Err("The host slot needs a human controller".into());
        }
        let seats = self.record.seats();
        if !new_seat
            && self.state().actors.iter().all(|(&id, a)| {
                !(1..=32).contains(&id)
                    || seats & (1 << (id - 1)) == 0
                    || a.bot == (mask & (1 << (id - 1)) == 0)
            })
        {
            return Ok(());
        }
        let tick = self.state().tick;
        if self
            .record
            .controllers
            .get(&tick)
            .is_some_and(|changes| changes.len() >= 64)
        {
            return Err("Advance the game before changing seats again".into());
        }
        self.branch();
        self.sim.controllers(mask, seats);
        if tick > 0 {
            self.record.controllers.entry(tick).or_default().push(mask);
        }
        let hash = self.state().hash();
        if let Some(key) = self.record.keys.get_mut(&tick) {
            key.body = self.sim.snapshot();
            key.info.hash = hash;
        }
        self.anchors.split_off(&tick);
        self.record.final_hash = Some(hash);
        Ok(())
    }
    pub fn branch(&mut self) {
        let t = self.state().tick;
        if self.end() > t {
            self.record.inputs.split_off(&t);
            self.record.keys.split_off(&(t + 1));
            self.record.cues.split_off(&(t + 1));
            self.record.controllers.split_off(&(t + 1));
            self.anchors.split_off(&(t + 1));
            self.record.end = t;
            self.record.final_hash = None;
        }
    }
    pub fn step(&mut self, mut inputs: Commands) {
        self.branch();
        let t = self.state().tick;
        inputs.retain(|id, c| {
            *c != Input::default() && self.state().actors.get(id).is_some_and(|a| !a.bot)
        });
        if self
            .record
            .inputs
            .last_key_value()
            .map_or(!inputs.is_empty(), |(_, last)| *last != inputs)
        {
            self.record.inputs.insert(t, inputs.clone());
        }
        self.sim.step(inputs);
        if let Some(cue) = self.sim.last_cue() {
            self.record.cues.insert(t + 1, cue);
        }
        self.record.end = t + 1;
        self.record.final_hash = None;
        if (t + 1).is_multiple_of(PERIOD) {
            let info = CheckpointInfo {
                tick: t + 1,
                hash: self.state().hash(),
            };
            self.record.keys.insert(
                t + 1,
                Checkpoint {
                    info,
                    body: self.sim.snapshot(),
                },
            );
        }
        if self.network && (t + 1).is_multiple_of(4) {
            self.anchors.insert(t + 1, self.sim.snapshot());
            while self.anchors.len() > 34 {
                self.anchors.pop_first();
            }
        }
    }
    pub(crate) fn enable_prediction(&mut self) {
        self.network = true
    }
}
