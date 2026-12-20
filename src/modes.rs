//! Match state is causal, including objective timers, succession, round
//! rosters and the Survival director. There is no separate wall clock.
use crate::model::*;
mod versus;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
pub(crate) use versus::credit;
pub use versus::{
    AssaultMode, Contest, FirstWolf, GoalMotion, NextVip, NextWolf, Points, TeamScore, Versus,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Campaign,
    Arena,
    Survival,
    Sandbox,
    #[default]
    Deathmatch,
    Ctf,
    Blade,
    Hill,
    Juggernaut,
    Infection,
    Vip,
    Territories,
    Assault,
}
pub const ALL: [Mode; 13] = [
    Mode::Campaign,
    Mode::Arena,
    Mode::Survival,
    Mode::Sandbox,
    Mode::Deathmatch,
    Mode::Ctf,
    Mode::Blade,
    Mode::Hill,
    Mode::Juggernaut,
    Mode::Infection,
    Mode::Vip,
    Mode::Territories,
    Mode::Assault,
];
impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ctf => "Capture the Flag",
            Self::Blade => "Heavenly Blade",
            Self::Hill => "King of the Hill",
            Self::Juggernaut => "Big Bad Wolf",
            Self::Vip => "VIP",
            Self::Campaign => "Campaign",
            Self::Arena => "Arena",
            Self::Survival => "Survival",
            Self::Deathmatch => "Deathmatch",
            Self::Infection => "Infection",
            Self::Territories => "Territories",
            Self::Assault => "Assault",
            Self::Sandbox => "Sandbox",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlagRole {
    #[default]
    Auto,
    Attacker,
    Defender,
    Both,
}

/// Durations are integer simulation ticks. Zero lives, score and time limits
/// mean unlimited. A tied score at the limit plays on until the tie breaks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MatchOptions {
    pub limit: i32,
    pub rounds: u16,
    pub lives: u32,
    pub respawn_ticks: u32,
    pub time_limit: u32,
    pub one_sided: bool,
    pub shuffle_roles: bool,
    pub flag_roles: BTreeMap<Team, FlagRole>,
    pub defense_time: u32,
    pub enemy_carriers: bool,
    pub friendly_markers: bool,
    pub enemy_markers: bool,
    pub flag_radius: u8,
    pub capture_radius: u8,
    pub base_radius: u8,
    pub pillar_height: u8,
    pub flag_home: bool,
    pub loose_capture: bool,
    pub capture_ticks: u32,
    pub arm_ticks: u32,
    pub disarm_ticks: u32,
    pub fuse_ticks: u32,
    pub symmetric: bool,
    pub protect_last: bool,
    pub lock_territories: bool,
    pub hill_interval: u32,
    pub flag_return: u32,
    pub reset_ticks: u32,
    pub sync_respawn: bool,
    pub respawn_on_kill: bool,
    #[serde(default, skip_serializing_if = "Versus::standard")]
    pub versus: Versus,
}
impl Default for MatchOptions {
    fn default() -> Self {
        Self::for_mode(Mode::default())
    }
}
impl MatchOptions {
    pub fn for_mode(mode: Mode) -> Self {
        use Mode::*;
        Self {
            limit: match mode {
                Ctf | Assault => 3,
                Vip => 5,
                Juggernaut => 10,
                Deathmatch | Infection => 25,
                Blade | Hill | Territories => 100,
                _ => 0,
            },
            rounds: if mode == Arena { 3 } else { 1 },
            lives: 0,
            respawn_ticks: 3 * HZ,
            time_limit: if mode == Infection { 300 * HZ } else { 0 },
            one_sided: false,
            shuffle_roles: false,
            flag_roles: BTreeMap::new(),
            defense_time: 180 * HZ,
            enemy_carriers: true,
            friendly_markers: true,
            enemy_markers: true,
            flag_radius: 2,
            capture_radius: 3,
            base_radius: if mode == Ctf { 14 } else { 8 },
            pillar_height: 6,
            flag_home: false,
            loose_capture: false,
            capture_ticks: 5 * HZ,
            arm_ticks: 3 * HZ,
            disarm_ticks: 5 * HZ,
            fuse_ticks: 15 * HZ,
            symmetric: false,
            protect_last: false,
            lock_territories: false,
            hill_interval: 60 * HZ,
            flag_return: 3 * HZ,
            reset_ticks: if mode == Blade { 25 * HZ } else { 30 * HZ },
            sync_respawn: false,
            respawn_on_kill: false,
            versus: Versus::default(),
        }
    }
}

#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Zone {
    pub pos: V,
    pub owner: Team,
    pub claimant: Team,
    pub ticks: u32,
    pub contested: bool,
}
#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flag {
    pub pos: V,
    pub carrier: Option<Id>,
    pub dropped: bool,
    pub momentum: Option<V>,
    pub last_bearers: BTreeMap<Team, Id>,
    pub unattended: u32,
    pub returning: u32,
    // Assault uses the same exclusive carry/drop rules.
    pub armed_at: Option<Team>,
    pub arming_at: Option<Team>,
    pub arming: u32,
    pub disarming: u32,
    pub fuse: u32,
}
impl Flag {
    fn at(pos: V) -> Self {
        Self {
            pos,
            ..Default::default()
        }
    }
}
#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Front {
    pub enemy: Team,
    pub launched: u32,
    pub next: Tick,
    pub members: u32,
    pub out: bool,
}
#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModeState {
    /// The last few eliminations are kept with the checkpoint. Rewinding
    /// removes speculative entries instead of creating a second notification.
    #[serde(default)]
    pub recent: Vec<(Tick, Death)>,
    pub campaign: Option<crate::campaign::Campaign>,
    pub options: MatchOptions,
    pub scores: BTreeMap<Team, i32>,
    pub winner: Option<Team>,
    pub round: u16,
    pub round_wins: BTreeMap<Team, u16>,
    pub round_start: Tick,
    pub wave: u32,
    pub battery: u32,
    pub fronts: BTreeMap<Team, Front>,
    pub rest_until: Tick,
    pub flags: BTreeMap<Team, Flag>,
    pub assignments: BTreeMap<Team, FlagRole>,
    pub blade: Option<Id>,
    pub juggernaut: Option<Id>,
    pub vips: BTreeMap<Team, Id>,
    pub zones: Vec<Zone>,
    pub hill: usize,
    pub bases: BTreeMap<Team, V>,
    pub captures: BTreeMap<Id, u32>,
    pub returns: BTreeMap<Id, u32>,
    initial: BTreeMap<Id, (Team, Race, i32)>,
    death_counts: BTreeMap<Id, u32>,
    last_survivor: bool,
    successor: Option<(Id, Tick)>,
    next_raider: Id,
    fallen: BTreeSet<Id>,
    #[serde(default, skip_serializing_if = "Contest::empty")]
    pub contest: Contest,
}

impl ModeState {
    pub(crate) fn original_seat(&self, id: Id) -> bool {
        (1..=32).contains(&id) && (self.initial.contains_key(&id) || self.campaign.is_some())
    }
    pub(crate) fn initial_race(&self, id: Id) -> Option<Race> {
        self.initial.get(&id).map(|&(_, race, _)| race)
    }
}

const SEC: Tick = HZ as Tick;
const ZONE: i32 = 3 * M;
const REACH: i32 = M * 3 / 2;
fn near(a: V, b: V, radius: i32) -> bool {
    (a - b).len() <= radius
}
fn live(s: &State, id: Id) -> Option<&Actor> {
    s.actors.get(&id).filter(|a| a.alive())
}
fn pick(s: &State, stream: u32, candidates: impl Iterator<Item = Id>) -> Option<Id> {
    candidates.min_by_key(|&id| (rng(s.seed, s.tick, id, stream), id))
}
fn add(g: &mut ModeState, team: Team, points: i32) {
    let score = g.scores.entry(team).or_default();
    *score = score.saturating_add(points);
}
fn leader<K: Copy + Ord, T: Ord>(scores: &BTreeMap<K, T>) -> Option<K> {
    let (&winner, best) = scores.iter().max_by_key(|(_, v)| *v)?;
    (scores.values().filter(|v| *v == best).count() == 1).then_some(winner)
}
pub fn has_blade(s: &State, id: Id) -> bool {
    matches!(s.mode, Mode::Blade | Mode::Assault)
        && s.game.flags.values().any(|f| f.carrier == Some(id))
}
pub fn hostile(s: &State, a: Id, b: Id) -> bool {
    if crate::campaign::passive(s, a) || crate::campaign::passive(s, b) {
        return false;
    }
    if s.mode == Mode::Juggernaut
        && !s.game.options.versus.hostile_pack
        && (s.game.juggernaut.is_some() || s.game.options.versus.first_wolf == FirstWolf::Random)
    {
        return a != b && (s.game.juggernaut == Some(a) || s.game.juggernaut == Some(b));
    }
    let (Some(a), Some(b)) = (s.actors.get(&a), s.actors.get(&b)) else {
        return false;
    };
    if a.team == b.team {
        return false;
    }
    if s.mode == Mode::Survival {
        s.game
            .fronts
            .iter()
            .any(|(&t, f)| (a.team == t && b.team == f.enemy) || (b.team == t && a.team == f.enemy))
    } else {
        true
    }
}
pub fn speed_percent(s: &State, id: Id) -> i32 {
    match s.mode {
        Mode::Ctf if s.game.flags.values().any(|f| f.carrier == Some(id)) => 80,
        Mode::Juggernaut if s.game.juggernaut == Some(id) => 80,
        Mode::Infection
            if !s.game.options.symmetric && s.actors.get(&id).is_some_and(|a| a.team == 2) =>
        {
            120
        }
        _ => 100,
    }
}
pub fn jump_percent(s: &State, id: Id) -> i32 {
    if s.mode == Mode::Ctf && s.game.flags.values().any(|f| f.carrier == Some(id)) {
        85
    } else {
        100
    }
}
pub fn damage_percent(s: &State, id: Id) -> i32 {
    if s.game.juggernaut == Some(id) {
        150
    } else {
        100
    }
}

fn wolf(s: &mut State, chosen: Id) {
    if let Some(a) = s.actors.get_mut(&chosen) {
        s.game.juggernaut = Some(chosen);
        a.race = Race::Wolf;
        a.drop_all(&mut s.items);
        a.max_hp = a.max_hp.saturating_mul(5) / 2;
        if a.alive() {
            a.hp = a.max_hp;
            a.bleed = 2500;
        }
    }
}

pub fn init(s: &mut State) {
    if !s.game.fronts.is_empty() {
        let raiders: BTreeSet<_> = s.game.fronts.values().map(|f| f.enemy).collect();
        let roster: BTreeSet<_> = s.game.initial.keys().copied().collect();
        remove_actors(s, |id, a| {
            !roster.contains(&id) && a.bot && raiders.contains(&a.team)
        });
    }
    if let Some(old) = s.game.juggernaut
        && let Some(&(_, race, hp)) = s.game.initial.get(&old)
        && let Some(a) = s.actors.get_mut(&old)
    {
        a.race = race;
        a.max_hp = hp;
        a.hp = hp;
        a.bleed = 1000;
    }
    s.game = ModeState {
        options: MatchOptions::for_mode(s.mode),
        round: 1,
        round_start: s.tick,
        initial: s
            .actors
            .iter()
            .map(|(&id, a)| (id, (a.team, a.race, a.max_hp)))
            .collect(),
        ..Default::default()
    };
    start_round(s);
}
/// Apply options during setup, before any actions. A symmetric Infection
/// variant must restore the player's selected teams rather than keep the
/// default random starting zombie.
pub fn configure(s: &mut State, opts: MatchOptions) {
    if s.mode == Mode::Infection && s.game.options.symmetric != opts.symmetric {
        let zombie = pick(s, 104, s.actors.keys().copied());
        for (&id, a) in &mut s.actors {
            if opts.symmetric {
                if let Some(&(team, _, _)) = s.game.initial.get(&id) {
                    a.team = team;
                }
            } else {
                a.team = if Some(id) == zombie { 2 } else { 1 }
            }
        }
    }
    let regroup = s.mode == Mode::Infection
        && (s.game.options.symmetric != opts.symmetric
            || s.game.options.versus.starting_infected != opts.versus.starting_infected
            || s.game.options.versus.infected_percent != opts.versus.infected_percent);
    if regroup {
        s.game.contest.initial_infected.clear();
        if !opts.symmetric && opts.versus.starting_infected == 0 {
            let zombie = pick(s, 104, s.actors.keys().copied());
            for (&id, a) in &mut s.actors {
                a.team = if Some(id) == zombie { 2 } else { 1 };
            }
        }
    }
    let teams_changed = opts.versus.teams != s.game.options.versus.teams;
    s.game.options = opts;
    if teams_changed {
        versus::sides(s);
    }
    if s.mode == Mode::Ctf {
        flag_setup(s);
    }
    versus::setup(s);
    if regroup || teams_changed {
        deploy_teams(s);
    }
}
fn deploy_teams(s: &mut State) {
    let mut actors: Vec<_> = s.actors.keys().copied().collect();
    actors.sort_by_key(|&id| (rng(s.seed, s.tick, id, 473), id));
    // A later deployment may avoid an earlier reservation, never an actor
    // who will also be moved away from the previous round's position.
    for a in s.actors.values_mut() {
        a.hp = 0;
    }
    for id in actors {
        revive(s, id);
    }
}
pub fn can_capture(s: &State, team: Team) -> bool {
    s.game.assignments.get(&team) != Some(&FlagRole::Defender)
}
fn flag_setup(s: &mut State) {
    let g = &mut s.game;
    let opt = &g.options;
    g.flags.clear();
    g.assignments.clear();
    let teams: Vec<_> = g.bases.keys().copied().collect();
    if teams.is_empty() {
        return;
    }
    // Rotate role slots, not actor or team IDs. An explicitly named role
    // belongs to its original team in round one. Round results stay put.
    let mut slots = teams.clone();
    if g.round > 1 && opt.shuffle_roles {
        slots.sort_by_key(|&t| (rng(s.seed, u64::from(g.round), u32::from(t), 1317), t));
    } else {
        slots.rotate_left(usize::from(g.round.saturating_sub(1)) % teams.len());
    }
    let named = teams.iter().any(|t| {
        matches!(
            opt.flag_roles.get(t),
            Some(FlagRole::Defender | FlagRole::Both)
        )
    });
    for (index, (&slot, &team)) in teams.iter().zip(&slots).enumerate() {
        let role = if !opt.one_sided {
            FlagRole::Both
        } else if index == 0 && !named {
            FlagRole::Defender
        } else {
            match opt.flag_roles.get(&slot).copied().unwrap_or_default() {
                FlagRole::Auto => FlagRole::Attacker,
                other => other,
            }
        };
        g.assignments.insert(team, role);
    }
    if teams.len() > 1 && g.assignments.values().all(|r| *r == FlagRole::Defender) {
        g.assignments
            .insert(*slots.last().unwrap(), FlagRole::Attacker);
    }
    for (&team, &role) in &g.assignments {
        if role != FlagRole::Attacker {
            g.flags.insert(team, Flag::at(g.bases[&team]));
        }
    }
}
fn start_round(s: &mut State) {
    if s.game.options.versus.teams != 0 {
        versus::sides(s);
    }
    if s.mode == Mode::Juggernaut {
        // Each competitor scores independently even though the pack is
        // allied against the current wolf. Scores must travel with players.
        for (index, a) in s.actors.values_mut().enumerate() {
            a.team = Team::try_from(index + 1).unwrap_or(Team::MAX);
        }
    }
    let teams: BTreeSet<Team> = s.actors.values().map(|a| a.team).collect();
    for &team in &teams {
        s.game.bases.insert(team, s.arena.spawn(team));
        s.game.scores.insert(team, 0);
    }
    if matches!(s.mode, Mode::Hill | Mode::Territories | Mode::Blade) {
        let mut goals = s.arena.goals.clone();
        if goals.is_empty() {
            let center = s.arena.spawn(1).scale(1, 2) + s.arena.spawn(2).scale(1, 2);
            goals.push(ground(s, center).unwrap_or_else(|| s.arena.spawn(1)));
        }
        if s.mode == Mode::Territories && goals.len() < 2 {
            for &p in s.game.bases.values() {
                if goals.iter().all(|&q| !near(p, q, 2 * ZONE)) {
                    goals.push(p)
                }
            }
        }
        s.game.zones = goals
            .into_iter()
            .map(|pos| Zone {
                pos,
                ..Default::default()
            })
            .collect();
    }
    match s.mode {
        Mode::Ctf => flag_setup(s),
        Mode::Assault => {
            for (&team, &base) in &s.game.bases {
                s.game.flags.insert(team, Flag::at(base));
            }
        }
        Mode::Blade => {
            let center = s.game.zones[0].pos;
            s.items.retain(|(pos, _)| !near(*pos, center, REACH));
            s.game.flags.insert(0, Flag::at(center));
        }
        Mode::Juggernaut => {
            if let Some(id) = pick(s, 103, s.actors.keys().copied()) {
                wolf(s, id)
            }
        }
        Mode::Infection if !s.game.options.symmetric => {
            let zombie = pick(s, 104, s.actors.keys().copied());
            for (&id, a) in &mut s.actors {
                a.team = if Some(id) == zombie { 2 } else { 1 }
            }
        }
        Mode::Vip => {
            for team in teams {
                if let Some(id) = pick(
                    s,
                    105,
                    s.actors
                        .iter()
                        .filter(|(_, a)| a.team == team)
                        .map(|(&id, _)| id),
                ) {
                    s.game.vips.insert(team, id);
                }
            }
        }
        Mode::Survival => {
            let mut used = teams.clone();
            for team in teams {
                let Some(enemy) = (1..=Team::MAX).find(|t| !used.contains(t)) else {
                    continue;
                };
                used.insert(enemy);
                let members = s.actors.values().filter(|a| a.team == team).count() as u32;
                s.game.fronts.insert(
                    team,
                    Front {
                        enemy,
                        members,
                        ..Default::default()
                    },
                );
            }
            s.game.next_raider = s
                .actors
                .keys()
                .next_back()
                .copied()
                .unwrap_or(0)
                .wrapping_add(1);
            new_battery(s);
        }
        _ => {}
    }
    versus::setup(s);
    if s.game.round > 1 || matches!(s.mode, Mode::Infection | Mode::Juggernaut) {
        deploy_teams(s);
    }
}

fn finish(s: &mut State, team: Team) {
    let g = &mut s.game;
    let wins = g.round_wins.entry(team).or_default();
    *wins = wins.saturating_add(1);
    let rounds = g.options.rounds.max(1);
    if *wins > rounds / 2 || (g.round >= rounds && leader(&g.round_wins).is_some()) {
        g.winner = leader(&g.round_wins);
        return;
    }
    let prev = std::mem::take(g);
    g.options = prev.options;
    g.recent = prev.recent;
    g.round = prev.round.saturating_add(1);
    g.round_wins = prev.round_wins;
    g.round_start = s.tick;
    g.initial = prev.initial;
    s.projectiles.clear();
    s.memory.clear();
    s.last_seen.clear();
    s.wounds.clear();
    s.strikes.clear();
    s.items = s.arena.pickups.clone();
    for (&id, a) in &mut s.actors {
        if let Some(&(team, race, hp)) = g.initial.get(&id) {
            a.team = team;
            a.race = race;
            a.max_hp = hp
        }
        a.set_slots([Gear::Empty; 4]);
        a.respawn(s.arena.spawn(a.team));
    }
    start_round(s);
}

/// Read the entire batch of defeats against the *old* roster. A newly
/// converted player cannot retroactively infect a second player this tick.
fn defeats(s: &mut State, deaths: &[Death]) -> BTreeSet<Team> {
    versus::defeats(s, deaths);
    let mut kills = BTreeSet::new();
    let mut converts = BTreeMap::new();
    let mut vip_vacancies = BTreeSet::new();
    let mut succession = None;
    for d in deaths {
        let Some(victim) = s.actors.get(&d.victim) else {
            continue;
        };
        let team = victim.team;
        let vip = s.game.vips.get(&team) == Some(&d.victim);
        if vip {
            vip_vacancies.insert(team);
        }
        let was_wolf = s.game.juggernaut == Some(d.victim);
        if was_wolf {
            succession = Some(None);
        }
        let count = s.game.death_counts.entry(d.victim).or_default();
        *count = count.saturating_add(1);
        let Some(k) = d.killer.filter(|&k| hostile(s, k, d.victim)) else {
            continue;
        };
        let side = s.actors[&k].team;
        kills.insert(side);
        let points = match s.mode {
            Mode::Deathmatch => 1,
            Mode::Survival => i32::from(s.game.fronts.contains_key(&side)),
            Mode::Vip => i32::from(vip),
            Mode::Juggernaut => {
                if was_wolf {
                    succession = Some(Some(k));
                }
                i32::from(was_wolf || s.game.juggernaut == Some(k))
            }
            Mode::Infection => {
                if crate::traits::can_convert(s, k, d.victim) {
                    converts.insert(d.victim, side);
                }
                1
            }
            _ => 0,
        };
        if points > 0 && (!versus::custom_scoring(s) || s.mode == Mode::Survival) {
            add(&mut s.game, side, points)
        }
    }
    if s.mode == Mode::Vip && s.game.options.versus.next_vip == NextVip::NextDeath {
        for team in s.game.contest.waiting_vip.clone() {
            let candidates = deaths
                .iter()
                .map(|d| d.victim)
                .filter(|id| s.actors.get(id).is_some_and(|a| a.team == team));
            if let Some(id) = pick(s, 106, candidates) {
                s.game.vips.insert(team, id);
                s.game.contest.waiting_vip.remove(&team);
            }
        }
    }
    for team in vip_vacancies {
        match s.game.options.versus.next_vip {
            NextVip::Same => continue,
            NextVip::NextDeath => {
                s.game.vips.remove(&team);
                s.game.contest.waiting_vip.insert(team);
                continue;
            }
            NextVip::Random => {}
        }
        let members = s
            .actors
            .iter()
            .filter(|(_, a)| a.team == team && a.alive())
            .map(|(&id, _)| id);
        if let Some(id) = pick(s, 106, members) {
            s.game.vips.insert(team, id);
        }
    }
    if s.mode == Mode::Juggernaut && s.game.juggernaut.is_none() && s.game.successor.is_none() {
        let candidates = deaths
            .iter()
            .filter_map(|d| match s.game.options.versus.first_wolf {
                FirstWolf::Random => None,
                FirstWolf::FirstDeath => Some(d.victim),
                FirstWolf::FirstKill => d.killer.filter(|&id| hostile(s, id, d.victim)),
            });
        if let Some(id) = pick(s, 780, candidates) {
            wolf(s, id);
        }
    } else if let Some(old) = s.game.juggernaut
        && s.game.options.versus.next_wolf == NextWolf::Victim
    {
        let victims = deaths
            .iter()
            .filter(|d| d.killer == Some(old))
            .map(|d| d.victim);
        if let Some(id) = pick(s, 781, victims) {
            succession = Some(Some(id));
        }
    }
    if let Some(mut successor) = succession {
        let old = s.game.juggernaut;
        if let Some(id) = old
            && !s.actors[&id].alive()
            && s.game.options.versus.restore_lives
        {
            s.game.death_counts.clear();
        }
        match s.game.options.versus.next_wolf {
            NextWolf::Same => successor = old,
            NextWolf::Random => successor = None,
            NextWolf::Victim if successor.is_none_or(|id| s.actors[&id].alive()) => successor = old,
            _ => {}
        }
        if let Some(previous) = s.game.juggernaut.take()
            && let Some(a) = s.actors.get_mut(&previous)
            && let Some(&(_, race, hp)) = s.game.initial.get(&previous)
        {
            a.race = race;
            a.max_hp = hp;
            a.hp = a.hp.min(hp);
            a.bleed = a.bleed.min(1000);
        }
        if let Some(id) = successor.or_else(|| pick(s, 107, s.actors.keys().copied())) {
            let wait = if s.game.options.versus.next_wolf == NextWolf::Victim {
                0
            } else {
                s.game.options.versus.wolf_delay.unwrap_or(3 * HZ)
            };
            s.game.successor = Some((id, s.tick.saturating_add(Tick::from(wait))));
        }
    }
    if let Some((id, at)) = s.game.successor
        && s.tick >= at
    {
        s.game.successor = None;
        wolf(s, id);
    }
    if !converts.is_empty() {
        if s.game.options.protect_last {
            for &team in s.game.bases.keys() {
                let members: Vec<_> = s
                    .actors
                    .iter()
                    .filter(|(_, a)| a.team == team)
                    .map(|(&id, _)| id)
                    .collect();
                if members.iter().all(|id| converts.contains_key(id))
                    && let Some(id) = pick(s, 108, members.into_iter())
                {
                    converts.remove(&id);
                }
            }
        }
        for (id, team) in converts {
            if let Some(a) = s.actors.get_mut(&id) {
                a.team = team;
            }
        }
        if !s.game.options.symmetric
            && !s.game.last_survivor
            && s.actors.values().filter(|a| a.team == 1).count() == 1
        {
            s.game.last_survivor = true;
            let bonus = s.game.options.versus.value(s.mode, Points::Last);
            add(&mut s.game, 1, i32::from(bonus));
        }
    }
    kills
}

fn zones(s: &mut State, elapsed: Tick) {
    let hill = s.mode == Mode::Hill;
    let defender = if s.game.options.one_sided && !hill {
        versus::defender(s)
    } else {
        0
    };
    let seconds = elapsed.is_multiple_of(SEC);
    let g = &mut s.game;
    if hill && !g.options.versus.random_order && g.options.hill_interval > 0 && !g.zones.is_empty()
    {
        g.hill = ((elapsed.saturating_sub(1) / u64::from(g.options.hill_interval))
            % g.zones.len() as u64) as usize;
    }
    let mut points = Vec::new();
    for (i, z) in g.zones.iter_mut().enumerate() {
        if hill && i != g.hill {
            z.owner = 0;
            z.contested = false;
            continue;
        }
        let teams: BTreeSet<_> = s
            .actors
            .values()
            .filter(|a| a.alive() && near(a.pos, z.pos, ZONE))
            .map(|a| a.team)
            .collect();
        z.contested = teams.len() > 1;
        let only = if teams.len() == 1 {
            *teams.first().unwrap()
        } else {
            0
        };
        if hill {
            z.owner = only;
        } else if !z.contested && (!g.options.lock_territories || z.owner == defender) {
            if z.claimant != only || only == z.owner {
                z.ticks = 0;
            }
            z.claimant = only;
            if only != 0 && only != z.owner {
                z.ticks = z.ticks.saturating_add(1);
                if z.ticks >= g.options.capture_ticks {
                    z.owner = only;
                    z.ticks = 0;
                    if g.options.lock_territories {
                        points.push((only, 1))
                    }
                }
            }
        }
        if seconds && z.owner != 0 && !hill && !g.options.lock_territories {
            points.push((
                z.owner,
                i32::from(g.options.versus.hold_points.unwrap_or(1)),
            ))
        }
    }
    for (team, amount) in points {
        add(g, team, amount);
    }
    if seconds && hill {
        versus::hill(s);
    }
}

fn ground(s: &State, p: V) -> Option<V> {
    let floor = s.arena.floor(p + V::new(0, M / 2, 0))?;
    (floor > s.arena.void_y).then_some(V { y: floor, ..p })
}
fn home(s: &State, team: Team) -> V {
    if team == 0
        && let Some(z) = s.game.zones.first()
    {
        return z.pos;
    }
    s.game
        .bases
        .get(&team)
        .copied()
        .unwrap_or_else(|| s.arena.spawn(team))
}

/// Contest all possible simultaneous pickups before assigning any. Nearest
/// takes priority, then a keyed random draw independent of iteration order.
fn carrying(s: &mut State, elapsed: Tick) {
    let ctf = s.mode == Mode::Ctf;
    let blade = s.mode == Mode::Blade;
    let opt = &s.game.options;
    let turn_in = i32::from(opt.capture_radius.max(1)) * M;
    let reach = if ctf {
        i32::from(opt.flag_radius.max(1)) * M
    } else {
        REACH
    };
    let mut flags = s.game.flags.clone();
    let mut planted = s.game.contest.planted_by.clone();
    let mut reserved = BTreeSet::new();
    let mut bids = Vec::new();
    let mut blade_awards = vec![];
    let mut points = Vec::new();
    let mut captures = Vec::new();
    let mut returns = Vec::new();
    for (&side, f) in &mut flags {
        let base = home(s, side);
        if let Some(defender) = f.armed_at {
            let mut guarding = false;
            let mut contested = false;
            for a in s
                .actors
                .values()
                .filter(|a| a.alive() && near(a.pos, f.pos, ZONE))
            {
                if a.team == defender {
                    guarding = true;
                } else {
                    contested = true;
                }
            }
            f.disarming = if guarding && !contested {
                f.disarming.saturating_add(1)
            } else {
                0
            };
            f.fuse = f.fuse.saturating_sub(1);
            if guarding && !contested && f.disarming >= opt.disarm_ticks {
                planted.remove(&side);
                *f = if opt.versus.leave_on_disarm {
                    Flag {
                        dropped: true,
                        ..Flag::at(f.pos)
                    }
                } else {
                    Flag::at(base)
                };
            } else if f.fuse == 0 {
                points.push(planted.remove(&side).unwrap_or(side));
                *f = Flag::at(base);
            }
            continue;
        }
        if let Some(id) = f.carrier {
            reserved.insert(id);
            if let Some(a) = live(s, id) {
                f.pos = a.pos;
                if ctf {
                    let own_home = s
                        .game
                        .flags
                        .get(&a.team)
                        .is_none_or(|own| !own.dropped && own.carrier.is_none());
                    if (!opt.flag_home || own_home) && near(f.pos, home(s, a.team), turn_in) {
                        points.push(a.team);
                        captures.push(id);
                        *f = Flag::at(base);
                    }
                } else if blade {
                    if elapsed.is_multiple_of(SEC) {
                        if versus::custom_scoring(s) {
                            blade_awards
                                .push((id, i32::from(opt.versus.value(s.mode, Points::Carry))));
                        } else {
                            points.push(a.team)
                        }
                    }
                } else if let Some((&defender, &pedestal)) = s
                    .game
                    .bases
                    .iter()
                    .find(|(t, p)| versus::can_plant(s, a.team, **t) && near(f.pos, **p, ZONE))
                {
                    if f.arming_at != Some(defender) {
                        f.arming_at = Some(defender);
                        f.arming = 0;
                    }
                    f.arming = f.arming.saturating_add(1);
                    if f.arming >= opt.arm_ticks {
                        f.armed_at = Some(defender);
                        f.carrier = None;
                        f.pos = pedestal;
                        f.fuse = opt.fuse_ticks;
                        if side == 0 && f.fuse != 0 {
                            planted.insert(side, a.team);
                        }
                        if f.fuse == 0 {
                            points.push(a.team);
                            *f = Flag::at(base);
                        }
                    }
                } else {
                    f.arming = 0;
                    f.arming_at = None;
                }
            } else {
                let p = s.actors.get(&id).map_or(f.pos, |a| a.pos);
                if ctf && p.y > s.arena.void_y {
                    f.pos = p + V::new(0, M, 0);
                    f.momentum = Some(s.actors.get(&id).map_or(V::ZERO, |a| a.vel));
                    f.dropped = true;
                    f.carrier = None;
                } else if let Some(pos) = ground(s, p) {
                    *f = Flag {
                        dropped: true,
                        ..Flag::at(pos)
                    };
                } else {
                    *f = Flag::at(base);
                }
            }
            continue;
        }
        if let Some(mut v) = f.momentum {
            // Same quantized gravity phase as character movement. A loose
            // flag stops on its first surface contact and never bounces.
            let phase = (s.tick.saturating_sub(1) % 100) as i32;
            let g = 6 * s.rules.gravity;
            v.y =
                v.y.saturating_sub((phase + 1) * g / 100 - phase * g / 100)
                    .max(-2200);
            let next = f.pos + v;
            if let Some(y) = s.arena.floor(V { y: f.pos.y, ..next })
                && next.y <= y
            {
                f.pos = V { y, ..next };
                f.momentum = None;
            } else if !s.arena.sight(f.pos, next) {
                f.momentum = Some(V::ZERO);
            } else {
                f.pos = next;
                f.momentum = Some(v);
            }
            if f.pos.y <= s.arena.void_y {
                *f = Flag::at(base);
                continue;
            }
        }
        if ctf && f.dropped && opt.loose_capture {
            // Evaluate all zones first, scoring at most one even in overlaps.
            let target = s
                .game
                .bases
                .iter()
                .filter(|&(&team, &p)| {
                    team != side
                        && can_capture(s, team)
                        && near(f.pos, p, turn_in)
                        && (!opt.flag_home
                            || s.game
                                .flags
                                .get(&team)
                                .is_none_or(|own| !own.dropped && own.carrier.is_none()))
                })
                .min_by_key(|&(&team, &p)| {
                    (
                        (f.pos - p).len(),
                        rng(s.seed, s.tick, side.into(), team.into()),
                    )
                });
            if let Some((&team, _)) = target {
                points.push(team);
                if let Some(&id) = f.last_bearers.get(&team) {
                    captures.push(id);
                }
                *f = Flag::at(base);
                continue;
            }
        }
        let mut friends = Vec::new();
        for (&id, a) in s.actors.iter().filter(|(_, a)| a.alive()) {
            let distance = (a.pos - f.pos).len();
            if ctf && side == a.team && f.dropped && distance <= reach {
                friends.push(id);
            }
            if distance > reach || a.held_by.is_some() {
                continue;
            }
            if (ctf && side != a.team && can_capture(s, a.team))
                || (!ctf && a.race != Race::Wolf && (blade || side == 0 || side == a.team))
            {
                bids.push((
                    distance,
                    rng(s.seed, s.tick, id, 200 + u32::from(side)),
                    id,
                    side,
                ));
            }
        }
        if f.dropped {
            f.unattended = f.unattended.saturating_add(1);
            // Integer square-root reinforcement curve. Track 1/256th ticks.
            let rate = ((friends.len() as u64) * 65536).isqrt() as u32;
            f.returning = if rate == 0 {
                0
            } else {
                f.returning.saturating_add(rate)
            };
            if rate > 0 && f.returning >= opt.flag_return.saturating_mul(256) {
                returns.extend(friends);
                *f = Flag::at(base);
            } else if opt.reset_ticks != 0 && f.unattended >= opt.reset_ticks {
                *f = Flag::at(base);
            }
        }
    }
    bids.sort_unstable();
    for (_, _, id, side) in bids {
        let f = flags.get_mut(&side).unwrap();
        // A completed return or unattended reset invalidates earlier bids.
        if f.carrier.is_some()
            || (s.game.flags[&side].dropped && !f.dropped)
            || !reserved.insert(id)
        {
            continue;
        }
        if !ctf && let Some(a) = s.actors.get_mut(&id) {
            for slot in [&mut a.gear, &mut a.reserve[0]] {
                if *slot != Gear::Empty {
                    s.items.push((a.pos, std::mem::take(slot)));
                }
            }
        }
        f.carrier = Some(id);
        if ctf {
            f.last_bearers.insert(s.actors[&id].team, id);
        }
        f.momentum = None;
        f.dropped = false;
        f.pos = s.actors[&id].pos;
        f.unattended = 0;
        f.returning = 0;
    }
    versus::award(s, blade_awards);
    s.game.contest.planted_by = planted;
    s.game.flags = flags;
    if blade {
        s.game.blade = s.game.flags.get(&0).and_then(|f| f.carrier);
    }
    for team in points {
        add(&mut s.game, team, 1);
    }
    for id in returns {
        let n = s.game.returns.entry(id).or_default();
        *n = n.saturating_add(1);
    }
    for id in captures {
        if s.game.options.versus.respawn_on_capture {
            let team = s.actors[&id].team;
            for actor in s
                .actors
                .values_mut()
                .filter(|a| a.team == team && !a.alive())
            {
                actor.dead_ticks = u32::MAX;
            }
        }
        let n = s.game.captures.entry(id).or_default();
        *n = n.saturating_add(1);
    }
}

// Port of the unmodified director budget in survival.as. All quantities
// here are integral, including the weighted draw among best spends.
pub fn waves_for_battery(n: u32) -> u32 {
    1 + n.max(1).ilog2().min(6)
}
pub fn wave_budget(n: u32, wave: u32, members: u32) -> u32 {
    let base = n.clamp(1, 80);
    let step = 1 + ((base - 1) / 10).min(3);
    base - (waves_for_battery(n) - 1)
        + wave.saturating_sub(1).min(6) * step
        + members.clamp(1, 256).saturating_sub(1) * base.min(4)
}
fn mix(mut x: u32) -> u32 {
    x = (x ^ (x >> 16)).wrapping_mul(0x7feb352d);
    x = (x ^ (x >> 15)).wrapping_mul(0x846ca68b);
    x ^ (x >> 16)
}
pub fn plan_wave(seed: u64, n: u32, wave: u32, members: u32) -> Vec<(Race, Gear)> {
    plan_budget(seed, n, wave, members, wave_budget(n, wave, members))
}
fn plan_budget(seed: u64, n: u32, wave: u32, members: u32, allowance: u32) -> Vec<(Race, Gear)> {
    const CAP: usize = 10;
    let members = members.clamp(1, 256);
    let mut budget = allowance as usize;
    let mut state = mix(mix(mix((seed ^ (seed >> 32)) as u32).wrapping_add(n)).wrapping_add(wave))
        .wrapping_add(members);
    let mut next = || {
        state = state.wrapping_add(0x9e3779b9);
        mix(state)
    };
    let mut offers = Vec::new();
    for (race, cost, min_battery) in [
        (Race::Rabbit, 2, 1),
        (Race::Mouse, 1, 1),
        (Race::Cat, 5, 4),
        (Race::Dog, 11, 8),
        (Race::Wolf, 22, 16),
    ] {
        if n < min_battery {
            continue;
        }
        for (gear, extra) in [
            (Gear::Empty, 0),
            (Gear::Dagger, 1),
            (Gear::Staff, 3),
            (Gear::Sword, 5),
            (Gear::Spear, 9),
        ] {
            if gear != Gear::Empty && (n < 4 || race == Race::Wolf) {
                break;
            }
            if cost + extra <= budget {
                offers.push((race, gear, cost + extra, if extra == 0 { 6 } else { 1 }));
            }
        }
    }
    let crowd = |i: usize| ((1usize << i) - 1).div_ceil(members as usize);
    let mut best = vec![vec![0; budget + 1]; CAP + 1];
    for i in (0..CAP).rev() {
        for left in 1..=budget {
            best[i][left] = offers
                .iter()
                .filter_map(|&(_, _, cost, _)| {
                    let price = cost + crowd(i);
                    (price <= left).then(|| price + best[i + 1][left - price])
                })
                .max()
                .unwrap_or(0);
        }
    }
    let mut plan = Vec::new();
    for i in 0..CAP {
        let valid = offers.iter().copied().filter(|&(_, _, cost, _)| {
            let price = cost + crowd(i);
            price <= budget && price + best[i + 1][budget - price] == best[i][budget]
        });
        let total: u32 = valid.clone().map(|(_, _, _, w)| w).sum();
        if total == 0 {
            break;
        }
        let mut draw = next() % total;
        let Some((race, gear, cost, _)) = valid.into_iter().find(|&(_, _, _, weight)| {
            if draw < weight {
                true
            } else {
                draw -= weight;
                false
            }
        }) else {
            break;
        };
        if race == Race::Rabbit {
            let _ = next();
        } // variant appearance draw
        plan.push((race, gear));
        budget -= cost + crowd(i);
    }
    plan
}

/// Reject ledges lacking a supporting footprint and spawns under low ceilings.
fn safe_floor(s: &State, p: V) -> Option<V> {
    let p = ground(s, p)?;
    let edge = 3 * M / 4;
    for x in [-edge, edge] {
        for z in [-edge, edge] {
            let q = p + V::new(x, 0, z);
            if p.y.abs_diff(s.arena.floor(q)?) > M as u32 / 3 {
                return None;
            }
        }
    }
    if s.arena
        .blocks
        .region(p, p, 0)
        .any(|b| b.under(p) && b.min.y < p.y.saturating_add(2 * M) && b.max.y > p.y)
    {
        None
    } else {
        Some(p)
    }
}
fn ring(s: &State, id: Id, index: u32, center: V, radius: i32) -> V {
    let bits = rng(s.seed, s.tick, id, index + 400);
    let direction = V::new((bits as i16).into(), 0, ((bits >> 16) as i16).into()).unit();
    center + direction.scale(radius, M)
}
fn raid_spawn(s: &State, id: Id, team: Team) -> V {
    let center = s
        .actors
        .values()
        .find(|a| a.team == team && a.alive())
        .map_or(home(s, team), |a| a.pos);
    let radius = (9 + s.game.battery.min(20) as i32) * M;
    for i in 0..32 {
        let r = radius - (i as i32 / 8) * 2 * M;
        let p = ring(s, id, i, center, r);
        if let Some(q) = safe_floor(s, p)
            && p.y.abs_diff(q.y) < (3 * M) as u32
            && s.actors
                .values()
                .all(|a| !a.alive() || !near(q, a.pos, if a.team == team { 6 * M } else { M }))
        {
            return q;
        }
    }
    s.arena
        .spawns
        .iter()
        .copied()
        .max_by_key(|&p| (p - center).len())
        .unwrap_or(center)
}
fn launch(s: &mut State, team: Team) {
    let f = &s.game.fronts[&team];
    let enemy = f.enemy;
    let wave = f.launched + 1;
    let (budget, remaining) = crate::mods::scaling::wave(s, team, wave, f.members);
    let plan = plan_budget(s.seed, s.game.battery, wave, f.members, budget);
    let count = plan.len().max(1) as u32;
    let delay = (20 + 3 * (plan.len() as Tick).saturating_sub(1)) * SEC;
    for (i, (race, gear)) in plan.into_iter().enumerate() {
        while s.game.next_raider == 0 || s.actors.contains_key(&s.game.next_raider) {
            s.game.next_raider = s.game.next_raider.wrapping_add(1);
        }
        let id = s.game.next_raider;
        s.game.next_raider = id.wrapping_add(1);
        let mut a = Actor::new(enemy, true, raid_spawn(s, id, team), race);
        a.gear = gear;
        a.local_senses = true;
        s.actors.insert(id, a);
        crate::shop::register_wave(s, team, wave, id);
        crate::mods::scaling::allocate(
            s,
            id,
            remaining / count + u32::from((i as u32) < remaining % count),
        );
    }
    let f = s.game.fronts.get_mut(&team).unwrap();
    f.next = s.tick.saturating_add(delay);
    f.launched = wave;
    s.game.wave = s.game.wave.max(wave);
}
fn new_battery(s: &mut State) {
    s.game.battery = s.game.battery.saturating_add(1);
    s.game.wave = 0;
    s.game.rest_until = 0;
    let parties: Vec<_> = s
        .game
        .fronts
        .iter()
        .filter(|(_, f)| !f.out)
        .map(|(&t, _)| t)
        .collect();
    for t in parties {
        let f = s.game.fronts.get_mut(&t).unwrap();
        f.launched = 0;
        f.members = f
            .members
            .max(s.actors.values().filter(|a| a.team == t).count() as u32);
        launch(s, t);
    }
}
fn survival(s: &mut State) {
    let mut purge = BTreeSet::new();
    let mut deploy = Vec::new();
    let mut cleared = true;
    for (&team, f) in &mut s.game.fronts {
        if f.out {
            continue;
        }
        if !s.actors.values().any(|a| a.team == team && a.alive()) {
            f.out = true;
            purge.insert(f.enemy);
            continue;
        }
        if f.launched < waves_for_battery(s.game.battery) {
            cleared = false;
            if s.tick >= f.next {
                deploy.push(team)
            }
        }
        if s.actors.values().any(|a| a.team == f.enemy && a.alive()) {
            cleared = false
        }
    }
    if !purge.is_empty() {
        remove_actors(s, |_, a| purge.contains(&a.team));
    }
    if s.game.fronts.values().all(|f| f.out) {
        // Single-party defeat is credited to the raiders. With multiple
        // parties the highest score wins, and zero represents a tie.
        s.game.winner = Some(if s.game.fronts.len() == 1 {
            s.game.fronts.values().next().unwrap().enemy
        } else {
            leader(&s.game.scores).unwrap_or(0)
        });
        return;
    }
    for team in deploy {
        launch(s, team);
    }
    if !cleared {
        return;
    }
    if s.game.rest_until == 0 {
        // Keep this battery's bodies and loot through the next fight. Purge
        // the older generation only once, after all fronts finish.
        let retired = std::mem::take(&mut s.game.fallen);
        remove_actors(s, |id, a| retired.contains(&id) && !a.alive());
        let raiders: BTreeSet<_> = s.game.fronts.values().map(|f| f.enemy).collect();
        s.game.fallen = s
            .actors
            .iter()
            .filter_map(|(&id, a)| (raiders.contains(&a.team) && !a.alive()).then_some(id))
            .collect();
        for i in (0..s.progression.abandoned.min(s.items.len())).rev() {
            if !s.progression.floor.contains_key(&i) {
                s.items.remove(i);
                s.progression.take(i);
            }
        }
        s.progression.abandoned = s.items.len();
        s.game.rest_until = s.tick.saturating_add(20 * SEC); // 10 s victory + 10 s deployment
    }
    if s.tick >= s.game.rest_until {
        let ids: Vec<_> = s
            .actors
            .iter()
            .filter(|(_, a)| s.game.fronts.get(&a.team).is_some_and(|f| !f.out))
            .map(|(&id, _)| id)
            .collect();
        for id in ids {
            if crate::shop::enabled(s) && s.rules.economy.healing && s.rules.economy.shop {
                continue;
            }
            if !s.actors[&id].alive() {
                revive(s, id);
            }
            let a = s.actors.get_mut(&id).unwrap();
            a.hp = a.max_hp;
            a.bleed = 1000;
            s.wounds.remove(&id);
        }
        new_battery(s);
    }
}
fn remove_actors(s: &mut State, remove: impl Fn(Id, &Actor) -> bool) {
    s.actors.retain(|&id, a| !remove(id, a));
    let exists = |id: &Id| s.actors.contains_key(id);
    s.memory.retain(|(a, b), _| exists(a) && exists(b));
    s.last_seen.retain(|(a, b), _| exists(a) && exists(b));
    s.wounds.retain(|id, _| exists(id));
    s.strikes.retain(|id, _| exists(id));
    s.scripts.haste.retain(|id, _| exists(id));
    s.scripts.power.retain(|id, _| exists(id));
    s.scripts.ranks.retain(|id, _| exists(id));
    for history in s.wounds.values_mut() {
        history.retain(|w| exists(&w.source));
    }
    s.game.death_counts.retain(|id, _| exists(id));
    s.projectiles.retain(|p| exists(&p.owner));
    let remaining: BTreeSet<_> = s.actors.keys().copied().collect();
    for a in s.actors.values_mut() {
        if a.held_by.is_some_and(|id| !remaining.contains(&id)) {
            a.held_by = None;
            a.hold_ticks = 0;
        }
    }
}

/// Candidates must stay on a ledge that supports the entire actor. A base
/// is an exclusion for its opponents even when an ally is already inside.
fn spawn_for(s: &State, id: Id) -> V {
    let team = s.actors[&id].team;
    let anchor = s.arena.spawn(team);
    let base_limited = matches!(s.mode, Mode::Ctf | Mode::Assault);
    let mut best = None;
    for i in 0..32 {
        let candidate = if i == 0 {
            anchor
        } else {
            ring(s, id, i, anchor, ((i as i32 + 2) / 3) * M)
        };
        let Some(p) = safe_floor(s, candidate) else {
            continue;
        };
        if p.y.abs_diff(anchor.y) > M as u32 {
            continue;
        }
        if base_limited
            && s.game
                .bases
                .iter()
                .any(|(&t, &q)| t != team && near(q, p, i32::from(s.game.options.base_radius) * M))
        {
            continue;
        }
        let mut clearance = 6 * M;
        let mut occupied = false;
        for a in s.actors.values().filter(|a| a.alive()) {
            let d = (p - a.pos).len();
            if d < M {
                occupied = true;
                break;
            }
            if a.team != team {
                clearance = clearance.min(d);
            }
        }
        if occupied {
            continue;
        }
        if clearance == 6 * M {
            return p;
        }
        if best.is_none_or(|(d, _)| clearance > d) {
            best = Some((clearance, p));
        }
    }
    best.map_or(anchor, |(_, p)| p)
}

pub(crate) fn revive(s: &mut State, id: Id) {
    let pos = spawn_for(s, id);
    let a = s.actors.get_mut(&id).unwrap();
    a.respawn(pos);
    s.game.contest.delay.remove(&id);
    if s.game.juggernaut == Some(id) {
        a.bleed = 2500;
    }
    s.wounds.remove(&id);
    s.strikes.remove(&id);
    s.memory.retain(|&(a, b), _| a != id && b != id);
    s.last_seen.retain(|&(a, b), _| a != id && b != id);
}
fn allowed(s: &State, id: Id) -> bool {
    s.game.options.lives == 0
        || s.game.death_counts.get(&id).copied().unwrap_or(0) < s.game.options.lives
}
pub fn respawn_delay(s: &State, id: Id) -> u32 {
    let g = &s.game;
    let previous = g
        .death_counts
        .get(&id)
        .copied()
        .unwrap_or(0)
        .saturating_sub(1);
    g.options
        .respawn_ticks
        .saturating_add(previous.saturating_mul(g.options.versus.death_growth))
        .saturating_add(g.contest.delay.get(&id).copied().unwrap_or(0))
}
fn respawns(s: &mut State, kills: &BTreeSet<Team>) {
    let mut wake = BTreeSet::new();
    if s.game.options.respawn_on_kill {
        wake.extend(kills);
    }
    let waiting: Vec<_> = s
        .actors
        .iter()
        .filter(|(id, a)| !a.alive() && allowed(s, **id))
        .map(|(&id, a)| {
            let ready = a.dead_ticks > respawn_delay(s, id);
            if ready && s.game.options.sync_respawn {
                wake.insert(a.team);
            }
            (id, ready)
        })
        .collect();
    let mut order: Vec<_> = waiting
        .into_iter()
        .filter(|&(id, ready)| ready || wake.contains(&s.actors[&id].team))
        .map(|(id, _)| id)
        .collect();
    // Reserve space between simultaneous revivals, without favoring seat one.
    order.sort_by_key(|&id| (rng(s.seed, s.tick, id, 109), id));
    for id in order {
        revive(s, id);
    }
}

pub fn advance(s: &mut State, deaths: &[Death]) {
    if s.game.winner.is_some() {
        return;
    }
    let elapsed = s.tick.saturating_sub(s.game.round_start);
    for a in s.actors.values_mut().filter(|a| !a.alive()) {
        a.dead_ticks = a.dead_ticks.saturating_add(1);
    }
    s.game
        .recent
        .retain(|(t, _)| s.tick.saturating_sub(*t) < 5 * HZ as Tick);
    s.game
        .recent
        .extend(deaths.iter().cloned().map(|d| (s.tick, d)));
    if !deaths.is_empty() {
        s.game
            .recent
            .sort_by_key(|(tick, d)| (*tick, d.victim, d.killer, d.pos.x, d.pos.y, d.pos.z));
    }
    s.game.recent.drain(..s.game.recent.len().saturating_sub(4));
    let old_wolf = s.game.juggernaut;
    let old_vips = s.game.vips.clone();
    let kills = defeats(s, deaths);
    let changed = old_wolf != s.game.juggernaut || old_vips != s.game.vips;
    if s.mode == Mode::Vip
        && s.game.options.versus.vip_elimination
        && deaths
            .iter()
            .any(|d| old_vips.values().any(|&id| d.victim == id))
    {
        let winning = old_vips
            .iter()
            .filter(|(_, id)| !deaths.iter().any(|d| d.victim == **id))
            .map(|(&team, _)| team)
            .collect::<Vec<_>>();
        if winning.len() == 1 {
            finish(s, winning[0])
        } else if let Some(t) = leader(&s.game.scores) {
            finish(s, t)
        } else {
            s.game.winner = Some(0)
        }
        return;
    }
    versus::goal_tick(s, elapsed, changed);
    match s.mode {
        Mode::Survival => {
            survival(s);
            return;
        }
        Mode::Campaign if s.game.campaign.is_some() => {
            crate::campaign::advance(s);
            return;
        }
        Mode::Arena | Mode::Campaign => {
            let alive: BTreeSet<_> = s
                .actors
                .values()
                .filter(|a| a.alive())
                .map(|a| a.team)
                .collect();
            if alive.len() == 1 {
                let team = *alive.first().unwrap();
                add(&mut s.game, team, 1);
                finish(s, team);
            } else if alive.is_empty() {
                // Simultaneous elimination draws. No arbitrary last event wins.
                s.game.winner = Some(0);
            }
            return;
        }
        Mode::Territories | Mode::Hill => zones(s, elapsed),
        Mode::Ctf | Mode::Assault | Mode::Blade => carrying(s, elapsed),
        Mode::Infection => {
            let teams: BTreeSet<_> = s.actors.values().map(|a| a.team).collect();
            if teams.len() == 1 {
                finish(s, *teams.first().unwrap());
                return;
            }
        }
        _ => {}
    }
    let g = &s.game;
    let timed_out = g.options.time_limit != 0
        && elapsed >= u64::from(g.options.time_limit)
        && !versus::overtime(g, elapsed);
    let defending = if s.mode == Mode::Territories && g.options.one_sided {
        versus::defender(s)
    } else {
        0
    };
    let locked = s.mode == Mode::Territories
        && g.options.lock_territories
        && g.zones.iter().all(|z| z.owner != defending);
    if defending != 0
        && timed_out
        && !locked
        && !g
            .scores
            .values()
            .any(|&p| g.options.limit > 0 && p >= g.options.limit)
    {
        finish(s, defending);
        return;
    }
    if s.mode == Mode::Ctf
        && g.options.one_sided
        && (timed_out
            || g.options.defense_time > 0 && elapsed >= Tick::from(g.options.defense_time))
        && !(g.options.limit > 0 && g.scores.values().any(|&v| v >= g.options.limit))
    {
        // A single defender wins by denying the capture limit. Multiple
        // defenders compare remaining returns, with a draw for equal results.
        let defenses = g
            .assignments
            .iter()
            .filter(|(_, r)| **r == FlagRole::Defender)
            .map(|(&team, _)| {
                let returns = g
                    .returns
                    .iter()
                    .filter(|(i, _)| s.actors.get(i).is_some_and(|a| a.team == team))
                    .map(|(_, n)| u64::from(*n))
                    .sum::<u64>();
                (team, returns)
            })
            .collect::<BTreeMap<_, _>>();
        if !defenses.is_empty() {
            if let Some(side) = leader(&defenses) {
                finish(s, side)
            } else {
                s.game.winner = Some(0)
            }
            return;
        }
    }
    if timed_out
        && ((s.mode == Mode::Assault && g.options.versus.assault == AssaultMode::OneSided)
            || (s.mode == Mode::Vip && g.options.one_sided && g.options.versus.vip_elimination))
        && !g
            .scores
            .values()
            .any(|&v| g.options.limit > 0 && v >= g.options.limit)
    {
        if !g.flags.values().any(|f| f.armed_at.is_some()) {
            finish(s, versus::defender(s));
            return;
        }
        respawns(s, &kills);
        return;
    }
    if timed_out && s.mode == Mode::Infection && !g.options.symmetric {
        finish(s, 1);
        return;
    }
    if let Some(team) = leader(&g.scores)
        && (timed_out || locked || (g.options.limit > 0 && g.scores[&team] >= g.options.limit))
    {
        finish(s, team);
        return;
    }
    if locked {
        s.game.winner = Some(0);
        return;
    }
    if g.options.lives != 0 && s.mode != Mode::Juggernaut {
        let remaining: BTreeSet<_> = s
            .actors
            .iter()
            .filter(|(id, a)| a.alive() || allowed(s, **id))
            .map(|(_, a)| a.team)
            .collect();
        if remaining.len() == 1 {
            finish(s, *remaining.first().unwrap());
            return;
        }
        if remaining.is_empty() {
            s.game.winner = Some(leader(&g.scores).unwrap_or(0));
            return;
        }
    }
    respawns(s, &kills);
}

pub fn objective(s: &State, id: Id) -> Option<V> {
    let a = live(s, id)?;
    let t = a.team;
    let g = &s.game;
    let nearest = |points: Vec<V>| points.into_iter().min_by_key(|&p| (a.pos - p).len());
    if g.options.versus.goals && (g.juggernaut == Some(id) || g.vips.get(&t) == Some(&id)) {
        return g.zones.get(g.hill).map(|z| z.pos);
    }
    match s.mode {
        Mode::Hill => g.zones.get(g.hill).map(|z| z.pos),
        Mode::Territories => {
            let defending = if g.options.one_sided {
                versus::defender(s)
            } else {
                0
            };
            if t == defending {
                return g
                    .zones
                    .iter()
                    .filter(|z| z.owner == t)
                    .max_by_key(|z| (z.ticks, z.contested))
                    .map(|z| z.pos);
            }
            let choices: Vec<_> = g
                .zones
                .iter()
                .filter(|z| z.owner != t && (!g.options.lock_territories || z.owner == defending))
                .collect();
            if choices.is_empty() {
                return None;
            }
            // Stable squad assignments spread multiple allies over the map.
            let rank = s
                .actors
                .range(..id)
                .filter(|(_, other)| other.team == t)
                .count();
            Some(choices[rank % choices.len()].pos)
        }
        Mode::Ctf => {
            if g.flags.values().any(|f| f.carrier == Some(id)) {
                return Some(home(s, t));
            }
            if let Some(own) = g.flags.get(&t)
                && (own.dropped || own.carrier.is_some())
            {
                return Some(own.pos);
            }
            if !can_capture(s, t) {
                return g.bases.get(&t).copied();
            }
            nearest(
                g.flags
                    .iter()
                    .filter(|(team, _)| **team != t)
                    .map(|(_, f)| f.pos)
                    .collect(),
            )
        }
        Mode::Blade => {
            if g.blade == Some(id) {
                Some(home(s, t))
            } else {
                g.flags.get(&0).map(|f| f.pos)
            }
        }
        Mode::Assault => {
            if let Some(plant) = g.flags.values().find(|f| f.armed_at == Some(t)) {
                return Some(plant.pos);
            }
            let Some(own) = g.flags.get(&t).or_else(|| g.flags.get(&0)) else {
                return g.bases.get(&t).copied();
            };
            if own
                .carrier
                .is_some_and(|id| s.actors.get(&id).is_some_and(|a| a.team == t))
            {
                nearest(
                    g.bases
                        .iter()
                        .filter(|(team, _)| versus::can_plant(s, t, **team))
                        .map(|(_, p)| *p)
                        .collect(),
                )
            } else {
                Some(own.pos)
            }
        }
        Mode::Juggernaut => g
            .juggernaut
            .filter(|&j| j != id)
            .and_then(|j| live(s, j))
            .map(|a| a.pos),
        Mode::Vip => nearest(
            g.vips
                .iter()
                .filter(|(team, _)| **team != t)
                .filter_map(|(_, id)| live(s, *id).map(|a| a.pos))
                .collect(),
        ),
        Mode::Survival | Mode::Arena | Mode::Deathmatch | Mode::Infection => nearest(
            s.actors
                .iter()
                .filter(|(b, f)| f.alive() && hostile(s, id, **b))
                .map(|(_, a)| a.pos)
                .collect(),
        ),
        _ => None,
    }
}

pub fn markers(s: &State) -> Vec<(V, Team, String)> {
    let mut out = crate::traits::markers(s);
    if s.game.campaign.is_some() {
        out.extend(crate::campaign::markers(s));
        return out;
    }
    let g = &s.game;
    for (&side, f) in &g.flags {
        let text = match s.mode {
            Mode::Blade => "Heavenly Blade".into(),
            Mode::Assault if f.armed_at.is_some() => format!("Fuse {}s", f.fuse.div_ceil(HZ)),
            Mode::Assault if f.arming > 0 => {
                format!("Arm {}%", percent(f.arming, g.options.arm_ticks))
            }
            Mode::Assault => "Blade".into(),
            _ if f.returning > 0 => format!(
                "Return {}%",
                percent(f.returning / 256, g.options.flag_return)
            ),
            _ => "Flag".into(),
        };
        out.push((f.pos, side, text));
        if side != 0 && (s.mode == Mode::Assault || f.carrier.is_some() || f.dropped) {
            out.push((home(s, side), side, "Base".into()));
        }
    }
    if matches!(s.mode, Mode::Ctf | Mode::Assault) {
        for (&side, &pos) in &g.bases {
            if !g.flags.contains_key(&side) {
                out.push((pos, side, "Base".into()));
            }
        }
    }
    for (i, z) in g.zones.iter().enumerate() {
        if s.mode != Mode::Territories
            && (i != g.hill || matches!(s.mode, Mode::Blade | Mode::Assault))
        {
            continue;
        }
        let text = if matches!(s.mode, Mode::Vip | Mode::Juggernaut) {
            "Goal".into()
        } else if s.mode == Mode::Hill {
            "Hill".to_owned()
        } else {
            format!("Zone {}", i + 1)
        };
        let text = if z.contested {
            format!("{text} contested")
        } else if z.ticks > 0 {
            format!("{text} {}%", percent(z.ticks, g.options.capture_ticks))
        } else {
            text
        };
        out.push((z.pos, z.owner, text));
    }
    for (&team, &id) in &g.vips {
        if let Some(a) = live(s, id) {
            out.push((a.pos, team, "VIP".into()));
        }
    }
    if let Some(a) = g.juggernaut.and_then(|id| live(s, id)) {
        out.push((a.pos, a.team, "Big Bad Wolf".into()));
    }
    out
}
fn percent(n: u32, total: u32) -> u32 {
    ((u64::from(n) * 100) / u64::from(total.max(1))).min(100) as u32
}
