//! Data-only session mods. The entire resolved ruleset is part of the genesis
//! checkpoint. Replays never consult whatever mods happen to be installed.
pub mod manifest;
pub mod scaling;
use crate::{model::*, modes::Mode};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Rules {
    pub friendly_fire: bool,
    pub gravity: i32,
    pub speed: i32,
    pub damage: i32,
    pub jump: i32,
    pub recognition: u16,
    pub forget: u16,
    pub team_sight: bool,
    pub grabs: bool,
    pub traits: crate::traits::Config,
    pub progression: bool,
    pub economy: crate::shop::Config,
    pub scaling: bool,
    pub difficulty: scaling::Config,
    pub packages: BTreeMap<String, manifest::Package>,
    pub mods: BTreeMap<String, Module>,
    pub programs: BTreeMap<String, crate::script::Program>,
    /// Actor with match-level shop controls. None uses the first human.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<Id>,
}
impl Default for Rules {
    fn default() -> Self {
        Self {
            friendly_fire: false,
            gravity: 100,
            speed: 100,
            damage: 100,
            jump: 100,
            recognition: 180,
            forget: 360,
            team_sight: true,
            grabs: true,
            traits: Default::default(),
            progression: false,
            economy: Default::default(),
            scaling: false,
            difficulty: Default::default(),
            packages: BTreeMap::new(),
            mods: BTreeMap::new(),
            programs: BTreeMap::new(),
            host: None,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Module {
    pub version: u32,
    pub hooks: Vec<Hook>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hook {
    pub event: Event,
    pub team: Option<Team>,
    pub effect: Effect,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    Every(u32),
    Kill,
    Death,
    Checkpoint,
    Wave,
    Respawn,
    Round,
    Battery,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    Mend(u16),
    Armor(u16),
    Experience(u16),
    Haste(i16),
    Damage(i16),
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Runtime {
    pub scaling: scaling::Runtime,
    pub activations: BTreeMap<String, u64>,
    pub haste: BTreeMap<Id, i32>,
    pub power: BTreeMap<Id, i32>,
    pub faults: BTreeMap<String, Tick>,
    pub ranks: BTreeMap<Id, u32>,
    /// Sparse storage. Omission is equivalent to an all-zero row.
    #[serde(default)]
    pub memory: BTreeMap<String, BTreeMap<Id, crate::script::Memory>>,
}
impl Runtime {
    pub fn cells(&self, module: &str, id: Id) -> crate::script::Memory {
        self.memory
            .get(module)
            .and_then(|table| table.get(&id))
            .copied()
            .unwrap_or_default()
    }
}
impl Rules {
    pub fn validate(&self) -> Result<(), String> {
        self.traits.validate()?;
        if self.host.is_some_and(|i| !(1..=32).contains(&i)) {
            return Err("Invalid host seat".into());
        }
        if !self.difficulty.valid()
            || self.packages.len() > 64
            || self
                .packages
                .iter()
                .any(|(k, p)| k != &p.id || k.len() > 96 || p.settings.len() > 512)
        {
            return Err("invalid package or difficulty settings".into());
        }
        if !(25..=400).contains(&self.gravity)
            || !(10..=200).contains(&self.speed)
            || !(0..=500).contains(&self.damage)
            || !(10..=200).contains(&self.jump)
        {
            return Err("invalid movement or damage percentage".into());
        }
        if self.mods.len() > 128 || self.programs.len() > 32 {
            return Err("too many modules".into());
        }
        for (id, m) in &self.mods {
            if id.is_empty()
                || id.len() > 96
                || m.version == 0
                || m.hooks.len() > 128
                || m.hooks.iter().any(|h| h.event == Event::Every(0))
            {
                return Err(format!("invalid module {id}"));
            }
        }
        Ok(())
    }
}
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Bundle {
    #[serde(default)]
    packages: Vec<String>,
    #[serde(default)]
    settings: BTreeMap<String, u32>,
    #[serde(default)]
    rules: Rules,
    #[serde(default)]
    scripts: BTreeMap<String, String>,
    #[serde(default)]
    options: BTreeMap<String, serde_json::Value>,
}
pub fn apply_file(s: &mut State, path: &Path) -> Result<(), String> {
    if s.tick != 0 {
        return Err("mods must be resolved before the opening tick".into());
    }
    let mut b: Bundle = if path.extension().is_some_and(|e| e == "xml") {
        Bundle {
            packages: vec![
                path.file_name()
                    .ok_or("bad manifest")?
                    .to_string_lossy()
                    .into_owned(),
            ],
            ..Default::default()
        }
    } else {
        serde_json::from_slice(&std::fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?
    };
    if !b.rules.packages.is_empty() {
        return Err("declare mods by package name or mod.xml".into());
    }
    if !b.rules.programs.is_empty() || b.scripts.len() > 32 {
        return Err("provide scripts by relative source path".into());
    }
    let root = path.canonicalize().map_err(|e| e.to_string())?;
    let root = root.parent().ok_or("invalid rules directory")?;
    manifest::resolve(&mut b.rules, root, &b.packages, &b.settings)?;
    for (id, file) in b.scripts {
        let source = root.join(file).canonicalize().map_err(|e| e.to_string())?;
        if !source.starts_with(root)
            || !source.is_file()
            || source.extension().is_none_or(|e| e != "as")
            || source.metadata().map_err(|e| e.to_string())?.len()
                > crate::script::MAX_SOURCE as u64
            || id.is_empty()
            || id.len() > 96
            || b.rules.mods.contains_key(&id)
            || b.rules.programs.contains_key(&id)
        {
            return Err(format!("invalid script module {id}"));
        }
        let code = manifest::program(root, &source).map_err(|e| format!("{id}: {e}"))?;
        b.rules.programs.insert(id, code);
    }
    b.rules.validate()?;
    let mut table = serde_json::to_value(&s.game.options).unwrap();
    for (k, v) in b.options {
        if table.get(&k).is_none() && k != "versus" {
            return Err(format!("unknown option {k}"));
        }
        table[k] = v;
    }
    let mut opts: crate::modes::MatchOptions =
        serde_json::from_value(table).map_err(|e| e.to_string())?;
    manifest::apply(&mut b.rules, &mut opts, s.mode, &b.settings)?;
    b.rules.validate()?;
    if opts.rounds == 0 || opts.rounds > 1000 || opts.hill_interval == 0 || opts.limit < 0 {
        return Err("invalid round, hill or score options".into());
    }
    crate::modes::configure(s, opts);
    s.rules = b.rules;
    Ok(())
}
pub(crate) fn pve(s: &State) -> bool {
    matches!(s.mode, Mode::Survival | Mode::Arena | Mode::Campaign)
}
pub(crate) fn power(s: &State, id: Id) -> i32 {
    (100 + s.scripts.power.get(&id).copied().unwrap_or(0)).clamp(10, 300)
}
#[derive(Default)]
struct Delta {
    hp: i32,
    armor: u32,
    xp: u32,
    speed: i32,
    power: i32,
}
impl Delta {
    fn add(&mut self, effect: Effect, count: u32) {
        let d = self;
        match effect {
            Effect::Mend(n) => {
                d.hp =
                    d.hp.saturating_add(i32::from(n).saturating_mul(count as i32))
            }
            Effect::Armor(n) => {
                d.armor = d.armor.saturating_add(u32::from(n).saturating_mul(count))
            }
            Effect::Experience(n) => d.xp = d.xp.saturating_add(u32::from(n).saturating_mul(count)),
            Effect::Haste(n) => {
                d.speed = d
                    .speed
                    .saturating_add(i32::from(n).saturating_mul(count as i32))
            }
            Effect::Damage(n) => {
                d.power = d
                    .power
                    .saturating_add(i32::from(n).saturating_mul(count as i32))
            }
        }
    }
}
pub(crate) fn after(
    s: &mut State,
    deaths: &[Death],
    spawned: &[Id],
    events: crate::script::Events,
) {
    let mut deltas = BTreeMap::<Id, Delta>::new();
    for (&id, a) in &s.actors {
        let kills = deaths.iter().filter(|d| d.killer == Some(id)).count() as u32;
        for (name, m) in &s.rules.mods {
            for h in &m.hooks {
                if h.team.is_some_and(|t| a.team != t) {
                    continue;
                }
                let count = match h.event {
                    Event::Every(n) => u32::from(n > 0 && s.tick.is_multiple_of(n as u64)),
                    Event::Kill => kills,
                    Event::Death => u32::from(deaths.iter().any(|d| d.victim == id)),
                    Event::Checkpoint => u32::from(events.checkpoint),
                    Event::Wave => u32::from(events.wave),
                    Event::Respawn => u32::from(spawned.contains(&id)),
                    Event::Round => u32::from(events.round),
                    Event::Battery => u32::from(events.battery),
                };
                if count == 0 {
                    continue;
                }
                *s.scripts.activations.entry(name.clone()).or_default() += count as u64;
                let d = deltas.entry(id).or_default();
                d.add(h.effect, count);
            }
        }
    }
    // Each script sees only its own prior cells and the common event snapshot.
    // No effects or memory writes leave the module until every actor succeeds.
    for (name, code) in &s.rules.programs {
        if s.scripts.faults.contains_key(name) {
            continue;
        }
        let batch: Result<Vec<_>, String> = s
            .actors
            .keys()
            .map(|&id| {
                let kills = deaths.iter().filter(|d| d.killer == Some(id)).count() as u32;
                let cells = s.scripts.cells(name, id);
                crate::script::run_events(
                    code,
                    s,
                    id,
                    kills,
                    cells,
                    crate::script::Events {
                        respawn: spawned.contains(&id),
                        death: deaths.iter().any(|d| d.victim == id),
                        ..events
                    },
                )
                .map(|(effects, next)| (id, effects, (cells != next).then_some(next)))
            })
            .collect();
        match batch {
            Ok(batch) => {
                for (id, effects, changed) in batch {
                    if let Some(cells) = changed {
                        if cells == crate::script::Memory::default() {
                            if let Some(rows) = s.scripts.memory.get_mut(name) {
                                rows.remove(&id);
                            }
                        } else {
                            s.scripts
                                .memory
                                .entry(name.clone())
                                .or_default()
                                .insert(id, cells);
                        }
                    }
                    if effects.is_empty() {
                        continue;
                    }
                    *s.scripts.activations.entry(name.clone()).or_default() += 1;
                    for effect in effects {
                        deltas.entry(id).or_default().add(effect, 1)
                    }
                }
            }
            Err(_) => {
                s.scripts.faults.insert(name.clone(), s.tick);
            }
        }
    }
    for (id, d) in deltas {
        if d.xp > 0 {
            let payer = if crate::shop::enabled(s) {
                crate::shop::wallet(s, id)
            } else {
                id
            };
            let a = s.actors.get_mut(&payer).unwrap();
            a.xp = a.xp.saturating_add(d.xp);
        }
        let a = s.actors.get_mut(&id).unwrap();
        a.armor = d.armor.saturating_add(u32::from(a.armor)).min(85) as u16;
        if d.hp > 0 {
            crate::combat::heal(s, id, d.hp, d.hp)
        }
        for (table, n) in [
            (&mut s.scripts.haste, d.speed),
            (&mut s.scripts.power, d.power),
        ] {
            if n != 0 {
                let v = table.entry(id).or_default();
                *v = v.saturating_add(n).clamp(-80, 150);
            }
        }
    }
    s.scripts.haste.retain(|id, _| s.actors.contains_key(id));
    s.scripts.power.retain(|id, _| s.actors.contains_key(id));
    s.scripts.ranks.retain(|id, _| s.actors.contains_key(id));
    // Keep defeated actors across their respawn. Despawned actors and unloaded
    // modules must not accumulate rows or leak data into a later allocation.
    s.scripts.memory.retain(|module, rows| {
        rows.retain(|id, _| s.actors.contains_key(id));
        !rows.is_empty() && s.rules.programs.contains_key(module)
    });
}
