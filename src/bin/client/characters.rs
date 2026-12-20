//! Runtime-only stock character import. PHXBN weights index face corners, before
//! OBJ welds. ANM matrices are in model space, authored on the generic rig.
//! Motion here never writes to gameplay, animation events or hit detection.
use super::*;
use bevy::asset::RenderAssetUsages;
#[path = "characters/attachments.rs"]
mod attachments;
#[path = "characters/camo.rs"]
mod camo;
pub use camo::Camouflage;
#[path = "characters/campaign.rs"]
mod campaign;
#[path = "characters/campaign_gear.rs"]
mod campaign_gear;
#[path = "characters/detail.rs"]
mod detail;
#[path = "characters/outfits.rs"]
mod outfits;
use bevy::mesh::{Indices, PrimitiveTopology};
use lichenthrope::{model::PatrolPose, ragdoll as rag};
use outfits::Appearance;
use std::{collections::BTreeMap, fs, path::Path};

const BASE: usize = 52;
const ASSETS: [(&str, &str, &str, f32); 5] = [
    ("rat", "rats/rat/rat", "rats/rat/rat_c", 0.85),
    (
        "turner",
        "IGF_Turner/IGF_Turner",
        "IGF_Turner/IGF_Turner_color",
        1.,
    ),
    ("cat", "cats/cat_body_base", "cats/cat_calico_c", 1.1),
    ("dog_soldier", "dogs/dog_soldier", "dogs/dog_soldier_c", 1.),
    ("wolf2", "IGF_Wolf/IGF_Wolf", "IGF_Wolf/IGF_Wolf_Color", 1.3),
];

struct Bytes<'a>(&'a [u8]);
impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }
    fn u(&mut self) -> Option<usize> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?) as usize)
    }
    fn count(&mut self) -> Option<usize> {
        self.u().filter(|n| *n <= 65536)
    }
    fn f(&mut self) -> Option<f32> {
        let x = f32::from_le_bytes(self.take(4)?.try_into().ok()?);
        x.is_finite().then_some(x)
    }
    fn v(&mut self) -> Option<Vec3> {
        Some(vec3(self.f()?, self.f()?, self.f()?))
    }
    fn matrix(&mut self) -> Option<Mat4> {
        let mut m = [0.; 16];
        for x in &mut m {
            *x = self.f()?;
        }
        Some(Mat4::from_cols_array(&m))
    }
}

struct Bone {
    parent: usize,
    joint: Vec3,
    end: Vec3,
    axis: Quat,
}
fn bones(b: &mut Bytes) -> Option<Vec<Bone>> {
    if !(10..=11).contains(&b.u()?) || b.u()? != 1 {
        return None;
    }
    let n = b.count()?;
    let pts = (0..n).map(|_| b.v()).collect::<Option<Vec<_>>>()?;
    b.take(n * 4)?;
    let count = b.count()?;
    if !(BASE..=512).contains(&count) {
        return None;
    }
    let mut bones = Vec::new();
    for _ in 0..count {
        let a = *pts.get(b.count()?)?;
        let end = *pts.get(b.count()?)?;
        let dir = (end - a).try_normalize().unwrap_or(Vec3::Z);
        let up = if dir.z.abs() > 0.95 { Vec3::X } else { Vec3::Z };
        let x = up.cross(dir).normalize();
        let axis = Quat::from_mat3(&Mat3::from_cols(x, dir.cross(x), dir)).normalize();
        bones.push(Bone {
            parent: 0,
            joint: a,
            end,
            axis,
        });
    }
    for (i, bone) in bones.iter_mut().enumerate() {
        let parent = b.u()?;
        if i != 0 && parent >= i {
            return None;
        }
        bone.parent = parent;
    }
    b.take(count * (4 + 12 + 64))?;
    Some(bones)
}
#[derive(Clone)]
struct Frame {
    socket: Option<Transform>,
    support: Option<Vec3>,
    t: f32,
    rot: Vec<Quat>,
    keys: detail::Expression,
}
struct Clip {
    frames: Vec<Frame>,
    seconds: f32,
}
impl Clip {
    fn read(path: &Path, reference: &[Bone]) -> Option<Self> {
        let bytes = fs::read(path).ok()?;
        let mut frames = Vec::new();
        let meta = lichenthrope::animation::frames_with_sockets(
            &bytes,
            |time, matrices, shapes, socket| {
                if matrices.len() != reference.len() * 64 {
                    return None;
                }
                let mut b = Bytes(matrices);
                let mut rot = Vec::with_capacity(reference.len());
                for bone in reference {
                    let m = b.matrix()?;
                    let r = Quat::from_mat4(&m).normalize() * bone.axis.inverse();
                    if !r.is_finite() {
                        return None;
                    }
                    rot.push(r);
                }
                let mut keys = [0; 5];
                for shape in shapes {
                    let i = match shape.name {
                        b"fist_l" => 0,
                        b"fist_r" => 1,
                        b"wink_l" => 2,
                        b"wink_r" => 3,
                        b"mouth_open" => 4,
                        _ => continue,
                    };
                    let value = f32::from_bits(shape.bits);
                    if value.is_finite() {
                        keys[i] = (value.clamp(0., 1.) * 255.).round() as u8;
                    }
                }
                frames.push(Frame {
                    socket: attachments::track(matrices, socket),
                    support: attachments::support(matrices, socket),
                    keys,
                    t: time as f32,
                    rot,
                });
                Some(())
            },
        )?;
        let duration = meta.duration_ms as f32;
        for frame in &mut frames {
            frame.t /= duration;
        }
        frames.sort_by(|a, b| a.t.total_cmp(&b.t));
        Some(Self {
            frames,
            seconds: duration * 0.001,
        })
    }
    fn pair(&self, t: f32) -> (&Frame, &Frame, f32) {
        let split = self.frames.partition_point(|f| f.t < t);
        let a = &self.frames[split.saturating_sub(1)];
        let b = &self.frames[split.min(self.frames.len() - 1)];
        let alpha = ((t - a.t) / (b.t - a.t).max(0.0001)).clamp(0., 1.);
        (a, b, alpha)
    }
    fn shapes(&self, t: f32) -> detail::Expression {
        let (a, b, alpha) = self.pair(t);
        std::array::from_fn(|i| {
            (f32::from(a.keys[i]) * (1. - alpha) + f32::from(b.keys[i]) * alpha).round() as u8
        })
    }
    fn sample(&self, t: f32) -> impl Fn(usize) -> Quat + '_ {
        let (a, b, alpha) = self.pair(t);
        move |i| a.rot[i].slerp(b.rot[i], alpha)
    }
    fn pose(&self, t: f32, bones: &[Bone]) -> Vec<Mat4> {
        self.blend(t, bones, None)
    }
    fn blend(&self, t: f32, bones: &[Bone], transition: Option<(&Clip, f32, f32)>) -> Vec<Mat4> {
        let from = self.sample(t);
        let other = transition.map(|(clip, progress, weight)| (clip.sample(progress), weight));
        let mut out: Vec<Mat4> = Vec::with_capacity(bones.len());
        for (i, bone) in bones.iter().enumerate() {
            // Additional tail bones follow their species' skeleton rather than
            // taking unrelated indices from a rabbit clip.
            let m = if i >= self.frames[0].rot.len() {
                out[bone.parent]
            } else {
                let mut q = from(i);
                if let Some((sample, weight)) = &other {
                    q = q.slerp(sample(i), *weight);
                }
                let target = if i == 0 {
                    bone.joint
                } else {
                    out[bone.parent].transform_point3(bone.joint)
                };
                Mat4::from_rotation_translation(q, target - q * bone.joint)
            };
            out.push(m);
        }
        out
    }
}

/// Ground speed calibration comes from the stock synced animation groups.
/// Distance advances on the simulation timeline so a replay can start mid-step.
fn gait(
    a: &Actor,
    clips: &BTreeMap<&'static str, Clip>,
    bones: &[Bone],
    scale: f32,
) -> Option<Vec<Mat4>> {
    let crouch = a.action == Action::Crouch;
    let (walk, run, threshold) = match (crouch, a.race, a.gear) {
        (true, _, Gear::Dagger) => ("sneaky_walk_knife", "sneaky_run_knife", 5.5),
        (true, _, _) => ("sneakwalk", "sneaky_run", 5.5),
        (_, Race::Wolf, Gear::Empty) => ("w_walk_2", "w_run", 3.3),
        (_, _, Gear::Dagger) => ("walk_3", "run5_knife", 5.5),
        (_, _, Gear::Sword) => ("walk_3", "run5_sword", 5.5),
        (_, _, Gear::Staff | Gear::Spear) => ("walk_3", "run_spear", 5.5),
        _ => ("walk_3", "run5", 5.5),
    };
    let pace = world(a.vel.flat()).length() * HZ as f32 / scale;
    let backwards = a.facing.dot(a.vel.flat()) < 0;
    let phase = |walk: bool| {
        let t = rag::stride(a, walk) as f32 / M as f32;
        if backwards { 1. - t } else { t }
    };
    let walker = clips.get(walk)?;
    let runner = clips.get(run)?;
    let weight = ((pace - 1.6) / (threshold - 1.6)).clamp(0., 1.);
    let mut pose = if pace < 1.4 {
        let idle = if crouch {
            "combatcrouch"
        } else {
            "actionidle_extended"
        };
        clips
            .get(idle)?
            .blend(0., bones, Some((walker, phase(true), pace / 1.4)))
    } else {
        walker.blend(phase(true), bones, Some((runner, phase(false), weight)))
    };
    // Aim and travel need not agree. Turn the legs toward the travel
    // direction and retain upper-body facing, including while backing up.
    let heading = world(a.facing);
    let travel = world(a.vel.flat()).normalize_or_zero() * if backwards { -1. } else { 1. };
    let yaw = heading
        .cross(travel)
        .y
        .atan2(heading.dot(travel))
        .clamp(-1.25, 1.25);
    if yaw.abs() > 0.005 {
        let origin = pose[0].transform_point3(bones[1].joint);
        let q = Quat::from_rotation_y(yaw * (pace / 2.).min(1.));
        let twist = Mat4::from_rotation_translation(q, origin - q * origin);
        pose[0] = twist * pose[0];
        for m in &mut pose[38..] {
            *m = twist * *m;
        }
    }
    Some(pose)
}

// ANM jump is a vertical-velocity coordinate, not a timed jump cycle.
// Retail r_jumpflail.xml combines it with a moving balance layer.
// Reconstruct from this tick alone so scrubbing or rollback cannot leave
// behind the previous animation's phase or landing transition.
fn air_pose(
    a: &Actor,
    arena: Option<&Arena>,
    body: &Body,
    clips: &BTreeMap<&'static str, Clip>,
    jump: &Clip,
    phase: f32,
) -> Vec<Mat4> {
    let bones = &body.bones;
    let velocity = world(a.vel) * HZ as f32;
    let launch = if a.race == Race::Rabbit { 5. } else { 3. };
    let up = (0.25 - 0.5 * velocity.y / launch).clamp(0., 1.);
    let flail = clips.get("flailfall").map(|clip| {
        let amount = ((velocity.length() - 10.) * 0.05).clamp(0.3, 0.6 + (phase * 2.).sin() * 0.2);
        (clip, (phase / clip.seconds).rem_euclid(1.), amount)
    });
    let mut pose = jump.blend(up, bones, flail);
    if a.jump_fuel > 0
        && velocity.y > 0.
        && let Some(arms) = clips.get("jump_arms")
    {
        let fuel = if a.race == Race::Rabbit {
            HZ / 2
        } else {
            HZ / 10
        };
        let time = fuel.saturating_sub(a.jump_fuel.into()) as f32 / HZ as f32;
        let t = ((time + 0.04) / arms.seconds).min(1.);
        let weight = 0.5 * ((1. - t) * 4.).min(1.);
        if weight > 0. {
            blend_chain(&mut pose, bones, &arms.pose(t, bones), 3..29, weight);
        }
    }
    // Feather into the current stride in the last fraction of a second.
    // Over gaps there is no support, so the fall animation continues.
    if velocity.y < 0.
        && let Some(y) = arena.and_then(|map| map.floor(a.pos))
    {
        let height = a.pos.y.saturating_sub(y).max(0) as f32 / M as f32;
        let t = (1. - height / (0.10 - velocity.y * 0.16)).clamp(0., 1.);
        if t > 0.
            && let Some(landing) = gait(a, clips, bones, body.scale)
        {
            blend_chain(
                &mut pose,
                bones,
                &landing,
                0..bones.len(),
                t * t * (3. - 2. * t),
            );
        }
    }
    pose
}

fn blend_chain(
    pose: &mut [Mat4],
    bones: &[Bone],
    layer: &[Mat4],
    range: std::ops::Range<usize>,
    weight: f32,
) {
    for i in range {
        let b = &bones[i];
        let origin = if i == 0 {
            pose[i]
                .transform_point3(b.joint)
                .lerp(layer[i].transform_point3(b.joint), weight)
        } else {
            pose[b.parent].transform_point3(b.joint)
        };
        let q = Quat::from_mat4(&pose[i])
            .normalize()
            .slerp(Quat::from_mat4(&layer[i]).normalize(), weight);
        pose[i] = Mat4::from_rotation_translation(q, origin - q * b.joint);
    }
}

/// Reconstruct the installed rig at authored bone lengths. Transport the
/// previous segment's twist to its child, then align the child's long axis.
/// Limb roll follows the chest and hip frames even when the body is upside
/// down. Blend in rotation space so no intermediate pose shrinks a limb.
fn articulate(pose: &mut [Mat4], bones: &[Bone], body: &rag::Body, root: Quat, waking: f32) -> f32 {
    let local = body
        .joints
        .map(|v| root.inverse() * world(v - body.joints[rag::PELVIS]));
    let axis = |i: usize, j: usize| (local[j] - local[i]).normalize_or_zero();
    let frame = |x: Vec3, y: Vec3| {
        let z = x.cross(y).normalize_or_zero();
        if z == Vec3::ZERO {
            return Quat::IDENTITY;
        }
        Quat::from_mat3(&Mat3::from_cols(y.cross(z), y, z)).normalize()
    };
    let [left, right] = rag::SIDES;
    let hips = frame(
        axis(right + rag::HIP, left + rag::HIP),
        axis(rag::PELVIS, rag::SPINE),
    );
    let chest = frame(axis(right, left), axis(rag::SPINE, rag::NECK));
    let mut q = vec![Quat::IDENTITY; bones.len()];
    let weight = (body.age as f32 / 14.).min(1.) * (1. - (waking * 2.6).min(1.));
    let weight = weight * weight * (3. - 2. * weight);
    // A simulated link may span several bones. Rotate the entire chain
    // along its chord so the end effector lands on the simulated joint
    // while retaining the authored angles at twist and finger bones.
    let mut link = |base: Quat, first: usize, last: usize, from, to| {
        let target = axis(from, to);
        let source = (base * (bones[last].end - bones[first].joint)).normalize_or_zero();
        let rotation = if source == Vec3::ZERO || target == Vec3::ZERO {
            base
        } else {
            (Quat::from_rotation_arc(source, target) * base).normalize()
        };
        q[first..=last].fill(rotation);
        rotation
    };
    link(hips, 1, 1, rag::PELVIS, rag::SPINE);
    let chest = link(chest, 2, 2, rag::SPINE, rag::NECK);
    let neck = link(chest, 29, 30, rag::NECK, rag::JAW);
    let mut head = link(neck, 31, 31, rag::JAW, rag::CROWN);
    // Rest on the cheek when face down. A snout can extend far outside
    // the sphere used for head contact, especially on the wolf rig.
    let down = (-(head * Vec3::Z).y).clamp(0., 1.);
    let up = axis(rag::JAW, rag::CROWN);
    if down > 0. && up != Vec3::ZERO {
        head = Quat::from_axis_angle(up, 1.6 * down) * head;
    }
    link(head, 32, 34, rag::CROWN, rag::EARS);
    link(head, 35, 37, rag::CROWN, rag::EARS + 1);
    let mut palms = [Quat::IDENTITY; 2];
    for (side, start) in [left, right].into_iter().enumerate() {
        let arm = 3 + 13 * side;
        let leg = 38 + 7 * side;
        link(chest, arm, arm + 2, rag::NECK, start + rag::SHOULDER);
        let bicep = link(
            chest,
            arm + 3,
            arm + 4,
            start + rag::SHOULDER,
            start + rag::ELBOW,
        );
        let forearm = link(
            bicep,
            arm + 5,
            arm + 6,
            start + rag::ELBOW,
            start + rag::WRIST,
        );
        palms[side] = link(
            forearm,
            arm + 7,
            arm + 10,
            start + rag::WRIST,
            start + rag::HAND,
        );
        link(hips, leg, leg, rag::PELVIS, start + rag::HIP);
        let thigh = link(hips, leg + 1, leg + 2, start + rag::HIP, start + rag::KNEE);
        let calf = link(
            thigh,
            leg + 3,
            leg + 4,
            start + rag::KNEE,
            start + rag::HOCK,
        );
        let foot = link(calf, leg + 5, leg + 5, start + rag::HOCK, start + rag::FOOT);
        link(foot, leg + 6, leg + 6, start + rag::FOOT, start + rag::TOE);
    }
    let mut tail = hips;
    for i in 52..bones.len().min(59) {
        let end = rag::TAIL + i - 52;
        tail = link(tail, i, i, if i == 52 { rag::PELVIS } else { end - 1 }, end);
    }
    q[0] = hips;
    q[31] = head;
    q[14..=15].fill(palms[0]);
    q[27..=28].fill(palms[1]);
    for (i, bone) in bones.iter().enumerate() {
        let r = Quat::from_mat4(&pose[i])
            .normalize()
            .slerp(q[i], weight)
            .normalize();
        let origin = if i == 0 {
            bone.joint
        } else {
            pose[bone.parent].transform_point3(bone.joint)
        };
        pose[i] = Mat4::from_rotation_translation(r, origin - r * bone.joint);
    }
    weight
}

/// Solve a two-link limb while retaining the authored bend direction
/// and the twist of the intervening bones. Translate the whole distal
/// subtree, including fingers, so it keeps its authored orientation.
fn reach_limb(pose: &mut [Mat4], bones: &[Bone], start: usize, end: usize, delta: Vec3) {
    if delta.length_squared() < 1e-12 || !delta.is_finite() {
        return;
    }
    let sample = |i: usize| pose[i].transform_point3(bones[i].joint);
    let origin = sample(start);
    let joint = sample(start + 2);
    let tip = sample(start + 4);
    let target = tip + delta;
    let upper = origin.distance(joint);
    let lower = joint.distance(tip);
    let Some(axis) = (target - origin).try_normalize() else {
        return;
    };
    if upper.min(lower) < 0.001 {
        return;
    }
    let reach = target
        .distance(origin)
        .clamp((upper - lower).abs() + 0.0001, upper + lower - 0.0001);
    let along = (upper * upper - lower * lower + reach * reach) / (2. * reach);
    let side = (upper * upper - along * along).max(0.).sqrt();
    let pole = (joint - origin)
        .reject_from_normalized(axis)
        .try_normalize()
        .or_else(|| Vec3::Z.reject_from_normalized(axis).try_normalize())
        .unwrap_or(Vec3::X);
    let next_joint = origin + axis * along + pole * side;
    let next_tip = origin + axis * reach;
    let top = arc_at(joint - origin, next_joint - origin, origin, origin);
    let bottom = arc_at(tip - joint, next_tip - next_joint, joint, next_joint);
    for m in &mut pose[start..start + 2] {
        *m = top * *m
    }
    for m in &mut pose[start + 2..start + 4] {
        *m = bottom * *m
    }
    let delta = Mat4::from_translation(next_tip - tip);
    for m in &mut pose[start + 4..=end] {
        *m = delta * *m;
    }
}
fn arc_at(old: Vec3, new: Vec3, start: Vec3, stop: Vec3) -> Mat4 {
    // The fast arc constructor snaps tiny angles to zero. At full reach
    // that can leave the wrist unattached for small grip adjustments.
    let (from, to) = (old.normalize(), new.normalize());
    let half = 1. + from.dot(to);
    let q = if half < 1e-5 {
        Quat::from_rotation_arc(from, to)
    } else {
        Quat::from_vec4(from.cross(to).extend(half)).normalize()
    };
    Mat4::from_rotation_translation(q, stop - q * start)
}
fn bend_leg(pose: &mut [Mat4], bones: &[Bone], start: usize, lift: f32, slope: f32) {
    let end = start + 5;
    reach_limb(pose, bones, start, end, Vec3::Y * lift);
    if slope != 0. {
        let origin = pose[end].transform_point3(bones[end].joint);
        let toe = pose[end].transform_vector3(bones[end].end - bones[end].joint);
        if toe.length() > 0.001 {
            let incline = slope.clamp(-toe.length() * 0.5, toe.length() * 0.5);
            pose[end] = arc_at(toe, toe + Vec3::Y * incline, origin, origin) * pose[end];
        }
    }
}

// Only query surfaces within stepping distance. Feet overhanging a cliff
// retain the original pose, and a high kick never tries to plant its toe.
fn support(arena: &Arena, a: &Actor, root: Transform, body: &Body, pose: &[Mat4]) -> [i32; 4] {
    let sample = |p: Vec3| {
        let point = root.rotation * (p * body.scale);
        let v = a.pos
            + V::new(
                (point.x * M as f32).round() as i32,
                0,
                (point.z * M as f32).round() as i32,
            );
        arena
            .floor(v)
            .map(|y| y.saturating_sub(a.pos.y))
            .filter(|h| h.unsigned_abs() <= M as u32 / 3)
    };
    let mut heights = [0; 4];
    for (side, foot) in [44, 51].into_iter().enumerate() {
        let ankle = pose[foot].transform_point3(body.bones[foot].joint);
        let toe = pose[foot].transform_point3(body.bones[foot].end);
        if let Some(h) = sample(ankle) {
            heights[side * 2] = h;
            heights[side * 2 + 1] = sample(toe).unwrap_or(h);
        }
    }
    heights
}

fn plant(pose: &mut [Mat4], bones: &[Bone], heights: [i32; 4], scale: f32) -> f32 {
    if heights == [0; 4] {
        return 0.;
    }
    let foot_floor = |poses: &[Mat4]| {
        [44, 51]
            .into_iter()
            .map(|i| {
                let p = poses[i];
                p.transform_point3(bones[i].joint)
                    .y
                    .min(p.transform_point3(bones[i].end).y)
            })
            .fold(f32::MAX, f32::min)
    };
    let lowest = foot_floor(pose);
    let base = heights[0].min(heights[2]);
    let units = M as f32 * scale;
    for (side, start) in [39, 46].into_iter().enumerate() {
        let joint = pose[start + 5].transform_point3(bones[start + 5].joint);
        let weight = (1. - (joint.y - lowest - 0.08) * 4.).clamp(0., 1.);
        let h = heights[side * 2];
        let slope = heights[side * 2 + 1] - h;
        bend_leg(
            pose,
            bones,
            start,
            (h - base) as f32 * weight / units,
            slope as f32 * weight / units,
        );
    }
    // Skinning normally aligns the lowest vertex with the actor root.
    // Preserve the swing phase even if the planted foot has now risen.
    base as f32 / M as f32 + (foot_floor(pose) - lowest) * scale
}

fn patrol_clip(a: &Actor, arena: Option<&Arena>) -> Option<&'static str> {
    if a.action != Action::Idle
        || !a.grounded
        || a.vel.flat() != V::ZERO
        || a.stunned != 0
        || a.held_by.is_some()
        || !a.alive()
    {
        return None;
    }
    let patrol = a.patrol?;
    patrol.waiting?;
    match arena?.paths.get(&patrol.point)?.pose {
        PatrolPose::Stand => None,
        PatrolPose::Sit => Some("sit_cross_legged"),
        PatrolPose::Sleep => Some("sleep"),
        PatrolPose::Wounded => Some("sit_injuredneck"),
    }
}

#[derive(Default)]
pub struct Context<'a> {
    pub actor: Option<Id>,
    pub blade: bool,
    pub costume: Option<usize>,
    pub authored: Option<campaign::Palette>,
    pub speaking: bool,
    pub arena: Option<&'a Arena>,
    pub color: Option<[u8; 3]>,
    pub armor: Option<[u8; 9]>,
    pub ragdoll: Option<&'a rag::Body>,
    pub story: Option<(&'a str, f32)>,
}

#[derive(Clone)]
struct Vertex {
    source: usize,
    uv: [f32; 2],
    t: Vec4,
    p: Vec3,
    n: Vec3,
    weights: [(usize, f32); 4],
}
struct Coat {
    material: Handle<StandardMaterial>,
    fins: Option<Vec<[f32; 4]>>,
}
struct Body {
    style: Appearance,
    bones: Vec<Bone>,
    verts: Vec<Vertex>,
    fur: Option<detail::Fur>,
    morphs: detail::Morphs,
    mesh: Mesh,
    mat: Handle<StandardMaterial>,
    teams: BTreeMap<Dye, Coat>,
    dyes: Option<DyeSource>,
    scale: f32,
}
impl Body {
    fn load(
        path: &Path,
        style: Appearance,
        images: &mut Assets<Image>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Option<Self> {
        let (rig, obj, tex, scale) = (&style.rig, &style.obj, &style.tex, style.scale);
        let source = fs::read_to_string(path.join(format!("Models/Characters/{obj}.obj"))).ok()?;
        let mut pos = Vec::new();
        let mut texcoords = Vec::new();
        let mut faces = Vec::new();
        let mut lo = Vec3::splat(f32::MAX);
        let mut hi = -lo;
        for line in source.lines() {
            let mut tokens = line.split_ascii_whitespace();
            let tag = tokens.next();
            let mut float = || tokens.next()?.parse::<f32>().ok().filter(|x| x.is_finite());
            match tag {
                Some("v") => {
                    let p = vec3(float()?, float()?, float()?);
                    lo = lo.min(p);
                    hi = hi.max(p);
                    pos.push(p);
                }
                Some("vt") => texcoords.push([float()?, 1. - float()?]),
                Some("f") => {
                    for _ in 0..3 {
                        let mut ids = tokens.next()?.split('/');
                        let mut index = || ids.next()?.parse::<usize>().ok()?.checked_sub(1);
                        faces.push((index()?, index()?));
                    }
                }
                _ => {}
            }
        }
        let center = (lo + hi) * 0.5;
        let file = fs::read(path.join(format!("Skeletons/r_{rig}.phxbn"))).ok()?;
        let mut b = Bytes(&file);
        let bones = bones(&mut b)?;
        if file[0] >= 11 && b.u()? != faces.len() {
            return None;
        }
        let mut weights = Bytes(b.take(faces.len() * 16)?);
        let mut verts = Vec::new();
        let mut uv = Vec::new();
        let mut idx = Vec::new();
        let mut lookup = BTreeMap::new();
        let mut normals = vec![Vec3::ZERO; pos.len()];
        for f in faces.as_chunks::<3>().0 {
            let a = *pos.get(f[0].0)?;
            let u = *pos.get(f[1].0)? - a;
            let v = *pos.get(f[2].0)? - a;
            for (i, _) in f {
                normals[*i] += u.cross(v);
            }
        }
        for (p, t) in faces {
            let mut skin = [(0, 0.); 4];
            let mut sum = 0.;
            for influence in &mut skin {
                let w = weights.f()?.max(0.);
                let id = b.f()? as usize;
                if w > 0. && id >= bones.len() {
                    return None;
                }
                *influence = (id.min(bones.len() - 1), w);
                sum += w;
            }
            if sum <= 0. {
                skin[0] = (0, 1.)
            } else {
                for val in &mut skin {
                    val.1 /= sum;
                }
            }
            if let Some(&id) = lookup.get(&(p, t)) {
                idx.push(id);
                continue;
            }
            let id = verts.len() as u32;
            verts.push(Vertex {
                source: p,
                uv: *texcoords.get(t)?,
                t: vec4(1., 0., 0., 1.),
                p: *pos.get(p)? - center,
                n: normals[p].normalize_or_zero(),
                weights: skin,
            });
            uv.push(*texcoords.get(t)?);
            lookup.insert((p, t), id);
            idx.push(id);
        }
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
        mesh.insert_indices(Indices::U32(idx));
        detail::tangents(&mut mesh, &mut verts);
        mesh.enable_raytracing = true;
        let raw = ::image::open(path.join(format!("Textures/Characters/{tex}.tga")))
            .ok()?
            .into_rgba8();
        let fur = style.fins.as_deref().and_then(|fins| {
            detail::Fur::load(path, fins, center, &verts, &raw, images, materials)
        });
        let maps = detail::maps(path, &style.normal, &raw, &mesh, &verts);
        let mut material = StandardMaterial {
            base_color_texture: Some(images.add(camo::skin(detail::image(raw, true)))),
            perceptual_roughness: 0.88,
            ..default()
        };
        if let Some((normal, gloss)) = maps {
            material.normal_map_texture = Some(images.add(normal));
            material.metallic_roughness_texture = Some(images.add(gloss));
            material.perceptual_roughness = 1.;
        }
        let mat = materials.add(material);
        Some(Self {
            morphs: detail::Morphs::load(path, obj, &pos, style.morph.as_deref()),
            style,
            bones,
            verts,
            fur,
            mesh,
            mat,
            teams: default(),
            dyes: None,
            scale,
        })
    }
    fn skin(&self, mesh: &mut Mesh, pose: &[Mat4], offsets: &[Vec3]) -> f32 {
        update_mesh(&self.verts, mesh, pose, offsets)
    }
}
fn update_mesh(verts: &[Vertex], mesh: &mut Mesh, pose: &[Mat4], offsets: &[Vec3]) -> f32 {
    let mut points = Vec::with_capacity(verts.len());
    let mut normals = Vec::with_capacity(verts.len());
    let mut tangents = Vec::with_capacity(verts.len());
    let mut floor = f32::MAX;
    for v in verts {
        let mut p = Vec3::ZERO;
        let mut n = Vec3::ZERO;
        let mut t = Vec3::ZERO;
        let local = v.p + offsets.get(v.source).copied().unwrap_or_default();
        for &(i, w) in &v.weights {
            if w > 0. {
                p += pose[i].transform_point3(local) * w;
                n += pose[i].transform_vector3(v.n) * w;
                t += pose[i].transform_vector3(v.t.truncate()) * w;
            }
        }
        floor = floor.min(p.y);
        points.push(p.to_array());
        n = n.normalize_or_zero();
        normals.push(n.to_array());
        tangents.push(
            (t - n * t.dot(n))
                .normalize_or_zero()
                .extend(v.t.w)
                .to_array(),
        );
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, points);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
    floor
}
// Material and slot are stable progression IDs. Legacy combatants that
// carry a single aggregate rating use the historical eight-piece order.
pub(super) const METAL: [&str; 9] = [
    "breastplate",
    "backplate",
    "helmet",
    "lower_arm",
    "lower_arm",
    "shoulder_b",
    "shoulder_b",
    "hip_plate",
    "hip_plate",
];
pub(super) const CHITIN: [&str; 9] = [
    "chestplate",
    "backplate",
    "helmet",
    "armchunk",
    "armchunk",
    "shoulderblade",
    "shoulderblade",
    "thighpiece",
    "thighpiece",
];
const LEGACY: [usize; 8] = [4, 3, 6, 5, 8, 7, 0, 1];

#[derive(Clone)]
struct Anchor {
    bone: usize,
    weight: f32,
    bind: Mat4,
}
#[derive(Clone)]
struct Plate {
    scale: Vec3,
    anchors: Vec<Anchor>,
}
type Plates = BTreeMap<(u8, usize), Plate>;

fn prefab(file: &Path, last: usize) -> Option<Vec<(String, Plate)>> {
    use quick_xml::{Reader, events::Event};
    let data = fs::read_to_string(file).ok()?;
    let mut reader = Reader::from_str(&data);
    let mut attachments: Vec<Vec<Anchor>> = vec![];
    let mut objects = vec![];
    loop {
        let e = match reader.read_event().ok()? {
            Event::Start(e) | Event::Empty(e) => e,
            Event::Eof => break,
            _ => continue,
        };
        let attr = |name: &str| {
            String::from_utf8(e.try_get_attribute(name).ok()??.value.into_owned()).ok()
        };
        let num = |key: &str| attr(key)?.parse::<f32>().ok().filter(|x| x.is_finite());
        match e.name().as_ref() {
            b"EnvObjectAttachment" => attachments.push(vec![]),
            b"BoneConnect" => {
                let weight = num("num_connections")?;
                if weight <= 0. {
                    continue;
                }
                let bone = attr("bone_id")?
                    .parse::<usize>()
                    .ok()
                    .filter(|i| *i < BASE)?;
                let mut m = [0.; 16];
                for (index, v) in m.iter_mut().enumerate() {
                    *v = num(&format!("m{index}"))?;
                }
                attachments.last_mut()?.push(Anchor {
                    bone,
                    weight,
                    bind: Mat4::from_cols_array(&m),
                });
            }
            b"EnvObject" => {
                let anchors = std::mem::take(attachments.get_mut(objects.len())?);
                objects.push((
                    attr("type_file")?,
                    Plate {
                        scale: vec3(num("s0")?, num("s1")?, num("s2")?),
                        anchors,
                    },
                ));
                if objects.len() > last {
                    break;
                }
            }
            _ => {}
        }
    }
    Some(objects)
}

fn reference(dir: &Path, key: &str) -> Option<Vec<Bone>> {
    let raw = fs::read(dir.join(format!("Skeletons/r_{key}.phxbn"))).ok()?;
    bones(&mut Bytes(&raw))
}

fn plates(dir: &Path) -> Plates {
    let mut out = Plates::new();
    for (tier, file, rig, ratio, order) in [
        (
            3,
            "Objects/lugaru_campaign/turner_armored.xml",
            "turner",
            1.,
            [0, 1, usize::MAX, 2, 3, 5, 7, 10, 11],
        ),
        (
            2,
            "Prefabs/handofouran.xml",
            "male_cat",
            0.96078,
            [3, 4, 0, 7, 7, 1, 2, 9, 10],
        ),
    ] {
        let Some(source) = prefab(&dir.join(file), 11) else {
            continue;
        };
        let Some(ref_bones) = reference(dir, rig) else {
            continue;
        };
        for (slot, index) in order.into_iter().enumerate() {
            let Some((file, piece)) = source.get(index) else {
                continue;
            };
            let name = if tier == 2 { CHITIN[slot] } else { METAL[slot] };
            if piece.anchors.is_empty() || !file.ends_with(&format!("{name}.xml")) {
                continue;
            }
            let mut plate = piece.clone();
            plate.scale /= ratio;
            for a in &mut plate.anchors {
                let local = a.bind.w_axis.truncate() / ratio - ref_bones[a.bone].joint;
                a.bind.w_axis = local.extend(1.);
                // The chitin cuff is originally above the elbow. Move the
                // socket to the forearm and mirror for the opposite side.
                if tier == 2 && matches!(slot, 3 | 4) {
                    // Armchunk's joint offset includes most of the upper
                    // arm. Anchor its centre to the forearm midpoint.
                    a.bind.w_axis = ((ref_bones[9].end - ref_bones[9].joint) * 0.5
                        + vec3(0.015, 0.043, 0.))
                    .extend(1.);
                    a.bone = 9;
                    if slot == 4 {
                        a.bone = 22;
                        mirror(&mut a.bind);
                    }
                }
            }
            if tier == 2 && slot == 4 {
                plate.scale.x *= -1.;
            }
            if tier == 3 {
                out.insert((4, slot), plate.clone());
            }
            out.insert((tier, slot), plate);
        }
    }
    // Head attachment on the common biped rig is bone 31.
    for tier in [3, 4] {
        out.insert(
            (tier, 2),
            Plate {
                scale: Vec3::splat(0.98),
                anchors: vec![Anchor {
                    bone: 31,
                    weight: 1.,
                    bind: Mat4::from_rotation_translation(
                        Quat::from_rotation_x(-0.22),
                        vec3(0., 0.071, 0.073),
                    ),
                }],
            },
        );
    }
    for (first, clip, r, l) in [
        (3, "lower_arm", 22, 9),
        (5, "shoulder", 2, 2),
        (7, "thigh", 47, 40),
    ] {
        if let Some(mut plate) = wood(dir, clip, r) {
            out.insert((1, first + 1), plate.clone());
            plate.anchors[0].bone = l;
            mirror(&mut plate.anchors[0].bind);
            out.insert((1, first), plate);
        }
    }
    out
}
fn mirror(m: &mut Mat4) {
    let flip = Mat4::from_scale(vec3(-1., 1., 1.));
    *m = flip * *m * flip;
}

// A stock guard is an item socket, not an environment attachment. Read
// the first weapon matrix beside the 52 pose matrices in the ANM stream.
fn wood(dir: &Path, clip: &str, bone: usize) -> Option<Plate> {
    let bytes = fs::read(dir.join(format!("Animations/r_misc_right_{clip}.anm"))).ok()?;
    let mut b = Bytes(&bytes);
    if b.u()? != 10 {
        return None;
    }
    b.take(2 + 4 * 4)?;
    let n = b.count()?;
    b.take(4 * n)?;
    if b.count()? != BASE {
        return None;
    }
    let mut matrices = Bytes(b.take(BASE * 64)?);
    matrices.take(bone * 64)?;
    let src = matrices.matrix()?;
    if b.count()? == 0 {
        return None;
    }
    let socket = b.matrix()?;
    let ref_bones = reference(dir, "rig")?;
    let reference = &ref_bones[bone];
    let mid = (reference.end - reference.joint) * 0.5;
    let local = Mat4::from_rotation_translation(reference.axis, mid)
        * src.inverse()
        * socket
        * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2);
    if !local.is_finite() {
        return None;
    }
    Some(Plate {
        scale: Vec3::ONE,
        anchors: vec![Anchor {
            bone,
            weight: 1.,
            bind: local,
        }],
    })
}

impl Plate {
    fn fit(
        &self,
        root: Transform,
        pose: &[Mat4],
        body: &Body,
        race: Race,
        slot: usize,
    ) -> Transform {
        let size = match race {
            Race::Wolf => 1.31,
            Race::Dog => 1.10,
            Race::Mouse => 1.08,
            Race::Cat => 0.96,
            Race::Rabbit => 1.,
        };
        let depth = match (race, slot) {
            (Race::Wolf, 0) => 0.095,
            (Race::Dog, 0) => 0.050,
            (Race::Mouse, 0) => 0.025,
            (Race::Mouse, 1) => -0.025,
            (Race::Cat, 0) => 0.016,
            _ => 0.,
        };
        let mut weight = 0.;
        let mut position = Vec3::ZERO;
        let mut rotation = Quat::IDENTITY;
        for anchor in &self.anchors {
            let i = anchor.bone;
            let offset = anchor.bind.w_axis.truncate();
            let local = body.bones[i].joint + offset * size + Vec3::Z * depth;
            let w = anchor.weight;
            position += pose[i].transform_point3(local) * w;
            weight += w;
            let q = Quat::from_mat4(&(pose[i] * anchor.bind)).normalize();
            rotation = rotation.slerp(q, w / weight);
        }
        root.mul_transform(Transform {
            translation: position / weight,
            rotation,
            scale: self.scale * size,
        })
    }
}

struct Instance {
    fur: Option<detail::Layer>,
    e: Entity,
    race: usize,
    color: Option<Dye>,
    mesh: Handle<Mesh>,
    last: Option<(&'static str, u32)>,
    last_story: String,
    last_heights: [i32; 4],
    last_expression: detail::Expression,
    last_support: bool,
    last_air: Option<(u32, V, u16)>,
    last_gait: Option<(V, V, u32, Action)>,
    last_body: Option<([V; 32], V)>,
    floor: f32,
}
pub struct Grips {
    pub authored: Vec<(&'static str, [u8; 3], Transform)>,
    pub mounted: [Option<Transform>; 4],
    pub blade: Option<Transform>,
    pub hand: Vec3,
    pub offhand: Vec3,
    pub belt: [Vec3; 2],
    pub pelvis: Quat,
    pub armor: Vec<(u8, usize, Transform)>,
}
#[derive(Default)]
pub struct Cast {
    chapter: campaign::Chapter,
    sockets: attachments::Sockets,
    ready: bool,
    rows: Vec<Instance>,
    next: usize,
    bodies: Vec<Option<Body>>,
    costumes: BTreeMap<(usize, &'static str), usize>,
    clips: BTreeMap<&'static str, Clip>,
    reference: Vec<Bone>,
    story: BTreeMap<String, Option<Clip>>,
    grip: Option<Grips>,
    plates: Plates,
}
impl Cast {
    pub fn begin(
        &mut self,
        _: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) {
        self.next = 0;
        if self.ready {
            return;
        }
        self.ready = true;
        let Some(dir) = lichenthrope::scenery::data() else {
            return;
        };
        let Some(reference) = fs::read(dir.join("Skeletons/r_rig.phxbn"))
            .ok()
            .and_then(|raw| bones(&mut Bytes(&raw)))
        else {
            error!(
                "Could not read Overgrowth rig. Set OVERGROWTH_DATA to the installed Data directory."
            );
            return;
        };
        for clip in [
            "combatidle",
            "run5",
            "walk_3",
            "sneakwalk",
            "sneaky_run",
            "sneaky_walk_knife",
            "sneaky_run_knife",
            // Stock attack XML groups use the matching neutral animation.
            "bigdogswordarmstance",
            "bigdogswordarmstancecrouch",
            "bigdogswordarmstancecharge",
            "bigdogswordarmstancesneak",
            "bigdogswordthreat",
            "bigdogswordattackclose",
            "bigdogswordattackover",
            "bigdogswordattackside",
            "haymaker",
            "jab",
            "kickup",
            "kneestrike",
            "knifebackslash",
            "lowkick",
            "rightcross",
            "roundhouse",
            "smallswordslashleft",
            "smallswordthrust",
            "soccerkick",
            "spearslash",
            "spearslashclose",
            "spearstabfar",
            "spinkickright",
            "sweep",
            "sweepkick",
            "thrustkick",
            "thrustpunch",
            "twinkick",
            "upperkick",
            "frontkick",
            "jump",
            "jump_arms",
            "flailfall",
            "roll",
            "combatcrouch",
            "activeblockmedright",
            "actionidle_glance",
            "actionidle_extended",
            "actionidle",
            "knifeslash",
            "knifethrow",
            "legcannon",
            "spearstab",
            "spearsweep",
            "smallswordslashright",
            "rearchoke",
            "rearchokedstance",
            "run5_knife",
            "run5_sword",
            "run_spear",
            "spearrun",
            "spearcrouchstance",
            "spearblockright",
            "spearthrow",
            "woundedidle",
            "sit_cross_legged",
            "sleep",
            "sit_injuredneck",
            "actionidle_knife_threat",
            "actionidle_sword_threat",
            "spearstance",
            "onback",
            "standfromback2",
            "standfromfront",
            "knifeunsheathe",
            "swordunsheathe",
            "blockfronthard",
            "rearchokestance",
            "rearchoked",
            "ledge_hang",
            "ledge_hang_active",
            "ledge_climb_fast",
            "wallrunup",
            "wallrunleft",
            "wallrunright",
        ] {
            if let Some(mut data) =
                Clip::read(&dir.join(format!("Animations/r_{clip}.anm")), &reference)
            {
                // The four flail keys cover the first three quarters of
                // the cycle. Close it so the wrists circle without a pop.
                if clip == "flailfall" && data.frames.last().is_some_and(|f| f.t < 1.) {
                    let mut seam = data.frames[0].clone();
                    seam.t = 1.;
                    data.frames.push(seam);
                }
                self.clips.insert(clip, data);
            } else {
                warn!("Unavailable animation {clip}");
            }
        }
        if let Some(wolf) = self::reference(&dir, "wolf2") {
            for clip in ["w_walk_2", "w_run"] {
                if let Some(data) = Clip::read(&dir.join(format!("Animations/{clip}.anm")), &wolf) {
                    self.clips.insert(clip, data);
                }
            }
        }
        self.sockets = attachments::Sockets::read(&dir);
        self.reference = reference;
        self.plates = plates(&dir);
        if self.plates.len() != 33 {
            warn!("Found {}/33 armor attachment templates", self.plates.len());
        }
        for (i, entry) in ASSETS.iter().enumerate() {
            let body = Body::load(&dir, Appearance::default_for(i), images, materials);
            if body.is_none() {
                error!("Failed to read installed {} mesh, skin or texture", entry.0);
            }
            self.bodies.push(body);
        }
        info!(
            "Loaded {} installed character rigs and {} motion clips",
            self.bodies.iter().flatten().count(),
            self.clips.len()
        );
    }
    pub fn draw(
        &mut self,
        cmd: &mut Commands,
        meshes: &mut Assets<Mesh>,
        a: &Actor,
        mut root: Transform,
        phase: f32,
        context: Context<'_>,
    ) -> bool {
        let (mut armor, mut authored) = self
            .grip
            .take()
            .map(|g| (g.armor, g.authored))
            .unwrap_or_default();
        armor.clear();
        authored.clear();
        let index = context.costume.unwrap_or_else(|| species(a.race));
        let scripted = context.story.filter(|(name, seconds)| {
            a.alive()
                && !name.is_empty()
                && name.len() <= 120
                && seconds.is_finite()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b' '))
        });
        if let Some((key, _)) = scripted
            && !self.story.contains_key(key)
            && !self
                .clips
                .contains_key(key.strip_prefix("r_").unwrap_or(key))
        {
            if self.story.len() >= 64 {
                self.story.clear()
            }
            let clip = lichenthrope::scenery::data().and_then(|dir| {
                let name = format!("{key}.anm");
                let animations = dir.join("Animations").canonicalize().ok()?;
                let path = animations.join(name).canonicalize().ok()?;
                if !path.starts_with(&animations) || path.metadata().ok()?.len() > 4 << 20 {
                    return None;
                }
                Clip::read(&path, &self.reference)
            });
            self.story.insert(key.into(), clip);
        }
        let Some(body) = self.bodies.get(index).and_then(Option::as_ref) else {
            return false;
        };
        let color = context
            .authored
            .map(Dye::Scripted)
            .or_else(|| palette(a, context.color).map(Dye::Team));
        let coat = color.as_ref().and_then(|c| body.teams.get(c));
        let material = coat.map_or(&body.mat, |d| &d.material);
        let fins = coat.and_then(|d| d.fins.as_deref());
        let progress = |frames: f32| 1. - a.cooldown as f32 / frames;
        // Only choose a key from the loaded clip table. A recorded action
        // cannot open arbitrary files or supply floating point simulation state.
        let attack = self
            .clips
            .get_key_value(a.attack_clip.as_str())
            .map(|(&key, _)| key);
        let waking = context.ragdoll.and_then(|b| b.prone).map(|prone| {
            let elapsed = 1. - f32::from(a.stunned.min(rag::STAND)) / f32::from(rag::STAND);
            (
                if prone {
                    "standfromfront"
                } else {
                    "standfromback2"
                },
                elapsed,
            )
        });
        let patrol = patrol_clip(a, context.arena);
        let blade = context.blade || a.gear == Gear::Sword;
        let two_handed = (context.blade || a.gear.two_handed())
            && a.reserve[0] == Gear::Empty
            && context.ragdoll.is_none();
        let (name, t) = match a.action {
            _ if waking.is_some() => waking.unwrap(),
            _ if context.ragdoll.is_some_and(|b| b.age >= 14) => ("combatidle", 0.),
            _ if !a.alive() && context.ragdoll.is_none() => ("onback", 0.),
            _ if a.parkour.grip.is_some() => {
                let g = a.parkour.grip.unwrap();
                if g.mantle != 0 {
                    ("ledge_climb_fast", g.mantle as f32 / 50.)
                } else if a.vel.x != 0 || a.vel.z != 0 {
                    ("ledge_hang_active", 0.)
                } else {
                    ("ledge_hang", 0.)
                }
            }
            _ if a.parkour.wall.is_some() => {
                let normal = world(a.parkour.wall.unwrap());
                let side = world(a.facing).cross(normal).y;
                let clip = if side.abs() < 0.5 {
                    "wallrunup"
                } else if side > 0. {
                    "wallrunright"
                } else {
                    "wallrunleft"
                };
                (
                    clip,
                    (a.parkour.wall_ticks as f32 / (HZ as f32 * 0.52)).fract(),
                )
            }
            // Use the synchronized standing pair for a mobile hold. The
            // struggle clips take both actors to ground and need a shared root.
            _ if a.held_by.is_some() && a.hold_ticks < 20 => {
                ("rearchoked", a.hold_ticks as f32 / 20.)
            }
            _ if a.held_by.is_some() => ("rearchokedstance", 0.),
            // reaction_medfront.xml specifies a full-body recoil. The original
            // pain flinch is an additive layer and starts in the bind pose.
            _ if a.stunned > 0 && a.held_by.is_none() && a.alive() && context.ragdoll.is_none() => {
                let elapsed = 1. - a.stunned.min(15) as f32 / 15.;
                ("blockfronthard", 0.12 + elapsed * 0.58)
            }
            Action::Idle if patrol.is_some() => (patrol.unwrap(), 0.),
            Action::Swap => (
                if a.gear == Gear::Dagger {
                    "knifeunsheathe"
                } else {
                    "swordunsheathe"
                },
                progress(24.),
            ),
            Action::Drop => ("actionidle", 0.),
            Action::Interact => ("actionidle_glance", -1.),
            Action::Strike if attack.is_some() && a.attack_duration > 0 => {
                (attack.unwrap(), progress(f32::from(a.attack_duration)))
            }
            Action::Strike if !a.grounded => ("legcannon", progress(66.)),
            Action::Strike => (
                match a.gear {
                    Gear::Empty => "frontkick",
                    Gear::Dagger => "knifeslash",
                    Gear::Staff => "spearsweep",
                    Gear::Spear => "spearstab",
                    Gear::Sword => "smallswordslashright",
                },
                progress(45.),
            ),
            Action::Crouch if blade && two_handed => (
                if a.vel.flat() == V::ZERO {
                    "bigdogswordarmstancecrouch"
                } else {
                    "bigdogswordarmstancesneak"
                },
                0.,
            ),
            Action::Guard if blade && two_handed => ("bigdogswordthreat", 0.),
            Action::Crouch if two_handed => ("spearcrouchstance", 0.),
            Action::Guard if two_handed => ("spearblockright", 0.),
            Action::Throw if two_handed && !blade => ("spearthrow", progress(40.)),
            Action::Crouch => ("combatcrouch", 0.),
            Action::Guard => ("activeblockmedright", 1.),
            Action::Dodge => ("roll", progress(54.)),
            Action::Grab if a.cooldown == 0 => ("rearchokestance", 0.),
            Action::Grab => ("rearchoke", progress(20.)),
            Action::Throw => ("knifethrow", progress(40.)),
            _ if !a.grounded => ("jump", 0.),
            _ if blade && two_handed => (
                if a.vel.flat() == V::ZERO {
                    "bigdogswordarmstance"
                } else {
                    "bigdogswordarmstancecharge"
                },
                0.,
            ),
            _ if a.vel.x != 0 || a.vel.z != 0 => (
                match a.gear {
                    Gear::Dagger => "run5_knife",
                    Gear::Staff | Gear::Spear => "spearrun",
                    Gear::Sword => "run5_sword",
                    _ => "run5",
                },
                -1.,
            ),
            _ => (
                match a.gear {
                    Gear::Dagger => "actionidle_knife_threat",
                    Gear::Sword => "actionidle_sword_threat",
                    Gear::Spear | Gear::Staff => "spearstance",
                    _ if a.hp < a.max_hp / 3 => "woundedidle",
                    _ => "actionidle_extended",
                },
                -1.,
            ),
        };
        let Some(clip) = self
            .clips
            .get(name)
            .or_else(|| self.clips.get("combatidle"))
        else {
            return false;
        };
        let (clip, t, story_key) = scripted
            .and_then(|(key, seconds)| {
                let custom = self
                    .clips
                    .get(key.strip_prefix("r_").unwrap_or(key))
                    .or_else(|| self.story.get(key)?.as_ref())?;
                Some((custom, seconds.max(0.) / custom.seconds, key))
            })
            .unwrap_or((clip, t, ""));
        let progress = if clip.frames.len() == 1 {
            0.
        } else if name == "spearrun" && story_key.is_empty() {
            rag::stride(a, false) as f32 / M as f32
        } else if t < 0. {
            (phase * if name.starts_with("run") { 2. } else { 1. } / clip.seconds).fract()
        } else {
            t.clamp(0., 1.)
        };
        // The aerial follow-through is valid only before landing. Blend
        // rotations first, then reconstruct joint positions at fixed lengths.
        let landed = name == "legcannon" && a.grounded && progress > 0.30;
        let free_air = name == "jump" && story_key.is_empty();
        let mut pose = if free_air {
            air_pose(a, context.arena, body, &self.clips, clip, phase)
        } else if landed {
            let x = ((progress - 0.30) / 0.36).min(1.);
            let weight = x * x * (3. - 2. * x);
            clip.blend(
                progress,
                &body.bones,
                self.clips
                    .get("combatcrouch")
                    .map(|stance| (stance, 0., weight)),
            )
        } else {
            clip.pose(progress, &body.bones)
        };
        let stepping = a.vel.flat() != V::ZERO
            && a.grounded
            && a.parkour.grip.is_none()
            && a.stunned == 0
            && a.held_by.is_none()
            && context.ragdoll.is_none()
            && context.story.is_none()
            && matches!(
                a.action,
                Action::Idle | Action::Crouch | Action::Guard | Action::Jump | Action::Interact
            );
        if stepping && let Some(walk) = gait(a, &self.clips, &body.bones, body.scale) {
            // The synchronized running clip for pole weapons has foot
            // contacts but no keyed grip. Keep its legs and use the
            // matching upper-body layer with a full ANM item track.
            if matches!(a.action, Action::Guard | Action::Interact)
                || (two_handed
                    && (name.starts_with("bigdogsword")
                        || matches!(name, "spearrun" | "spearcrouchstance")))
            {
                let delta = pose[0].transform_point3(body.bones[1].joint)
                    - walk[0].transform_point3(body.bones[1].joint);
                for (dst, src) in pose[38..].iter_mut().zip(&walk[38..]) {
                    *dst = Mat4::from_translation(delta) * *src;
                }
            } else {
                pose = walk
            }
        }
        let mount_key = if story_key.is_empty() {
            name
        } else {
            story_key.trim_start_matches("r_")
        };
        let grip_ik =
            two_handed && (mount_key.starts_with("spear") || mount_key.starts_with("bigdogsword"));
        if grip_ik {
            clip.align_support(progress, &mut pose, &body.bones, &self.reference);
        }
        let heights = context
            .arena
            .filter(|_| {
                a.grounded
                    && a.alive()
                    && a.parkour.grip.is_none()
                    && context.ragdoll.is_none()
                    && context.story.is_none()
                    && patrol.is_none()
                    && !matches!(a.action, Action::Dodge | Action::Grab | Action::Strike)
            })
            .map_or([0; 4], |arena| support(arena, a, root, body, &pose));
        let floor_offset = plant(&mut pose, &body.bones, heights, body.scale);
        let falling = context.ragdoll.map(|fall| {
            let blend = articulate(
                &mut pose,
                &body.bones,
                fall,
                root.rotation,
                waking.map_or(0., |(_, x)| x),
            );
            let pelvis = pose[0].transform_point3(body.bones[1].joint);
            let origin = world(fall.joints[rag::PELVIS])
                - root.rotation * (pelvis * root.scale * body.scale);
            (origin, blend)
        });
        let instance = if let Some(row) = self.rows.get_mut(self.next) {
            if row.race != index || row.color != color {
                if let Some(layer) = row.fur.take() {
                    cmd.entity(layer.entity).despawn();
                }
                row.fur = body.fur.as_ref().map(|fur| fur.spawn(cmd, meshes, fins));
                row.color = color;
                row.race = index;
                row.last = None;
                row.mesh = meshes.add(body.mesh.clone());
                cmd.entity(row.e)
                    .insert((Mesh3d(row.mesh.clone()), MeshMaterial3d(material.clone())));
            }
            row
        } else {
            let mesh = meshes.add(body.mesh.clone());
            let e = cmd
                .spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    root,
                    Visibility::Visible,
                ))
                .id();
            self.rows.push(Instance {
                fur: body.fur.as_ref().map(|fur| fur.spawn(cmd, meshes, fins)),
                e,
                race: index,
                color,
                mesh,
                last: None,
                last_story: String::new(),
                last_heights: [0; 4],
                last_support: false,
                last_air: None,
                last_gait: None,
                last_expression: [0; 5],
                last_body: None,
                floor: 0.,
            });
            self.rows.last_mut().unwrap()
        };
        self.next += 1;
        // Avoid CPU skinning, GPU uploads and RT acceleration structure rebuilds on static poses.
        let key = (
            if landed { "legcannon_landed" } else { name },
            progress.to_bits(),
        );
        let mut expression = detail::expression(clip.shapes(progress), a, phase, context.speaking);
        if grip_ik && a.alive() && a.stunned == 0 {
            // Follow keyed finger release during throws and wide swings.
            expression[..2].copy_from_slice(&clip.shapes(progress)[..2]);
        }
        if (name == "sleep" && story_key.is_empty()) || story_key == "r_sleep" {
            expression[2..4].fill(255);
        }
        let air = free_air.then_some((phase.to_bits(), a.pos, a.jump_fuel));
        let stride = (stepping || free_air).then_some((a.vel, a.facing, a.gait, a.action));
        let physical = context.ragdoll.map(|body| (body.joints, a.facing));
        if instance.last_air != air
            || instance.last != Some(key)
            || instance.last_expression != expression
            || instance.last_support != grip_ik
            || instance.last_gait != stride
            || instance.last_heights != heights
            || instance.last_story != story_key
            || instance.last_body != physical
            || falling.is_some_and(|(_, w)| w < 1.)
        {
            instance.last_expression = expression;
            let offsets = body.morphs.apply(expression);
            instance.last_support = grip_ik;
            instance.last_air = air;
            instance.last_gait = stride;
            instance.last_body = physical;
            instance.last_heights = heights;
            if instance.last_story != story_key {
                story_key.clone_into(&mut instance.last_story);
            }
            if let (Some(fur), Some(layer)) = (&body.fur, &instance.fur) {
                fur.skin(&mut meshes.get_mut(&layer.mesh).unwrap(), &pose, &offsets);
            }
            instance.floor = body.skin(
                &mut meshes.get_mut(&instance.mesh).unwrap(),
                &pose,
                &offsets,
            );
            instance.last = Some(key);
        }
        let floor = instance.floor;
        root.scale *= body.scale;
        root.translation += root.rotation * Vec3::Y * (floor_offset - floor * root.scale.y);
        if let Some((origin, weight)) = falling {
            root.translation = root.translation.lerp(origin, weight);
        } else if let Some(g) = a.parkour.grip {
            // Animated hanging hands should meet the same authored ledge
            // that the fixed-point solver selected, even on small species.
            let left = pose[11].transform_point3(body.bones[12].joint);
            let right = pose[24].transform_point3(body.bones[25].joint);
            let hands = root.transform_point((left + right) * 0.5);
            let fade = 1. - (g.mantle as f32 / 30.).clamp(0., 1.);
            let delta = world(g.edge) - hands;
            root.translation +=
                (Vec3::Y * delta.y + world(g.normal) * delta.dot(world(g.normal))) * fade;
        }
        cmd.entity(instance.e).insert(root);
        if let Some(layer) = &instance.fur {
            cmd.entity(layer.entity).insert(root);
        }
        // The common skeleton shares the palm and pelvis bone numbers.
        // Anchors are sampled after retargeting, scaling and foot placement.
        let point = |bone: usize, p: Vec3| root.transform_point(pose[bone].transform_point3(p));
        let mut add = |tier: u8, slot: usize| {
            if let Some(plate) = self.plates.get(&(tier, slot)) {
                armor.push((tier, slot, plate.fit(root, &pose, body, a.race, slot)));
            }
        };
        let equipped = self.chapter.equipment(context.actor, a.race);
        for piece in equipped {
            if context.armor.is_none_or(|slots| slots[piece.slot] == 0) {
                authored.push((piece.name, piece.color, piece.fit(root, &pose)));
            }
        }
        if let Some(slots) = context.armor {
            for (slot, tier) in slots.into_iter().enumerate() {
                add(tier, slot)
            }
        } else if equipped.is_empty() {
            for &slot in LEGACY.iter().take(usize::from(a.armor / 10)) {
                add(3, slot)
            }
        }
        let item_pose = attachments::Pose {
            root,
            bones: &body.bones,
            skin: &pose,
            authored: if context.ragdoll.is_none() {
                clip.socket(progress)
            } else {
                None
            },
        };
        let owned = [a.gear, a.reserve[0], a.reserve[1], a.reserve[2]];
        self.grip = Some(Grips {
            authored,
            mounted: std::array::from_fn(|slot| self.mounted(&item_pose, owned[slot], slot)),
            blade: self.mounted(&item_pose, Gear::Sword, 0),
            hand: point(24, body.bones[25].joint),
            offhand: point(11, body.bones[12].joint),
            belt: [-1., 1.]
                .map(|side| point(0, body.bones[0].joint + vec3(0.17 * side, 0.055, -0.035))),
            pelvis: root.rotation * Quat::from_mat4(&pose[0]),
            armor,
        });
        true
    }
    pub fn grip(&self) -> Option<&Grips> {
        self.grip.as_ref()
    }
    pub fn finish(&mut self, cmd: &mut Commands) {
        for row in self.rows.drain(self.next..) {
            cmd.entity(row.e).despawn();
            if let Some(layer) = row.fur {
                cmd.entity(layer.entity).despawn();
            }
        }
        // Release CPU source textures when this model leaves the scene.
        // Baked materials are independent GPU assets.
        for (i, body) in self.bodies.iter_mut().enumerate() {
            if let Some(b) = body
                && b.dyes.is_some()
                && !self.rows.iter().any(|row| row.race == i)
            {
                b.dyes = None;
            }
        }
    }
}

// Cloth and rope masks are authored alongside the character's diffuse map.
// Keep a bounded set of variants per species and retain the untinted model
// in menus. The selected material is local presentation only.
const TEAM_COLORS: [[u8; 3]; 8] = [
    [44, 186, 238],
    [241, 48, 34],
    [174, 91, 245],
    [83, 213, 73],
    [254, 163, 35],
    [238, 72, 171],
    [70, 231, 184],
    [243, 221, 85],
];

fn species(race: Race) -> usize {
    match race {
        Race::Rabbit => 1,
        Race::Mouse => 0,
        Race::Cat => 2,
        Race::Dog => 3,
        Race::Wolf => 4,
    }
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Dye {
    Team([u8; 3]),
    Scripted(campaign::Palette),
}
// A chapter often has many differently dyed instances of one model.
// Decode the source pair once, retaining only a bounded working resolution.
struct DyeSource {
    texture: ::image::RgbaImage,
    mask: ::image::RgbaImage,
    channels: u8,
}
impl DyeSource {
    fn load(style: &Appearance) -> Option<Self> {
        let root = lichenthrope::scenery::data()?.join("Textures/Characters");
        let (name, channels) = style.mask.as_ref()?;
        let read = |name: &str| {
            let raw = ::image::open(root.join(format!("{name}.tga"))).ok()?;
            let scaled = if raw.width().max(raw.height()) > 1024 {
                raw.resize(1024, 1024, ::image::imageops::FilterType::Nearest)
            } else {
                raw
            };
            Some(scaled.into_rgba8())
        };
        Some(Self {
            texture: read(&style.tex)?,
            mask: read(name)?,
            channels: *channels,
        })
    }
    fn bake(&self, dye: Dye) -> Option<Image> {
        let Self {
            texture,
            mask,
            channels,
        } = self;
        let side = texture.width().min(if matches!(dye, Dye::Scripted(_)) {
            512
        } else {
            1024
        });
        let gamma: [u8; 256] =
            std::array::from_fn(|i| ((i as f32 / 255.).powf(1. / 2.2) * 255.).round() as u8);
        let height = (side * texture.height() / texture.width()).max(1);
        let mut pixels = vec![0u8; (side * height * 4) as usize];
        use rayon::prelude::*;
        pixels
            .par_chunks_mut(side as usize * 4)
            .enumerate()
            .for_each(|(y, row)| {
                for (x, dst) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    let read = |img: &::image::RgbaImage| {
                        img.get_pixel(
                            x as u32 * img.width() / side,
                            y as u32 * img.height() / height,
                        )
                        .0
                    };
                    let src = read(texture);
                    let sample = read(mask);
                    if let Dye::Scripted(colors) = dye {
                        // Installed mask RGBA channels are independent palette
                        // weights. Unmasked texels use the fifth color.
                        for channel in 0..3 {
                            let base = i32::from(colors[4][channel]);
                            let mut value = base * 255;
                            for i in 0..4 {
                                value +=
                                    i32::from(sample[i]) * (i32::from(colors[i][channel]) - base);
                            }
                            let tone = gamma[(value / 255).clamp(0, 255) as usize];
                            dst[channel] = (u16::from(src[channel]) * u16::from(tone) / 255) as u8;
                        }
                        dst[3] = src[3];
                        continue;
                    }
                    let Dye::Team(color) = dye else {
                        unreachable!()
                    };
                    let strength = (0..3)
                        .filter(|i| channels & (1 << i) != 0)
                        .map(|i| sample[i])
                        .max()
                        .unwrap_or_default();
                    let shade = (src[0] as u32 + 2 * src[1] as u32 + src[2] as u32) / 4;
                    let weight = strength as u32;
                    for k in 0..3 {
                        let target = ((shade + 24) * color[k] as u32 / 154).min(255);
                        dst[k] = ((src[k] as u32 * (255 - weight) + target * weight) / 255) as u8;
                    }
                    dst[3] = src[3];
                }
            });
        let img = ::image::RgbaImage::from_raw(side, height, pixels)?;
        Some(Image::from_dynamic(
            ::image::DynamicImage::ImageRgba8(img),
            true,
            RenderAssetUsages::RENDER_WORLD,
        ))
    }
}
fn palette(a: &Actor, color: Option<[u8; 3]>) -> Option<[u8; 3]> {
    color.or_else(|| (a.team != 0).then(|| TEAM_COLORS[(a.team as usize - 1) % TEAM_COLORS.len()]))
}
impl Cast {
    fn outfit(
        &mut self,
        index: usize,
        tint: Option<Dye>,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) {
        let Some(color) = tint else {
            return;
        };
        let Some(body) = self.bodies.get_mut(index).and_then(Option::as_mut) else {
            return;
        };
        body.teams.entry(color).or_insert_with(|| {
            let mut mat = materials.get(&body.mat).cloned().unwrap_or_default();
            if body.dyes.is_none() {
                body.dyes = DyeSource::load(&body.style);
            }
            let painted = body.dyes.as_ref().and_then(|dye| dye.bake(color));
            let mut fins = None;
            if let Some(image) = painted {
                fins = body.fur.as_ref().and_then(|f| f.paint(&image));
                mat.base_color_texture = Some(images.add(camo::skin(image)));
            } else if let Dye::Team(color) = color {
                // Some species have no authored cloth mask. Use a softer
                // coat tint without replacing their markings.
                let [r, g, b] = color.map(|v| 0.26 + 0.93 * v as f32 / 255.);
                mat.base_color = Color::linear_rgb(r, g, b);
                fins = body.fur.as_ref().and_then(|f| f.tint([r, g, b]));
            }
            Coat {
                material: materials.add(mat),
                fins,
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires a local Overgrowth installation"]
    fn installed_jump_balances_then_blends_into_turners_running_stride() {
        let mut cast = Cast::default();
        cast.begin(
            &mut Assets::default(),
            &mut Assets::default(),
            &mut Assets::default(),
        );
        let body = cast.bodies[species(Race::Rabbit)].as_ref().unwrap();
        let map = Arena::training();
        // White Flags at tick 3810. A held jump is coming down at about
        // 8 m/s, nine ticks from touching the grass.
        let mut a = Actor::new(1, false, V::new(0, 2500, 0), Race::Rabbit);
        a.facing = V::new(-M, 0, 0);
        a.gait = 114702;
        a.grounded = false;
        a.vel = V::new(-300, -278, 2);
        a.action = Action::Jump;
        let sample = |a: &Actor, phase| {
            air_pose(a, Some(&map), body, &cast.clips, &cast.clips["jump"], phase)
        };
        let cycle = cast.clips["flailfall"].seconds;
        let mut high = a.clone();
        high.pos.y = 4 * M;
        let begin = sample(&high, cycle + 0.0001);
        let end = sample(&high, cycle - 0.0001);
        for i in [11, 24] {
            assert!(begin[i].abs_diff_eq(end[i], 0.01));
        }
        let phase = 3810. / HZ as f32 + 0.356;
        let pose = sample(&a, phase);
        let palms = |pose: &[Mat4]| [11, 24].map(|k| pose[k].transform_point3(body.bones[k].end));
        let [left, right] = palms(&pose);
        assert!((left.x - right.x).abs() < 0.95, "{left:?} {right:?}");
        let other = sample(&a, phase + 0.23);
        assert!(left.distance(palms(&other)[0]) > 0.015);
        assert_eq!(pose, sample(&a, phase));
        for (i, b) in body.bones.iter().enumerate().skip(1) {
            assert!(
                pose[i]
                    .transform_point3(b.joint)
                    .abs_diff_eq(pose[b.parent].transform_point3(b.joint), 0.0001)
            );
        }
        a.pos.y = 0;
        let landed = sample(&a, phase);
        let run = gait(&a, &cast.clips, &body.bones, body.scale).unwrap();
        for (x, y) in palms(&landed).into_iter().zip(palms(&run)) {
            assert!(x.abs_diff_eq(y, 0.0001), "{x:?} vs {y:?}");
        }
    }

    #[test]
    #[ignore = "requires a local Overgrowth installation"]
    fn installed_leg_ik_and_ragdolls_preserve_limb_connections() {
        let mut cast = Cast::default();
        cast.begin(
            &mut Assets::default(),
            &mut Assets::default(),
            &mut Assets::default(),
        );
        let mut state = Snapshot::new(Mode::Deathmatch, 1, Arena::training());
        state.arena.rigs = lichenthrope::scenery::default_arena().unwrap().rigs;
        for race in [Race::Mouse, Race::Rabbit, Race::Cat, Race::Dog, Race::Wolf] {
            let body = cast.bodies[species(race)].as_ref().unwrap();
            let bones = &body.bones;
            let mut a = Actor::new(1, false, V::ZERO, race);
            a.hp = 0;
            state.actors.insert(1, a);
            rag::advance(&mut state, true, false);
            for _ in 0..150 {
                rag::advance(&mut state, false, false);
            }
            let check = |pose: &[Mat4]| {
                for (i, b) in bones.iter().enumerate().skip(1) {
                    let point = pose[i].transform_point3(b.joint);
                    assert!(
                        point.abs_diff_eq(pose[b.parent].transform_point3(b.joint), 0.001),
                        "{race:?} {i}"
                    );
                    assert!(
                        pose[i].determinant().is_finite()
                            && (pose[i].determinant() - 1.).abs() < 0.002
                    );
                }
            };
            let mut moving = Actor::new(1, false, V::ZERO, race);
            for action in [Action::Idle, Action::Crouch] {
                moving.action = action;
                for speed in [-275, -80, 80, 190, 275] {
                    moving.vel = V::new(20, 0, speed);
                    moving.gait = 5 * M as u32;
                    let pose = gait(&moving, &cast.clips, bones, body.scale).unwrap();
                    check(&pose);
                }
            }
            for name in ["actionidle_extended", "combatcrouch", "run5"] {
                let pose = cast.clips[name].pose(0.3, bones);
                let mut planted = pose.clone();
                let floor = plant(&mut planted, bones, [M / 6, M / 6 + 30, 0, 0], body.scale);
                check(&planted);
                assert!(floor.is_finite());
                assert!(planted[46].abs_diff_eq(pose[46], 0.001));
                if name == "actionidle_extended" {
                    let y = |p: &[Mat4]| p[44].transform_point3(bones[44].joint).y;
                    assert!(y(&planted) > y(&pose) + 0.05, "{race:?}");
                }
                for w in [0., 0.15, 0.72, 1.] {
                    let mut fall = pose.clone();
                    articulate(&mut fall, bones, &state.ragdolls[&1], Quat::IDENTITY, w);
                    check(&fall);
                    if w == 0. && name == "run5" {
                        let mut mesh = body.mesh.clone();
                        let physics = &state.ragdolls[&1];
                        let low = body.skin(&mut mesh, &fall, &[]);
                        let origin = world(physics.joints[0])
                            - body.scale * fall[0].transform_point3(bones[1].joint);
                        let floor = low * body.scale + origin.y;
                        assert!(floor.abs() < 0.075, "{race:?} skinned floor {floor}");
                        for (i, j) in [
                            (1, 1),
                            (2, 2),
                            (30, 3),
                            (31, 4),
                            (34, 23),
                            (37, 24),
                            (13, 8),
                            (44, 13),
                        ] {
                            let end = origin + body.scale * fall[i].transform_point3(bones[i].end);
                            assert!(
                                end.distance(world(physics.joints[j])) < 0.025,
                                "{race:?} link {j} bone {i}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn authored_patrol_pose_only_while_waiting_undisturbed() {
        use lichenthrope::model::{PathPoint, Patrol};
        let mut a = Actor::new(1, true, V::ZERO, Race::Rabbit);
        let mut arena = Arena::training();
        a.patrol = Some(Patrol {
            point: 3,
            waiting: Some(5),
            ..default()
        });
        for (pose, clip) in [
            (PatrolPose::Stand, None),
            (PatrolPose::Sit, Some("sit_cross_legged")),
            (PatrolPose::Wounded, Some("sit_injuredneck")),
            (PatrolPose::Sleep, Some("sleep")),
        ] {
            arena.paths.insert(3, PathPoint { pose, ..default() });
            assert_eq!(patrol_clip(&a, Some(&arena)), clip);
        }
        a.stunned = 3;
        assert!(patrol_clip(&a, Some(&arena)).is_none());
        a.stunned = 0;
        a.patrol.as_mut().unwrap().waiting = None;
        assert!(patrol_clip(&a, Some(&arena)).is_none());
    }

    #[test]
    fn truncated_character_data_is_rejected() {
        for n in 0..64 {
            assert!(bones(&mut Bytes(&[0; 64][..n])).is_none());
        }
    }

    #[test]
    #[ignore = "requires a local Overgrowth installation"]
    fn installed_rigs_animate() {
        let mut cast = Cast::default();
        let mut materials = Assets::default();
        cast.begin(
            &mut Assets::default(),
            &mut materials,
            &mut Assets::default(),
        );
        assert_eq!(cast.clips["jab"].shapes(0.5)[..2], [255, 255]);
        assert_eq!(cast.bodies.len(), ASSETS.len());
        assert_eq!(cast.clips.len(), 84);
        let bones = &cast.bodies[1].as_ref().unwrap().bones;
        let spear = &cast.clips["spearstance"];
        let skin = spear.pose(0., bones);
        let test = attachments::Pose {
            root: Transform::IDENTITY,
            bones,
            skin: &skin,
            authored: spear.socket(0.),
        };
        assert!(test.authored.is_some());
        let palm = skin[24].transform_point3(bones[25].joint);
        for gear in [Gear::Spear, Gear::Sword, Gear::Staff, Gear::Dagger] {
            let held = cast.mounted(&test, gear, 0).unwrap();
            assert!(held.translation.distance(palm) < 0.35, "{gear:?}");
            let rotated = attachments::Pose {
                root: Transform::from_rotation(Quat::from_rotation_y(1.)),
                ..test
            };
            let after = cast.mounted(&rotated, gear, 0).unwrap();
            assert!(
                rotated
                    .root
                    .transform_point(held.translation)
                    .abs_diff_eq(after.translation, 0.001)
            );
            assert!(
                after
                    .rotation
                    .dot(rotated.root.rotation * held.rotation)
                    .abs()
                    > 0.999
            );
        }
        let belt = [2, 3].map(|slot| cast.mounted(&test, Gear::Dagger, slot).unwrap());
        assert!(belt[0].translation.distance(belt[1].translation) > 0.18);
        assert!(cast.mounted(&test, Gear::Empty, 0).is_none());
        let air = &cast.clips["legcannon"];
        let land = &cast.clips["combatcrouch"];
        for w in [0., 0.5, 1.] {
            let pose = air.blend(0.8, bones, Some((land, 0., w)));
            let target = if w == 0. {
                air.pose(0.8, bones)
            } else {
                land.pose(0., bones)
            };
            for (i, bone) in bones.iter().enumerate().skip(1) {
                let joint = pose[i].transform_point3(bone.joint);
                assert!(joint.abs_diff_eq(pose[bone.parent].transform_point3(bone.joint), 0.0001));
                if w != 0.5 {
                    assert!(pose[i].abs_diff_eq(target[i], 0.0001));
                }
            }
        }
        let arena = lichenthrope::scenery::default_arena().unwrap();
        assert!(!arena.attacks.is_empty());
        for action in arena.attacks {
            assert!(
                cast.clips.contains_key(action.clip.as_str()),
                "missing ANM for {}",
                action.name
            );
            let file = lichenthrope::scenery::data()
                .unwrap()
                .join(format!("Animations/r_{}.anm", action.clip));
            assert_eq!(
                lichenthrope::animation::timing(&file),
                Some((action.impact, action.duration)),
                "{}",
                action.name
            );
        }
        for (i, body) in cast.bodies.iter().enumerate() {
            let body = body.as_ref().unwrap();
            let mat = materials.get(&body.mat).unwrap();
            assert!(mat.normal_map_texture.is_some() && mat.metallic_roughness_texture.is_some());
            assert_eq!(body.fur.is_some(), matches!(i, 0 | 1 | 4));
            if let Some(fur) = &body.fur {
                let coat = detail::image(
                    ::image::RgbaImage::from_pixel(4, 4, ::image::Rgba([255, 0, 0, 17])),
                    true,
                );
                let colors = fur.paint(&coat).unwrap();
                assert!(!colors.is_empty());
                assert!(colors.iter().all(|&c| c == [1., 0., 0., 1.]));
                let tinted = fur.tint([0., 1., 1.]).unwrap();
                assert_eq!(colors.len(), tinted.len());
                assert!(tinted.iter().all(|c| c[0] == 0. && c[3] == 1.));
            }
            if i == species(Race::Rabbit) {
                for expression in [
                    [255, 0, 0, 0, 0],
                    [0, 255, 0, 0, 0],
                    [0, 0, 255, 255, 0],
                    [0, 0, 0, 0, 255],
                ] {
                    assert!(
                        body.morphs
                            .apply(expression)
                            .iter()
                            .any(|d| d.length() > 0.005)
                    );
                }
            }
            for (name, clip) in &cast.clips {
                let pose = clip.pose(0.5, &body.bones);
                let mut mesh = body.mesh.clone();
                let floor = body.skin(&mut mesh, &pose, &[]);
                assert!((-2.0..1.0).contains(&floor), "{} {name}", ASSETS[i].0);
                assert_eq!(mesh.count_vertices(), body.verts.len());
                assert!(pose.iter().all(Mat4::is_finite));
            }
        }
    }
}
