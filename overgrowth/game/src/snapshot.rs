// Port of Source/Online/char_snapshot.cpp and proxy health from
// Source/Objects/movementobject.cpp, Overgrowth Online (crxhvrd).
// Matrix math from Wolfire Games LLC, Copyright 2022. SPDX-License-Identifier: Apache-2.0

//! The character wire record. Each scalar is written in little-endian order.
//! Compiler padding is never transmitted. The sender predicts joints with
//! exactly the decoded rotations and positions available to the receiver.

use super::movement::{Quaternion, Vec3};

pub(crate) mod buffer;
pub(crate) mod frame;
#[doc(hidden)]
pub use frame::CHECKS as STORAGE_CHECKS;

pub(crate) const MAX_BONES: usize = 64;
pub(crate) const MAX_MORPHS: usize = 128;
const LINK_TOLERANCE: f32 = 0.0025;
const STEPS: [u32; 3] = [2047, 2047, 1023];
const SHIFT: [u32; 3] = [21, 10, 0];
const IDENTITY: Quaternion = Quaternion {
    axis: Vec3::ZERO,
    w: 1.0,
};

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Bone {
    pub(super) rotation: Quaternion,
    pub(super) translation: Vec3,
    pub(super) scale: f32,
    pub(super) present: bool,
    pub(super) derived: bool,
}

impl Default for Bone {
    fn default() -> Self {
        Self {
            rotation: IDENTITY,
            translation: Vec3::ZERO,
            scale: 1.0,
            present: true,
            derived: false,
        }
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Link {
    pub(super) parent: i32,
    pub(super) joint_in_parent: Vec3,
    pub(super) joint_in_child: Vec3,
}

pub use crate::rig::morph::Morph;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Vitals {
    pub(crate) valid: bool,
    pub(crate) knocked_out: u8,
    pub(crate) state: u8,
    pub(crate) flags: u8,
    pub(crate) shield: u8,
    pub(crate) health: [f32; 4],
    pub(crate) duck: f32,
    pub(crate) target: i32,
    pub(crate) tethered: u8,
    pub(crate) tether_id: i32,
    pub(crate) stunned: f32,
    pub(crate) stunned_by: i32,
    pub(crate) attacked_by: i32,
    pub(crate) primary: u8,
    pub(crate) slots: [i32; 6],
}

impl Default for Vitals {
    fn default() -> Self {
        Self {
            valid: false,
            knocked_out: 0,
            state: 0,
            flags: 0,
            shield: 0,
            health: [1.0; 4],
            duck: 0.0,
            target: -1,
            tethered: 0,
            tether_id: -1,
            stunned: 0.0,
            stunned_by: -1,
            attacked_by: -1,
            primary: 1,
            slots: [-1; 6],
        }
    }
}

pub(crate) const ON_GROUND: u8 = 1;
pub(crate) const STARTLED: u8 = 2;
pub(crate) const BLOCKING: u8 = 4;
pub(crate) const UNAWARE: u8 = 64;
pub(crate) const HAS_WOUND: u8 = 8;
pub(crate) const RESTORE_PHASE: u8 = 16;
pub(crate) const RESTORE_SUCCEEDED: u8 = 32;
const HEALTH_FLAGS: u8 = HAS_WOUND | RESTORE_PHASE | RESTORE_SUCCEEDED;
const HEALTH_SCALE: f32 = 1000.0;

impl Vitals {
    // Only the owner simulates health. Consume its newest accepted absolute
    // values, independently of the animation jitter buffer. A hit or heal can
    // otherwise take hundreds of milliseconds to reach HUD and game scripts.
    fn with_owner_health(mut self, latest: &Self) -> Self {
        if !latest.valid {
            return self;
        }
        if !self.valid {
            // Joined on a lite record. There is no older pose state to blend.
            return *latest;
        }
        self.health = latest.health;
        self.shield = latest.shield;
        self.knocked_out = latest.knocked_out;
        self.attacked_by = latest.attacked_by;
        self.flags = (self.flags & !HEALTH_FLAGS) | (latest.flags & HEALTH_FLAGS);
        self
    }
}

pub(crate) struct HealthEffects {
    pub(crate) wound: bool,
    pub(crate) succeeded: bool,
    pub(crate) phase: bool,
    pub(crate) acknowledged: bool,
    pub(crate) clean: bool,
    pub(crate) damaged: bool,
    pub(crate) knockout: bool,
    pub(crate) died: bool,
}

pub(crate) fn proxy_health(
    v: &Vitals,
    previous_temp: f32,
    previous_blood: f32,
    previous_ko: i32,
    previous_phase: bool,
) -> HealthEffects {
    let [temp, permanent, blood, _] = v.health;
    let wound = v.flags & HAS_WOUND != 0;
    let phase = v.flags & RESTORE_PHASE != 0;
    let succeeded = v.flags & RESTORE_SUCCEEDED != 0;
    let acknowledged = phase != previous_phase;

    // Preserve the > 0.001 damage threshold in the wire format's signed
    // units. Widen before subtracting since either value can be negative.
    // Snapshots can be duplicated or skipped, so never sum them as deltas.
    let units = |value| i32::from(wire_units(value, HEALTH_SCALE));
    let damaged =
        units(previous_temp) - units(temp) > 1 || units(previous_blood) - units(blood) > 1;
    let knockout = previous_ko == 0 && v.knocked_out != 0;
    HealthEffects {
        wound,
        succeeded,
        phase,
        acknowledged,
        clean: acknowledged && succeeded && !wound && permanent >= 1.0 && blood >= 1.0,
        damaged,
        knockout,
        died: knockout && (v.knocked_out == 2 || (v.knocked_out == 1 && blood <= 0.0)),
    }
}

#[derive(Clone, Copy, Default)]
#[repr(C)]
pub struct Root {
    pub(crate) id: i32,
    pub(crate) src_ms: u32,
    pub(crate) skeleton: u32,
    pub(crate) position: Vec3,
    pub(crate) velocity: Vec3,
    pub(crate) facing: Vec3,
    pub(crate) has_morphs: bool,
    pub(crate) resumed: bool,
    pub(crate) vitals: Vitals,
}

pub(crate) struct View<'a> {
    pub(crate) root: Root,
    pub(crate) bones: &'a [Bone],
    pub(crate) morphs: &'a [Morph],
}

#[derive(Default)]
pub(crate) struct Rig<'a> {
    links: &'a [Link],
    order: &'a [i32],
}
impl Rig<'_> {
    fn matching(&self, n: usize) -> Option<(&[Link], &[i32])> {
        (n != 0 && n == self.links.len() && n == self.order.len())
            .then_some((self.links, self.order))
    }
}

fn xyz(v: Vec3) -> [f32; 3] {
    [v.0, v.1, v.2]
}
fn vector([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3(x, y, z)
}
fn squared(v: Vec3) -> f32 {
    v.dot(v)
}

pub(crate) fn pack(input: &Quaternion) -> u32 {
    let Vec3(x, y, z) = input.axis;
    let mut q = [x, y, z, input.w];
    let len = (squared(input.axis) + input.w * input.w).sqrt();
    if len > 1.0e-6 {
        for value in &mut q {
            *value /= len;
        }
    } else {
        q = [0.0, 0.0, 0.0, 1.0];
    }
    let mut largest = 0;
    for i in 1..4 {
        if q[i].abs() > q[largest].abs() {
            largest = i;
        }
    }
    let sign = if q[largest] < 0.0 { -1.0 } else { 1.0 };
    let mut bits = largest as u32;
    for (i, component) in q.into_iter().enumerate() {
        if i != largest {
            let v = component * sign / std::f32::consts::FRAC_1_SQRT_2 * 0.5 + 0.5;
            // 1022 gives zero an exact representation on the ten-bit grid.
            bits = (bits << 10) | ((v * 1022.0).round().min(1022.0) as u32);
        }
    }
    bits
}

pub(crate) fn unpack(bits: u32) -> Quaternion {
    let largest = (bits >> 30) as usize;
    let mut q = [0.0; 4];
    let mut sum = 0.0;
    let mut shift = 20_i32;
    for (i, value) in q.iter_mut().enumerate() {
        if i != largest {
            let v = ((bits >> shift) & 1023) as f32 / 1022.0;
            *value = (v - 0.5) * 2.0 * std::f32::consts::FRAC_1_SQRT_2;
            sum += *value * *value;
            shift -= 10;
        }
    }
    q[largest] = (1.0 - sum).max(0.0).sqrt();
    Quaternion {
        axis: Vec3(q[0], q[1], q[2]),
        w: q[3],
    }
}

fn rotate(q: Quaternion, v: Vec3) -> Vec3 {
    let m = crate::movement::rotation::matrix_from_quaternion(q);
    vector(std::array::from_fn(|i| {
        m[i] * v.0 + m[i + 4] * v.1 + m[i + 8] * v.2
    }))
}

pub(crate) fn predict(link: &Link, parent: &Bone, local: Quaternion) -> Vec3 {
    parent.translation + rotate(parent.rotation, link.joint_in_parent)
        - rotate(local, link.joint_in_child)
}

#[derive(Default)]
struct Packet(Vec<u8>);

fn wire_units(value: f32, scale: f32) -> i16 {
    // The fork uses std::min(32767, q), which also maps NaN to 32767.
    let rounded = (value * scale).round();
    if rounded.is_nan() {
        32767
    } else {
        rounded.clamp(-32767.0, 32767.0) as i16
    }
}

impl Packet {
    fn q16(&mut self, value: f32, scale: f32) {
        self.0
            .extend_from_slice(&wire_units(value, scale).to_le_bytes());
    }
    fn int(&mut self, value: i32) {
        self.0.extend_from_slice(&value.to_le_bytes());
    }
    fn word(&mut self, value: u32) {
        self.0.extend_from_slice(&value.to_le_bytes());
    }

    fn body(&mut self, root: &Root, bones: &[Bone], morphs: &[Morph], rig: &Rig) -> i32 {
        self.int(root.id);
        self.word(root.src_ms);
        for v in xyz(root.position) {
            self.0.extend_from_slice(&v.to_le_bytes());
        }
        for v in xyz(root.velocity) {
            self.q16(v, 100.0);
        }
        let len = squared(root.facing).sqrt();
        let facing = if len > 1.0e-6 {
            root.facing / len
        } else {
            root.facing
        };
        for v in xyz(facing) {
            self.q16(v, 32767.0);
        }
        let bones = &bones[..bones.len().min(MAX_BONES)];
        let morphs = &morphs[..morphs.len().min(MAX_MORPHS)];
        let has_morphs = root.has_morphs && !morphs.is_empty();
        self.0.extend_from_slice(&[
            (has_morphs as u8) | ((root.resumed as u8) << 2),
            bones.len() as u8,
        ]);
        self.word(root.skeleton);
        let sent = if bones.is_empty() {
            -1
        } else {
            self.bones(root.position, bones, rig)
        };
        let scaled = bones
            .iter()
            .enumerate()
            .filter(|(_, b)| (b.scale - 1.0).abs() > 0.0001);
        self.0.push(scaled.clone().count() as u8);
        for (i, bone) in scaled {
            self.0.push(i as u8);
            self.0.extend_from_slice(&bone.scale.to_le_bytes());
        }
        if has_morphs {
            self.0.push(morphs.len() as u8);
            for m in morphs {
                self.0.push(m.index);
                self.q16(m.display, 1000.0);
                self.q16(m.modifier, 1000.0);
            }
        }
        sent
    }

    fn bones(&mut self, origin: Vec3, bones: &[Bone], rig: &Rig) -> i32 {
        let n = bones.len();
        let mut present = 0_u64;
        let mut min = [0.0_f32; 3];
        let mut max = min;
        let mut codes = [0; MAX_BONES];
        let mut seen = [Bone::default(); MAX_BONES];
        for (i, bone) in bones.iter().enumerate() {
            if !bone.present {
                continue;
            }
            present |= 1 << i;
            for (j, value) in xyz(bone.translation - origin).into_iter().enumerate() {
                if value.is_finite() {
                    min[j] = min[j].min(value);
                    max[j] = max[j].max(value);
                }
            }
            codes[i] = pack(&bone.rotation);
            seen[i].rotation = unpack(codes[i]);
        }
        let bytes = n.div_ceil(8);
        self.0.extend_from_slice(&present.to_le_bytes()[..bytes]);
        let lo = min.map(|v| ((v * 100.0).floor() as i32).max(-32767) as i16);
        let size: [u16; 3] = std::array::from_fn(|j| {
            let hi = (max[j] * 100.0).ceil() as i32;
            hi.saturating_sub(lo[j] as i32).clamp(1, 65535) as u16
        });
        for x in lo {
            self.0.extend_from_slice(&x.to_le_bytes());
        }
        for x in size {
            self.0.extend_from_slice(&x.to_le_bytes());
        }

        let mut mask = 0_u64;
        let mut offsets = [0; MAX_BONES];
        let linked = rig.matching(n);
        for k in 0..n {
            let i = linked.map_or(k, |(_, order)| order[k] as usize);
            if i >= n || !bones[i].present {
                continue;
            }
            let actual = bones[i].translation;
            if let Some((links, _)) = linked {
                let parent = links[i].parent as usize;
                if parent < n && bones[parent].present {
                    let pos = predict(&links[i], &seen[parent], seen[i].rotation);
                    if squared(pos - actual).sqrt() <= LINK_TOLERANCE {
                        seen[i].translation = pos;
                        continue;
                    }
                }
            }
            for (j, value) in xyz(actual - origin).into_iter().enumerate() {
                let t = if value.is_finite() {
                    (value * 100.0 - lo[j] as f32) / size[j] as f32
                } else {
                    0.0
                };
                offsets[i] |= ((t.clamp(0.0, 1.0) * STEPS[j] as f32).round() as u32) << SHIFT[j];
            }
            mask |= 1 << i;
            seen[i].translation = position(origin, lo, size, offsets[i]);
        }
        self.0.extend_from_slice(&mask.to_le_bytes()[..bytes]);
        for (i, &code) in codes[..n].iter().enumerate() {
            if present & (1 << i) != 0 {
                self.word(code);
            }
        }
        for (i, &offset) in offsets[..n].iter().enumerate() {
            if mask & (1 << i) != 0 {
                self.word(offset);
            }
        }
        mask.count_ones() as i32
    }

    fn vitals(&mut self, v: &Vitals) {
        if !v.valid {
            return;
        }
        self.0[32] |= 2;
        self.0
            .extend_from_slice(&[v.knocked_out, v.state, v.flags, v.shield]);
        for health in v.health {
            self.q16(health, HEALTH_SCALE);
        }
        self.0.push((v.duck * 255.0).round().min(255.0) as u8);
        self.int(v.target);
        self.0.push(v.tethered);
        self.int(v.tether_id);
        self.0.push((v.stunned * 100.0).round().min(255.0) as u8);
        self.int(v.stunned_by);
        self.int(v.attacked_by);
        self.0.push(v.primary);
        self.0
            .push(v.slots.iter().filter(|&&id| id != -1).count() as u8);
        for (i, &id) in v.slots.iter().enumerate() {
            if id != -1 {
                self.0.push(i as u8);
                self.int(id);
            }
        }
    }
}

fn position(origin: Vec3, lo: [i16; 3], size: [u16; 3], bits: u32) -> Vec3 {
    origin
        + vector(std::array::from_fn(|i| {
            let t = ((bits >> SHIFT[i]) & STEPS[i]) as f32 / STEPS[i] as f32;
            (lo[i] as f32 + t * size[i] as f32) / 100.0
        }))
}

struct Reader<'a> {
    bytes: &'a [u8],
    cursor: usize,
}

impl Reader<'_> {
    fn get<const N: usize>(&mut self) -> Option<[u8; N]> {
        let end = self.cursor.checked_add(N)?;
        let bytes = self.bytes.get(self.cursor..end)?.try_into().ok()?;
        self.cursor = end;
        Some(bytes)
    }
    fn byte(&mut self) -> Option<u8> {
        Some(self.get::<1>()?[0])
    }
    fn int(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.get()?))
    }
    fn word(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.get()?))
    }
    fn float(&mut self) -> Option<f32> {
        Some(f32::from_le_bytes(self.get()?))
    }
    fn q16(&mut self, scale: f32) -> Option<f32> {
        Some(i16::from_le_bytes(self.get()?) as f32 / scale)
    }
    fn mask(&mut self, n: usize) -> Option<u64> {
        let mut bits = 0;
        for i in 0..n.div_ceil(8) {
            bits |= (self.byte()? as u64) << (8 * i);
        }
        Some(bits)
    }
    fn bones(&mut self, bones: &mut [Bone], origin: Vec3) -> Option<()> {
        let present = self.mask(bones.len())?;
        let mut lo = [0; 3];
        let mut size = [0; 3];
        for v in &mut lo {
            *v = i16::from_le_bytes(self.get()?);
        }
        for v in &mut size {
            *v = u16::from_le_bytes(self.get()?);
            if *v == 0 {
                return None;
            }
        }
        let mask = self.mask(bones.len())?;
        for (i, bone) in bones.iter_mut().enumerate() {
            bone.present = present & (1 << i) != 0;
            if bone.present {
                bone.rotation = unpack(self.word()?);
                bone.derived = mask & (1 << i) == 0;
            }
        }
        for bone in bones {
            if bone.present && !bone.derived {
                bone.translation = position(origin, lo, size, self.word()?);
            }
        }
        Some(())
    }

    fn vitals(&mut self) -> Option<Vitals> {
        let mut v = Vitals {
            valid: true,
            knocked_out: self.byte()?,
            state: self.byte()?,
            flags: self.byte()?,
            shield: self.byte()?,
            health: [
                self.q16(HEALTH_SCALE)?,
                self.q16(HEALTH_SCALE)?,
                self.q16(HEALTH_SCALE)?,
                self.q16(HEALTH_SCALE)?,
            ],
            duck: self.byte()? as f32 / 255.0,
            target: self.int()?,
            tethered: self.byte()?,
            tether_id: self.int()?,
            stunned: self.byte()? as f32 / 100.0,
            stunned_by: self.int()?,
            attacked_by: self.int()?,
            primary: self.byte()?,
            slots: [-1; 6],
        };
        let filled = self.byte()? as usize;
        if filled > v.slots.len() {
            return None;
        }
        for _ in 0..filled {
            let slot = self.byte()? as usize;
            let id = self.int()?;
            *v.slots.get_mut(slot)? = id;
        }
        Some(v)
    }

    fn read(&mut self) -> Option<(Root, Vec<Bone>, Vec<Morph>)> {
        let id = self.int()?;
        let src_ms = self.word()?;
        let position = Vec3(self.float()?, self.float()?, self.float()?);
        let velocity = Vec3(self.q16(100.0)?, self.q16(100.0)?, self.q16(100.0)?);
        let facing = Vec3(self.q16(32767.0)?, self.q16(32767.0)?, self.q16(32767.0)?);
        let flags = self.byte()?;
        let count = self.byte()? as usize;
        if count > MAX_BONES {
            return None;
        }
        let skeleton = self.word()?;
        let mut bones = vec![Bone::default(); count];
        if count != 0 {
            self.bones(&mut bones, position)?;
        }
        for _ in 0..self.byte()? {
            let index = self.byte()? as usize;
            let value = self.float()?;
            bones.get_mut(index)?.scale = value;
        }
        let has_morphs = flags & 1 != 0;
        let resumed = flags & 4 != 0;
        // The writer caps at 128, but older readers allow the full u8 range.
        let count = if has_morphs { self.byte()? } else { 0 };
        let mut morphs = Vec::with_capacity(count as usize);
        for _ in 0..count {
            morphs.push(Morph {
                index: self.byte()?,
                display: self.q16(1000.0)?,
                modifier: self.q16(1000.0)?,
            });
        }
        let vitals = if flags & 2 != 0 {
            self.vitals()?
        } else {
            Vitals::default()
        };
        Some((
            Root {
                id,
                src_ms,
                skeleton,
                position,
                velocity,
                facing,
                has_morphs,
                resumed,
                vitals,
            },
            bones,
            morphs,
        ))
    }
}

/// The destination is sampled at record dispatch. A relay can forward a
/// valid frame while its own actor waits for the new skeleton to load.
#[derive(Default)]
#[repr(C)]
pub struct Destination {
    pub(crate) owner: u32,
    pub(crate) skeleton: u32,
    pub(crate) slots_ms: u32,
    pub(crate) local: bool,
    pub(crate) proxy: bool,
}

#[repr(i32)]
#[derive(Debug, PartialEq)]
pub enum Issue {
    OtherSkeleton,
    Nonfinite,
}

/// Packet dispatch is synchronous. The matched skeleton is borrowed only
/// for reconstruction. Accept may run scripts that replace the actor and
/// invalidate the scene, so every subsequent record starts with a lookup.
pub(crate) trait Receiver {
    fn lookup(&mut self, id: i32) -> Option<Destination>;
    fn links(&self) -> Rig<'_>;
    fn issue(&mut self, issue: Issue);
    fn accept(&mut self, frame: &View<'_>, show: bool, reconcile: bool, wire: &[u8], hash: u64);
}

pub(crate) fn receive(scene: &mut impl Receiver, host: bool, from: u8, bytes: &[u8]) -> bool {
    let mut reader = Reader { bytes, cursor: 0 };
    while reader.cursor < bytes.len() {
        let begin = reader.cursor;
        let Some((root, mut bones, morphs)) = reader.read() else {
            return false;
        };
        let Some(destination) = scene.lookup(root.id) else {
            continue;
        };
        if destination.local || (host && destination.owner != u32::from(from)) {
            continue;
        }
        let mismatch = root.skeleton != 0
            && destination.skeleton != 0
            && root.skeleton != destination.skeleton;
        if mismatch {
            scene.issue(Issue::OtherSkeleton);
            if !host {
                continue;
            }
        } else if !resolve(&mut bones, &scene.links()) {
            continue;
        }
        let frame = View {
            root,
            bones: &bones,
            morphs: &morphs,
        };
        if !finite(&frame) {
            if !mismatch {
                scene.issue(Issue::Nonfinite);
            }
            continue;
        }
        let reconcile = !mismatch
            && destination.proxy
            && root.vitals.valid
            && root.src_ms >= destination.slots_ms;
        // Preserve the exact owner bytes when relaying derived joints. The
        // receiving character may have a different rig from this host.
        let (wire, hash) = if host {
            let record = &bytes[begin..reader.cursor];
            (record, hash(&record[8..]))
        } else {
            (&[][..], 0)
        };
        scene.accept(&frame, !mismatch, reconcile, wire, hash);
    }
    true
}

fn resolve(bones: &mut [Bone], rig: &Rig) -> bool {
    if !bones.iter().any(|b| b.derived) {
        return true;
    }
    let Some((links, order)) = rig.matching(bones.len()) else {
        return false;
    };
    for &i in order {
        let i = i as usize;
        let Some(bone) = bones.get(i) else {
            return false;
        };
        if !bone.derived {
            continue;
        }
        let link = &links[i];
        let Some(parent) = bones.get(link.parent as usize) else {
            return false;
        };
        if parent.derived || !parent.present {
            return false;
        }
        bones[i].translation = predict(link, parent, bone.rotation);
        bones[i].derived = false;
    }
    true
}

pub(crate) fn finite(frame: &View) -> bool {
    let finite = |v| xyz(v).into_iter().all(f32::is_finite);
    finite(frame.root.position)
        && finite(frame.root.velocity)
        && finite(frame.root.facing)
        && frame.bones.iter().all(|b| {
            finite(b.translation)
                && b.scale.is_finite()
                && finite(b.rotation.axis)
                && b.rotation.w.is_finite()
        })
}

pub(crate) fn same_vitals(a: &Vitals, b: &Vitals) -> bool {
    if !a.valid || !b.valid {
        return a.valid == b.valid;
    }
    let changed = a
        .health
        .iter()
        .zip(b.health)
        .any(|(x, y)| (*x - y).abs() > 0.0005)
        || (a.duck - b.duck).abs() > 0.004
        || (a.stunned - b.stunned).abs() > 0.01;
    !changed
        && a.knocked_out == b.knocked_out
        && a.state == b.state
        && a.flags == b.flags
        && a.shield == b.shield
        && a.target == b.target
        && a.tethered == b.tethered
        && a.tether_id == b.tether_id
        && a.stunned_by == b.stunned_by
        && a.attacked_by == b.attacked_by
        && a.primary == b.primary
        && a.slots == b.slots
}

pub(crate) fn similar(a: &View, b: &View, pos_tol: f32, rot_tol: f32) -> bool {
    if a.root.skeleton != b.root.skeleton
        || a.bones.len() != b.bones.len()
        || squared(a.root.position - b.root.position) > pos_tol * pos_tol
        || squared(a.root.facing - b.root.facing) > rot_tol * rot_tol
    {
        return false;
    }
    let min_dot = crate::physics::scalar::cos(rot_tol * 0.5);
    for (x, y) in a.bones.iter().zip(b.bones) {
        if x.present != y.present || (x.scale - y.scale).abs() > 0.001 {
            return false;
        }
        if x.present {
            let dot = x.rotation.axis.dot(y.rotation.axis) + x.rotation.w * y.rotation.w;
            if dot.abs() < min_dot || squared(x.translation - y.translation) > pos_tol * pos_tol {
                return false;
            }
        }
    }
    same_vitals(&a.root.vitals, &b.root.vitals)
}

pub(crate) fn hash(bytes: &[u8]) -> u64 {
    // The original offset basis differs from the standard 64-bit FNV basis.
    bytes.iter().fold(1469598103934665603_u64, |v, &byte| {
        (v ^ u64::from(byte)).wrapping_mul(1099511628211)
    })
}

// Playback and lag compensation use separate histories.
const MAX_EXTRAPOLATION_MS: f64 = 100.0;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Arrival {
    lag: f64,
    gap: f64,
    bracket: f64,
    hold_at: u32,
    accept: bool,
    hold: bool,
    measure: bool,
}

pub(crate) fn arrival(
    has_last: bool,
    last: u32,
    src: u32,
    resumed: bool,
    arrival: f64,
    interval: f64,
) -> Arrival {
    let gap = src as f64 - last as f64;
    let hold = has_last && gap > 250.0 && (resumed || gap > 1000.0);
    Arrival {
        lag: arrival - src as f64,
        gap,
        bracket: arrival - last as f64,
        hold_at: (src as f64 - interval.min(gap * 0.5)) as u32,
        accept: !has_last || src > last,
        hold,
        measure: has_last && !hold,
    }
}

#[repr(C)]
#[derive(Clone)]
pub struct Samples {
    values: [f64; 64],
    count: usize,
}

impl Default for Samples {
    fn default() -> Self {
        Self {
            values: [0.; 64],
            count: 0,
        }
    }
}

impl Samples {
    fn sorted(&mut self) -> &[f64] {
        let values = &mut self.values[..self.count.min(64)];
        values.sort_unstable_by(f64::total_cmp);
        values
    }
}

pub(crate) fn interval(gaps: &mut Samples) -> f64 {
    let sorted = gaps.sorted();
    if sorted.is_empty() {
        33.0
    } else {
        sorted[(sorted.len() - 1) * 3 / 4]
    }
}

pub(crate) fn target(lags: &mut Samples, brackets: &mut Samples, interval: f64) -> f64 {
    let sorted = lags.sorted();
    let Some(&base) = sorted.first() else {
        return 0.0;
    };
    let jitter = sorted[((sorted.len() - 1) as f64 * 0.95) as usize] - base;
    let mut offset = base + jitter + interval;
    // Equal arrival lag can hide burst loss. Reserve enough time for the
    // next actual packet to arrive before crossing the current bracket.
    let brackets = brackets.sorted();
    if !brackets.is_empty() {
        offset = offset.max(brackets[(brackets.len() - 1) * 95 / 100]);
    }
    offset + 4.0
}

pub(crate) fn delay(lags: &Samples, play_offset: f64) -> f64 {
    lags.values[..lags.count.min(64)]
        .iter()
        .copied()
        .reduce(f64::min)
        .map_or(0.0, |base| play_offset - base)
}

const FRAMES: usize = 64;
const GAP_SAMPLES: usize = 16;

/// Timing metadata in arrival order, independent of pose storage.
/// Sorting these samples must not change which sample expires next tick.
#[repr(C)]
#[derive(Default)]
pub struct History {
    lags: Samples,
    gaps: Samples,
    brackets: Samples,
    frames: usize,
    roots: usize,
    last: u32,
}

#[repr(C)]
pub struct Store {
    event: Arrival,
    offset: f64,
    prune_frames: u8,
    prune_root: bool,
    prune_lag: bool,
    prune_gap: bool,
    prune_bracket: bool,
    inherit_vitals: bool,
}

impl Samples {
    fn record(&mut self, value: f64, limit: usize) -> bool {
        let full = self.count >= limit;
        if full {
            self.values.copy_within(1..limit, 0);
            self.count = limit - 1;
        }
        self.values[self.count] = value;
        self.count += 1;
        full
    }
}

pub(crate) fn store(h: &mut History, src: u32, resumed: bool, vitals: bool, arrival: f64) -> Store {
    // A synthetic hold must use the old interval. Ordinary captures use
    // the interval *after* adding this gap. Never sort the gap list before
    // choosing the oldest element for eviction.
    let mut event = self::arrival(h.frames != 0, h.last, src, resumed, arrival, 0.);
    let mut store = Store {
        event,
        offset: 0.,
        prune_frames: 0,
        prune_root: false,
        prune_lag: false,
        prune_gap: false,
        prune_bracket: false,
        inherit_vitals: false,
    };
    if !event.accept {
        return store;
    }
    if event.measure {
        store.prune_bracket = h.brackets.record(event.bracket, FRAMES);
        store.prune_gap = h.gaps.record(event.gap, GAP_SAMPLES);
    }
    let interval = interval(&mut h.gaps.clone());
    if event.hold {
        event.hold_at = (src as f64 - interval.min(event.gap * 0.5)) as u32;
        store.event = event;
    }
    store.prune_lag = h.lags.record(event.lag, FRAMES);
    store.offset = target(&mut h.lags.clone(), &mut h.brackets.clone(), interval);
    store.prune_frames = (h.frames + 1 + usize::from(event.hold)).saturating_sub(FRAMES) as u8;
    store.prune_root = h.roots >= FRAMES;
    store.inherit_vitals = h.frames != 0 && !vitals;
    store
}

/// Return the number of older poses to retire before interpolating.
/// Always keep one pose for bounded extrapolation. The authority history
/// has its own lifetime, independent of this playback cursor.
fn step(
    p: &mut Playback,
    target: f64,
    now: f64,
    newest: u32,
    frames: usize,
    time_at: impl Fn(usize) -> u32,
) -> usize {
    advance(p, target, now, newest);
    let mut current = 0;
    while current + 1 < frames && f64::from(time_at(current + 1)) <= p.render_src {
        current += 1;
    }
    current
}

fn lerp(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a * (1.0 - t) + b * t
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReceivedRoot {
    source: u32,
    position: Vec3,
    velocity: Vec3,
}

fn position_at(history: &[ReceivedRoot], source: u32) -> Option<Vec3> {
    if source < history.first()?.source {
        return None;
    }
    let last = history.last()?;
    let position = if source >= last.source {
        let ahead = (source - last.source) as f64;
        if ahead > MAX_EXTRAPOLATION_MS {
            return None;
        }
        last.position + last.velocity * (ahead / 1000.0) as f32
    } else {
        let i = history.partition_point(|p| p.source < source);
        let b = &history[i];
        if b.source == source {
            b.position
        } else {
            let a = &history[i - 1];
            let t = (source - a.source) as f32 / (b.source - a.source) as f32;
            lerp(a.position, b.position, t)
        }
    };
    xyz(position)
        .into_iter()
        .all(f32::is_finite)
        .then_some(position)
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Playback {
    play_offset: f64,
    last_now: f64,
    render_src: f64,
    dt: f64,
    last_position: Vec3,
    correction: Vec3,
    last_sampled: u32,
    started: bool,
    extrapolating: bool,
    rebase: bool,
    recovering: bool,
}

/// Advance the receiver's playhead before choosing the pair of frames.
pub(crate) fn advance(p: &mut Playback, target: f64, now: f64, newest: u32) {
    p.dt = if p.started {
        (now - p.last_now).max(0.0)
    } else {
        0.0
    };
    p.recovering = p.started && p.extrapolating && newest != p.last_sampled && p.dt < 100.0;
    p.rebase = !p.started || (p.play_offset - target).abs() > 1000.0;
    if p.rebase {
        p.play_offset = target;
        p.started = true;
    } else {
        let dt = p.dt.min(100.0);
        let diff = target - p.play_offset;
        let big = diff.abs() > 150.0;
        if diff > 0.0 {
            p.play_offset += diff.min(dt * if big { 1.0 } else { 0.10 });
        } else {
            p.play_offset -= (-diff).min(dt * if big { 0.25 } else { 0.05 });
        }
    }
    p.last_now = now;
    p.render_src = now - p.play_offset;
    p.last_sampled = newest;
}

fn shift(root: &mut Root, bones: &mut [Bone], delta: Vec3) {
    root.position = root.position + delta;
    for bone in bones {
        bone.translation = bone.translation + delta;
    }
}

impl Playback {
    fn recover(&mut self, resumed: bool, root: &mut Root, bones: &mut [Bone]) {
        if self.rebase || resumed {
            self.correction = Vec3::ZERO;
        } else {
            if self.recovering {
                let expected = self.last_position + root.velocity * (self.dt / 1000.0) as f32;
                let error = expected - root.position;
                self.correction = if squared(error) < 2.25 {
                    error
                } else {
                    Vec3::ZERO
                };
            }
            self.correction = self.correction * libm::exp(-self.dt / 40.0) as f32;
            if squared(self.correction) > 1.0e-8 {
                shift(root, bones, self.correction);
            }
        }
        self.last_position = root.position;
    }
}

fn blend_bones(out: &mut [Bone], a: &[Bone], b: &[Bone], t: f32) {
    for ((dst, x), y) in out.iter_mut().zip(a).zip(b) {
        // The scratch bone may previously have belonged to another rig.
        dst.present = x.present;
        dst.derived = x.derived;
        let q = x.rotation.slerp(y.rotation, t);
        let len = (squared(q.axis) + q.w * q.w).sqrt();
        dst.rotation = Quaternion {
            axis: q.axis / len,
            w: q.w / len,
        };
        dst.translation = lerp(x.translation, y.translation, t);
        dst.scale = x.scale + (y.scale - x.scale) * t;
    }
}

fn render<'a>(
    p: &mut Playback,
    a: &View,
    b: Option<&View>,
    latest: &Root,
    root: &mut Root,
    resize: impl FnOnce(usize) -> &'a mut [Bone],
) {
    let past_first = p.render_src > a.root.src_ms as f64;
    let next = b.filter(|_| past_first);
    let mut source = a.bones;
    let mut blend = None;
    if let Some(b) = next {
        let t = ((p.render_src - a.root.src_ms as f64)
            / (b.root.src_ms as f64 - a.root.src_ms as f64)) as f32;
        root.skeleton = a.root.skeleton;
        root.resumed = a.root.resumed;
        root.id = b.root.id;
        root.src_ms = p.render_src as u32;
        root.position = lerp(a.root.position, b.root.position, t);
        root.velocity = lerp(a.root.velocity, b.root.velocity, t);
        root.facing = lerp(a.root.facing, b.root.facing, t);
        root.has_morphs = false;
        root.vitals = a.root.vitals;
        if a.bones.len() == b.bones.len() {
            blend = Some((b.bones, t));
        } else if t >= 0.5 {
            source = b.bones;
            root.skeleton = b.root.skeleton;
        }
    } else {
        *root = a.root;
    }
    root.vitals = root.vitals.with_owner_health(&latest.vitals);
    let bones = resize(source.len());
    if let Some((other, t)) = blend {
        blend_bones(bones, source, other, t);
    } else {
        bones.copy_from_slice(source);
    }
    p.extrapolating = past_first && b.is_none();
    if p.extrapolating {
        let dt = (p.render_src - a.root.src_ms as f64).min(MAX_EXTRAPOLATION_MS) / 1000.0;
        shift(root, bones, a.root.velocity * dt as f32);
    }
    p.recover(latest.resumed, root, bones);
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "CharSnapshot",
        packet_matches_original_writer_and_content_hash,
        degenerate_quaternion_and_opposite_signs,
        invalid_lengths_masks_and_slots_fail,
        derived_bones_require_a_present_resolved_parent,
        quantization_saturates_and_preserves_native_nan_encoding,
        burst_loss_extends_the_delay_even_with_constant_lag,
        idle_resume_holds_the_last_pose_without_skewing_the_gap_estimate,
        root_history_interpolates_only_received_frames_and_limits_prediction,
        delayed_frame_recovery_moves_the_whole_pose_and_resets_on_resume,
        playback_adjusts_delay_asymmetrically_and_rebases_on_clock_jumps,
        delayed_pose_reads_health_at_the_head_of_the_stream,
        out_of_order_heal_cannot_undo_a_later_injury,
        damage_time_uses_a_signed_difference_at_packet_precision,
        knockout_and_heal_transitions_are_not_replayed,
        receiving_respects_simulation_ownership_and_relays_original_bytes,
        full_history_evicts_actual_oldest_and_never_counts_a_hold_as_a_pose,
        playback_retires_through_the_last_frame_at_or_before_the_playhead,
    );
    use super::*;

    // Original CharSnapshot::Write output. A three-bone rig has one
    // explicit position, one derived position, and one scaled connector.
    fn fixture() -> Vec<u8> {
        let hex = concat!(
            "2a000000fa0000000000803f000000c00000003f0d00f3ffff7f00000000ff7f",
            "0703443322110300000000000001006400010001fffdf7dffffdf7df00000000",
            "0102000000400107fa000cfe00000000e803e803e803e803000c00000000ffff",
            "ffff00ffffffffffffffff01010463000000"
        );
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect()
    }

    fn rig() -> Rig<'static> {
        const BASE: Link = Link {
            parent: -1,
            joint_in_parent: Vec3::ZERO,
            joint_in_child: Vec3::ZERO,
        };
        static LINKS: [Link; 3] = [
            BASE,
            Link {
                parent: 0,
                joint_in_parent: Vec3::UP,
                ..BASE
            },
            BASE,
        ];
        static ORDER: [i32; 3] = [0, 1, 2];
        Rig {
            links: &LINKS,
            order: &ORDER,
        }
    }

    #[cfg_attr(test, test)]
    fn packet_matches_original_writer_and_content_hash() {
        let original = fixture();
        let mut reader = Reader {
            bytes: &original,
            cursor: 0,
        };
        let (mut root, mut bones, morphs) = reader.read().unwrap();
        assert_eq!(reader.cursor, 114);
        assert_eq!((root.id, root.src_ms, root.skeleton), (42, 250, 0x11223344));
        assert_eq!(root.velocity, Vec3(0.13, -0.13, 327.67));
        assert!(root.resumed && root.has_morphs && root.vitals.valid);
        assert_eq!(root.vitals.slots, [-1, -1, -1, -1, 99, -1]);
        assert_eq!(
            (morphs[0].index, morphs[0].display, morphs[0].modifier),
            (7, 0.25, -0.5)
        );
        assert!(bones[1].derived && !bones[2].present);
        assert_eq!(bones[2].scale, 2.0);
        assert!(resolve(&mut bones, &rig()));
        assert_eq!(bones[1].translation, Vec3(1.0, -1.0, 0.5));
        root.velocity = Vec3(0.125, -0.125, 1000.0);
        root.facing = Vec3(0.0, 0.0, 2.0);
        let mut packet = Packet::default();
        assert_eq!(packet.body(&root, &bones, &morphs, &rig()), 1);
        assert_eq!(packet.0.len(), 76);
        assert_eq!(packet.0[32], 5);
        let hash = |packet: &Packet| hash(&packet.0[8..]);
        assert_eq!(hash(&packet), 8534278714353195363);
        packet.vitals(&root.vitals);
        assert_eq!(packet.0, original);
        assert_eq!(hash(&packet), 5708110313565719564);
    }

    #[cfg_attr(test, test)]
    fn degenerate_quaternion_and_opposite_signs() {
        assert_eq!(pack(&IDENTITY), 0xdff7fdff);
        for w in [0.0, f32::NAN, -1.0] {
            let q = Quaternion {
                axis: Vec3::ZERO,
                w,
            };
            assert_eq!(unpack(pack(&q)), IDENTITY);
        }
        let q = Quaternion {
            axis: Vec3(-0.5, 0.5, 0.5),
            w: 0.5,
        };
        let neg = Quaternion {
            axis: q.axis * -1.0,
            w: -q.w,
        };
        assert_eq!(pack(&q), pack(&neg));
        assert_eq!(pack(&q) >> 30, 0);
    }

    #[cfg_attr(test, test)]
    fn invalid_lengths_masks_and_slots_fail() {
        let packet = fixture();
        for end in 0..packet.len() {
            let mut r = Reader {
                bytes: &packet[..end],
                cursor: 0,
            };
            assert!(r.read().is_none(), "truncation at byte {end}");
        }
        // Bone count, zero-width box, scale index, slot count, slot index.
        for (index, value) in [(33, 65), (45, 0), (65, 3), (108, 7), (109, 6)] {
            let mut bytes = packet.clone();
            bytes[index] = value;
            let mut r = Reader {
                bytes: &bytes,
                cursor: 0,
            };
            assert!(r.read().is_none(), "corruption at byte {index}");
        }
        let mut r = Reader {
            bytes: &packet,
            cursor: usize::MAX,
        };
        assert!(r.read().is_none());
    }

    #[cfg_attr(test, test)]
    fn derived_bones_require_a_present_resolved_parent() {
        let bytes = fixture();
        let (_, mut bones, _) = Reader {
            bytes: &bytes,
            cursor: 0,
        }
        .read()
        .unwrap();
        assert!(!resolve(&mut bones, &Rig::default()));
        bones[0].present = false;
        assert!(!resolve(&mut bones, &rig()));
        bones[0].present = true;
        assert!(resolve(&mut bones, &rig()));
        bones[1].translation = bones[1].translation + Vec3(0.01, 0.0, 0.0);
        let mut packet = Packet::default();
        assert_eq!(packet.body(&Root::default(), &bones, &[], &rig()), 2);
    }

    #[cfg_attr(test, test)]
    fn quantization_saturates_and_preserves_native_nan_encoding() {
        let mut packet = Packet::default();
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            packet.q16(value, 1.0);
        }
        assert_eq!(packet.0, [0xff, 0x7f, 0xff, 0x7f, 0x01, 0x80]);
    }

    #[cfg_attr(test, test)]
    fn burst_loss_extends_the_delay_even_with_constant_lag() {
        fn samples(data: &[f64]) -> Samples {
            let mut values = [0.0; 64];
            values[..data.len()].copy_from_slice(data);
            Samples {
                values,
                count: data.len(),
            }
        }
        assert_eq!(interval(&mut samples(&[])), 33.0);
        let interval = interval(&mut samples(&[300.0, 20.0, 30.0, 10.0, 40.0]));
        assert_eq!(interval, 40.0);
        let mut lags = samples(&[18.0; 5]);
        let mut brackets = samples(&[48.0, 58.0, 118.0, 38.0, 318.0]);
        assert_eq!(target(&mut lags, &mut samples(&[]), interval), 62.0);
        let target = target(&mut lags, &mut brackets, interval);
        assert_eq!(target, 122.0);
        assert_eq!(delay(&lags, target), 104.0);
    }

    #[cfg_attr(test, test)]
    fn idle_resume_holds_the_last_pose_without_skewing_the_gap_estimate() {
        let arrival = |source, resumed| arrival(true, 100, source, resumed, 1500.0, 33.0);
        assert!(!arrival(100, false).accept);
        assert!(!arrival(90, true).accept);
        assert!(arrival(350, true).measure);
        assert!(arrival(1100, false).measure);
        assert!(arrival(1101, false).hold);
        let resume = arrival(351, true);
        assert!(resume.accept && resume.hold && !resume.measure);
        assert_eq!(resume.hold_at, 318);
    }

    #[cfg_attr(test, test)]
    fn root_history_interpolates_only_received_frames_and_limits_prediction() {
        let mut history = [
            ReceivedRoot {
                source: 100,
                position: Vec3::ZERO,
                velocity: Vec3::ZERO,
            },
            ReceivedRoot {
                source: 600,
                position: Vec3::UP,
                velocity: Vec3::UP * 10.0,
            },
        ];
        assert_eq!(position_at(&history, 99), None);
        assert_eq!(position_at(&history, 350), Some(Vec3::UP * 0.5));
        assert_eq!(position_at(&history, 700), Some(Vec3::UP * 2.0));
        assert_eq!(position_at(&history, 701), None);
        history[1].position.0 = f32::NAN;
        assert_eq!(position_at(&history, 600), None);
    }

    #[cfg_attr(test, test)]
    fn delayed_frame_recovery_moves_the_whole_pose_and_resets_on_resume() {
        let mut playback = Playback::default();
        advance(&mut playback, 30.0, 1000.0, 970);
        playback.extrapolating = true;
        playback.last_position = Vec3::UP;
        advance(&mut playback, 30.0, 1040.0, 1010);
        assert!(playback.recovering);
        let mut root = Root::default();
        let mut bones = [Bone::default()];
        playback.recover(false, &mut root, &mut bones);
        assert_eq!(root.position, Vec3::UP * (-1.0_f64).exp() as f32);
        assert_eq!(bones[0].translation, root.position);
        playback.recover(true, &mut root, &mut bones);
        assert_eq!(playback.correction, Vec3::ZERO);

        // A 1.5 m teleport must bypass correction even without a resume flag.
        playback.last_position = Vec3::UP * 1.5;
        let mut teleported = Root::default();
        playback.recover(false, &mut teleported, &mut []);
        assert_eq!(teleported.position, Vec3::ZERO);
    }

    #[cfg_attr(test, test)]
    fn playback_adjusts_delay_asymmetrically_and_rebases_on_clock_jumps() {
        let mut playback = Playback::default();
        for (now, target, expected) in [
            (1000.0, 50.0, 50.0),
            (1040.0, 90.0, 54.0),
            (1080.0, 50.0, 52.0),
            (1120.0, 250.0, 92.0),
            (1160.0, -100.0, 82.0),
            (1200.0, 1150.0, 1150.0),
        ] {
            advance(&mut playback, target, now, 950);
            assert_eq!(playback.play_offset, expected);
            assert_eq!(playback.render_src, now - expected);
        }
        assert!(playback.rebase);
    }

    #[cfg_attr(test, test)]
    fn delayed_pose_reads_health_at_the_head_of_the_stream() {
        let past = Vitals {
            valid: true,
            flags: 1 | 4 | RESTORE_SUCCEEDED,
            state: 2,
            shield: 2,
            target: 21,
            ..Vitals::default()
        };
        let head = Vitals {
            valid: true,
            health: [-0.15, 0.35, 0.7, 0.006],
            knocked_out: 1,
            flags: HAS_WOUND | 2,
            state: 5,
            attacked_by: 8,
            ..Vitals::default()
        };
        let view = |src_ms, position| View {
            root: Root {
                src_ms,
                position,
                vitals: past,
                ..Root::default()
            },
            bones: &[],
            morphs: &[],
        };
        let a = view(100, Vec3::ZERO);
        let b = view(200, Vec3::UP);
        for (t, y) in [(100., 0.), (150., 0.5)] {
            let mut playback = Playback {
                render_src: t,
                ..Playback::default()
            };
            let mut root = Root::default();
            render(
                &mut playback,
                &a,
                Some(&b),
                &Root {
                    vitals: head,
                    ..Root::default()
                },
                &mut root,
                |n| {
                    assert_eq!(n, 0);
                    &mut []
                },
            );
            assert_eq!(root.position, Vec3::UP * y);
            let v = root.vitals;
            assert_eq!(v.health, head.health);
            assert_eq!((v.shield, v.knocked_out, v.attacked_by), (0, 1, 8));
            assert_eq!((v.state, v.target, v.flags), (2, 21, 1 | 4 | HAS_WOUND));
            // A recovery at the head cannot be rewound by another old pose.
            let recovered = v.with_owner_health(&past);
            assert_eq!(recovered.health, [1.; 4]);
            assert_eq!(recovered.knocked_out, 0);
        }
        let lite = Vitals::default();
        assert_eq!(lite.with_owner_health(&head).health, head.health);
        assert_eq!(head.with_owner_health(&lite).health, head.health);
        assert!(!lite.with_owner_health(&lite).valid);
    }

    #[cfg_attr(test, test)]
    fn out_of_order_heal_cannot_undo_a_later_injury() {
        let healed = Vitals {
            valid: true,
            flags: RESTORE_PHASE | RESTORE_SUCCEEDED,
            ..Vitals::default()
        };
        let wounded = Vitals {
            flags: healed.flags | HAS_WOUND,
            health: [0.25, 0.7, 0.8, 0.5],
            attacked_by: 11,
            ..healed
        };
        // The pose still shows the heal at 100 ms. Reordered records and
        // duplicates must neither remove the newer injury nor acknowledge a
        // pending second purchase. This is the same gate used by Buffer::Push.
        let mut newest = (100, healed);
        for (source, v) in [(200, wounded), (100, healed), (150, healed), (200, healed)] {
            let arrival = arrival(true, newest.0, source, false, 260.0, 33.0);
            if arrival.accept {
                newest = (source, v);
            }
            let visible = healed.with_owner_health(&newest.1);
            assert_eq!(visible.health, wounded.health);
            assert_eq!(visible.attacked_by, wounded.attacked_by);
            let effects = proxy_health(&visible, 0.25, 0.8, 0, true);
            assert!(effects.wound && !effects.acknowledged && !effects.clean);
        }

        let second_heal = Vitals {
            flags: RESTORE_SUCCEEDED,
            ..healed
        };
        assert!(arrival(true, newest.0, 300, false, 320.0, 33.0).accept);
        assert!(!arrival(true, 300, 200, true, 350.0, 33.0).accept);
        let visible = wounded.with_owner_health(&second_heal);
        let effects = proxy_health(&visible, 0.25, 0.8, 0, true);
        assert!(effects.acknowledged && effects.clean && !effects.wound);
        assert_eq!(visible.health, [1.0; 4]);
    }

    #[cfg_attr(test, test)]
    fn damage_time_uses_a_signed_difference_at_packet_precision() {
        let mut v = Vitals {
            valid: true,
            ..Vitals::default()
        };
        for old in -32765..=32767 {
            let temp = old as f32 / HEALTH_SCALE;
            v.health[0] = (old - 1) as f32 / HEALTH_SCALE;
            assert!(!proxy_health(&v, temp, 1.0, 0, false).damaged);
            v.health[0] = (old - 2) as f32 / HEALTH_SCALE;
            assert!(proxy_health(&v, temp, 1.0, 0, false).damaged);
        }
        v.health[0] = -32.767;
        assert!(proxy_health(&v, 32.767, 1.0, 0, false).damaged);
        v.health[0] = 32.767;
        assert!(!proxy_health(&v, -32.767, 1.0, 0, false).damaged);
        v.health[2] = -0.001;
        assert!(proxy_health(&v, 32.767, 0.001, 0, false).damaged);
    }

    #[cfg_attr(test, test)]
    fn knockout_and_heal_transitions_are_not_replayed() {
        let mut v = Vitals {
            valid: true,
            knocked_out: 1,
            ..Vitals::default()
        };
        let ko = proxy_health(&v, 1.0, 1.0, 0, false);
        assert!(ko.knockout && !ko.died);
        assert!(!proxy_health(&v, 1.0, 1.0, 1, false).knockout);
        v.health[2] = 0.0;
        assert!(proxy_health(&v, 1.0, 1.0, 0, false).died);
        v.health[2] = 1.0;
        v.knocked_out = 2;
        assert!(proxy_health(&v, 1.0, 1.0, 0, false).died);

        v.knocked_out = 0;
        v.flags = RESTORE_PHASE | RESTORE_SUCCEEDED;
        let first = proxy_health(&v, 0.5, 0.5, 1, false);
        assert!(first.clean && first.acknowledged && !first.damaged);
        let repeated = proxy_health(&v, 1.0, 1.0, 0, first.phase);
        assert!(!repeated.clean && !repeated.acknowledged);
        v.flags |= HAS_WOUND;
        assert!(!proxy_health(&v, 0.5, 0.5, 0, false).clean);
        v.flags = RESTORE_PHASE;
        assert!(!proxy_health(&v, 0.5, 0.5, 0, false).clean);
    }

    #[cfg_attr(test, test)]
    fn receiving_respects_simulation_ownership_and_relays_original_bytes() {
        #[derive(Default)]
        struct SceneState {
            local: bool,
            mismatch: bool,
            slots_ms: u32,
            issues: Vec<Issue>,
            commits: Vec<(bool, bool, Vec<u8>, u64, Vec3)>,
        }
        impl Receiver for SceneState {
            fn lookup(&mut self, id: i32) -> Option<Destination> {
                (id == 42).then_some(Destination {
                    owner: 1,
                    local: self.local,
                    proxy: true,
                    skeleton: if self.mismatch { 1 } else { 0x11223344 },
                    slots_ms: self.slots_ms,
                })
            }
            fn links(&self) -> Rig<'_> {
                rig()
            }
            fn issue(&mut self, issue: Issue) {
                self.issues.push(issue);
            }
            fn accept(
                &mut self,
                frame: &View,
                show: bool,
                reconcile: bool,
                wire: &[u8],
                hash: u64,
            ) {
                self.commits.push((
                    show,
                    reconcile,
                    wire.to_vec(),
                    hash,
                    frame.bones[1].translation,
                ));
            }
        }
        let original = fixture();
        let mut state = SceneState::default();
        assert!(receive(&mut state, true, 2, &original));
        assert!(state.commits.is_empty());
        state.local = true;
        assert!(receive(&mut state, false, 2, &original));
        assert!(state.commits.is_empty());
        state.local = false;
        assert!(receive(&mut state, true, 1, &original));
        assert_eq!(
            state.commits.pop(),
            Some((
                true,
                true,
                original.clone(),
                5708110313565719564,
                Vec3(1., -1., 0.5)
            ))
        );
        state.mismatch = true;
        assert!(receive(&mut state, false, 1, &original));
        assert!(state.commits.is_empty());
        assert!(receive(&mut state, true, 1, &original));
        let (show, slots, bytes, _, _) = state.commits.pop().unwrap();
        assert!(!show && !slots);
        assert_eq!(bytes, original);
        state.mismatch = false;
        state.slots_ms = 251;
        let mut bad = original.clone();
        bad[8..12].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(receive(
            &mut state,
            false,
            1,
            &[bad, original.clone()].concat()
        ));
        assert_eq!(
            state.issues,
            [Issue::OtherSkeleton, Issue::OtherSkeleton, Issue::Nonfinite]
        );
        assert_eq!(state.commits.len(), 1);
        let (show, slots, bytes, _, _) = state.commits.pop().unwrap();
        assert!(show && !slots && bytes.is_empty());
        assert!(!receive(&mut state, true, 1, &original[..10]));
        assert!(state.commits.is_empty());
    }

    #[cfg_attr(test, test)]
    fn full_history_evicts_actual_oldest_and_never_counts_a_hold_as_a_pose() {
        fn history() -> History {
            let timing = |value, count| Samples {
                values: [value; 64],
                count,
            };
            History {
                lags: timing(14., 64),
                gaps: timing(30., 16),
                brackets: timing(44., 64),
                frames: 64,
                roots: 64,
                last: 2000,
            }
        }
        let mut h = history();
        h.gaps.values[0] = 999.;
        let stale = store(&mut h, 1999, true, false, 2080.);
        assert!(!stale.event.accept);
        assert_eq!(h.gaps.values[0], 999.);
        let fresh = store(&mut h, 2032, false, true, 2046.);
        assert_eq!(fresh.offset, 48.);
        assert_eq!(fresh.prune_frames, 1);
        assert!(fresh.prune_gap && fresh.prune_bracket && fresh.prune_lag && fresh.prune_root);
        assert!(!fresh.inherit_vitals);
        assert!(!h.gaps.values[..16].contains(&999.));
        let hold = store(&mut history(), 3000, true, false, 3014.);
        assert_eq!(hold.prune_frames, 2);
        assert!(hold.prune_root && hold.inherit_vitals);
        assert!(!hold.prune_gap && !hold.prune_bracket);
        assert_eq!(hold.event.hold_at, 2970);
        assert_eq!(hold.offset, 48.);
    }

    #[cfg_attr(test, test)]
    fn playback_retires_through_the_last_frame_at_or_before_the_playhead() {
        fn time(i: usize) -> u32 {
            100 + 30 * i as u32
        }
        for (now, expected) in [
            (99., 0),
            (129., 0),
            (130., 1),
            (177., 2),
            (190., 3),
            (340., 3),
        ] {
            let discard = step(&mut Playback::default(), 0., now, 190, 4, time);
            assert_eq!(discard, expected);
        }
    }
}
