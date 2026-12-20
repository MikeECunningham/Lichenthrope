//! State is the sole writable causal resource. Each reader has its own output.
//! A system's only dependencies are the specific reductions it consumes.
use crate::{Cue, model::Commands};
use crate::{
    bot,
    combat::{self, Effects, Hit},
    model::*,
    modes, mods, physics,
};
use bevy_ecs::{
    prelude::*,
    schedule::{MultiThreadedExecutor, SingleThreadedExecutor},
};
use bevy_tasks::{ComputeTaskPool, TaskPoolBuilder};
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
macro_rules! buffer {
 ($($name:ident:$ty:ty),*)=>{$(#[derive(Default,Resource)] struct $name($ty);)*}
}
buffer!(LastCue:Option<Cue>,Orders:crate::shop::Orders,Stats:BTreeMap<Id,crate::traits::Resolved>,Received:Commands,AI:Commands,Valid:Commands,Visibility:bot::Sight,
    Displacements:BTreeMap<Id,V>,Motion:BTreeMap<Id,physics::Move>,Attacks:Effects,Flight:Effects);
#[derive(Resource, Default)]
struct Routes {
    routes: BTreeMap<Id, Route>,
    patrols: BTreeMap<Id, Patrol>,
}
#[derive(Resource)]
struct Parallel(bool);

fn split<T: Send>(s: &State, p: bool, work: impl Fn(Id) -> T + Send + Sync) -> Vec<T> {
    let ids: Vec<_> = s.actors.keys().copied().collect();
    if p && ids.len() >= 16 {
        ids.into_par_iter().map(work).collect()
    } else {
        ids.into_iter().map(work).collect()
    }
}
fn bots(
    s: Res<State>,
    nav: Res<crate::nav::Surface>,
    p: Res<Parallel>,
    mut out: ResMut<AI>,
    mut routes: ResMut<Routes>,
) {
    out.0.clear();
    routes.routes.clear();
    routes.patrols.clear();
    for (id, (input, route, patrol)) in split(&s, p.0, |id| {
        s.actors[&id].bot.then(|| (id, bot::decide(&s, &nav, id)))
    })
    .into_iter()
    .flatten()
    {
        out.0.insert(id, input);
        if let Some(route) = route {
            routes.routes.insert(id, route);
        }
        if let Some(p) = patrol {
            routes.patrols.insert(id, p);
        }
    }
}
fn observe(s: Res<State>, p: Res<Parallel>, mut out: ResMut<Visibility>) {
    out.0 = split(&s, p.0, |id| bot::observe(&s, id))
        .into_iter()
        .flatten()
        .collect();
}
fn stats(s: Res<State>, mut out: ResMut<Stats>) {
    out.0 = s
        .actors
        .keys()
        .map(|&id| (id, crate::traits::resolve(&s, id)))
        .collect();
}
fn contacts(s: Res<State>, mut out: ResMut<Displacements>) {
    out.0 = physics::contacts(&s)
}
fn missiles(s: Res<State>, mut out: ResMut<Flight>) {
    out.0 = combat::missiles(&s)
}
fn validate(s: Res<State>, human: Res<Received>, ai: Res<AI>, mut out: ResMut<Valid>) {
    out.0.clear();
    for (&id, a) in &s.actors {
        let mut cmd = if a.bot {
            ai.0.get(&id)
        } else {
            human.0.get(&id)
        }
        .copied()
        .unwrap_or_default();
        if s.progression.until.is_some() && crate::shop::purchase(cmd.action) {
        } else if !a.alive() || a.stunned > 0 || a.held_by.is_some() {
            cmd = Input::default()
        } else if crate::shop::purchase(cmd.action) { /* validated in the economy reducer */
        } else if s.actors.values().any(|b| b.held_by == Some(id)) {
            // Grabs continue while held. Bots maintain their own grabs.
            cmd.action = if a.bot || cmd.action == Action::Grab {
                Action::Grab
            } else {
                Action::Idle
            };
        } else if a.cooldown > 0
            && !matches!(cmd.action, Action::Idle | Action::Crouch)
            && !(cmd.action == Action::Jump && a.action == Action::Jump)
            || matches!(cmd.action, Action::Throw | Action::Drop) && a.gear == Gear::Empty
            || cmd.action == Action::Swap && (a.gear.two_handed() || a.reserve == [Gear::Empty; 3])
            || matches!(
                cmd.action,
                Action::Throw | Action::Interact | Action::Drop | Action::Swap
            ) && modes::has_blade(&s, id)
            || cmd.action == Action::Dodge && !a.grounded
            || cmd.action == Action::Grab && !s.rules.grabs
        {
            cmd.action = Action::Idle
        }
        out.0.insert(id, cmd);
    }
}
fn integrate(s: Res<State>, p: Res<Parallel>, v: Res<Valid>, mut out: ResMut<Motion>) {
    out.0 = split(&s, p.0, |id| {
        s.actors[&id]
            .alive()
            .then(|| (id, physics::plan(&s, id, v.0[&id])))
    })
    .into_iter()
    .flatten()
    .collect();
}
fn shop(s: Res<State>, v: Res<Valid>, mut out: ResMut<Orders>) {
    out.0 = crate::shop::reduce(&s, &v.0)
}
fn attack(s: Res<State>, v: Res<Valid>, mut out: ResMut<Attacks>) {
    out.0 = combat::reduce(&s, &v.0)
}
#[allow(clippy::too_many_arguments)] // Independent ECS read and write sets
fn commit(
    p: Res<Parallel>,
    human: Res<Received>,
    mut state: ResMut<State>,
    mut routes: ResMut<Routes>,
    mut nav: ResMut<crate::nav::Surface>,
    mut orders: ResMut<Orders>,
    scales: Res<Stats>,
    v: Res<Valid>,
    vis: ResMut<Visibility>,
    dis: Res<Displacements>,
    mov: Res<Motion>,
    mut attacks: ResMut<Attacks>,
    mut flight: ResMut<Flight>,
    mut cue: ResMut<LastCue>,
) {
    let s = &mut *state;
    cue.0 = None;
    s.tick += 1;
    if s.game.winner.is_some() {
        crate::ragdoll::advance(s, false, p.0);
        return;
    }
    if crate::shop::intermission(s, &mut orders.0) {
        crate::ragdoll::advance(s, false, p.0);
        return;
    }
    if crate::campaign::step_cinematic(s, &human.0) {
        return;
    }
    s.routes = std::mem::take(&mut routes.routes);
    for (&id, &patrol) in &routes.patrols {
        if let Some(a) = s.actors.get_mut(&id) {
            a.patrol = Some(patrol);
        }
    }
    bot::publish(s, std::mem::take(&mut vis.into_inner().0), &scales.0);
    let mut e = std::mem::take(&mut attacks.0);
    let holding: BTreeSet<_> = s.actors.values().filter_map(|a| a.held_by).collect();
    for (&id, m) in &mov.0 {
        let a = s.actors.get_mut(&id).unwrap();
        let i = v.0[&id];
        a.facing = m.face;
        if a.grounded && m.grounded {
            a.gait = a.gait.wrapping_add((m.pos - a.pos).flat().len() as u32);
        }
        a.pos = if let Some(&push) = dis.0.get(&id) {
            physics::push(&s.arena, m.pos, push)
        } else {
            m.pos
        };
        a.vel = m.vel;
        a.grounded = m.grounded;
        a.jump_fuel = m.jump_fuel;
        a.jump_cut = m.jump_cut;
        a.jump_held = m.jump_held;
        a.motion_remainder = m.motion_remainder;
        a.parkour = m.parkour;
        a.guard = (a.guard + 2 + (s.tick & 1) as i32)
            .min(1000)
            .min(a.hp * 1000 / a.max_hp.max(1));
        a.cooldown = a.cooldown.saturating_sub(1);
        a.stunned = a.stunned.saturating_sub(1);
        if a.held_by.is_some() {
            a.hold_ticks = a.hold_ticks.saturating_add(1)
        }
        if i.action != Action::Idle || a.cooldown == 0 || holding.contains(&id) {
            a.action = i.action
        }
        let delay = match i.action {
            Action::Strike => {
                let (clip, duration) = e
                    .anim
                    .remove(&id)
                    .unwrap_or_else(|| (String::new(), if a.grounded { 45 } else { 66 }));
                a.attack_duration = duration;
                a.attack_clip = clip;
                duration
            }
            Action::Throw => {
                s.progression.release(id, 0);
                a.gear = Gear::Empty;
                40
            }
            Action::Swap => {
                if let Some(k) = a.reserve.iter().position(|g| *g != Gear::Empty)
                    && a.draw()
                {
                    s.progression.swap(id, k as u8 + 1);
                }
                24
            }
            Action::Drop => {
                e.drops.push((
                    a.pos,
                    std::mem::take(&mut a.gear),
                    s.progression.release(id, 0),
                ));
                24
            }
            Action::Interact => 26,
            Action::Dodge => 54,
            Action::Grab => 20,
            Action::Jump if m.launched => 12,
            _ => 0,
        };
        a.cooldown = a.cooldown.max(delay);
        let mut depth = 0;
        let mut drowned = false;
        for pool in &s.arena.water {
            if let Some(d) = pool.depth(a.pos) {
                depth = depth.max(d);
                drowned |= d > if pool.lethal { 3 * M / 2 } else { 7 * M / 2 };
            }
        }
        a.submerged = if depth
            > if a.action == Action::Crouch {
                M
            } else {
                M * 3 / 2
            } {
            a.submerged.saturating_add(1)
        } else {
            0
        };
        if depth > 0 {
            let drag = (depth - M * 2 / 5).clamp(0, M);
            let v = a.vel.scale(10 * M - drag, 10 * M);
            a.vel.x = v.x;
            a.vel.z = v.z;
            a.jump_fuel = (i32::from(a.jump_fuel) * (M - drag) / M) as u16;
        }
        drowned |= a.submerged >= 10 * HZ as u16;
        let blood_loss = crate::campaign::story::lethal(s, id);
        let fatal = blood_loss || drowned || crate::campaign::story::fall_zone(s, id);
        if m.fall > 0 || fatal {
            e.hits.push(Hit {
                reaction: Default::default(),
                to: id,
                by: None,
                value: if fatal || m.fall == i32::MAX {
                    i32::MAX
                } else {
                    crate::shop::scale(s, id, 4, m.fall)
                },
                push: V::ZERO,
                flesh: blood_loss,
            })
        }
    }
    let previous = crate::shop::Milestone::capture(s);
    let deaths = combat::resolve(s, e, std::mem::take(&mut flight.0), &scales.0);
    crate::shop::buy(s, std::mem::take(&mut orders.0));
    let dead: BTreeSet<_> = s
        .actors
        .iter()
        .filter_map(|(&id, a)| (!a.alive()).then_some(id))
        .collect();
    let (round, battery) = (s.game.round, s.game.battery);
    let area = s.game.campaign.as_ref().map(|c| c.index);
    let reached = s.game.campaign.as_ref().map(|c| c.reached);
    let last_rest = s.game.rest_until;
    let previous_wins = s.game.round_wins.get(&1).copied().unwrap_or_default();
    let wave = s.game.wave;
    let captures = |s: &State| s.game.captures.values().map(|&n| u64::from(n)).sum::<u64>();
    let old = captures(s);
    modes::advance(s, &deaths);
    cue.0 = if s.game.winner.is_some() {
        Some(Cue::Finish)
    } else if area != s.game.campaign.as_ref().map(|c| c.index) {
        Some(Cue::Chapter)
    } else if round != s.game.round {
        Some(Cue::Round)
    } else if battery != s.game.battery {
        Some(Cue::Battery)
    } else if captures(s) > old {
        Some(Cue::Capture)
    } else if !deaths.is_empty() {
        Some(Cue::Elimination)
    } else if wave != s.game.wave {
        Some(Cue::Wave)
    } else {
        None
    };
    let reset = round != s.game.round || area != s.game.campaign.as_ref().map(|c| c.index);
    let spawned: Vec<_> = s
        .actors
        .iter()
        .filter_map(|(&id, a)| (a.alive() && (reset || dead.contains(&id))).then_some(id))
        .collect();
    if reset {
        s.routes.clear();
        *nav = crate::nav::Surface::from_map(&s.arena);
        s.strikes.clear();
        s.memory.clear();
        s.last_seen.clear();
        s.projectiles.clear();
        s.wounds.clear();
    }
    let valid = |id: &Id| s.actors.get(id).is_some_and(Actor::alive) && !dead.contains(id);
    s.memory.retain(|(id, j), _| valid(id) && valid(j));
    s.last_seen.retain(|(id, j), _| valid(id) && valid(j));
    s.routes.retain(|id, _| valid(id));
    s.strikes.retain(|id, _| valid(id));
    s.wounds.retain(|id, _| valid(id));
    crate::traits::advance(s, &spawned, reset);
    let won = s.game.winner == Some(1)
        || (s.mode == crate::modes::Mode::Campaign && reset)
        || s.game.round_wins.get(&1).copied().unwrap_or_default() > previous_wins
        || (last_rest == 0 && s.game.rest_until != 0);
    mods::scaling::advance(s, reset, won);
    crate::shop::after(s, previous);
    let checkpoint = area.is_some()
        && (reset
            || reached != s.game.campaign.as_ref().map(|c| c.reached)
            || s.game.winner == Some(1));
    mods::after(
        s,
        &deaths,
        &spawned,
        crate::script::Events {
            checkpoint,
            round: s.game.round != round,
            battery: s.game.battery > battery,
            wave: s.game.wave > wave || s.game.battery > battery,
            ..Default::default()
        },
    );
    crate::ragdoll::advance(s, reset, p.0);
}

pub struct Simulation {
    world: World,
    schedule: Schedule,
}
impl Simulation {
    pub fn new(initial: State) -> Self {
        Self::with_parallel(initial, true)
    }
    pub fn with_parallel(mut initial: State, parallel: bool) -> Self {
        crate::traits::init(&mut initial);
        if initial.tick == 0 {
            crate::shop::begin(&mut initial);
            mods::scaling::start(&mut initial)
        }
        ComputeTaskPool::get_or_init(|| {
            TaskPoolBuilder::new()
                .num_threads(
                    std::thread::available_parallelism()
                        .map_or(1, usize::from)
                        .min(8),
                )
                .build()
        });
        let mut world = World::new();
        world.insert_resource(crate::nav::Surface::from_map(&initial.arena));
        world.init_resource::<LastCue>();
        world.init_resource::<Routes>();
        world.insert_resource(initial);
        world.insert_resource(Parallel(parallel));
        world.init_resource::<Orders>();
        world.init_resource::<Stats>();
        world.init_resource::<Received>();
        world.init_resource::<AI>();
        world.init_resource::<Valid>();
        world.init_resource::<Visibility>();
        world.init_resource::<Displacements>();
        world.init_resource::<Motion>();
        world.init_resource::<Attacks>();
        world.init_resource::<Flight>();
        let mut schedule = Schedule::default();
        if parallel {
            schedule.set_executor(MultiThreadedExecutor::new());
        } else {
            schedule.set_executor(SingleThreadedExecutor::default());
        }
        schedule.add_systems((
            stats,
            bots,
            observe,
            contacts,
            missiles,
            validate.after(bots),
            integrate.after(validate),
            attack.after(validate),
            shop.after(validate),
            commit
                .after(shop)
                .after(stats)
                .after(integrate)
                .after(attack)
                .after(observe)
                .after(contacts)
                .after(missiles),
        ));
        Self { world, schedule }
    }
    pub fn state(&self) -> &State {
        self.world.resource::<State>()
    }
    pub fn step(&mut self, human: Commands) {
        self.world.resource_mut::<Received>().0 = human;
        self.schedule.run(&mut self.world);
    }
    // Changes are applied at a tick boundary. Slot inventory, identity,
    // perception, wounds and active moves survive the controller handoff.
    pub(crate) fn controllers(&mut self, human: u32, seats: u32) {
        let mut s = self.world.resource_mut::<State>();
        for id in 1..=32 {
            let bit = 1 << (id - 1);
            if seats & bit == 0 {
                continue;
            }
            let bot = human & bit == 0;
            if !bot && s.game.campaign.is_some() && !s.actors.contains_key(&id) {
                // Missing slots can be filled only in the reserved story namespace.
                if crate::campaign::reinforce(&mut s, id).is_err() {
                    continue;
                }
            }
            if let Some(a) = s.actors.get_mut(&id)
                && a.bot != bot
            {
                a.bot = bot;
                s.routes.remove(&id);
                s.progression.ready.remove(&id);
            }
        }
    }
    pub(crate) fn last_cue(&self) -> Option<Cue> {
        self.world.resource::<LastCue>().0
    }
    pub(crate) fn snapshot(&mut self) -> State {
        let mut s = self.world.resource_mut::<State>();
        let arena = std::mem::take(&mut s.arena);
        let chapters = s
            .game
            .campaign
            .as_mut()
            .map(|c| std::mem::take(&mut c.chapters));
        let rules = std::mem::take(&mut s.rules);
        let snap = s.clone();
        s.rules = rules;
        s.arena = arena;
        if let Some(chapters) = chapters {
            s.game.campaign.as_mut().unwrap().chapters = chapters
        }
        snap
    }
    pub(crate) fn restore(&mut self, state: State) {
        if self.state().arena != state.arena {
            self.world
                .insert_resource(crate::nav::Surface::from_map(&state.arena));
        }
        self.world.insert_resource(state)
    }
}
