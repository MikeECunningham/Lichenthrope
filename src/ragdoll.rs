//! Articulated bodies in the same integer world as moving characters.
//! The importer measures the installed PHXBN rigs and ANM poses once.
//! No file access, render pose or worker scheduling affects an ongoing match.
use crate::model::*;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::{fs::File, io::Read, path::PathBuf};

const N: usize = 32;
pub const KNOCKDOWN: u16 = 150;
pub const STAND: u16 = 64;
pub const PELVIS: usize = 0;
pub const SPINE: usize = 1;
pub const NECK: usize = 2;
pub const JAW: usize = 3;
pub const CROWN: usize = 4;
pub const SIDES: [usize; 2] = [5, 14];
pub const SHOULDER: usize = 0;
pub const ELBOW: usize = 1;
pub const WRIST: usize = 2;
pub const HAND: usize = 3;
pub const HIP: usize = 4;
pub const KNEE: usize = 5;
pub const HOCK: usize = 6;
pub const FOOT: usize = 7;
pub const TOE: usize = 8;
pub const EARS: usize = 23;
pub const TAIL: usize = 25;
const PARENT: [usize; N] = [
    0, 0, 1, 2, 3, 2, 5, 6, 7, 0, 9, 10, 11, 12, 2, 14, 15, 16, 0, 18, 19, 20, 21, 4, 4, 0, 25, 26,
    27, 28, 29, 30,
];
// First and last PHXBN bones on each link, inclusive. Split/twist bones
// are reconstructed by the client. Omit the optional tail on shorter rigs.
const LINKS: [(usize, usize); N] = [
    (0, 0),
    (1, 1),
    (2, 2),
    (29, 30),
    (31, 31),
    (3, 5),
    (6, 7),
    (8, 9),
    (10, 13),
    (38, 38),
    (39, 40),
    (41, 42),
    (43, 43),
    (44, 44),
    (16, 18),
    (19, 20),
    (21, 22),
    (23, 26),
    (45, 45),
    (46, 47),
    (48, 49),
    (50, 50),
    (51, 51),
    (32, 34),
    (35, 37),
    (52, 52),
    (53, 53),
    (54, 54),
    (55, 55),
    (56, 56),
    (57, 57),
    (58, 58),
];
const RIGS: [&str; 5] = ["rat", "turner", "cat", "dog_soldier", "wolf2"];
fn species(race: Race) -> usize {
    match race {
        Race::Mouse => 0,
        Race::Rabbit => 1,
        Race::Cat => 2,
        Race::Dog => 3,
        Race::Wolf => 4,
    }
}
fn scale(race: usize) -> i32 {
    [85, 100, 110, 100, 130][race]
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rigs {
    shapes: [Option<Shape>; 5],
    poses: [Option<[V; EARS]>; 8],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reactions: Option<std::collections::BTreeMap<String, Reaction>>,
}
// One sample per installed attack. Existing recordings omitted this trailing
// field and retain the former whole-body release (including its hash bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Site {
    Low,
    Mid,
    High,
    Point(V),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Reaction {
    site: Site,
    direction: V,
    line: V,
}
impl Default for Reaction {
    fn default() -> Self {
        Self {
            site: Site::Mid,
            direction: V::new(0, 0, M),
            line: V::ZERO,
        }
    }
}
impl Default for Rigs {
    fn default() -> Self {
        Self {
            shapes: Default::default(),
            poses: Default::default(),
            reactions: Some(Default::default()),
        }
    }
}
impl Reaction {
    pub(crate) fn projectile(point: V) -> Self {
        Self {
            site: Site::Point(point),
            ..Self::default()
        }
    }

    fn read(bytes: &[u8]) -> Option<Self> {
        use crate::import::{attr, fixed};
        use quick_xml::{Reader, events::Event};
        let mut result = Reaction::default();
        let mut xml = Reader::from_reader(bytes);
        loop {
            match xml.read_event().ok()? {
                Event::Start(tag) | Event::Empty(tag) => match tag.name().as_ref() {
                    b"flags" => {
                        result.site = match attr(&tag, "height")?.as_str() {
                            "high" => Site::High,
                            "medium" => Site::Mid,
                            "low" => Site::Low,
                            _ => return None,
                        }
                    }
                    b"impact_dir" => {
                        let read = |k| fixed(&attr(&tag, k)?);
                        let v = V::new(read("x")?, read("y")?, read("z")?);
                        if !(1..=M * 4).contains(&v.len()) {
                            return None;
                        }
                        result.direction = v;
                    }
                    _ => {}
                },
                Event::Eof => return Some(result),
                _ => {}
            }
        }
    }

    // The stock attack event identifies a keyed contact time. In an armed
    // ANM the first socket's Z is the animated shaft in character space.
    fn shaft(bytes: &[u8], impact: u16) -> Option<V> {
        let mut best = None;
        let time = i64::from(impact) * 1000;
        crate::animation::frames_with_sockets(bytes, |ms, _, _, socket| {
            if let Some(item) = socket {
                let d = (ms * i64::from(HZ)).abs_diff(time);
                let z = read_v(&item.matrix[32..])?;
                if (M / 2..=2 * M).contains(&z.len()) && best.is_none_or(|(old, _)| d < old) {
                    best = Some((d, z.unit()));
                }
            }
            Some(())
        })?;
        best.map(|(_, line)| line)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Shape {
    length: [u16; N],
    // Cross-braces prevent a free shoulder or hip from folding into the spine.
    shoulders: u16,
    hips: u16,
    ribs: u16,
    abdomen: u16,
}

// Decode the input IEEE bits directly. Bound translations to +/- 16 metres,
// round to 1/4096 with ties away from zero, and reject NaNs and infinities.
fn fixed(bits: u32) -> Option<i32> {
    let exponent = (bits >> 23) & 255;
    if exponent > 131 {
        return None;
    }
    let mantissa = (bits & 0x7fffff) | 0x800000;
    let shift = 138 - exponent;
    let abs = mantissa
        .checked_shr(shift - 1)
        .unwrap_or_default()
        .div_ceil(2);
    if abs > 16 * M as u32 {
        return None;
    }
    Some(if bits >> 31 == 0 {
        abs as i32
    } else {
        -(abs as i32)
    })
}
fn read_v(bytes: &[u8]) -> Option<V> {
    let get = |i| fixed(u32::from_le_bytes(bytes.get(i..i + 4)?.try_into().ok()?));
    Some(V::new(get(0)?, get(4)?, get(8)?))
}
impl Shape {
    fn read(bytes: &[u8], race: usize) -> Option<Self> {
        let mut data = bytes;
        let mut word = || {
            let (part, next) = data.split_at_checked(4)?;
            data = next;
            Some(u32::from_le_bytes(part.try_into().ok()?) as usize)
        };
        if !(10..=11).contains(&word()?) || word()? != 1 {
            return None;
        }
        let n = word()?;
        if !(52..=512).contains(&n) {
            return None;
        }
        let mut points = Vec::with_capacity(n);
        for _ in 0..n {
            let mut coord = || fixed(word()? as u32);
            points.push(V::new(coord()?, coord()?, coord()?));
        }
        for _ in 0..n {
            word()?;
        }
        let bones = word()?;
        if !(52..=512).contains(&bones) {
            return None;
        }
        let mut end = Vec::with_capacity(bones);
        for _ in 0..bones {
            points.get(word()?)?;
            end.push(*points.get(word()?)?);
        }
        let distance = |a: usize, b: usize| {
            let len = (end[LINKS[a].1] - end[LINKS[b].1]).len() * scale(race) / 100;
            (len > M / 50 && len < M).then_some(len as u16)
        };
        let mut length = [0; N];
        for i in 1..N {
            if LINKS[i].1 >= bones {
                break;
            }
            length[i] = distance(i, PARENT[i])?;
        }
        Some(Self {
            length,
            shoulders: distance(5, 14)?,
            hips: distance(9, 18)?,
            ribs: distance(5, 1)?,
            abdomen: distance(9, 1)?,
        })
    }
    // Headless fixtures and mod levels can lack one or more skeletons.
    fn standard(race: usize) -> Self {
        let dim = |mm: i32| (mm * M * scale(race) / 100_000) as u16;
        let mut length = [0; N];
        length[1..5].copy_from_slice(&[170, 220, 105, 115].map(dim));
        for side in SIDES {
            length[side..side + 9]
                .copy_from_slice(&[170, 245, 185, 170, 155, 250, 300, 215, 145].map(dim));
        }
        length[EARS..TAIL].fill(dim(210));
        Self {
            length,
            shoulders: dim(320),
            hips: dim(180),
            ribs: dim(225),
            abdomen: dim(310),
        }
    }
}

fn motion(bytes: &[u8], samples: &mut [Option<[V; EARS]>], fractions: &[i64]) -> Option<()> {
    let mut frames = vec![];
    let timing = crate::animation::frames(bytes, |time, matrices| {
        if matrices.len() != 52 * 64 {
            return None;
        }
        frames.push((time, frames.len()));
        Some(())
    })?;
    let selected = fractions
        .iter()
        .map(|&fraction| {
            let wanted = i64::from(timing.duration_ms) * fraction / 100;
            frames
                .iter()
                .min_by_key(|(t, _)| t.abs_diff(wanted))
                .map(|&(_, i)| i)
        })
        .collect::<Option<Vec<_>>>()?;
    let mut index = 0;
    crate::animation::frames(bytes, |_, matrices| {
        for (slot, &i) in selected.iter().enumerate() {
            if i != index {
                continue;
            }
            let mut pose = [V::ZERO; EARS];
            for k in 1..EARS {
                let (a, b) = LINKS[k];
                // ANM matrices point local Z along the current bone. For
                // multi-segment shoulders, sample the central clavicle.
                let bone = (a + b) / 2;
                let dir = read_v(&matrices[bone * 64 + 32..])?;
                if !(M / 2..=M * 2).contains(&dir.len()) {
                    return None;
                }
                pose[k] = dir.unit();
            }
            samples[slot] = Some(pose);
        }
        index += 1;
        Some(())
    })?;
    Some(())
}
impl Rigs {
    pub(crate) fn reaction(&self, attack: &Attack) -> Reaction {
        self.reactions
            .as_ref()
            .and_then(|map| map.get(&attack.name))
            .copied()
            .unwrap_or_default()
    }

    pub(crate) fn import(attacks: &[Attack], find: impl Fn(&str, &str) -> Option<PathBuf>) -> Self {
        let mut out = Self::default();
        let read = |path: String, ext: &str, limit: u64| {
            let file = File::open(find(&path, ext)?).ok()?;
            let mut bytes = Vec::new();
            file.take(limit).read_to_end(&mut bytes).ok()?;
            Some(bytes)
        };
        for attack in attacks {
            let Some(mut reaction) = read(
                format!("Data/Attacks/{}.xml", attack.name),
                ".xml",
                128 * 1024,
            )
            .and_then(|data| Reaction::read(&data)) else {
                continue;
            };
            if attack.gear != Gear::Empty {
                reaction.line = read(
                    format!("Data/Animations/r_{}.anm", attack.clip),
                    ".anm",
                    4 << 20,
                )
                .and_then(|data| Reaction::shaft(&data, attack.impact))
                .unwrap_or(V::ZERO);
            }
            out.reactions
                .as_mut()
                .unwrap()
                .insert(attack.name.clone(), reaction);
        }
        for (index, name) in RIGS.iter().enumerate() {
            if let Some(bytes) = read(format!("Data/Skeletons/r_{name}.phxbn"), ".phxbn", 16384) {
                out.shapes[index] = Shape::read(&bytes, index);
            }
        }
        for (index, name, fractions) in [
            (0, "actionidle_extended", &[0][..]),
            (1, "combatcrouch", &[0]),
            (2, "jump", &[20, 75]),
            (4, "run5", &[0, 25, 50, 75]),
        ] {
            if let Some(bytes) = read(format!("Data/Animations/r_{name}.anm"), ".anm", 4 << 20) {
                motion(&bytes, &mut out.poses[index..], fractions);
            }
        }
        out
    }
    pub fn imported(&self, race: Race) -> bool {
        self.shapes[species(race)].is_some()
    }
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Body {
    pub joints: [V; N],
    velocity: [V; N],
    race: Race,
    pub age: u32,
    /// Set once when a grounded survivor starts standing. True means
    /// their chest is facing down. Keep this choice through recovery.
    pub prone: Option<bool>,
    last_stun: u16,
    still: u8,
    gravity_remainder: i64,
}

// Relative inverse masses for the solver, and contact radii in millimetres.
// Keep the chest and pelvis heavier than the distal limbs. Only contacts
// between nonadjacent links are candidates for self-separation.
const MOBILITY: [i32; N] = [
    3, 3, 4, 6, 4, 5, 10, 12, 16, 4, 6, 7, 10, 11, 5, 10, 12, 16, 4, 6, 7, 10, 11, 38, 38, 20, 23,
    26, 30, 33, 38, 40,
];
const RADII: [i32; N] = [
    135, 140, 110, 100, 115, 85, 60, 45, 50, 95, 70, 60, 53, 46, 85, 60, 45, 50, 95, 70, 60, 53,
    46, 32, 32, 52, 47, 42, 38, 34, 30, 25,
];
// The wolf has a long muzzle and much broader chest relative to its
// skeleton. Values here are local rig millimetres, before species scale.
const WOLF_RADII: [i32; N] = [
    190, 215, 239, 225, 227, 221, 85, 72, 76, 169, 122, 80, 80, 107, 221, 85, 72, 76, 169, 122, 80,
    80, 107, 46, 46, 68, 76, 92, 82, 62, 41, 31,
];
fn radius(i: usize, race: Race) -> i32 {
    let mm = match race {
        Race::Wolf => WOLF_RADII[i],
        Race::Dog if i <= CROWN || matches!(i, 5 | 9 | 14 | 18) => RADII[i] + 28,
        Race::Mouse if matches!(i, 13 | 22) => 74,
        _ => RADII[i],
    };
    mm * M * scale(species(race)) / 100_000
}
fn cross(a: V, b: V) -> V {
    let sub = |x: i32, y: i32, z: i32, w: i32| {
        ((i64::from(x) * i64::from(y) - i64::from(z) * i64::from(w)) / i64::from(M)) as i32
    };
    V::new(
        sub(a.y, b.z, a.z, b.y),
        sub(a.z, b.x, a.x, b.z),
        sub(a.x, b.y, a.y, b.x),
    )
}
fn clipped(v: V, max: i32) -> V {
    let len = v.len();
    if len > max { v.scale(max, len) } else { v }
}
fn shape(rigs: &Rigs, race: Race) -> Shape {
    let id = species(race);
    rigs.shapes[id]
        .clone()
        .unwrap_or_else(|| Shape::standard(id))
}
fn rest() -> [V; N] {
    let mut r = [V::ZERO; N];
    r[SPINE] = V::new(0, M, 0);
    r[NECK] = V::new(0, M, 500);
    r[JAW] = V::new(0, M, 2300);
    r[CROWN] = V::new(0, M, 0);
    for (i, s) in SIDES.into_iter().enumerate() {
        let d = if i == 0 { 1 } else { -1 };
        r[s + SHOULDER] = V::new(d * 160, -58, 0);
        r[s + ELBOW] = V::new(d * 75, -205, -35);
        r[s + WRIST] = V::new(d * 15, -128, 120);
        r[s + HAND] = V::new(-d * 10, -115, 70);
        r[s + HIP] = V::new(d * 90, -129, -12);
        r[s + KNEE] = V::new(d * 29, -208, 105);
        r[s + HOCK] = V::new(d * 5, -250, -150);
        r[s + FOOT] = V::new(d * 5, -175, 124);
        r[s + TOE] = V::new(d * 9, -1, 140);
        r[EARS + i] = V::new(d * 65, 210, -15);
    }
    r[TAIL..].fill(V::new(0, -95, -135));
    r.map(V::unit)
}
/// Fraction of a complete gait cycle, in units of M. Match the
/// 800 ms walk/run groups, adjusted for each rig's locomotion scale.
pub fn stride(a: &Actor, walking: bool) -> u32 {
    let speed = match (walking, a.action == Action::Crouch, a.race) {
        (true, true, _) => 24,
        (true, false, Race::Wolf) => 20,
        (true, _, _) => 22,
        (false, false, Race::Wolf) => 45,
        _ => 40,
    };
    let distance = (M * speed * 8 * scale(species(a.race)) / 10000) as u32;
    a.gait % distance * M as u32 / distance
}
const ASLEEP: u8 = 24;
impl Body {
    pub fn sleeping(&self) -> bool {
        self.still >= ASLEEP
    }
    fn release(a: &Actor, id: Id, s: &State, rig: &Shape, carried: Option<V>) -> Self {
        let motion = carried.unwrap_or(a.vel);
        let mut dir = rest();
        let pose = if !a.grounded {
            if motion.y > 0 { 2 } else { 3 }
        } else if matches!(a.action, Action::Crouch | Action::Dodge) {
            1
        } else if motion.flat().len() > M / 24 {
            4 + ((stride(a, false) + M as u32 / 8) / (M as u32 / 4) % 4) as usize
        } else {
            0
        };
        if let Some(sample) = s.arena.rigs.poses[pose] {
            dir[..EARS].copy_from_slice(&sample)
        }
        let mut forward = a.facing.flat().unit();
        if forward == V::ZERO {
            forward = V::new(0, 0, M)
        }
        let right = V::new(forward.z, 0, -forward.x);
        let rotate = |d: V| right.scale(d.x, M) + forward.scale(d.z, M) + V::new(0, d.y, 0);
        let mut out = Self {
            race: a.race,
            last_stun: a.stunned,
            ..Self::default()
        };
        let p = &mut out.joints;
        let mut bottom = 0;
        for i in 1..N {
            p[i] = p[PARENT[i]] + rotate(dir[i]).scale(i32::from(rig.length[i]), M);
            if i < TAIL {
                bottom = bottom.min(p[i].y - radius(i, a.race));
            }
        }
        if let Some(velocity) = carried {
            // Keep pre-contact momentum in the entire body. The localized
            // joint forces below generate the torque, so no random tilt.
            for x in p {
                *x = *x + a.pos - V::new(0, bottom, 0);
            }
            out.velocity.fill(clipped(velocity, M / 2));
            return out;
        }
        let roll = rng(s.seed, s.tick, id, 0x70687973);
        let side = (roll % 61) as i32 - 30;
        let tumble = if a.vel.flat().len() > M / 100 {
            a.vel.flat().unit()
        } else {
            forward.scale(if roll & 64 == 0 { 1 } else { -1 }, 1)
        };
        let tilt = tumble.scale(41, M) + right.scale(side, M);
        let v = clipped(a.vel, M / 2);
        for (i, x) in p.iter_mut().enumerate() {
            // Apply launch momentum at the torso. The feet lag the head,
            // which gives a forward/backward fall even for stationary deaths.
            let weight = (x.y - bottom).clamp(0, 2 * M);
            out.velocity[i] = v.scale(M + weight, 2 * M) + tilt.scale(weight - M / 2, M);
            *x = *x + a.pos - V::new(0, bottom, 0);
        }
        out
    }
    fn solve(&mut self, rig: &Shape, arena: &Arena, gravity: i32) {
        if self.sleeping() {
            return;
        }
        let count = rig.length[1..].iter().take_while(|&&l| l != 0).count() + 1;
        let p = &mut self.joints;
        let prior = *p;
        if p[PELVIS].y < arena.void_y.saturating_sub(3 * M) {
            self.still = ASLEEP;
            self.velocity = [V::ZERO; N];
            return;
        }
        self.age = self.age.saturating_add(1);
        const DEN: i64 = 1000 * (HZ as i64) * (HZ as i64);
        let force = 98 * i64::from(gravity.clamp(0, 400)) * i64::from(M)
            + self.gravity_remainder.clamp(0, DEN - 1);
        self.gravity_remainder = force % DEN;
        let down = V::new(0, (force / DEN) as i32, 0);
        let mut lo = p[0];
        let mut hi = p[0];
        let mut max_step = 1;
        for (i, x) in p.iter().enumerate().take(count) {
            lo = V::new(lo.x.min(x.x), lo.y.min(x.y), lo.z.min(x.z));
            hi = V::new(hi.x.max(x.x), hi.y.max(x.y), hi.z.max(x.z));
            self.velocity[i] = clipped(self.velocity[i] - down, M / 2);
            max_step = max_step.max(self.velocity[i].len());
        }
        let margin = V::new(M, M, M);
        lo = lo - margin;
        hi = hi + margin;
        let mut contacts = arena
            .blocks
            .region(lo, hi, 0)
            .filter(|b| {
                b.max.x >= lo.x
                    && b.max.y >= lo.y
                    && b.max.z >= lo.z
                    && b.min.x <= hi.x
                    && b.min.y <= hi.y
                    && b.min.z <= hi.z
                    && b.min.x <= b.max.x
                    && b.min.y <= b.max.y
                    && b.min.z <= b.max.z
            })
            .collect::<Vec<_>>();
        contacts.sort_unstable_by_key(|b| (b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z));
        let mut normals = [V::ZERO; N];
        // Small steps keep high-speed impacts on the near side of thin
        // platforms, including the smallest ears and tail tips.
        let steps = 1 + max_step / (M / 28);
        for k in 0..steps {
            for (i, x) in p.iter_mut().enumerate().take(count) {
                *x = *x + (self.velocity[i].scale(k + 1, steps) - self.velocity[i].scale(k, steps));
            }
            let iterations = if k + 1 == steps { 7 } else { 2 };
            for iter in 0..iterations {
                // Alternate sweep direction to avoid propagating every
                // correction toward the same end of a chain.
                // Integer projections round toward one side of a link.
                // Cancel their aggregate momentum before applying contact
                // forces. Otherwise a folded body can crawl along a floor.
                let origin = p[PELVIS];
                let before = centroid(p, count, origin);
                constrain(p, rig, count, iter % 2 == 0);
                let drift = centroid(p, count, origin) - before;
                for i in 0..count {
                    p[i] = p[i] - drift;
                    for block in &contacts {
                        if let Some(fix) = contact(p[i], radius(i, self.race), block) {
                            p[i] = p[i] + fix;
                            normals[i] = fix.unit();
                        }
                    }
                }
            }
        }
        let mut quiet = true;
        let mut touches = false;
        for i in 0..count {
            let mut v = p[i] - prior[i];
            if normals[i] != V::ZERO {
                touches = true;
                let n = normals[i];
                let normal = n.scale((v.dot(n) / i64::from(M)) as i32, M);
                // Ground friction and a low coefficient of restitution.
                let rebound = (-self.velocity[i].dot(n) / i64::from(M)).clamp(0, 1200) as i32;
                v = (v - normal).scale(4, 5) + n.scale(rebound.saturating_sub(40).max(0), 10 * M);
            }
            // Subtract drag as a separate quantity so tiny velocities do
            // not lose a whole unit to truncation on every airborne tick.
            self.velocity[i] = clipped(v - v.scale(1, 250), M / 2);
            quiet &= self.velocity[i].len() <= 5;
        }
        let anchor = p[PELVIS];
        p[count..].fill(anchor);
        self.velocity[count..].fill(V::ZERO);
        self.still = if quiet && touches {
            self.still.saturating_add(1)
        } else {
            0
        };
        if self.sleeping() {
            self.velocity = [V::ZERO; N]
        }
    }
}

// A point outside the box projects onto the rounded edge of the contact
// sphere. A point inside resolves through the nearest face, preferring the
// top face on exact ties. The contact set has a canonical coordinate order.
fn contact(p: V, r: i32, b: &Block) -> Option<V> {
    let q = V::new(
        p.x.clamp(b.min.x, b.max.x),
        p.y.clamp(b.min.y, b.max.y),
        p.z.clamp(b.min.z, b.max.z),
    );
    let d = p - q;
    if d.dot(d) >= i64::from(r * r) {
        return None;
    }
    let len = d.len();
    if len > 0 {
        return Some(d.scale(r - len, len));
    }
    let l = b.min - p;
    let h = b.max - p;
    [
        V::new(0, h.y.saturating_add(r), 0),
        V::new(0, l.y.saturating_sub(r), 0),
        V::new(h.x.saturating_add(r), 0, 0),
        V::new(l.x.saturating_sub(r), 0, 0),
        V::new(0, 0, h.z.saturating_add(r)),
        V::new(0, 0, l.z.saturating_sub(r)),
    ]
    .into_iter()
    .min_by_key(|v| v.dot(*v))
}

fn centroid(p: &[V; N], count: usize, origin: V) -> V {
    let mut sum = V::ZERO;
    let mut total = 0;
    for i in 0..count {
        let mass = 120 / MOBILITY[i];
        sum = sum + (p[i] - origin).scale(mass, 1);
        total += mass;
    }
    sum.scale(1, total)
}

fn separate(p: &mut [V; N], a: usize, b: usize, min: i32, max: i32) {
    let delta = p[b] - p[a];
    let len = delta.len();
    let target = len.clamp(min, max);
    if len == target {
        return;
    }
    let shift = if len == 0 {
        V::new(0, -target, 0)
    } else {
        delta.scale(len - target, len)
    };
    let first = shift.scale(MOBILITY[a], MOBILITY[a] + MOBILITY[b]);
    p[a] = p[a] + first;
    p[b] = p[b] - (shift - first);
}
fn constrain(p: &mut [V; N], rig: &Shape, count: usize, forward: bool) {
    let length = |i: usize| i32::from(rig.length[i]);
    // A limit on the chord between a joint's neighbours bounds flexion,
    // independent of the current orientation in world space.
    let mut bend = |i: usize, percent: i32| {
        let j = PARENT[i];
        separate(
            p,
            PARENT[j],
            i,
            (length(i) + length(j)) * percent / 100,
            i32::MAX,
        );
    };
    bend(NECK, 88);
    bend(JAW, 94);
    bend(CROWN, 90);
    for s in SIDES {
        bend(s + WRIST, 32);
        bend(s + HAND, 72);
        bend(s + HOCK, 34);
        bend(s + FOOT, 43);
        bend(s + TOE, 50);
    }
    for i in EARS..TAIL {
        bend(i, 65)
    }
    for i in TAIL + 1..count {
        bend(i, 80)
    }
    for (a, b, d) in [
        (5, 14, rig.shoulders),
        (9, 18, rig.hips),
        (5, 1, rig.ribs),
        (14, 1, rig.ribs),
        (9, 1, rig.abdomen),
        (18, 1, rig.abdomen),
    ] {
        let d = i32::from(d);
        separate(p, a, b, d, d);
    }
    let spine_height = length(SPINE) + length(NECK);
    separate(
        p,
        SPINE,
        CROWN,
        (length(NECK) + length(JAW) + length(CROWN)) * 87 / 100,
        i32::MAX,
    );
    separate(
        p,
        EARS,
        EARS + 1,
        length(EARS) * 2 / 5,
        length(EARS) * 6 / 5,
    );
    // A hip cannot rotate through the chest. Constrain the difference
    // between the two lateral axes while preserving the torso's centre.
    let axis_diff =
        (p[5] - p[14]) - (p[9] - p[18]).scale(i32::from(rig.shoulders), i32::from(rig.hips).max(1));
    let twist = (axis_diff - clipped(axis_diff, i32::from(rig.shoulders) / 2)).scale(1, 8);
    p[5] = p[5] - twist;
    p[14] = p[14] + twist;
    p[9] = p[9] + twist;
    p[18] = p[18] - twist;
    let across = (p[9] - p[18]).unit();
    let up = (p[NECK] - p[PELVIS]).unit();
    let front = cross(across, up).unit();
    for s in SIDES {
        separate(p, SPINE, s + KNEE, spine_height * 3 / 5, i32::MAX);
        separate(p, PELVIS, s + HOCK, spine_height * 3 / 5, i32::MAX);
        separate(p, SPINE, s + ELBOW, 740, i32::MAX);
        separate(p, SPINE, s + WRIST, 630, i32::MAX);
        separate(p, CROWN, s + HAND, 560, i32::MAX);
        // Resist inverted knee hinges while allowing rotation and splay
        // of the whole leg. The hock bends in the opposite direction.
        for (k, sign) in [(s + KNEE, 1), (s + HOCK, -1)] {
            let mid = p[k - 1] + (p[k + 1] - p[k - 1]).scale(1, 2);
            let off = ((p[k] - mid).dot(front) / i64::from(M)) as i32;
            if off * sign < -24 {
                let d = front.scale(off + sign * 24, 5 * M);
                p[k] = p[k] - d;
                p[k - 1] = p[k - 1] + d.scale(MOBILITY[k - 1], 2 * MOBILITY[k]);
                p[k + 1] = p[k + 1] + d.scale(MOBILITY[k + 1], 2 * MOBILITY[k]);
            }
        }
    }
    for k in 1..count {
        let i = if forward { k } else { count - k };
        separate(p, PARENT[i], i, length(i), length(i));
    }
}

/// Combat already summed all valid impulses onto the character root. When
/// that tick releases a body, start with its pre-impact motion, then apply
/// each contact against the same unmodified joint positions.
pub(crate) fn impacts(s: &mut State, hits: &[crate::combat::Hit]) {
    if s.arena.rigs.reactions.is_none() {
        return;
    };
    for group in hits.chunk_by(|a, b| a.to == b.to) {
        let id = group[0].to;
        let Some(a) = s.actors.get(&id) else { continue };
        let down = s.ragdolls.get(&id).filter(|b| b.race == a.race);
        if a.alive() && (a.held_by.is_some() || a.stunned < KNOCKDOWN && down.is_none()) {
            continue;
        }
        let contacts = group
            .iter()
            .filter(|h| h.by.is_some() && h.value > 0 && h.push != V::ZERO);
        let mut contacts = contacts.peekable();
        if contacts.peek().is_none() {
            continue;
        }
        let rig = shape(&s.arena.rigs, a.race);
        let mut body = if let Some(b) = down {
            b.clone()
        } else {
            let motion = contacts.clone().fold(a.vel, |v, h| v - h.push);
            Body::release(a, id, s, &rig, Some(motion))
        };
        let mut sums = [V::ZERO; N];
        let mut correction = V::ZERO;
        for hit in contacts {
            let applied = body.accumulate(&rig, hit.reaction, hit.push, &mut sums);
            correction = correction + (applied - hit.push);
        }
        body.still = 0;
        body.prone = None;
        body.last_stun = a.stunned;
        for (v, impulse) in body.velocity.iter_mut().zip(sums) {
            *v = clipped(*v + impulse, M / 2)
        }
        // The character footprint follows the same lateral impulse as
        // the articulated body. No post-hit joint is read by another hit.
        s.actors.get_mut(&id).unwrap().vel = a.vel + correction;
        s.ragdolls.insert(id, body);
    }
}
impl Body {
    fn accumulate(&self, rig: &Shape, reaction: Reaction, push: V, sums: &mut [V; N]) -> V {
        let p = &self.joints;
        let mid = |a: usize, b: usize| p[a] + (p[b] - p[a]).scale(1, 2);
        let hit = match reaction.site {
            Site::High => mid(JAW, CROWN),
            Site::Mid => mid(SPINE, NECK),
            Site::Low => mid(SIDES[0] + KNEE, SIDES[1] + KNEE),
            Site::Point(position) => position,
        };
        let forward = push.flat().unit();
        let right = V::new(-forward.z, 0, forward.x);
        let orient = |d: V| right.scale(d.x, M) + forward.scale(d.z, M) + V::new(0, d.y, 0);
        let impulse = if reaction.direction == V::new(0, 0, M) {
            push
        } else {
            orient(reaction.direction).scale(push.len(), M)
        };
        let line = orient(V::new(
            reaction.line.x.saturating_neg(),
            reaction.line.y,
            reaction.line.z,
        ))
        .unit();
        let count = rig.length[1..].iter().take_while(|&&l| l != 0).count() + 1;
        let mut weighted = 0i64;
        let mut mass = 0i64;
        let mut kernel = [0i64; N];
        for i in 0..count {
            let mut d = p[i] - hit;
            if line != V::ZERO {
                d = d - line.scale((d.dot(line) / i64::from(M)) as i32, M);
            }
            // RiggedObject::ApplyForce[Line]ToRagdoll distributes impulse
            // proportional to mass / (squared distance in metres + 0.01).
            // Dividing by the same joint mass gives the velocity change.
            let m = i64::from(120 / MOBILITY[i]);
            let soft = i64::from(M * M) / 100;
            kernel[i] = (1i64 << 40) / d.dot(d).saturating_add(soft);
            weighted += kernel[i] * m;
            mass += m;
        }
        for i in 0..count {
            let add = |x: i32| {
                (i64::from(x) * kernel[i] * mass / weighted.max(1))
                    .clamp(-i64::from(M), i64::from(M)) as i32
            };
            sums[i] = sums[i] + V::new(add(impulse.x), add(impulse.y), add(impulse.z));
        }
        impulse
    }
}

/// Read all manifolds from the same pose before applying any impulse.
/// Broad-phase bounds use only active joints. A sleeping pair costs no
/// projection work, while a falling actor can wake a settled one.
fn exchange(s: &mut State) {
    if s.ragdolls.len() < 2 || s.ragdolls.values().all(Body::sleeping) {
        return;
    }
    let bounds = |b: &Body| {
        let mut lo = b.joints[0];
        let mut hi = lo;
        let rig = shape(&s.arena.rigs, b.race);
        let count = rig.length[1..].iter().take_while(|&&l| l != 0).count() + 1;
        for i in 0..count {
            let p = b.joints[i];
            let r = radius(i, b.race);
            let l = p - V::new(r, r, r);
            let h = p + V::new(r, r, r);
            lo = V::new(lo.x.min(l.x), lo.y.min(l.y), lo.z.min(l.z));
            hi = V::new(hi.x.max(h.x), hi.y.max(h.y), hi.z.max(h.z));
        }
        (lo, hi, count)
    };
    let mut entries = s
        .ragdolls
        .iter()
        .filter(|(_, b)| b.prone.is_none())
        .map(|(&id, b)| (id, b, bounds(b)))
        .collect::<Vec<_>>();
    entries.sort_unstable_by_key(|(id, _, (lo, _, _))| (lo.x, *id));
    let mut sums = std::collections::BTreeMap::<Id, [V; N]>::new();
    for (idx, &(a, left, (min, max, na))) in entries.iter().enumerate() {
        for &(b, right, (lo, hi, nb)) in &entries[idx + 1..] {
            if lo.x > max.x {
                break;
            }
            if left.sleeping() && right.sleeping()
                || hi.y < min.y
                || lo.y > max.y
                || hi.z < min.z
                || lo.z > max.z
            {
                continue;
            }
            for (i, &weight_a) in MOBILITY.iter().take(na).enumerate() {
                for (j, &weight_b) in MOBILITY.iter().take(nb).enumerate() {
                    let delta = left.joints[i] - right.joints[j];
                    let r = radius(i, left.race) + radius(j, right.race);
                    if delta.dot(delta) >= i64::from(r * r) {
                        continue;
                    }
                    let distance = delta.len();
                    let normal = if distance != 0 {
                        delta.unit()
                    } else {
                        // Exactly coincident contacts have no unique normal.
                        let sign = if rng(s.seed, s.tick, a, b) & 1 == 0 {
                            M
                        } else {
                            -M
                        };
                        V::new(sign, 0, 0)
                    };
                    let relative = left.velocity[i] - right.velocity[j];
                    let closing = (-relative.dot(normal) / i64::from(M)).clamp(0, 500) as i32;
                    let strength = ((r - distance) / 12 + closing / 2).min(M / 40);
                    let impulse = normal.scale(strength, M);
                    let split = impulse.scale(weight_a, weight_a + weight_b);
                    let v = &mut sums.entry(a).or_default()[i];
                    *v = *v + split;
                    let w = &mut sums.entry(b).or_default()[j];
                    *w = *w - (impulse - split);
                }
            }
        }
    }
    for (id, sums) in sums {
        let b = s.ragdolls.get_mut(&id).unwrap();
        if sums.iter().any(|impulse| impulse.len() > 6) {
            b.still = 0;
        }
        if !b.sleeping() {
            for (velocity, impulse) in b.velocity.iter_mut().zip(sums) {
                *velocity = *velocity + clipped(impulse, M / 40);
            }
        }
    }
}

/// Corpses never read another corpse's in-progress solution. Each job owns
/// its body, with all integration history stored in the checkpointed state.
pub fn advance(s: &mut State, reset: bool, parallel: bool) {
    if reset {
        s.ragdolls.clear()
    }
    s.ragdolls.retain(|id, b| {
        s.actors.get(id).is_some_and(|a| {
            (!a.alive() || a.stunned > 0 && a.held_by.is_none()) && b.race == a.race
        })
    });
    let rigs = &s.arena.rigs;
    for (&id, a) in &s.actors {
        let knock = a.stunned >= KNOCKDOWN && a.alive() && a.held_by.is_none();
        if let Some(body) = s.ragdolls.get_mut(&id) {
            if (knock || !a.alive()) && body.prone.take().is_some() {
                body.still = 0;
                body.velocity.fill(clipped(a.vel, M / 2));
            } else if knock && a.stunned > body.last_stun {
                body.still = 0;
                for v in &mut body.velocity {
                    *v = clipped(*v + a.vel, M / 2);
                }
            }
            body.last_stun = a.stunned;
        } else if !a.alive() || knock {
            let body = Body::release(a, id, s, &shape(rigs, a.race), None);
            s.ragdolls.insert(id, body);
        }
    }
    exchange(s);
    let rigs = &s.arena.rigs;
    let solve = |body: &mut Body| {
        if !body.sleeping() && body.prone.is_none() {
            body.solve(&shape(rigs, body.race), &s.arena, s.rules.gravity)
        }
    };
    if parallel && s.ragdolls.len() > 1 {
        s.ragdolls.par_iter_mut().for_each(|(_, body)| solve(body));
    } else {
        s.ragdolls.values_mut().for_each(solve);
    }
    // Keep the upright collision footprint as the gameplay authority.
    // Pull it toward the pelvis only through valid horizontal space and
    // wait for support before playing a get-up. A fallen survivor can be
    // pushed over an edge and takes normal landing damage on the way down.
    for (&id, body) in &mut s.ragdolls {
        let a = s.actors.get_mut(&id).unwrap();
        if !a.alive() || body.prone.is_some() {
            continue;
        }
        a.parkour = Parkour::default();
        let delta = (body.joints[PELVIS] - a.pos).flat();
        a.pos = crate::physics::push(&s.arena, a.pos, clipped(delta, M / 12));
        if !a.grounded {
            a.stunned = a.stunned.max(STAND + 1);
        } else if a.stunned <= STAND {
            let across = (body.joints[5] - body.joints[14]).unit();
            let up = (body.joints[NECK] - body.joints[PELVIS]).unit();
            body.prone = Some(cross(across, up).y < 0);
            if up.flat().len() > M / 8 {
                a.facing = (V::ZERO - up.flat()).unit();
            }
            a.vel = V::ZERO;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ieee_decode_is_bounded_and_rounds_symmetrically() {
        assert_eq!(fixed(0x3f800000), Some(M));
        assert_eq!(fixed(0xbf800000), Some(-M));
        assert_eq!(fixed(1), Some(0));
        assert_eq!(fixed(0x39000000), Some(1));
        assert_eq!(fixed(0xb9000000), Some(-1));
        assert_eq!(fixed(0x7fc00000), None);
        assert_eq!(fixed(0xff800000), None);
        assert_eq!(fixed(0x42000000), None);
        for n in 0..512 {
            assert!(Shape::read(&vec![0; n], 1).is_none())
        }
    }

    #[test]
    #[ignore = "requires a local Overgrowth installation"]
    fn installed_armed_contacts_use_the_animated_axis() {
        let arena = crate::scenery::default_arena().unwrap();
        let entry = |name| {
            let attack = arena.attacks.iter().find(|a| a.name == name).unwrap();
            arena.rigs.reaction(attack)
        };
        let sweep = entry("staffsweep");
        assert_eq!(sweep.site, Site::Low);
        assert_eq!(sweep.direction, V::new(M, 0, 0));
        assert!(sweep.line.len().abs_diff(M) < 4);
        assert_eq!(entry("jab").site, Site::High);
        assert_eq!(entry("jab").line, V::ZERO);
        let thrust = entry("spearstab");
        assert_eq!(thrust.site, Site::Mid);
        assert!(thrust.line.z > M * 3 / 4);
        let stored = rmp_serde::to_vec(&arena.rigs).unwrap();
        assert_eq!(rmp_serde::from_slice::<Rigs>(&stored).unwrap(), arena.rigs);
    }

    #[test]
    fn old_checkpoint_omits_reactions_and_roundtrips_unchanged() {
        let new = Rigs::default();
        let bytes = rmp_serde::to_vec(&(&new.shapes, &new.poses)).unwrap();
        let old: Rigs = rmp_serde::from_slice(&bytes).unwrap();
        assert!(old.reactions.is_none());
        assert!(new.reactions.is_some());
        assert_eq!(bytes, rmp_serde::to_vec(&old).unwrap());
        let mut state = State::new(crate::modes::Mode::Deathmatch, 1, Arena::training());
        state.arena.rigs = old;
        state.actors.get_mut(&1).unwrap().hp = 0;
        impacts(
            &mut state,
            &[crate::combat::Hit {
                reaction: Default::default(),
                to: 1,
                by: Some(2),
                value: 100,
                flesh: false,
                push: V::new(50, 0, 0),
            }],
        );
        assert!(state.ragdolls.is_empty());
    }

    #[test]
    fn localized_forces_transfer_momentum_and_distinguish_line_contacts() {
        let state = State::new(crate::modes::Mode::Deathmatch, 1, Arena::training());
        let a = Actor::new(1, false, V::ZERO, Race::Rabbit);
        let rig = shape(&state.arena.rigs, a.race);
        let body = Body::release(&a, 1, &state, &rig, Some(V::ZERO));
        let impulse = V::new(0, 0, 110);
        let sample = |site, line| {
            let mut sums = [V::ZERO; N];
            body.accumulate(
                &rig,
                Reaction {
                    site,
                    line,
                    ..Default::default()
                },
                impulse,
                &mut sums,
            );
            let mean = centroid(&sums, TAIL, V::ZERO);
            assert!(mean.z.abs_diff(impulse.z) <= 1, "{mean:?}");
            sums
        };
        let high = sample(Site::High, V::ZERO);
        let low = sample(Site::Low, V::ZERO);
        let knee = SIDES[0] + KNEE;
        assert!(high[CROWN].z > high[knee].z * 5);
        assert!(low[knee].z > low[CROWN].z * 5);
        let shaft = body.joints[knee] - (body.joints[CROWN] + body.joints[JAW]).scale(1, 2);
        let line = sample(Site::High, shaft.unit());
        assert!(line[knee].z > high[knee].z * 5);
        assert!(line[CROWN].z < high[CROWN].z);
    }

    #[test]
    fn simultaneous_impulses_share_the_release_pose_and_wake_a_still_body() {
        let mut s = State::new(crate::modes::Mode::Deathmatch, 1, Arena::training());
        let target = s.actors.get_mut(&1).unwrap();
        target.stunned = KNOCKDOWN;
        target.vel = V::new(15, 0, 20);
        let hit = |by, push| crate::combat::Hit {
            reaction: Default::default(),
            to: 1,
            by: Some(by),
            value: 300,
            flesh: false,
            push,
        };
        let pair = || [hit(2, V::new(15, 0, 0)), hit(3, V::new(0, 0, 20))];
        let mut reversed = s.clone();
        let mut hits = pair();
        impacts(&mut s, &hits);
        hits.reverse();
        impacts(&mut reversed, &hits);
        assert_eq!(s.ragdolls, reversed.ragdolls);
        let b = s.ragdolls.get_mut(&1).unwrap();
        b.still = ASLEEP;
        b.velocity.fill(V::ZERO);
        let prior = b.joints;
        impacts(&mut s, &[hit(2, V::new(0, 0, -90))]);
        let b = &s.ragdolls[&1];
        assert!(!b.sleeping());
        assert_eq!(prior, b.joints);
        assert!(b.velocity[NECK].z < 0);
    }

    #[test]
    fn constrained_link_lengths_remain_bounded_on_impact() {
        let mut s = State::new(crate::modes::Mode::Deathmatch, 77, Arena::training());
        s.actors.clear();
        let mut a = Actor::new(1, false, V::new(0, 5 * M, 0), Race::Rabbit);
        a.hp = 0;
        a.grounded = false;
        a.vel = V::new(75, -368, 120);
        s.actors.insert(1, a);
        let rig = shape(&s.arena.rigs, Race::Rabbit);
        for _ in 0..300 {
            advance(&mut s, false, false);
            let p = &s.ragdolls[&1].joints;
            for i in 1..TAIL {
                let d = (p[i] - p[PARENT[i]]).len();
                let l = i32::from(rig.length[i]);
                assert!(d.abs_diff(l) < M as u32 / 20, "bone {i} length {d}/{l}");
            }
            for side in SIDES {
                assert!((p[side + HOCK] - p[side + HIP]).len() > M / 10);
                assert!((p[side + WRIST] - p[side + SHOULDER]).len() > M / 12);
            }
        }
    }
}
