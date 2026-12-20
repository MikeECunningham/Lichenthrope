use crate::modes::{Mode, ModeState};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub const HZ: u32 = 120;
pub const M: i32 = 4096;
pub type Id = u32;
pub type Team = u16;
pub type Tick = u64;
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct V {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}
// V::new(x,y,z), pos + delta, pos - delta, v.scale(n:i32,d:i32), v.len()->i32, v.flat()->Self, v.unit()->Self (scaled to M), v.dot(v)->i64
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Race {
    Mouse,
    #[default]
    Rabbit,
    Cat,
    Dog,
    Wolf,
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gear {
    #[default]
    Empty,
    Dagger,
    Staff,
    Sword,
    Spear,
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    #[default]
    Idle,
    Jump,
    Strike,
    Guard,
    Dodge,
    Grab,
    Throw,
    Interact,
    Crouch,
    BuyHeal,
    BuyArmor,
    BuyPower,
    BuySpeed,
    BuyGear,
    BuyAlly,
    Shop(crate::shop::Order),
    Swap,
    Drop,
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Input {
    pub x: i8,
    pub z: i8,
    pub aim_x: i8,
    pub aim_z: i8,
    pub action: Action,
}
pub type Commands = BTreeMap<Id, Input>;
/// Edge point in world coordinates and outward unit normal in fixed point.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grip {
    pub edge: V,
    pub normal: V,
    pub mantle: u16,
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parkour {
    pub grip: Option<Grip>,
    pub wall: Option<V>,
    pub wall_ticks: u16,
    pub regrab: u16,
    pub wall_spent: bool,
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PathPoint {
    pub pose: PatrolPose,
    pub pos: V,
    pub wait: u32,
    pub links: Vec<u32>,
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PatrolPose {
    #[default]
    Stand,
    Sit,
    Sleep,
    Wounded,
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Patrol {
    pub point: u32,
    pub previous: Option<u32>,
    pub waiting: Option<u32>,
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Actor {
    #[serde(default)]
    pub patrol: Option<Patrol>,
    #[serde(default)]
    pub local_senses: bool,
    #[serde(default)]
    pub training: u8,
    #[serde(default)]
    pub submerged: u16,
    #[serde(default)]
    pub gait: u32,
    pub team: Team,
    pub bot: bool,
    pub race: Race,
    pub pos: V,
    pub vel: V,
    pub facing: V,
    pub hp: i32,
    pub max_hp: i32,
    pub bleed: i32,
    pub gear: Gear,
    pub reserve: [Gear; 3],
    pub armor: u16,
    pub guard: i32,
    pub attack_clip: String,
    pub attack_duration: u16,
    pub action: Action,
    pub cooldown: u16,
    pub stunned: u16,
    pub grounded: bool,
    pub parkour: Parkour,
    pub jump_fuel: u16,
    pub jump_cut: u16,
    pub jump_held: bool,
    pub motion_remainder: V,
    pub held_by: Option<Id>,
    pub hold_ticks: u16,
    pub dead_ticks: u32,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub xp: u32,
}
// Actor::new(team:Team,bot:bool,pos:V,race:Race)->Self, a.alive()->bool, a.respawn(pos:V)
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Block {
    pub min: V,
    pub max: V,
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attack {
    pub name: String,
    pub clip: String,
    pub gear: Gear,
    pub reach: i32,
    pub impact: u16,
    pub duration: u16,
    pub blunt: [i32; 2],
    pub sharp: [i32; 2],
    pub pressure: [i32; 2],
    pub force: u32,
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Placement {
    pub asset: String,
    pub pos: V,
    pub basis: [[i64; 3]; 3],
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Water {
    pub center: V,
    pub axes: [V; 3],
    pub lethal: bool,
    pub invisible: bool,
}
impl Water {
    /// The authored wet_cube spans local coordinates -2 through +2.
    /// Project onto the three oriented axes, retaining fractional depth.
    pub fn depth(&self, p: V) -> Option<i32> {
        let delta = p - self.center;
        let mut top = 0;
        for (i, &axis) in self.axes.iter().enumerate() {
            let len = axis.len();
            if len == 0 {
                return None;
            }
            let u = delta.dot(axis) / i64::from(len);
            if u.abs() > 2 * i64::from(len) {
                return None;
            }
            if i == 1 {
                top = (2 * i64::from(len) - u).min(i64::from(i32::MAX)) as i32
            }
        }
        Some(top)
    }
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Arena {
    #[serde(default)]
    pub paths: BTreeMap<u32, PathPoint>,
    #[serde(default)]
    pub patrol_starts: BTreeMap<u32, u32>,
    #[serde(default)]
    pub water: Vec<Water>,
    #[serde(default)]
    pub rigs: crate::ragdoll::Rigs,
    pub attacks: Vec<Attack>,
    pub placements: Vec<Placement>,
    pub source: String,
    pub name: String,
    pub blocks: crate::spatial::Blocks,
    pub spawns: Vec<V>,
    pub goals: Vec<V>,
    pub pickups: Vec<(V, Gear)>,
    pub void_y: i32,
}
// arena.floor(pos:V)->Option<i32>, arena.spawn(team:Team)->V, arena.sight(a:V,b:V)->bool
#[derive(
    Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize, bevy_ecs::prelude::Resource,
)]
pub struct State {
    #[serde(default)]
    pub ragdolls: BTreeMap<Id, crate::ragdoll::Body>,
    #[serde(default)]
    pub progression: crate::shop::Runtime,
    pub tick: Tick,
    pub seed: u64,
    pub actors: BTreeMap<Id, Actor>,
    pub arena: Arena,
    pub mode: Mode,
    pub game: ModeState,
    pub projectiles: Vec<Projectile>,
    pub items: Vec<(V, Gear)>,
    pub routes: BTreeMap<Id, Route>,
    pub memory: BTreeMap<(Id, Id), u16>,
    pub rules: Rules,
    pub wounds: BTreeMap<Id, Vec<Wound>>,
    pub scripts: crate::mods::Runtime,
    pub traits: crate::traits::Runtime,
    pub strikes: BTreeMap<Id, Strike>,
    pub last_seen: BTreeMap<(Id, Id), Tick>,
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Death {
    pub victim: Id,
    pub killer: Option<Id>,
    pub pos: V,
}
// rng(seed:u64,tick:u64,id:u32,stream:u32)->u64. State::new(mode:Mode,seed:u64,arena:Arena)->Self sets 2v2 1 human id=1. Arena::training()->Self. State::start() after changing teams, calls modes::init

pub use crate::mods::Rules;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Projectile {
    #[serde(default)]
    pub serial: u32,
    pub pos: V,
    pub vel: V,
    pub owner: Id,
    pub gear: Gear,
    pub ttl: u16,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wound {
    pub source: Id,
    pub at: Tick,
    pub damage: i32,
    pub bleed: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Strike {
    pub ticks: u16,
    pub aerial: bool,
    pub gear: Gear,
}

// Signed fixed point, metres / 4096. Velocities use the same scale per tick.
// Operands are widened before scaling. Saturate at coordinate limits.
impl V {
    pub const ZERO: Self = Self::new(0, 0, 0);
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
    pub fn flat(self) -> Self {
        Self::new(self.x, 0, self.z)
    }
    pub fn scale(self, n: i32, d: i32) -> Self {
        let k = |x: i32| {
            (i64::from(x) * i64::from(n) / i64::from(d)).clamp(i32::MIN as i64, i32::MAX as i64)
                as i32
        };
        Self::new(k(self.x), k(self.y), k(self.z))
    }
    #[allow(clippy::len_without_is_empty)] // Euclidean vector length
    pub fn len(self) -> i32 {
        self.dot(self).isqrt().min(i32::MAX as i64) as i32
    }
    pub fn unit(self) -> Self {
        self.scale(M, self.len().max(1))
    }
    pub fn dot(self, b: Self) -> i64 {
        (self.x as i64 * b.x as i64)
            .saturating_add(self.y as i64 * b.y as i64)
            .saturating_add(self.z as i64 * b.z as i64)
    }
}
macro_rules! op {
    ($t:ident,$f:ident,$a:ident) => {
        impl std::ops::$t for V {
            type Output = Self;
            fn $f(self, b: Self) -> Self {
                Self::new(self.x.$a(b.x), self.y.$a(b.y), self.z.$a(b.z))
            }
        }
    };
}
op!(Add, add, saturating_add);
op!(Sub, sub, saturating_sub);

/// A random draw is addressed, never consumed. Separate purpose numbers keep
/// unrelated systems independent even if their tasks execute in reverse order.
pub fn rng(seed: u64, tick: u64, id: u32, stream: u32) -> u64 {
    fn avalanche(mut z: u64) -> u64 {
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    avalanche(
        avalanche(seed ^ 0xa0761d6478bd642f).wrapping_add(tick)
            ^ avalanche(((id as u64) << 32) | stream as u64),
    )
}

impl Actor {
    pub fn new(team: Team, bot: bool, pos: V, race: Race) -> Self {
        let hp = match race {
            Race::Mouse => 730,
            Race::Rabbit => 1000,
            Race::Cat => 1180,
            Race::Dog => 1450,
            Race::Wolf => 2000,
        };
        Self {
            guard: 1000,
            team,
            bot,
            pos,
            race,
            hp,
            max_hp: hp,
            bleed: 1000,
            grounded: true,
            facing: V::new(0, 0, if team == 1 { -M } else { M }),
            ..Default::default()
        }
    }
    pub fn alive(&self) -> bool {
        self.hp > 0 && self.bleed > 0
    }
    pub fn respawn(&mut self, pos: V) {
        self.submerged = 0;
        self.gait = 0;
        self.pos = pos;
        self.vel = V::ZERO;
        self.hp = self.max_hp;
        self.bleed = 1000;
        self.dead_ticks = 0;
        self.grounded = true;
        self.parkour = Parkour::default();
        self.jump_fuel = 0;
        self.jump_cut = 0;
        self.jump_held = false;
        self.motion_remainder = V::ZERO;
        self.guard = 1000;
        self.attack_clip.clear();
        self.attack_duration = 0;
        self.stunned = 0;
        self.cooldown = 0;
        self.action = Action::Idle;
        self.held_by = None;
        self.hold_ticks = 0;
    }
}
impl Block {
    pub fn under(&self, p: V) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.z >= self.min.z && p.z <= self.max.z
    }
    // Slab test with outward-rounded 32.32 parameters, independent of FPU modes.
    pub fn intersects(&self, a: V, b: V) -> bool {
        let mut lo = 0i128;
        let mut hi = 1i128 << 32;
        for (x, y, l, h) in [
            (a.x, b.x, self.min.x, self.max.x),
            (a.y, b.y, self.min.y, self.max.y),
            (a.z, b.z, self.min.z, self.max.z),
        ] {
            if x.max(y) < l || x.min(y) > h {
                return false;
            }
            if x == y {
                continue;
            }
            let t = |v: i32| ((v as i128 - x as i128) << 32) / (y as i128 - x as i128);
            let (u, v) = (t(l), t(h));
            lo = lo.max(u.min(v));
            hi = hi.min(u.max(v));
            if lo > hi {
                return false;
            }
        }
        true
    }
}
impl Arena {
    /// Standing clearance for spawn and objective placement, including the
    /// edges of the collision footprint under low ceilings and overhangs.
    pub fn headroom(&self, p: V) -> bool {
        let r = crate::physics::R;
        self.blocks.region(p, p, r).all(|b| {
            b.max.y <= p.y
                || b.min.y >= p.y.saturating_add(2 * M)
                || b.min.x >= p.x.saturating_add(r)
                || b.max.x <= p.x.saturating_sub(r)
                || b.min.z >= p.z.saturating_add(r)
                || b.max.z <= p.z.saturating_sub(r)
        })
    }
    pub fn floor(&self, p: V) -> Option<i32> {
        self.blocks
            .region(p, p, 0)
            .filter(|b| b.under(p) && b.max.y <= p.y.saturating_add(M / 3))
            .map(|b| b.max.y)
            .max()
    }
    pub fn spawn(&self, team: Team) -> V {
        self.spawns
            .get(usize::from(team.saturating_sub(1)) % self.spawns.len().max(1))
            .copied()
            .unwrap_or_default()
    }
    pub fn sight(&self, a: V, b: V) -> bool {
        !self.blocks.region(a, b, 0).any(|obj| obj.intersects(a, b))
    }
    pub fn training() -> Self {
        let mut blocks = vec![];
        let mut ledge = |x, y, z, w, h, d| {
            blocks.push(Block {
                min: V::new(x * M, y * M, z * M),
                max: V::new((x + w) * M, (y + h) * M, (z + d) * M),
            })
        };
        ledge(-22, -3, -22, 44, 3, 44);
        for k in [-1, 1] {
            ledge(9 * k - 3, 0, -6, 6, 1, 12);
            ledge(11 * k - 1, 1, -4, 2, 2, 8);
            for l in [-1, 1] {
                ledge(6 * k - 1, 0, 8 * l - 1, 2, 3, 2);
                ledge(17 * k - 2, 0, 14 * l - 2, 4, 2, 4);
                ledge(13 * k - 2, 0, 15 * l - 1, 4, 1, 2);
            }
            ledge(-3, 0, 20 * k - 1, 6, 2, 2);
        }
        Self {
            water: vec![],
            paths: Default::default(),
            patrol_starts: Default::default(),
            rigs: Default::default(),
            attacks: vec![],
            placements: vec![],
            source: String::new(),
            name: "Windpass Courtyard".into(),
            blocks: blocks.into(),
            void_y: -10 * M,
            spawns: vec![
                V::new(0, 0, 14 * M),
                V::new(0, 0, -14 * M),
                V::new(-16 * M, 0, 0),
                V::new(16 * M, 0, 0),
            ],
            goals: vec![V::ZERO, V::new(-8 * M, M, 0), V::new(8 * M, M, 0)],
            pickups: vec![
                (V::new(2 * M, 0, 11 * M), Gear::Dagger),
                (V::new(-2 * M, 0, -11 * M), Gear::Dagger),
                (V::new(8 * M, M, 0), Gear::Staff),
                (V::new(-8 * M, M, 0), Gear::Staff),
                (V::ZERO, Gear::Sword),
            ],
        }
    }
}
impl State {
    pub fn new(mode: Mode, seed: u64, arena: Arena) -> Self {
        let mut s = Self {
            mode,
            seed,
            arena,
            ..Default::default()
        };
        for id in 1..=4 {
            if mode == Mode::Survival && id > 2
                || mode == Mode::Sandbox && id > 1
                || mode == Mode::Campaign && id == 2
            {
                continue;
            }
            let team = if id <= 2 { 1 } else { 2 };
            let mut p = s.arena.spawn(team);
            if id % 2 == 0 {
                let mut q = p + V::new(2 * M, 0, 0);
                if let Some(y) = s.arena.floor(q).filter(|y| p.y.abs_diff(*y) < M as u32) {
                    q.y = y;
                    p = q;
                }
            }
            let mut a = Actor::new(team, id != 1, p, Race::Rabbit);
            let look = (s.arena.spawn(3 - team) - p).flat().unit();
            if look != V::ZERO {
                a.facing = look
            }
            s.actors.insert(id, a);
        }
        s.start();
        s
    }
    pub fn start(&mut self) {
        self.items = self.arena.pickups.clone();
        crate::modes::init(self);
    }
    pub fn hash(&self) -> [u8; 32] {
        *blake3::hash(
            &rmp_serde::to_vec(&(crate::SIMULATION_VERSION, self)).expect("state encodes"),
        )
        .as_bytes()
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Route {
    pub via: Option<V>,
    pub goal: V,
    pub expires: Tick,
    pub jump: bool,
}
