//! Integer player traits. Resolved values are derived from the snapshot, never from
//! the previous resolution. This keeps expiration and role changes reversible.
use crate::{
    model::*,
    modes::{self, Mode},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AppearanceLayer {
    pub camo: Option<u8>,
    pub recognition_mult: Option<u16>,
    pub forget_mult: Option<u16>,
    pub waypoint: Option<u8>,
    pub seen_markers: Option<bool>,
}
impl AppearanceLayer {
    fn empty(&self) -> bool {
        self == &Self::default()
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Appearance {
    pub camo: u8,
    pub recognition_mult: u16,
    pub forget_mult: u16,
    pub waypoint: u8,
    pub seen_markers: bool,
}
impl Default for Appearance {
    fn default() -> Self {
        Self {
            camo: 0,
            recognition_mult: 100,
            forget_mult: 100,
            waypoint: 0,
            seen_markers: false,
        }
    }
}
macro_rules! fields {
    ($($name:ident:$kind:ty=$default:expr),+ $(,)?) => {
        /// Missing fields inherit. Explicit zeroes and false values are overrides.
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(default, deny_unknown_fields)]
        pub struct Layer {
            $(pub $name:Option<$kind>,)+
            pub race:Option<Race>,
            pub gear:Option<Gear>,
            pub reserve:[Option<Gear>;3],
            #[serde(default,skip_serializing_if="AppearanceLayer::empty")]
            pub appearance:AppearanceLayer,
        }
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct Resolved {
            $(pub $name:$kind,)+
            pub race:Option<Race>,
            pub gear:Option<Gear>,
            pub reserve:[Option<Gear>;3],
            pub appearance:Appearance,
        }
        impl Default for Resolved {
            fn default()->Self { Self { $($name:$default,)+ race:None,gear:None,reserve:[None;3],appearance:Appearance::default() } }
        }
        impl Layer {
            fn apply(&self, val:&mut Resolved) {
                $(if let Some(v)=self.$name {val.$name=v;})+
                let x=self.appearance;
                let out=&mut val.appearance;
                if let Some(v)=x.camo {out.camo=v;}
                if let Some(v)=x.recognition_mult{out.recognition_mult=v;}
                if let Some(v)=x.forget_mult{out.forget_mult=v;}
                if let Some(v)=x.waypoint{out.waypoint=v;}
                if let Some(v)=x.seen_markers{out.seen_markers=v;}
                if self.race.is_some(){val.race=self.race;}
                if self.gear.is_some(){val.gear=self.gear;}
                for (new,slot)in self.reserve.iter().zip(&mut val.reserve){if new.is_some(){*slot=*new;}}
            }
        }
    }
}
fields!(
    speed:i32=100, jump:i32=100, gravity:i32=100, damage:i32=100,
    carry_speed:i32=100, throw_speed:i32=100, throw_distance:i32=100,
    choke_damage:i32=100, bone:i32=100, bleed:i32=100, vampirism:i32=0,
    bone_regen:i32=0, bleed_regen:i32=0, sight:i32=100, hearing:i32=100,
    can_choke:bool=true, assassinate:bool=true, pickup:bool=true, team_sight:bool=true,
    see_all:bool=false, convert:bool=false, convertible:bool=true, regenerate:bool=false,
    chokeable:u8=1, recognition:u16=180, forget:u16=360,
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Leader,
    Hill,
    Carrier,
    Juggernaut,
    Zombie,
    Alpha,
    Last,
    VipTeam,
    VipProximity,
    Vip,
    Attacker,
    Defender,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Powerup {
    pub pos: V,
    pub radius: i32,
    pub duration: u32,
    pub cooldown: u32,
    pub team: Option<Team>,
    pub layer: Layer,
}
impl Default for Powerup {
    fn default() -> Self {
        Self {
            pos: V::ZERO,
            radius: 2,
            duration: 10 * HZ,
            cooldown: 30 * HZ,
            team: None,
            layer: Layer::default(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub base: Layer,
    pub teams: BTreeMap<Team, Layer>,
    pub players: BTreeMap<Id, Layer>,
    pub respawn: Layer,
    pub respawn_ticks: u32,
    pub roles: BTreeMap<Role, Layer>,
    pub vip_radius: i32,
    pub powerups: Vec<Powerup>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Runtime {
    spawn_until: BTreeMap<Id, Tick>,
    alpha: Option<Id>,
    active: BTreeMap<Id, (usize, Tick)>,
    ready: BTreeMap<usize, Tick>,
    pub(crate) natural: BTreeMap<Id, Race>,
    regeneration: BTreeMap<Id, (i32, i32)>,
    loadouts: BTreeMap<Id, [Option<Gear>; 4]>,
    empty_since: BTreeMap<Id, [Option<Tick>; 4]>,
}

impl Config {
    pub fn validate(&self) -> Result<(), String> {
        if self.powerups.len() > 64
            || self.teams.len() > 256
            || self.players.len() > 4096
            || !(0..=100).contains(&self.vip_radius)
        {
            return Err("Invalid trait table size or VIP radius".into());
        }
        for p in &self.powerups {
            if !(1..=100).contains(&p.radius) || p.duration == 0 || p.cooldown == 0 {
                return Err(
                    "Powerups need a radius of 1..100m and positive duration and cooldown".into(),
                );
            }
        }
        for l in [&self.base, &self.respawn]
            .into_iter()
            .chain(self.teams.values())
            .chain(self.players.values())
            .chain(self.roles.values())
            .chain(self.powerups.iter().map(|p| &p.layer))
        {
            for v in [
                l.speed,
                l.jump,
                l.damage,
                l.carry_speed,
                l.throw_speed,
                l.throw_distance,
                l.choke_damage,
                l.sight,
                l.hearing,
            ]
            .into_iter()
            .flatten()
            {
                if !(0..=400).contains(&v) {
                    return Err("Player trait percentage must be 0..400".into());
                }
            }
            for v in [l.bone, l.bleed, l.gravity].into_iter().flatten() {
                if !(10..=400).contains(&v) {
                    return Err("Health and gravity must be 10..400".into());
                }
            }
            for v in [l.bone_regen, l.bleed_regen, l.vampirism]
                .into_iter()
                .flatten()
            {
                if !(0..=100).contains(&v) {
                    return Err("Healing must be 0..100".into());
                }
            }
            if l.reserve.iter().flatten().any(|g| g.two_handed())
                || l.gear.is_some_and(Gear::two_handed) && l.reserve[0] == Some(Gear::Dagger)
            {
                return Err("Long gear uses both hands. Only daggers fit reserve slots".into());
            }
            let ap = l.appearance;
            if ap.camo.is_some_and(|v| v > 2)
                || ap.waypoint.is_some_and(|v| v > 2)
                || [ap.recognition_mult, ap.forget_mult]
                    .into_iter()
                    .flatten()
                    .any(|v| v > 400 && v != u16::MAX)
            {
                return Err("Invalid appearance or perception modifiers".into());
            }
            if l.chokeable.is_some_and(|v| v > 2) {
                return Err("chokeable must be 0, 1, or 2".into());
            }
        }
        Ok(())
    }
}
pub fn resolve(s: &State, id: Id) -> Resolved {
    at(s, id, s.tick)
}
/// Combat resolved at tick t before advancing the world clock to t+1.
/// An expiring powerup covers conversions caused by the last eligible hit.
pub(crate) fn can_convert(s: &State, killer: Id, victim: Id) -> bool {
    let tick = s.tick.saturating_sub(1);
    at(s, killer, tick).convert && at(s, victim, tick).convertible
}
fn at(s: &State, id: Id, tick: Tick) -> Resolved {
    let mut r = Resolved {
        team_sight: s.rules.team_sight,
        recognition: s.rules.recognition,
        forget: s.rules.forget,
        ..Default::default()
    };
    let Some(a) = s.actors.get(&id) else { return r };
    let cfg = &s.rules.traits;
    if s.mode == Mode::Infection {
        r.convert = s.game.options.symmetric || a.team == 2;
        r.convertible = s.game.options.symmetric || a.team != 2;
    }
    cfg.base.apply(&mut r);
    if let Some(l) = cfg.teams.get(&a.team) {
        l.apply(&mut r);
    }
    if let Some(l) = cfg.players.get(&id) {
        l.apply(&mut r);
    }
    if s.traits.spawn_until.get(&id).is_some_and(|&t| tick < t) {
        cfg.respawn.apply(&mut r);
    }
    let role = |which, r: &mut Resolved| {
        if let Some(layer) = cfg.roles.get(&which) {
            layer.apply(r);
        }
    };
    if modes::speed_percent(s, id) != 100 {
        r.speed = modes::speed_percent(s, id)
    }
    if modes::jump_percent(s, id) != 100 {
        r.jump = modes::jump_percent(s, id)
    }
    if modes::damage_percent(s, id) != 100 {
        r.damage = modes::damage_percent(s, id)
    }
    match s.mode {
        Mode::Deathmatch
            if cfg.roles.contains_key(&Role::Leader)
                && a.kills > 0
                && s.actors.values().all(|b| b.kills <= a.kills) =>
        {
            role(Role::Leader, &mut r)
        }
        Mode::Ctf | Mode::Blade | Mode::Assault
            if s.game.flags.values().any(|f| f.carrier == Some(id)) =>
        {
            role(Role::Carrier, &mut r)
        }
        Mode::Juggernaut if s.game.juggernaut == Some(id) => {
            r.race = Some(Race::Wolf);
            role(Role::Juggernaut, &mut r);
        }
        Mode::Hill
            if s.game
                .zones
                .get(s.game.hill)
                .is_some_and(|z| (z.pos - a.pos).len() <= 3 * M) =>
        {
            role(Role::Hill, &mut r)
        }
        Mode::Infection => {
            if !s.game.options.symmetric && a.team == 2 {
                role(Role::Zombie, &mut r);
                if s.traits.alpha == Some(id) || s.game.contest.initial_infected.contains(&id) {
                    role(Role::Alpha, &mut r);
                }
            }
            // Team conversion policies take priority over faction defaults.
            if let Some(team) = cfg.teams.get(&a.team) {
                r.convert = team.convert.unwrap_or(r.convert);
                r.convertible = team.convertible.unwrap_or(r.convertible);
            }
            if cfg.roles.contains_key(&Role::Last)
                && (s.game.options.symmetric || a.team != 2)
                && !s
                    .actors
                    .iter()
                    .any(|(&key, b)| key != id && b.team == a.team)
            {
                role(Role::Last, &mut r);
            }
        }
        Mode::Vip => {
            if let Some(&vip) = s.game.vips.get(&a.team) {
                role(Role::VipTeam, &mut r);
                if vip == id {
                    role(Role::Vip, &mut r);
                } else if cfg.vip_radius > 0
                    && s.actors.get(&vip).is_some_and(|b| {
                        b.alive() && (b.pos - a.pos).len() <= cfg.vip_radius.saturating_mul(M)
                    })
                {
                    role(Role::VipProximity, &mut r);
                }
            }
        }
        Mode::Territories => {
            if let Some(z) = s
                .game
                .zones
                .iter()
                .min_by_key(|z| (z.pos - a.pos).len())
                .filter(|z| (z.pos - a.pos).len() <= 3 * M)
            {
                role(
                    if z.owner == a.team {
                        Role::Defender
                    } else {
                        Role::Attacker
                    },
                    &mut r,
                );
            }
        }
        _ => {}
    }
    if let Some(&(index, until)) = s.traits.active.get(&id)
        && tick < until
        && let Some(pad) = cfg.powerups.get(index)
    {
        pad.layer.apply(&mut r);
    }
    crate::shop::modify(s, id, &mut r);
    crate::mods::scaling::modify(s, id, &mut r);
    r
}

/// Safe on a deserialized genesis checkpoint. Reapplying an initial gear layer
/// or collecting another pad on re-open would diverge before the first tick.
pub fn init(s: &mut State) {
    if s.tick == 0 && s.traits == Runtime::default() {
        advance(s, &[], true);
    }
}

fn pad_available(s: &State, index: usize) -> bool {
    s.traits.ready.get(&index).is_none_or(|&t| s.tick >= t)
}
pub(crate) fn markers(s: &State) -> Vec<(V, Team, String)> {
    s.rules
        .traits
        .powerups
        .iter()
        .enumerate()
        .filter(|(i, _)| pad_available(s, *i))
        .map(|(_, p)| (p.pos, p.team.unwrap_or(0), "Powerup".into()))
        .collect()
}

/// Allocate against one shared snapshot. Greedy match after sorting physical
/// distance and keyed lottery, so contact order and entity order cannot decide.
fn collect(s: &mut State) {
    let mut claims = Vec::new();
    for (index, pad) in s.rules.traits.powerups.iter().enumerate() {
        if !pad_available(s, index) {
            continue;
        }
        for (&id, a) in &s.actors {
            if !a.alive() || pad.team.is_some_and(|team| a.team != team) {
                continue;
            }
            let distance = (a.pos - pad.pos).len();
            if distance <= pad.radius.saturating_mul(M) {
                claims.push((
                    distance,
                    rng(s.seed, s.tick, id, 0x7100 + (index as u32)),
                    id,
                    index,
                ));
            }
        }
    }
    claims.sort_unstable();
    let mut won = std::collections::BTreeSet::new();
    for (_, _, id, index) in claims {
        if !pad_available(s, index) || !won.insert(id) {
            continue;
        }
        let pad = &s.rules.traits.powerups[index];
        s.traits
            .ready
            .insert(index, s.tick.saturating_add(Tick::from(pad.cooldown)));
        s.traits
            .active
            .insert(id, (index, s.tick.saturating_add(Tick::from(pad.duration))));
    }
}

/// Difference of cumulative integer totals distributes tiny heals over all
/// ticks of a second, including actors with non-round health capacities.
fn heal_step(tick: Tick, max: i32, rate: i32) -> i32 {
    let amount = i64::from(max.max(0)) * i64::from(rate.clamp(0, 100));
    let phase = (tick.saturating_sub(1) % Tick::from(HZ)) as i64;
    let divisor = i64::from(HZ) * 100;
    ((phase + 1) * amount / divisor - phase * amount / divisor) as i32
}

fn equip(s: &mut State, id: Id, traits: &Resolved) {
    let restricted = modes::has_blade(s, id);
    let actor = s.actors.get_mut(&id).unwrap();
    if let Some(race) = traits.race {
        if actor.race != race {
            s.traits.natural.entry(id).or_insert(actor.race);
            actor.race = race;
        }
    } else if let Some(original) = s.traits.natural.remove(&id) {
        actor.race = original;
    }
    if restricted || actor.race == Race::Wolf {
        if actor.race == Race::Wolf {
            s.progression.death(id, actor, Some(s.items.len()));
            actor.drop_all(&mut s.items);
        }
        s.traits.loadouts.remove(&id);
        s.traits.empty_since.remove(&id);
        return;
    }
    let desired = [
        traits.gear,
        traits.reserve[0],
        traits.reserve[1],
        traits.reserve[2],
    ];
    if desired == [None; 4] {
        s.traits.loadouts.remove(&id);
        s.traits.empty_since.remove(&id);
        return;
    }
    let last = s.traits.loadouts.insert(id, desired).unwrap_or_default();
    let timers = s.traits.empty_since.entry(id).or_default();
    let mut slots = actor.slots();
    for i in 0..4 {
        if desired[i] != last[i] {
            timers[i] = None;
        }
        let Some(gear) = desired[i] else { continue };
        let regen = traits.regenerate && gear != Gear::Empty && slots[i] == Gear::Empty;
        if !regen {
            timers[i] = None
        }
        if i == 1 && slots[0].two_handed() {
            continue;
        }
        if desired[i] != last[i]
            || regen
                && s.tick.saturating_sub(*timers[i].get_or_insert(s.tick)) >= Tick::from(HZ) * 3 / 2
        {
            s.progression.release(id, i as u8);
            slots[i] = gear;
            timers[i] = None;
        }
    }
    if slots[0].two_handed() && slots[1] != Gear::Empty {
        s.items.push((actor.pos, std::mem::take(&mut slots[1])));
    }
    actor.set_slots(slots);
}

/// Commit after the mode's spawn/role decisions. Round and chapter changes
/// rebuild the roster before this function and invalidate all temporary state.
pub fn advance(s: &mut State, spawned: &[Id], reset: bool) {
    let cfg = &s.rules.traits;
    if reset {
        s.traits = Runtime::default();
        if s.mode == Mode::Infection
            && !s.game.options.symmetric
            && cfg.roles.contains_key(&Role::Alpha)
        {
            s.traits.alpha = s
                .actors
                .iter()
                .find(|(_, a)| a.team == 2)
                .map(|(&id, _)| id);
        }
    }
    if cfg == &Config::default() && s.traits == Runtime::default() {
        return;
    }
    let existing = |id: &Id| s.actors.get(id).is_some_and(Actor::alive) && !spawned.contains(id);
    s.traits
        .active
        .retain(|id, (_, until)| existing(id) && *until > s.tick);
    s.traits
        .spawn_until
        .retain(|id, until| existing(id) && *until > s.tick);
    s.traits.ready.retain(|_, t| *t > s.tick);
    s.traits.loadouts.retain(|id, _| existing(id));
    s.traits.empty_since.retain(|id, _| existing(id));
    s.traits.natural.retain(|id, race| {
        if s.actors.get(id).is_some_and(Actor::alive) && !spawned.contains(id) {
            return true;
        }
        if let Some(a) = s.actors.get_mut(id) {
            // Juggernaut succession restores the original race in modes.
            a.race = if s.mode == Mode::Juggernaut && s.game.juggernaut != Some(*id) {
                s.game.initial_race(*id).unwrap_or(*race)
            } else {
                *race
            };
        }
        false
    });
    // Use the rates from the *previous* snapshot. A powerup lasting one
    // tick gets exactly one application, even if a role changed mid-commit.
    let pending = std::mem::take(&mut s.traits.regeneration);
    if cfg.respawn_ticks > 0 {
        for (&id, a) in &s.actors {
            if a.alive() && (reset || spawned.contains(&id)) {
                s.traits
                    .spawn_until
                    .insert(id, s.tick.saturating_add(Tick::from(cfg.respawn_ticks)));
            }
        }
    }
    if !cfg.powerups.is_empty() {
        collect(s);
    }
    let plans: Vec<_> = s
        .actors
        .iter()
        .filter(|(_, a)| a.alive())
        .map(|(&id, _)| (id, resolve(s, id)))
        .collect();
    for (id, r) in plans {
        equip(s, id, &r);
        if r.bone_regen > 0 || r.bleed_regen > 0 {
            s.traits
                .regeneration
                .insert(id, (r.bone_regen, r.bleed_regen));
        }
        if let Some(&(bone_rate, bleed_rate)) = pending.get(&id)
            && !spawned.contains(&id)
        {
            let bone = heal_step(s.tick, s.actors[&id].max_hp, bone_rate);
            let bleed = heal_step(
                s.tick,
                if s.game.juggernaut == Some(id) {
                    2500
                } else {
                    1000
                },
                bleed_rate,
            );
            if bone > 0 || bleed > 0 {
                crate::combat::heal(s, id, bone, bleed);
            }
        }
    }
}
