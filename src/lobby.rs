//! Local presets resolve files and seat preferences once. A replay embeds
//! the resulting typed simulation state, never a path to a mod or profile.
pub mod room;
use crate::{model::*, modes::Mode};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Tactics {
    #[default]
    Lobby,
    Mode,
    PvE,
    PvP,
}
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Difficulty {
    #[default]
    Lobby,
    Mode,
    Casual,
    Hardcore,
    Expert,
}
fn rotate<T: PartialEq + Copy>(list: &[T], value: T, reverse: bool) -> T {
    let i = list.iter().position(|&n| n == value).unwrap_or(0);
    list[(i + if reverse { list.len() - 1 } else { 1 }) % list.len()]
}
impl Difficulty {
    pub fn cycle(self, reverse: bool, inherit: bool) -> Self {
        use Difficulty::*;
        rotate(
            &[Lobby, Mode, Casual, Hardcore, Expert][usize::from(!inherit)..],
            self,
            reverse,
        )
    }
    fn base(self, mode: Mode) -> u8 {
        match self {
            Self::Expert => 2,
            Self::Casual => 0,
            Self::Mode | Self::Lobby if mode == Mode::Survival => 0,
            _ => 1,
        }
    }
}
impl Tactics {
    pub fn cycle(self, reverse: bool, inherit: bool) -> Self {
        use Tactics::*;
        rotate(
            &[Lobby, Mode, PvE, PvP][usize::from(!inherit)..],
            self,
            reverse,
        )
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Seat {
    pub human: bool,
    pub team: Team,
    pub race: Race,
    pub profile: String,
    pub handicap: Option<bool>,
    pub tactics: Tactics,
    pub difficulty: Difficulty,
}
impl Default for Seat {
    fn default() -> Self {
        Self {
            human: false,
            team: 1,
            race: Race::Rabbit,
            profile: String::new(),
            handicap: None,
            tactics: Tactics::Lobby,
            difficulty: Difficulty::Lobby,
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Story {
    Overgrowth,
    Lugaru,
    Drika,
    Therium,
    Training,
}
impl Story {
    pub fn label(self) -> &'static str {
        match self {
            Self::Overgrowth => "Overgrowth Story",
            Self::Lugaru => "Lugaru",
            Self::Drika => "Drika",
            Self::Therium => "Therium-2",
            Self::Training => "Training",
        }
    }
    pub fn manifest(self) -> Result<std::path::PathBuf, String> {
        let dir = match self {
            Self::Overgrowth => "wolfire_overgrowth_campaign",
            Self::Lugaru => "wolfire_lugaru_campaign",
            Self::Drika => "wolfire_drika",
            Self::Therium => "wolfire_timbles_therium",
            Self::Training => {
                return crate::scenery::asset("Levels/tutorial.xml")
                    .ok_or_else(|| "Training is missing from Overgrowth Data".into());
            }
        };
        crate::scenery::asset(&format!("Mods/{dir}/mod.xml"))
            .ok_or_else(|| format!("{} campaign is missing from Overgrowth Data", self.label()))
    }
    pub fn cycle(self, reverse: bool) -> Self {
        let mut selected = self;
        for _ in 0..5 {
            selected = rotate(
                &[
                    Self::Overgrowth,
                    Self::Lugaru,
                    Self::Drika,
                    Self::Therium,
                    Self::Training,
                ],
                selected,
                reverse,
            );
            if selected.manifest().is_ok() {
                break;
            }
        }
        selected
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Eq, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Preset {
    pub story: Option<Story>,
    pub mode: Mode,
    pub seed: u64,
    pub seats: Vec<Seat>,
    pub tactics: Tactics,
    pub difficulty: Difficulty,
    pub limit: i32,
    pub rounds: u16,
    pub map: Option<String>,
    pub rules: Option<String>,
    pub friendly_fire: Option<bool>,
    pub progression: Option<bool>,
    pub economy: Economy,
    pub variant: Option<GameRules>,
    pub rates: [Option<u8>; 7],
    pub packages: Vec<String>,
    pub map_style: crate::variant::Preset,
    pub scaling: Option<bool>,
    pub gravity: Option<i32>,
    pub damage: Option<i32>,
    pub jump: Option<i32>,
    pub speed: Option<i32>,
}
impl Default for Preset {
    fn default() -> Self {
        Self {
            mode: Mode::Deathmatch,
            story: None,
            seed: 7,
            tactics: Tactics::Mode,
            difficulty: Difficulty::Hardcore,
            seats: (0..4)
                .map(|i| Seat {
                    human: i == 0,
                    team: if i < 2 { 1 } else { 2 },
                    ..Default::default()
                })
                .collect(),
            limit: 0,
            rounds: 0,
            map: None,
            rules: None,
            friendly_fire: None,
            progression: None,
            economy: Economy::default(),
            variant: None,
            rates: [None; 7],
            packages: Vec::new(),
            map_style: crate::variant::Preset::Original,
            scaling: None,
            gravity: None,
            damage: None,
            jump: None,
            speed: None,
        }
    }
}
// Only explicit UI choices override a rules bundle. -1 means no time limit.
#[derive(Default, Serialize, Deserialize, Clone, Debug, Eq, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Economy {
    pub shared: Option<bool>,
    pub shop: Option<bool>,
    pub healing: Option<bool>,
    pub free_choices: Option<bool>,
    pub gain_damage: Option<bool>,
    pub gain_kill: Option<bool>,
    pub gain_checkpoint: Option<bool>,
    pub gain_round: Option<bool>,
    pub gain_match: Option<bool>,
    pub lose_damage: Option<bool>,
    pub lose_death: Option<bool>,
    pub timer_seconds: Option<i32>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameRules {
    pub options: crate::modes::MatchOptions,
    pub traits: crate::traits::Config,
}
impl GameRules {
    pub fn new(mode: Mode) -> Self {
        Self {
            options: crate::modes::MatchOptions::for_mode(mode),
            traits: Default::default(),
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        let o = &self.options;
        if o.hill_interval == 0
            || !(1..=1000).contains(&o.rounds)
            || !(0..=1000000).contains(&o.limit)
        {
            return Err("Invalid match options".into());
        }
        self.traits.validate()
    }
}
impl Preset {
    pub fn apply_settings(&self, s: &mut State) -> Result<(), String> {
        if let Some(path) = &self.rules {
            crate::mods::apply_file(s, Path::new(path))?;
        }
        if !self.packages.is_empty() {
            if self.packages.iter().any(|p| p.ends_with(".xml")) {
                return Err("Select a package ID".into());
            }
            crate::mods::manifest::resolve(
                &mut s.rules,
                Path::new("."),
                &self.packages,
                &Default::default(),
            )?;
        }
        self.apply_economy(&mut s.rules.economy)?;
        if let Some(v) = &self.variant {
            v.validate()?;
            crate::modes::configure(s, v.options.clone());
            s.rules.traits = v.traits.clone();
        }
        if self.rounds > 0 {
            s.game.options.rounds = self.rounds;
        }
        if self.limit > 0 {
            s.game.options.limit = self.limit;
        }
        let d = &mut s.rules.difficulty;
        for (v, field) in self.rates.iter().zip([
            &mut d.time,
            &mut d.completion,
            &mut d.performance,
            &mut d.rate,
            &mut d.stats,
            &mut d.ai,
            &mut d.equipment,
        ]) {
            if let Some(v) = v {
                *field = *v;
            }
        }
        macro_rules! apply{($($field:ident),*)=>{$(if let Some(x)=self.$field{s.rules.$field=x;})*}}
        apply!(
            friendly_fire,
            progression,
            scaling,
            gravity,
            damage,
            jump,
            speed
        );
        s.rules.validate()
    }
    pub fn apply_economy(&self, cfg: &mut crate::shop::Config) -> Result<(), String> {
        macro_rules! update { ($($name:ident),*) => {$(if let Some(value)=self.economy.$name {cfg.$name=value;})*} }
        update!(
            shared,
            shop,
            healing,
            free_choices,
            gain_damage,
            gain_kill,
            gain_checkpoint,
            gain_round,
            gain_match,
            lose_damage,
            lose_death
        );
        match self.economy.timer_seconds {
            None => {}
            Some(-1) => cfg.timer_seconds = None,
            Some(n) => cfg.timer_seconds = Some(n.try_into().map_err(|_| "Invalid shop timer")?),
        }
        for (i, seat) in self.seats.iter().enumerate() {
            let id = i as Id + 1;
            match seat.handicap {
                Some(true) => {
                    cfg.handicaps.insert(id);
                }
                Some(false) => {
                    cfg.handicaps.remove(&id);
                }
                None => {}
            }
        }
        Ok(())
    }
    fn validate(&self) -> Result<(), String> {
        if self.seats.is_empty() || self.seats.len() > 32 || !self.seats[0].human {
            return Err("Set up between 1 and 32 seats with a human first.".into());
        }
        for seat in &self.seats {
            if seat.team == 0
                || seat.team > 32
                || seat.profile.len() > 96
                || seat.profile.chars().any(char::is_control)
            {
                return Err("Invalid team or player name".into());
            }
        }
        if !(0..=1000000).contains(&self.limit) || self.rounds > 1000 {
            return Err("Invalid score or rounds".into());
        }
        Ok(())
    }
    pub fn save(&self, path: &str) -> Result<(), String> {
        self.validate()?;
        let tmp = Path::new(path).with_extension(format!("{}.preset.tmp", std::process::id()));
        let data = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        fs::write(&tmp, data)
            .and_then(|_| fs::rename(&tmp, path))
            .map_err(|e| e.to_string())
    }
    pub fn load(path: &str) -> Result<Self, String> {
        let p: Preset = serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        p.validate()?;
        Ok(p)
    }
    fn bot_settings(&self, a: &mut Actor, seat: &Seat) {
        if a.bot {
            let style = if seat.tactics == Tactics::Lobby {
                self.tactics
            } else {
                seat.tactics
            };
            a.local_senses = style == Tactics::PvE;
            let selected = if seat.difficulty == Difficulty::Lobby {
                self.difficulty
            } else {
                seat.difficulty
            };
            a.training = selected.base(self.mode);
        }
    }
    /// Story IDs 1..=32 travel with the players. XML actors, raiders and
    /// purchased companions use disjoint namespaces.
    pub fn campaign(&self, manifest: &Path, start: usize, count: usize) -> Result<State, String> {
        self.campaign_reporting(manifest, start, count, |_, _| true)
    }
    pub fn campaign_reporting(
        &self,
        manifest: &Path,
        start: usize,
        count: usize,
        report: impl FnMut(usize, usize) -> bool,
    ) -> Result<State, String> {
        self.validate()?;
        if self.mode != Mode::Campaign {
            return Err("Choose Campaign for a story manifest".into());
        }
        let mut s = crate::campaign::load_reporting(manifest, self.seed, start, count, report)?;
        self.apply_settings(&mut s)?;
        for (k, seat) in self.seats.iter().enumerate().skip(1) {
            let id = k as Id + 1;
            crate::campaign::join(&mut s, id)?;
            let a = s.actors.get_mut(&id).unwrap();
            a.bot = !seat.human;
            a.race = seat.race;
            a.max_hp = Actor::new(1, a.bot, a.pos, a.race).max_hp;
            a.hp = a.max_hp;
            self.bot_settings(a, seat);
        }
        Ok(s)
    }
    pub fn build(&self, arena: Arena) -> Result<State, String> {
        self.validate()?;
        if self.mode == Mode::Campaign
            && self.map.is_none()
            && let Some(story) = self.story
        {
            return self.campaign(&story.manifest()?, 0, 0);
        }
        let mut arena = match &self.map {
            Some(m) => crate::import::load(Path::new(m))?,
            None => arena,
        };
        if self.map_style != crate::variant::Preset::Original {
            crate::variant::pickups(&mut arena, self.map_style, self.seed);
        }
        let mut s = State {
            mode: self.mode,
            seed: self.seed,
            arena,
            ..Default::default()
        };
        let mut count = std::collections::BTreeMap::<Team, i32>::new();
        for (n, seat) in self.seats.iter().enumerate() {
            if self.mode == Mode::Sandbox && n > 0 {
                continue;
            }
            let team = seat.team;
            let i = count.entry(team).or_default();
            let mut p = s.arena.spawn(team);
            if *i > 0 {
                let sign = if *i % 2 == 0 { 1 } else { -1 };
                let mut q = p + V::new(sign * (1 + *i % 4 / 2) * M, 0, *i / 4 * M);
                if let Some(y) = s.arena.floor(q).filter(|y| y.abs_diff(p.y) < M as u32) {
                    q.y = y;
                    if s.arena.headroom(q) {
                        p = q;
                    }
                }
            }
            *i += 1;
            let mut a = Actor::new(team, !seat.human, p, seat.race);
            self.bot_settings(&mut a, seat);
            let look = (s.arena.spawn(if team == 1 { 2 } else { 1 }) - p)
                .flat()
                .unit();
            if look != V::ZERO {
                a.facing = look
            }
            s.actors.insert(n as Id + 1, a);
        }
        if self.mode == Mode::Campaign && s.actors.values().all(|a| a.team == 1) {
            s.actors
                .insert(33, Actor::new(2, true, s.arena.spawn(2), Race::Rabbit));
        }
        s.start();
        self.apply_settings(&mut s)?;
        Ok(s)
    }
}
