//! Fixed-tick interpreter for authored campaign goals and dialogue. The source
//! object numbers are level-local, including zero. Only live entities use Id.
use super::*;
use std::collections::VecDeque;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Script {
    pub links: Option<BTreeMap<String, String>>,
    pub goals: Vec<Goal>,
    pub scenes: BTreeMap<String, Scene>,
    pub triggers: BTreeMap<u32, Trigger>,
    pub people: BTreeMap<u32, Actor>,
    pub player: u32,
    pub inactive: BTreeSet<u32>,
    pub neutral: BTreeSet<u32>,
    pub items: BTreeMap<u32, (V, Gear)>,
    #[serde(default)]
    pub lessons: BTreeMap<u32, (Zone, String)>,
    #[serde(default)]
    pub score: String,
    #[serde(default)]
    pub falls: Vec<(usize, Zone)>,
    // Trailing and omitted when absent: older timeline chapter images must
    // hash identically when their original world had no authored effects.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub areas: Option<BTreeMap<u32, Area>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Area {
    pub zone: Zone,
    pub effect: Effect,
    pub disabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    Lava,
    Lethal {
        players: bool,
        npcs: bool,
    },
    Wake {
        characters: Vec<u32>,
        music: Option<i32>,
    },
    Boundary,
    NoGrab,
    Jump {
        velocity: i32,
        sustain: u16,
    },
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Goal {
    pub checkpoint: Option<Zone>,
    #[serde(default)]
    pub alternates: Vec<Zone>,
    pub defeat: Vec<u32>,
    pub optional: bool,
    pub spawn: bool,
    pub delay: u32,
    pub before: Vec<Op>,
    pub after: Vec<Op>,
    pub rally: Option<V>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Zone {
    pub center: V,
    pub extent: V,
    pub site: V,
    pub axes: [V; 3],
    pub dwell: Tick,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trigger {
    pub variants: Option<[String; 4]>,
    pub ko_only: bool,
    pub teammates: bool,
    pub npcs: bool,
    pub ignore_players: bool,
    pub downed_only: bool,
    pub branch: Option<String>,
    pub peaceful: bool,
    pub repeat: bool,
    pub zone: Zone,
    pub scene: String,
    pub disabled: bool,
    pub automatic: bool,
    pub fade: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scene {
    pub cast: BTreeSet<u32>,
    pub program: Vec<Op>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Op {
    Dialogue(String, bool, bool),
    Activate(u32),
    Enable(u32, bool),
    Music(i32),
    Sting,
    Place(u32, V, i32, V),
    Animate(u32, String),
    Camera(Shot),
    Speak(Line),
    Alert(Vec<u32>),
    Empty(u32),
    Equip(u32, u32),
    Fade,
    Win,
    Branch(String),
    Lesson(String, bool),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shot {
    pub eye: V,
    pub angles: V,
    pub fov: i32,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    pub actor: u32,
    pub speaker: String,
    pub text: String,
    pub color: Option<V>,
    pub voice: u16,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pose {
    pub position: Option<V>,
    pub yaw: i32,
    pub clip: String,
    pub at: Tick,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    pub shot: Option<Shot>,
    pub stage: BTreeMap<Id, Pose>,
    pub line: Option<Line>,
    pub began: Tick,
    pub duration: Tick,
    pub fade: bool,
    pub latched: bool,
    pub queued: VecDeque<Op>,
    pub disabled: BTreeSet<u32>,
    pub occupied: BTreeSet<u32>,
    pub passive: BTreeSet<Id>,
    pub withdrawn: BTreeMap<u32, Actor>,
    pub equipped: BTreeSet<u32>,
    pub rally: V,
    pub pending: Option<(Tick, usize)>,
    pub music: i32,
    pub sting: Option<Tick>,
    pub complete: bool,
    pub branch: String,
    #[serde(default)]
    pub lesson: Option<(String, Tick)>,
    #[serde(default)]
    pub arrivals: BTreeMap<(usize, usize, Id), Tick>,
}

impl Script {
    pub fn actor_id(&self, index: usize, key: u32) -> Option<Id> {
        if self.player == key {
            return Some(1);
        }
        let offset = self
            .people
            .keys()
            .filter(|&&k| k != self.player)
            .position(|&k| k == key)?;
        Some(33 + (index * 256 + offset) as Id)
    }
    pub fn is_exit(&self, t: &Trigger) -> bool {
        t.branch.is_some()
            || self.exits(&t.scene)
            || t.variants
                .as_ref()
                .is_some_and(|list| list.iter().any(|name| self.exits(name)))
    }
    pub fn dialogue<'a>(&'a self, t: &'a Trigger, s: &State) -> Option<&'a str> {
        if let Some(names) = &t.variants {
            let mut awake = 0;
            let mut unconscious = 0;
            let mut dead = 0;
            for a in s
                .actors
                .values()
                .filter(|a| a.bot && (a.team == 1) == t.teammates)
            {
                if a.alive() {
                    awake += 1;
                } else if a.bleed <= 0 {
                    dead += 1;
                } else {
                    unconscious += 1;
                }
            }
            let k = if dead + unconscious == 0 {
                0
            } else if t.ko_only {
                if awake == 0 { 3 } else { 2 }
            } else if dead == 0 {
                1
            } else if awake + unconscious == 0 {
                3
            } else {
                2
            };
            let name = &names[k];
            return self.scenes.contains_key(name).then_some(name.as_str());
        }
        self.scenes
            .contains_key(&t.scene)
            .then_some(t.scene.as_str())
    }
    fn exits(&self, name: &str) -> bool {
        self.scenes
            .get(name)
            .is_some_and(|scene| scene.program.contains(&Op::Win))
    }
}

/// Tutorial hints follow the viewer. Dialogue and scripts can also enable
/// or disable a zone and briefly issue a hint outside the hotspot.
pub fn lesson(s: &State, id: Id) -> Option<&str> {
    let actor = s.actors.get(&id).filter(|a| human(a))?;
    let c = s.game.campaign.as_ref()?;
    let script = c.chapters.get(c.index)?.story.as_ref()?;
    let p = &c.progress;
    if p.line.is_some() || p.complete {
        return None;
    }
    if script.triggers.iter().any(|(key, t)| {
        !p.disabled.contains(key)
            && !t.automatic
            && t.touches(actor)
            && script.dialogue(t, s).is_some()
    }) {
        return Some("talk");
    }
    script
        .lessons
        .iter()
        .filter(|(key, (zone, _))| !p.disabled.contains(key) && zone.contains(actor.pos))
        .min_by_key(|(_, (zone, _))| (zone.center - actor.pos).len())
        .map(|(_, (_, topic))| topic.as_str())
        .or_else(|| {
            p.lesson
                .as_ref()
                .filter(|(_, until)| s.tick < *until)
                .map(|(topic, _)| topic.as_str())
        })
}
pub fn passive(s: &State, id: Id) -> bool {
    s.game
        .campaign
        .as_ref()
        .is_some_and(|c| c.progress.passive.contains(&id))
}
fn human(a: &Actor) -> bool {
    !a.bot && a.team == 1 && a.alive()
}

impl Trigger {
    fn touches(&self, a: &Actor) -> bool {
        (if a.bot {
            self.npcs
        } else {
            !self.ignore_players && a.team == 1
        }) && (!self.downed_only || !a.alive())
            && self.zone.contains(a.pos)
    }
}

impl Zone {
    fn overlaps(&self, p: V) -> bool {
        let d = p + V::new(0, M, 0) - self.center;
        self.axes
            .iter()
            .zip([self.extent.x, self.extent.y, self.extent.z])
            .all(|(&axis, half)| {
                let padding = M / 3 + axis.y.abs() * 2 / 3;
                (d.dot(axis) / i64::from(M)).abs() <= i64::from(half + padding)
            })
    }
    fn contains(&self, p: V) -> bool {
        // Only reach and interaction triggers get a small second sphere
        // on the quantized support. Never move a fall volume to solid ground.
        self.overlaps(p) || (self.site - p).len() <= 2 * M
    }
}
/// Resolve fall damage with ordinary impacts. The source checkpoint number
/// is the earliest progress at which crossing this volume is fatal.
pub fn fall_zone(s: &State, id: Id) -> bool {
    let Some(c) = &s.game.campaign else {
        return false;
    };
    let Some(a) = s
        .actors
        .get(&id)
        .filter(|a| party(id) && a.alive() && a.team == 1)
    else {
        return false;
    };
    if a.grounded && (a.pos - c.progress.rally).len() <= 2 * M {
        return false;
    }
    c.chapters
        .get(c.index)
        .and_then(|ch| ch.story.as_ref())
        .is_some_and(|script| {
            script
                .falls
                .iter()
                .any(|(from, z)| c.reached >= *from && z.overlaps(a.pos))
        })
}

fn effects(s: &State) -> impl Iterator<Item = &Area> {
    let campaign = s.game.campaign.as_ref();
    campaign
        .and_then(|c| c.chapters.get(c.index))
        .and_then(|ch| ch.story.as_ref())
        .and_then(|script| script.areas.as_ref())
        .into_iter()
        .flatten()
        .filter_map(move |(key, area)| (!campaign?.progress.disabled.contains(key)).then_some(area))
}

/// Evaluate the current position, so leaving one no-grab volume while
/// still inside another cannot prematurely re-enable ledge catches.
pub fn no_grab(s: &State, p: V) -> bool {
    effects(s).any(|area| matches!(area.effect, Effect::NoGrab) && area.zone.overlaps(p))
}

/// Therium's player_jump_height object listens to level-wide jump events.
/// It is not a spatial trigger. Apply the override to the player who jumped
/// so a partner taking off cannot change a teammate's ongoing jump.
pub(crate) fn jump(s: &State) -> Option<(i32, u16)> {
    effects(s).find_map(|area| match area.effect {
        Effect::Jump { velocity, sustain } => Some((velocity, sustain)),
        _ => None,
    })
}

/// Authored kill volumes cause blood loss, distinct from a fall knockout.
/// Check the completed sweep so the event is applied on the tick of entry.
pub(crate) fn lethal(s: &State, id: Id) -> bool {
    let a = &s.actors[&id];
    effects(s).any(|area| {
        let affected = match area.effect {
            Effect::Lava => true,
            Effect::Lethal { players, npcs } => {
                if a.bot {
                    npcs
                } else {
                    players
                }
            }
            _ => false,
        };
        affected && area.zone.overlaps(a.pos)
    })
}

/// Add the original half metre per second each tick in local +Z. Drop the
/// vertical component, even on a tilted boundary. Sum before quantizing
/// at corners. The ordinary motion sweep resolves any wall in the way.
pub(crate) fn boundary(s: &State, id: Id) -> V {
    if passive(s, id) {
        return V::ZERO;
    }
    let p = s.actors[&id].pos;
    effects(s)
        .filter(|a| matches!(a.effect, Effect::Boundary) && a.zone.overlaps(p))
        .fold(V::ZERO, |v, a| v + a.zone.axes[2].flat())
        .scale(1, 2 * HZ as i32)
}

// The state is separated so no interpreter loop needs to clone the world.
struct Run<'a> {
    script: &'a Script,
    p: &'a mut Progress,
    index: usize,
    reached: &'a mut usize,
    s: &'a mut State,
}
impl<'a> Run<'a> {
    fn new(c: &'a mut Campaign, s: &'a mut State) -> Option<Self> {
        Some(Self {
            script: c.chapters.get(c.index)?.story.as_ref()?,
            p: &mut c.progress,
            index: c.index,
            reached: &mut c.reached,
            s,
        })
    }
    fn id(&self, key: u32) -> Option<Id> {
        self.script.actor_id(self.index, key)
    }
    fn enable(&mut self, key: u32, enabled: bool) {
        if self.script.triggers.contains_key(&key)
            || self.script.lessons.contains_key(&key)
            || self
                .script
                .areas
                .as_ref()
                .is_some_and(|areas| areas.contains_key(&key))
        {
            if enabled {
                self.p.disabled.remove(&key);
            } else {
                self.p.disabled.insert(key);
                self.p.occupied.remove(&key);
            }
        }
        let Some(id) = self.id(key).filter(|&id| id != 1) else {
            return;
        };
        if enabled {
            if let Some(a) = self.p.withdrawn.remove(&key) {
                self.s.actors.insert(id, a);
            }
        } else if let Some(a) = self.s.actors.remove(&id) {
            self.p.withdrawn.insert(key, a);
            self.s.strikes.remove(&id);
            self.s.routes.remove(&id);
            self.s.wounds.remove(&id);
            self.s.memory.retain(|&(a, b), _| a != id && b != id);
            self.s.last_seen.retain(|&(a, b), _| a != id && b != id);
            for a in self.s.actors.values_mut().filter(|a| a.held_by == Some(id)) {
                a.held_by = None;
                a.hold_ticks = 0;
            }
        }
    }
    fn activate(&mut self, key: u32) {
        self.enable(key, true);
        if let Some(id) = self.id(key)
            && !self.script.neutral.contains(&key)
        {
            self.p.passive.remove(&id);
        }
    }
    fn begin(&mut self) {
        self.p.music = -1;
        self.p.rally = self.s.actors[&1].pos;
        for (&key, a) in &self.script.people {
            if key == self.script.player {
                continue;
            }
            if let Some(id) = self.id(key) {
                self.s.actors.insert(id, a.clone());
                if self.script.inactive.contains(&key) || self.script.neutral.contains(&key) {
                    self.p.passive.insert(id);
                }
            }
        }
        for (&key, t) in &self.script.triggers {
            if t.disabled {
                self.p.disabled.insert(key);
            }
        }
        if let Some(areas) = &self.script.areas {
            self.p
                .disabled
                .extend(areas.iter().filter_map(|(&id, a)| a.disabled.then_some(id)));
        }
        for g in &self.script.goals {
            if g.spawn {
                for &key in &g.defeat {
                    self.enable(key, false);
                }
            }
        }
        self.before();
        self.play(false);
    }
    fn before(&mut self) {
        if let Some(goal) = self.script.goals.get(*self.reached) {
            for &k in &goal.defeat {
                // Some authored groups contain neutral actors. They appear
                // with the group and remain passive until the exit scene.
                self.activate(k);
            }
            self.p.queued.extend(goal.before.iter().cloned());
        } else if self.script.links.is_none()
            || !self
                .script
                .triggers
                .values()
                .any(|t| self.script.is_exit(t))
        {
            self.p.queued.push_back(Op::Win);
        }
    }
    fn equip(&mut self, key: u32, item: u32) {
        if self.p.equipped.contains(&item) {
            return;
        }
        let Some(id) = self.id(key) else { return };
        let Some(&(pos, gear)) = self.script.items.get(&item) else {
            return;
        };
        if let Some(a) = self.s.actors.get_mut(&id)
            && let Some((slots, drop)) = a.receive(gear)
        {
            let index = self
                .s
                .items
                .iter()
                .position(|&(p, g)| g == gear && p.x == pos.x && p.z == pos.z);
            if let Some(n) = index {
                self.s.items.remove(n);
            }
            let displaced =
                self.s
                    .progression
                    .collect(id, a, index.unwrap_or(self.s.items.len()), gear);
            a.set_slots(slots);
            self.p.equipped.insert(item);
            if let Some(g) = drop {
                if displaced != 0 {
                    self.s
                        .progression
                        .floor
                        .insert(self.s.items.len(), displaced);
                }
                self.s.items.push((a.pos, g));
            }
        }
    }
    fn play(&mut self, skip: bool) {
        // A dialogue may call another dialogue. Bound recursion and reject
        // unbounded self-referential chains without wedging the simulation.
        for _ in 0..8192 {
            let Some(op) = self.p.queued.pop_front() else {
                break;
            };
            match op {
                Op::Dialogue(name, fade, peaceful) => {
                    if peaceful
                        && self.s.actors.iter().any(|(&j, a)| {
                            a.team != 1
                                && a.alive()
                                && self.s.last_seen.get(&(j, 1)).is_some_and(|&t| {
                                    self.s.tick.saturating_sub(t) < Tick::from(HZ * 3)
                                })
                        })
                    {
                        continue;
                    }
                    if let Some(scene) = self.script.scenes.get(&name) {
                        self.p.fade = fade;
                        if self.p.queued.len() + scene.program.len() > 8192 {
                            break;
                        }
                        for e in scene.program.iter().rev() {
                            self.p.queued.push_front(e.clone());
                        }
                    }
                }
                Op::Music(n) => self.p.music = n,
                Op::Lesson(topic, enter) => {
                    self.p.lesson =
                        enter.then_some((topic, self.s.tick.saturating_add(8 * Tick::from(HZ))));
                }
                Op::Sting => self.p.sting = Some(self.s.tick),
                Op::Activate(k) => self.activate(k),
                Op::Enable(k, b) => self.enable(k, b),
                Op::Camera(shot) => self.p.shot = Some(shot),
                Op::Fade => self.p.fade = true,
                Op::Win => self.p.complete = true,
                Op::Branch(name) => self.p.branch = name,
                Op::Place(k, point, yaw, site) => {
                    if let Some(id) = self.id(k) {
                        let pose = self.p.stage.entry(id).or_default();
                        pose.position = Some(point);
                        pose.yaw = yaw;
                        if let Some(a) = self
                            .s
                            .actors
                            .get_mut(&id)
                            .or_else(|| self.p.withdrawn.get_mut(&k))
                            && a.alive()
                        {
                            a.pos = site;
                            a.vel = V::ZERO;
                            a.motion_remainder = V::ZERO;
                            a.facing = direction(yaw);
                            a.parkour = Parkour::default();
                            a.grounded = true;
                            self.s.routes.remove(&id);
                            if id == 1 {
                                let mut placed = vec![site];
                                for (&ally_id, ally) in &mut self.s.actors {
                                    if party(ally_id)
                                        && ally_id != 1
                                        && ally.team == 1
                                        && ally.alive()
                                    {
                                        ally.pos = beside(&self.s.arena, site, &placed);
                                        ally.motion_remainder = V::ZERO;
                                        placed.push(ally.pos);
                                        ally.facing = direction(yaw);
                                        ally.vel = V::ZERO;
                                        ally.parkour = Parkour::default();
                                        ally.grounded = true;
                                        self.s.routes.remove(&ally_id);
                                    }
                                }
                            }
                        }
                    }
                }
                Op::Animate(k, name) => {
                    if let Some(id) = self.id(k) {
                        let pose = self.p.stage.entry(id).or_default();
                        pose.clip = name;
                        pose.at = self.s.tick;
                    }
                }
                Op::Alert(keys) => {
                    for &a in &keys {
                        if let Some(i) = self.id(a) {
                            if self.script.inactive.contains(&a) {
                                self.activate(a);
                            }
                            let Some(left) = self.s.actors.get(&i) else {
                                continue;
                            };
                            for (&j, right) in &self.s.actors {
                                if right.alive()
                                    && left.team != right.team
                                    && !self.p.passive.contains(&j)
                                    && (keys.len() == 1
                                        || keys.iter().any(|&k| self.id(k) == Some(j)))
                                {
                                    self.s.last_seen.insert((i, j), self.s.tick);
                                }
                            }
                        }
                    }
                }
                Op::Empty(k) => {
                    if let Some(id) = self.id(k)
                        && let Some(a) = self.s.actors.get_mut(&id)
                    {
                        self.s.progression.death(id, a, Some(self.s.items.len()));
                        a.drop_all(&mut self.s.items);
                    }
                }
                Op::Equip(k, item) => self.equip(k, item),
                Op::Speak(line) if !skip => {
                    self.p.duration = ((line.text.chars().count() as Tick + 16) * Tick::from(HZ)
                        / 17)
                        .clamp(2 * Tick::from(HZ), 12 * Tick::from(HZ));
                    self.p.began = self.s.tick;
                    self.p.line = Some(line);
                    return;
                }
                Op::Speak(_) => {}
            }
        }
        self.p.queued.clear();
        self.p.shot = None;
        self.p.stage.clear();
        self.p.line = None;
        self.p.fade = false;
    }
    // activate_characters only wakes present characters. A separate
    // spawn_defeat command controls whether a withdrawn actor exists.
    fn awaken(&mut self) {
        let Some(areas) = &self.script.areas else {
            return;
        };
        for (&key, area) in areas {
            let Effect::Wake { characters, music } = &area.effect else {
                continue;
            };
            if self.p.disabled.contains(&key) {
                continue;
            }
            if !self
                .s
                .actors
                .values()
                .any(|a| human(a) && area.zone.overlaps(a.pos))
            {
                self.p.occupied.remove(&key);
                continue;
            }
            if !self.p.occupied.insert(key) {
                continue;
            }
            for &k in characters {
                if !self.script.neutral.contains(&k)
                    && let Some(id) = self.id(k)
                    && self.s.actors.contains_key(&id)
                {
                    self.p.passive.remove(&id);
                }
            }
            if let Some(layer) = music {
                self.p.music = *layer;
            }
        }
    }

    fn progress(&mut self) {
        self.p.latched = false;
        if self.p.line.is_some() || self.p.complete {
            return;
        }
        respawn_party(self.s, self.p.rally);
        self.awaken();
        if !self.s.actors.values().any(human) {
            self.p.arrivals.clear();
            return;
        }
        if let Some((at, next)) = self.p.pending {
            if self.s.tick >= at {
                self.p.pending = None;
                let goal = &self.script.goals[next - 1];
                self.p.rally = goal
                    .rally
                    .or_else(|| goal.checkpoint.map(|z| z.site))
                    .unwrap_or_else(|| self.s.actors.values().find(|a| human(a)).unwrap().pos);
                for (&id, a) in &mut self.s.actors {
                    if party(id) && a.team == 1 && a.alive() {
                        a.hp = a.max_hp;
                        a.bleed = 1000;
                        self.s.wounds.remove(&id);
                    }
                }
                self.p
                    .queued
                    .extend(goal.after.iter().filter(|&op| *op != Op::Sting).cloned());
                self.p.arrivals.clear();
                *self.reached = next;
                self.before();
                self.play(false);
            }
            return;
        }
        for (&key, t) in &self.script.triggers {
            if self.p.occupied.contains(&key) {
                if self.s.actors.values().any(|a| t.touches(a)) {
                    continue;
                }
                self.p.occupied.remove(&key);
            }
            if !self.p.disabled.contains(&key)
                && self.s.actors.values().any(|a| {
                    t.touches(a)
                        && (t.automatic
                            || a.bot
                            || matches!(a.action, Action::Interact | Action::Strike))
                })
            {
                if t.peaceful
                    && self.s.last_seen.iter().any(|(&(observer, target), &at)| {
                        self.s
                            .actors
                            .get(&observer)
                            .is_some_and(|a| a.team != 1 && a.alive())
                            && target == 1
                            && self.s.tick.saturating_sub(at) < Tick::from(3 * HZ)
                    })
                {
                    continue;
                }
                if t.branch.is_none() && self.script.dialogue(t, self.s).is_none() {
                    continue;
                }
                if t.repeat {
                    self.p.occupied.insert(key);
                } else {
                    self.p.disabled.insert(key);
                }
                if let Some(branch) = &t.branch {
                    self.p.branch.clone_from(branch);
                    self.p.complete = true;
                    return;
                }
                if let Some(scene) = self.script.dialogue(t, self.s) {
                    self.p
                        .queued
                        .push_back(Op::Dialogue(scene.to_owned(), t.fade, false));
                    self.play(false);
                    return;
                }
            }
        }
        for (i, g) in self.script.goals.iter().enumerate().skip(*self.reached) {
            let success = if let Some(z) = g.checkpoint {
                std::iter::once(&z)
                    .chain(&g.alternates)
                    .enumerate()
                    .any(|(index, z)| {
                        self.s.actors.iter().any(|(&id, a)| {
                            let key = (i, index, id);
                            if !human(a) || !z.contains(a.pos) {
                                self.p.arrivals.remove(&key);
                                return false;
                            }
                            z.dwell == 0
                                || self.s.tick.saturating_sub(
                                    *self.p.arrivals.entry(key).or_insert(self.s.tick),
                                ) >= z.dwell
                        })
                    })
            } else if !g.defeat.is_empty() {
                g.defeat.iter().all(|&k| {
                    self.id(k)
                        .is_none_or(|id| self.s.actors.get(&id).is_some_and(|a| !a.alive()))
                })
            } else {
                !self
                    .script
                    .triggers
                    .values()
                    .any(|t| self.script.is_exit(t))
            };
            if success {
                if g.after.contains(&Op::Sting) {
                    self.p.sting = Some(self.s.tick);
                }
                self.p.pending = Some((self.s.tick + Tick::from(g.delay), i + 1));
                return;
            }
            if !g.optional {
                break;
            }
        }
    }
}

// Rational sine approximation on a half turn. Stored yaw remains exact and
// only this normalized facing direction participates in play.
pub(super) fn direction(degrees: i32) -> V {
    let sine = |d: i32| {
        let x = d.rem_euclid(360 * M);
        let sign = if x >= 180 * M { -1 } else { 1 };
        let a = i64::from(x % (180 * M));
        let t = a * (i64::from(180 * M) - a);
        sign * ((4 * t * i64::from(M)) / (40_500 * i64::from(M) * i64::from(M) - t)) as i32
    };
    V::new(sine(degrees), 0, sine(degrees + 90 * M)).unit()
}

pub(super) fn start(s: &mut State) {
    if let Some(mut c) = s.game.campaign.take() {
        if training::is(&c) {
            c.progress.rally = s.actors[&1].pos;
        } else if let Some(mut run) = Run::new(&mut c, s) {
            run.begin();
        }
        s.game.campaign = Some(c);
    }
}
pub(super) fn advance(s: &mut State) -> bool {
    let Some(mut c) = s.game.campaign.take() else {
        return false;
    };
    if training::is(&c) {
        training::advance(&mut c, s);
    } else if let Some(mut run) = Run::new(&mut c, s) {
        run.progress();
    }
    let done = c.progress.complete && c.progress.line.is_none();
    s.game.campaign = Some(c);
    done
}
pub fn step_cinematic(s: &mut State, commands: &Commands) -> bool {
    let Some(c) = s.game.campaign.as_ref() else {
        return false;
    };
    if training::is(c) {
        // A player may skip while stunned or mid-attack. Only a fresh hold
        // can skip the following lesson, even when playing split-screen.
        let guard = commands.iter().any(|(id, i)| {
            i.action == Action::Guard && s.actors.get(id).is_some_and(|a| !a.bot && a.team == 1)
        });
        let p = &mut s.game.campaign.as_mut().unwrap().progress;
        if !guard {
            p.duration = 0;
            p.latched = false;
        } else if !p.latched {
            p.duration += 1;
        }
        return false;
    }
    if c.progress.line.is_none() {
        return false;
    }
    let mut c = s.game.campaign.take().unwrap();
    if let Some(mut run) = Run::new(&mut c, s) {
        let pressed = |action| {
            commands.iter().any(|(id, i)| {
                i.action == action && run.s.actors.get(id).is_some_and(|a| !a.bot && a.team == 1)
            })
        };
        let next = pressed(Action::Interact);
        let skip = pressed(Action::Dodge);
        let edge = (next || skip) && !run.p.latched;
        run.p.latched = next || skip;
        if edge || run.s.tick.saturating_sub(run.p.began) >= run.p.duration {
            run.play(edge && skip);
        }
    }
    s.game.campaign = Some(c);
    true
}

pub(super) fn markers(s: &State, c: &Campaign, script: &Script) -> Vec<(V, Team, String)> {
    if training::is(c) {
        return training::markers(s, c);
    }
    let mut markers = Vec::new();
    if c.progress.line.is_some() || c.progress.pending.is_some() {
        return markers;
    }
    if let Some(g) = script.goals.get(c.reached) {
        if let Some(z) = g.checkpoint {
            let best = std::iter::once(&z)
                .chain(&g.alternates)
                .min_by_key(|z| {
                    s.actors
                        .values()
                        .filter(|a| human(a))
                        .map(|a| (a.pos - z.site).len())
                        .min()
                })
                .unwrap();
            markers.push((best.site, 1, "Checkpoint".into()));
        }
        for &key in &g.defeat {
            if !script.neutral.contains(&key)
                && let Some(id) = script.actor_id(c.index, key)
                && let Some(a) = s.actors.get(&id).filter(|a| a.alive())
            {
                markers.push((a.pos, 2, "Defeat".into()));
            }
        }
    }
    if markers.is_empty() {
        for (&key, t) in &script.triggers {
            if c.progress.disabled.contains(&key) {
                continue;
            }
            if script.is_exit(t) {
                markers.push((t.zone.site, 1, "Exit".into()));
            } else if !t.automatic && script.dialogue(t, s).is_some() {
                markers.push((t.zone.site, 1, "Talk".into()));
            }
        }
    }
    markers
}
