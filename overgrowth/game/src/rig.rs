// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Physical rig derived from Graphics/skeleton.cpp. Bind pose geometry
//! and live body state are distinct. Joint updates follow skeleton order
//! even when separate characters evaluate twist in parallel.

use crate::movement::affine::inverse_view;
use crate::movement::rotation::relative_rotation;
use crate::movement::{BoneTransform, Quaternion, Vec3};

use std::collections::BTreeMap;
use std::ffi::CStr;
pub mod draw;
pub mod ik;
pub mod morph;

type Matrix = [f32; 16];

use crate::movement::affine::{point, product, swap_axes, translated};

pub(crate) fn chain_member(parents: &[i32], mut bone: i32, depth: i32) -> Option<usize> {
    if depth as usize > parents.len() && depth > 0 {
        return None;
    }
    for _ in 0..depth {
        bone = *parents.get(bone as usize)?;
    }
    (bone >= 0 && (bone as usize) < parents.len()).then_some(bone as usize)
}

#[derive(Clone, Copy)]
pub(crate) struct Chain {
    pub tip: i32,
    pub length: i32,
}

#[derive(Clone, Copy)]
pub(crate) struct ShapeSource {
    pub scale: Vec3,
    pub location: Vec3,
    pub rotation: Quaternion,
}

pub(crate) struct Shape {
    pub kind: Kind,
    pub radius: f32,
    pub scale: Vec3,
    pub location: Vec3,
    pub rotation: Quaternion,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Kind {
    Sphere,
    Capsule,
    Box,
}

pub(crate) struct Asset<'a> {
    pub parents: &'a [i32],
    pub symmetry: &'a [i32],
    pub center: Vec3,
    pub scale: f32,
    pub custom: bool,
}

fn parse_label(
    label: &[u8],
    parents: &[i32],
    find: impl Fn(&CStr) -> Chain,
) -> Option<(usize, Kind, bool)> {
    let text = label.to_ascii_lowercase();
    let (mut side, mut part, mut kind, mut mirror) = (None, None, None, false);
    for token in text.split(|&b| b == b' ' || b == 0) {
        match token {
            b"l" => side = Some(0),
            b"r" => side = Some(1),
            b"m" => mirror = true,
            b"capsule" => kind = Some(Kind::Capsule),
            b"sphere" => kind = Some(Kind::Sphere),
            b"box" => kind = Some(Kind::Box),
            b"eartip"
            | b"earbase"
            | b"head"
            | b"chest"
            | b"upperarm"
            | b"forearm"
            | b"abdomen"
            | b"hip"
            | b"thigh"
            | b"shin"
            | b"foot"
            | [b't', b'a', b'i', b'l', b'1'..=b'6'] => part = Some(token),
            _ => {}
        }
    }
    let pair = |left: &'static CStr, right: &'static CStr| Some([left, right][side?]);
    let (name, depth) = match part? {
        b"eartip" => (pair(c"leftear", c"rightear")?, 0),
        b"earbase" => (pair(c"leftear", c"rightear")?, 1),
        b"upperarm" => (pair(c"leftarm", c"rightarm")?, 5),
        b"forearm" => (pair(c"leftarm", c"rightarm")?, 3),
        b"head" => (c"head", 0),
        b"chest" => (c"torso", 0),
        b"abdomen" => (c"torso", 1),
        b"hip" => (c"torso", 2),
        b"thigh" => (pair(c"left_leg", c"right_leg")?, 5),
        b"shin" => (pair(c"left_leg", c"right_leg")?, 3),
        b"foot" => (pair(c"left_leg", c"right_leg")?, 1),
        [b't', b'a', b'i', b'l', n] => (c"tail", -i32::from(n - b'0')),
        _ => return None,
    };
    let chain = find(name);
    // Tail indices count from the root, all other chains from the tip.
    let steps = if depth < 0 {
        chain.length.saturating_add(depth)
    } else {
        depth
    };
    Some((chain_member(parents, chain.tip, steps)?, kind?, mirror))
}

impl ShapeSource {
    fn mirrored(mut self) -> Self {
        self.location.0 = -self.location.0;
        self.rotation.axis.2 = -self.rotation.axis.2;
        self.rotation.w = -self.rotation.w;
        self
    }
    fn center(self, model_center: Vec3, scale: f32) -> Vec3 {
        let Vec3(x, y, z) = self.location;
        (Vec3(x, z, -y) - model_center) * scale
    }
    fn volume(self, kind: Kind, scale: f32) -> f32 {
        // The source uses 3.1417, pow(float,int) promoted to double, and
        // an *unscaled* half-length in the cylinder volume. These affect COM.
        const PI: f32 = 3.1417;
        let Vec3(x, y, z) = self.scale * scale;
        match kind {
            Kind::Capsule => {
                let r = f64::from(x);
                let sphere = (f64::from(4.0 / 3.0 * PI) * libm::pow(r, 3.0)) as f32;
                let cylinder = (f64::from(PI) * (r * r) * f64::from(self.scale.2) * 2.0) as f32;
                sphere + cylinder
            }
            Kind::Sphere => 4.0 / 3.0 * PI * x * y * z,
            Kind::Box => (x * 2.0) * (y * 2.0) * (z * 2.0),
        }
    }
    fn child(self, kind: Kind, model_center: Vec3, scale: f32, capsule: &Matrix) -> Shape {
        let Vec3(x, y, z) = self.scale;
        let radius = match kind {
            Kind::Sphere => (x + y + z) / 3.0 * scale,
            Kind::Capsule => x * scale,
            Kind::Box => 0.0,
        };
        let size = Vec3(x, z, y);
        let size = if kind == Kind::Sphere {
            size / radius * scale
        } else {
            size * scale
        };
        let mut inv = relative_rotation(capsule);
        inv.axis = inv.axis * -1.0;
        let Vec3(a, b, c) = self.rotation.axis;
        let local = Quaternion {
            axis: Vec3(b, self.rotation.w, -c),
            w: a,
        };
        Shape {
            kind,
            radius,
            scale: size,
            location: point(&inverse_view(*capsule), self.center(model_center, scale)),
            rotation: inv.multiply(local),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Body {
    pub points: [i32; 2],
    pub start: Vec3,
    pub end: Vec3,
}

pub(crate) trait Assembly {
    fn bone(&self, i: usize) -> Body;
    fn capsule(&self, body: Body) -> Matrix;
    fn create(
        &mut self,
        i: usize,
        body: Body,
        custom: bool,
        pose: Matrix,
        children: &[Shape],
    ) -> Matrix;
    fn finish(&mut self, i: usize, offset: Vec3);
    fn connect(&mut self, a: usize, b: usize, point: i32);
}

pub(crate) fn assemble<'a>(
    asset: Asset<'_>,
    sources: impl Iterator<Item = (&'a [u8], ShapeSource)>,
    find: impl Fn(&CStr) -> Chain,
    ctx: &mut impl Assembly,
) {
    let parents = asset.parents;
    let symmetry = asset.symmetry;
    let mut parts = vec![Vec::new(); parents.len()];
    for (text, source) in sources {
        if let Some((bone, kind, mirror)) = parse_label(text, parents, &find) {
            parts[bone].push((kind, source));
            if mirror
                && let Some(&other) = symmetry.get(bone)
                && let Some(dst) = parts.get_mut(other as usize)
            {
                dst.push((kind, source.mirrored()));
            }
        }
    }
    // Insertion order is significant for Bullet constraint IDs. Traverse
    // point IDs numerically and preserve the order of bones at each point.
    let mut attached: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
    for (i, shapes) in parts.iter().enumerate() {
        let body = ctx.bone(i);
        let midpoint = (body.end + body.start) * 0.5;
        let mut pose = [0.0; 16];
        let mut children = Vec::with_capacity(shapes.len());
        if !shapes.is_empty() {
            pose = ctx.capsule(body);
            let mut volume = 0.0;
            let mut center = Vec3::ZERO;
            for &(kind, part) in shapes {
                let v = part.volume(kind, asset.scale);
                center = center + part.center(asset.center, asset.scale) * v;
                volume += v;
            }
            if volume > 0.0 && volume.is_finite() {
                pose = translated(pose, center / volume);
                for &(kind, part) in shapes {
                    children.push(part.child(kind, asset.center, asset.scale, &pose));
                }
            }
        }
        let world = ctx.create(i, body, asset.custom, pose, &children);
        ctx.finish(i, point(&inverse_view(world), midpoint) * -1.0);
        for id in body.points {
            attached.entry(id).or_default().push(i);
        }
    }
    for (id, bones) in attached {
        for (index, &a) in bones.iter().enumerate() {
            for &b in &bones[index + 1..] {
                ctx.connect(a, b, id);
            }
        }
    }
}

type Object = crate::Ptr;
type Constraint = crate::Ptr;

#[derive(Clone, Copy)]
pub(crate) struct BoneInfo {
    pub object: Object,
    pub parent: i32,
    pub group: i16,
    pub flags: i16,
    pub fixed: bool,
    pub visible: bool,
}
pub(crate) struct Connection {
    pub bones: [Object; 2],
    pub main: Constraint,
    pub fixed: Constraint,
    pub fixed_enabled: bool,
    pub rotational: bool,
}

/// Joint endpoints must be read afresh after a shift. No body or joint
/// fields are borrowed across an operation that mutates the rig.
pub(crate) trait RigView {
    fn bones(&self) -> usize;
    fn joints(&self) -> usize;
    fn bone(&self, i: usize) -> BoneInfo;
    fn joint(&self, i: usize) -> Connection;
    fn indices(&self) -> BTreeMap<Object, usize> {
        // Objects are lookup keys only. Every iteration order, including
        // ties, comes from bone and joint indices, never pointer ordering.
        (0..self.bones())
            .map(|i| (self.bone(i).object, i))
            .collect()
    }
}
pub(crate) enum Link {
    Body(Object),
    Constraint(Constraint),
}

pub(crate) fn link(
    view: &impl RigView,
    nulls: &[Constraint],
    link: bool,
    mut apply: impl FnMut(Link),
) {
    for i in 0..view.bones() {
        let bone = view.bone(i);
        if !bone.object.is_null() && (!link || !bone.fixed) {
            apply(Link::Body(bone.object))
        }
    }
    for i in 0..view.joints() {
        let joint = view.joint(i);
        if !joint.main.is_null() {
            apply(Link::Constraint(joint.main))
        }
        if !joint.fixed.is_null() && joint.fixed_enabled {
            apply(Link::Constraint(joint.fixed))
        }
    }
    for &c in nulls {
        apply(Link::Constraint(c))
    }
}

/// A motor only changes membership on the zero crossing. Changing a
/// nonzero target updates its strength without disturbing solver order.
pub(crate) fn strength(
    enabled: &mut bool,
    amount: f32,
    mut link: impl FnMut(bool),
    mut set: impl FnMut(f32),
) {
    if *enabled != (amount != 0.0) {
        *enabled = !*enabled;
        link(*enabled);
    }
    if *enabled {
        set(amount)
    }
}

pub(crate) fn nulls(
    view: &impl RigView,
    mut hit: impl FnMut(Object, Object) -> bool,
    mut add: impl FnMut(usize, usize),
) {
    let mut linked = std::collections::BTreeSet::new();
    for i in 0..view.joints() {
        let [a, b] = view.joint(i).bones;
        linked.insert((a, b));
        linked.insert((b, a));
    }
    let bodies: Vec<_> = (0..view.bones()).map(|i| view.bone(i)).collect();
    for (i, a) in bodies.iter().enumerate() {
        if a.fixed || a.object.is_null() {
            continue;
        }
        for (j, b) in bodies.iter().enumerate().skip(i + 1) {
            if !b.fixed
                && !b.object.is_null()
                && !linked.contains(&(a.object, b.object))
                && hit(a.object, b.object)
                && a.flags & b.group != 0
                && b.flags & a.group != 0
            {
                add(i, j);
            }
        }
    }
}

pub(crate) fn reduce_angles(angles: &mut [f32; 6], amount: f32) {
    for pair in angles.as_chunks_mut::<2>().0 {
        let mid = (pair[0] + pair[1]) * 0.5;
        for v in pair {
            *v = *v * (1.0 - amount) + mid * amount;
        }
    }
}
pub(crate) fn reduce(view: &impl RigView, tail: Chain, mut reduce_joint: impl FnMut(usize)) {
    let ids = view.indices();
    let mut affected = vec![true; view.bones()];
    let mut current = tail.tip as usize;
    for _ in 0..(tail.length.max(0) as usize).min(view.bones()) {
        let Some(slot) = affected.get_mut(current) else {
            break;
        };
        *slot = false;
        current = view.bone(current).parent as usize;
    }
    for i in 0..view.joints() {
        let joint = view.joint(i);
        if joint.rotational
            && joint
                .bones
                .iter()
                .all(|id| affected.get(*ids.get(id).unwrap_or(&0)) == Some(&true))
        {
            reduce_joint(i);
        }
    }
}

pub(crate) fn hinge_limits(initial: f32, [a, b]: [f32; 2]) -> (f32, f32) {
    let (low, high) = if a < b { (a, b) } else { (b, a) };
    (low + initial, high + initial)
}
pub(crate) fn rotation_limits([[x0, x1], [y0, y1], [z0, z1]]: [[f32; 2]; 3]) -> (Vec3, Vec3) {
    (Vec3(x0, y0, z0), Vec3(x1, y1, z1))
}

pub(crate) fn refresh(
    view: &impl RigView,
    bones: &[BoneTransform],
    lookup: impl Fn(Object) -> (usize, Vec3),
    mut set: impl FnMut(Constraint, Matrix, Matrix),
) {
    let get = |body: Object| {
        if body.is_null() {
            return None;
        }
        let (index, offset) = lookup(body);
        let mut bone = *bones.get(index)?;
        bone.origin = bone.point(offset);
        Some(bone.matrix())
    };
    for i in 0..view.joints() {
        let joint = view.joint(i);
        if joint.fixed.is_null() {
            continue;
        }
        if let [Some(a), Some(b)] = joint.bones.map(get) {
            set(joint.fixed, a, b);
        }
    }
}

pub(crate) fn twist(
    view: &impl RigView,
    bind: impl Fn(usize) -> Matrix,
    current: impl Fn(Object) -> (Matrix, Matrix),
    mut apply: impl FnMut(Object, Matrix, Vec3),
) {
    for i in 0..view.bones() {
        let bone = view.bone(i);
        if !bone.fixed || bone.object.is_null() {
            continue;
        }
        let mut parent = bone.parent as usize;
        for _ in 0..4 {
            if parent >= view.bones() {
                break;
            }
            let candidate = view.bone(parent);
            if !candidate.fixed && candidate.visible {
                break;
            }
            parent = candidate.parent as usize;
        }
        if parent >= view.bones() {
            continue;
        }
        let body = view.bone(parent).object;
        if body.is_null() {
            continue;
        }
        let p = bind(parent);
        let child = bind(i);
        let offset = product(&inverse_view(p), &child);
        // Bullet's raw transform is centered on COM. Position is evaluated
        // with the display-space pivot instead (important for offset limbs).
        let (world, display) = current(body);
        let rot = product(&world, &offset);
        let pos = point(&product(&display, &offset), Vec3::ZERO);
        apply(bone.object, rot, pos);
    }
}

// Asset-space geometry and the control skeleton have different masses.
// Hand and foot links still skin the mesh after their mass moves inboard.
pub(crate) fn body_masses(
    parents: &[i32],
    mass: &[f32],
    toes: [i32; 2],
    hands: [i32; 2],
    pairs: impl Iterator<Item = [i32; 2]>,
) -> (Vec<f32>, Vec<bool>) {
    let mut physics = mass.to_vec();
    let mut fixed = vec![false; mass.len()];
    let mut fold = |i: usize, parent: usize| {
        if i < mass.len() && parent < mass.len() {
            fixed[i] = true;
            physics[parent] += mass[i];
        }
    };
    for [a, b] in pairs {
        if parents.get(a as usize) == Some(&b) {
            fold(a as usize, b as usize);
        } else if parents.get(b as usize) == Some(&a) {
            fold(b as usize, a as usize);
        }
    }
    let leg = |i| toes.contains(&(i as i32));
    for i in 0..parents.len() {
        if leg(i)
            && let Some(p) = chain_member(parents, i as i32, 1)
        {
            fold(i, p);
        }
        for depth in 0..=2 {
            if let Some(p) = chain_member(parents, i as i32, depth)
                && hands.contains(&(p as i32))
                && let Some(arm) = chain_member(parents, p as i32, 3)
            {
                fold(i, arm);
            }
        }
    }
    (physics, fixed)
}

pub(crate) fn visibility(count: usize, ids: &[[f32; 4]], weights: &[[f32; 4]]) -> Vec<bool> {
    let mut visible = vec![false; count];
    for (ids, weights) in ids.iter().zip(weights) {
        for (&id, &w) in ids.iter().zip(weights) {
            if w > 0.0
                && id >= 0.0
                && let Some(slot) = visible.get_mut(id as usize)
            {
                *slot = true;
            }
        }
    }
    visible
}

pub(crate) trait Prune: RigView {
    fn delete(&self, joint: usize);
    fn shift(&self, joint: usize, a: usize, b: usize);
    fn color(&self, parent: Object, child: Object);
    fn remove(&self, i: usize, destroy: bool);
    fn reparent(&self, i: usize, parent: i32);
}
fn visible_parent(bones: &[BoneInfo], mut parent: i32) -> i32 {
    for _ in 0..bones.len() {
        let Some(ancestor) = bones.get(parent as usize) else {
            break;
        };
        if ancestor.visible {
            return parent;
        }
        parent = ancestor.parent;
    }
    -1
}
pub(crate) fn prune(view: &impl Prune) {
    let ids = view.indices();
    let bones: Vec<_> = (0..view.bones()).map(|i| view.bone(i)).collect();
    for (i, bone) in bones.iter().enumerate() {
        if !bone.fixed || !bone.visible {
            continue;
        }
        let parent = bone.parent as usize;
        let Some(ancestor) = bones.get(parent) else {
            continue;
        };
        // A shift changes the endpoints seen by subsequent iterations.
        for j in 0..view.joints() {
            let [a, b] = view
                .joint(j)
                .bones
                .map(|id| ids.get(&id).copied().unwrap_or(0));
            if i != a && i != b {
                continue;
            }
            if a == parent || b == parent {
                view.delete(j);
            } else {
                view.shift(
                    j,
                    if a == i { parent } else { a },
                    if b == i { parent } else { b },
                );
            }
        }
        if !ancestor.object.is_null() && !bone.object.is_null() {
            view.color(ancestor.object, bone.object);
        }
    }
    // Finish every shift before detaching fixed objects. Hidden links are
    // dropped later, after resolving parents against the full hierarchy.
    let remove = |i, bone: &BoneInfo, destroy| {
        for j in 0..view.joints() {
            if view.joint(j).bones.contains(&bone.object) {
                view.delete(j);
            }
        }
        view.remove(i, destroy);
    };
    for (i, b) in bones.iter().enumerate() {
        if b.fixed && b.visible {
            remove(i, b, false);
        }
    }
    for (i, b) in bones.iter().enumerate() {
        view.reparent(i, visible_parent(&bones, b.parent));
    }
    for (i, b) in bones.iter().enumerate() {
        if !b.visible {
            remove(i, b, true);
        }
    }
}

pub(crate) fn anchor(a: [i32; 2], b: [i32; 2], parents: &[i32]) -> i32 {
    // Prefer the last shared point. Disjoint bones use the first bone's
    // parent-side endpoint (the original test indexes the point ID).
    if b.contains(&a[1]) || (!b.contains(&a[0]) && parents.get(a[0] as usize) == Some(&a[1])) {
        a[1]
    } else {
        a[0]
    }
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Rig",
        fzx_label_follows_limb_or_tail_order,
        fzx_reflection_and_bullet_frames_remain_distinct,
        mass_of_fingers_moves_to_the_same_forearm_as_the_hand,
        angular_limits_keep_midpoints_and_allow_reversed_hinges,
        linking_skips_fixed_bones_and_inactive_motor_constraints,
        twist_skips_hidden_parent_and_uses_display_pivot,
        prune_rechecks_shifted_endpoints_before_detaching,
        constraints_skip_missing_bones_and_preserve_tail_range,
        fixed_joints_take_offsets_in_pose_space,
        anchor_prefers_shared_point_then_parent_side,
        skin_visibility_requires_a_positive_matched_weight,
        assembly_links_shared_points_in_id_then_bone_order,
    );
    use super::*;
    use crate::movement::rotation::matrix_from_quaternion;
    use std::cell::RefCell;
    use std::ptr;

    #[cfg_attr(test, test)]
    fn fzx_label_follows_limb_or_tail_order() {
        let parents = [-1, 0, 1, 2, 3, 4, 5, 6];
        let resolve = |s: &CStr| match s.to_bytes() {
            b"leftarm" => Chain { tip: 7, length: 6 },
            b"tail" => Chain { tip: 5, length: 5 },
            b"right_leg" => Chain { tip: 6, length: 6 },
            _ => Chain { tip: -1, length: 0 },
        };
        assert_eq!(
            parse_label(b"M l  upperArm capsule", &parents, resolve),
            Some((2, Kind::Capsule, true))
        );
        assert_eq!(
            parse_label(b"Tail2 sphere", &parents, resolve),
            Some((2, Kind::Sphere, false))
        );
        assert_eq!(
            parse_label(b"box R foot", &parents, resolve),
            Some((5, Kind::Box, false))
        );
        assert_eq!(parse_label(b"box R upperArm", &parents, resolve), None);
        assert_eq!(parse_label(b"forearm capsule", &parents, resolve), None);
        assert_eq!(
            parse_label(b"forearm l capsule", &parents[..2], resolve),
            None
        );
    }

    #[cfg_attr(test, test)]
    fn fzx_reflection_and_bullet_frames_remain_distinct() {
        let shape = ShapeSource {
            location: Vec3(2.0, 3.0, 4.0),
            scale: Vec3(1.0, 2.0, 3.0),
            rotation: Quaternion {
                axis: Vec3(0.5, 0.5, 0.5),
                w: 0.5,
            },
        };
        let world = translated(
            matrix_from_quaternion(BoneTransform::IDENTITY.rotation),
            Vec3(1.0, 2.0, 3.0),
        );
        let child = shape.mirrored().child(Kind::Box, Vec3::UP, 2.0, &world);
        assert_eq!(child.location, Vec3(-5.0, 4.0, -9.0));
        assert_eq!(child.scale, Vec3(2.0, 6.0, 4.0));
        assert_eq!(
            child.rotation,
            Quaternion {
                axis: Vec3(0.5, -0.5, 0.5),
                w: 0.5
            }
        );
        assert_eq!(shape.volume(Kind::Box, 2.0), 384.0);
        let sphere = shape.child(Kind::Sphere, Vec3::ZERO, 2.0, &world);
        assert_eq!(sphere.radius, 4.0);
        assert_eq!(sphere.scale, Vec3(0.5, 1.5, 1.0));
    }

    #[cfg_attr(test, test)]
    fn mass_of_fingers_moves_to_the_same_forearm_as_the_hand() {
        let parents = [-1, 0, 1, 2, 3, 4, 5, 0, 7, 1];
        let (mass, fixed) =
            body_masses(&parents, &[1.0; 10], [8, -1], [4, -1], [[1, 9]].into_iter());
        assert_eq!(mass, [1.0, 5.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0]);
        assert_eq!(
            fixed,
            [
                false, false, false, false, true, true, true, false, true, true
            ]
        );
    }

    #[cfg_attr(test, test)]
    fn angular_limits_keep_midpoints_and_allow_reversed_hinges() {
        let mut angles = [-3.0, 1.0, 0.0, 2.0, 4.0, 0.0];
        reduce_angles(&mut angles, 0.5);
        assert_eq!(angles, [-2.0, 0.0, 0.5, 1.5, 3.0, 1.0]);
        assert_eq!(hinge_limits(0.25, [3.0, 1.0]), (1.25, 3.25));
        let (lo, hi) = rotation_limits([[-2.0, 0.0], [0.5, 1.5], [3.0, 1.0]]);
        assert_eq!(lo, Vec3(-2.0, 0.5, 3.0));
        assert_eq!(hi, Vec3(0.0, 1.5, 1.0));
    }

    #[cfg_attr(test, test)]
    fn prune_rechecks_shifted_endpoints_before_detaching() {
        use std::cell::Cell;
        struct Bent {
            ends: Cell<[usize; 2]>,
            shifts: RefCell<Vec<[usize; 2]>>,
            removed: RefCell<Vec<(usize, bool)>>,
            parents: RefCell<Vec<i32>>,
        }
        let rig = Bent {
            ends: Cell::new([0, 3]),
            shifts: RefCell::default(),
            removed: RefCell::default(),
            parents: RefCell::default(),
        };
        impl RigView for Bent {
            fn bones(&self) -> usize {
                5
            }
            fn joints(&self) -> usize {
                1
            }
            fn bone(&self, i: usize) -> BoneInfo {
                BoneInfo {
                    object: ptr::without_provenance_mut(i + 1),
                    parent: [1, 2, -1, 4, 2][i],
                    fixed: i < 2,
                    visible: i != 4,
                    group: 1,
                    flags: 1,
                }
            }
            fn joint(&self, i: usize) -> Connection {
                assert_eq!(i, 0);
                Connection {
                    bones: self.ends.get().map(|id| self.bone(id).object),
                    ..Sample.joint(i)
                }
            }
        }
        impl Prune for Bent {
            fn delete(&self, _: usize) {
                panic!("shifted endpoints should both survive")
            }
            fn shift(&self, j: usize, a: usize, b: usize) {
                assert_eq!(j, 0);
                self.shifts.borrow_mut().push([a, b]);
                self.ends.set([a, b])
            }
            fn color(&self, _: Object, _: Object) {}
            fn remove(&self, i: usize, destroy: bool) {
                assert_eq!(self.ends.get(), [2, 3]);
                assert_eq!(self.parents.borrow().len(), if destroy { 5 } else { 0 });
                self.removed.borrow_mut().push((i, destroy));
            }
            fn reparent(&self, i: usize, parent: i32) {
                assert_eq!(self.parents.borrow().len(), i);
                self.parents.borrow_mut().push(parent);
            }
        }
        prune(&rig);
        assert_eq!(rig.shifts.take(), [[1, 3], [2, 3]]);
        assert_eq!(rig.removed.take(), [(0, false), (1, false), (4, true)]);
        assert_eq!(rig.parents.take(), [1, 2, -1, 2, 2]);
    }
    #[cfg_attr(test, test)]
    fn constraints_skip_missing_bones_and_preserve_tail_range() {
        let mut pairs = Vec::new();
        nulls(
            &Sample,
            |a, b| {
                assert_eq!((a.addr(), b.addr()), (1, 4));
                true
            },
            |i, j| pairs.push((i, j)),
        );
        assert_eq!(pairs, [(0, 3)]);
        let mut changed = Vec::new();
        reduce(&Sample, Chain { tip: 2, length: 1 }, |i| changed.push(i));
        assert_eq!(changed, [0]);
    }
    #[cfg_attr(test, test)]
    fn fixed_joints_take_offsets_in_pose_space() {
        let mut pose = BoneTransform::IDENTITY;
        pose.rotation = Quaternion {
            axis: Vec3::UP,
            w: 0.0,
        };
        pose.origin = Vec3(3., 0., 5.);
        let mut changed = Vec::new();
        refresh(
            &Sample,
            &[pose, pose],
            |b| (b.addr() - 1, Vec3(b.addr() as f32, 0., 0.)),
            |joint, a, b| changed.push((joint.addr(), a[12], b[12])),
        );
        assert_eq!(changed, [(20, 2., 1.)]);
    }
    struct Sample;
    impl RigView for Sample {
        fn bones(&self) -> usize {
            4
        }
        fn joints(&self) -> usize {
            2
        }
        fn bone(&self, i: usize) -> BoneInfo {
            BoneInfo {
                object: if i == 1 {
                    ptr::null_mut()
                } else {
                    ptr::without_provenance_mut(i + 1)
                },
                parent: i as i32 - 1,
                group: 1,
                flags: 1,
                fixed: i == 2,
                visible: i != 1,
            }
        }
        fn joint(&self, i: usize) -> Connection {
            Connection {
                bones: [
                    ptr::without_provenance_mut(i + 1),
                    ptr::without_provenance_mut(i + 2),
                ],
                main: ptr::without_provenance_mut(10 + i),
                fixed: ptr::without_provenance_mut(20 + i),
                fixed_enabled: i == 1,
                rotational: true,
            }
        }
    }
    #[cfg_attr(test, test)]
    fn linking_skips_fixed_bones_and_inactive_motor_constraints() {
        let events = RefCell::new(Vec::new());
        for on in [true, false] {
            link(&Sample, &[ptr::without_provenance_mut(30)], on, |kind| {
                let (Link::Body(p) | Link::Constraint(p)) = kind;
                events.borrow_mut().push((p.addr(), on));
            });
            let ids = if on {
                &[1, 4, 10, 11, 21, 30][..]
            } else {
                &[1, 3, 4, 10, 11, 21, 30][..]
            };
            assert_eq!(
                events.take(),
                ids.iter().map(|&id| (id, on)).collect::<Vec<_>>()
            );
        }
        let mut enabled = true;
        for target in [0.0, 0.0, 0.2, 0.3] {
            strength(
                &mut enabled,
                target,
                |on| events.borrow_mut().push((21, on)),
                |v| {
                    assert_eq!(target, v);
                    events.borrow_mut().push((99, true))
                },
            );
        }
        assert_eq!(
            events.take(),
            [(21, false), (21, true), (99, true), (99, true)]
        );
    }
    #[cfg_attr(test, test)]
    fn twist_skips_hidden_parent_and_uses_display_pivot() {
        let mut result = Vec::new();
        twist(
            &Sample,
            |i| {
                translated(
                    matrix_from_quaternion(BoneTransform::IDENTITY.rotation),
                    Vec3(i as f32, 0.0, 0.0),
                )
            },
            |obj| {
                let m = matrix_from_quaternion(Quaternion {
                    axis: Vec3::UP,
                    w: 0.0,
                });
                (
                    translated(m, Vec3(500.0, 1.0, 1.0)),
                    translated(m, Vec3(10.0, obj.addr() as f32, 3.0)),
                )
            },
            |obj, _, pos| result.push((obj.addr(), pos)),
        );
        assert_eq!(result, [(3, Vec3(8.0, 1.0, 3.0))]);
    }

    #[cfg_attr(test, test)]
    fn anchor_prefers_shared_point_then_parent_side() {
        let parents = [1, 2, -1];
        assert_eq!(anchor([0, 1], [1, 0], &parents), 1);
        assert_eq!(anchor([0, 1], [0, 2], &parents), 0);
        assert_eq!(anchor([0, 1], [2, 3], &parents), 1);
        assert_eq!(anchor([0, 1], [2, 3], &[]), 0);
    }
    #[cfg_attr(test, test)]
    fn skin_visibility_requires_a_positive_matched_weight() {
        let ids = [[1., 2., -1., 12.], [2., 2., 2., 2.]];
        let weights = [[1., 0., 1., 1.]];
        assert_eq!(visibility(3, &ids, &weights), [false, true, false]);
    }
    #[cfg_attr(test, test)]
    fn assembly_links_shared_points_in_id_then_bone_order() {
        #[derive(Default)]
        struct Built {
            shapes: Vec<(usize, Vec<Kind>, f32)>,
            joints: Vec<(i32, usize, usize)>,
            finished: usize,
        }
        impl Assembly for Built {
            fn bone(&self, i: usize) -> Body {
                Body {
                    points: [[7, 2], [2, 3], [7, 3], [7, 8]][i],
                    start: Vec3::ZERO,
                    end: Vec3::UP,
                }
            }
            fn capsule(&self, _: Body) -> Matrix {
                BoneTransform::IDENTITY.matrix()
            }
            fn create(
                &mut self,
                i: usize,
                _: Body,
                custom: bool,
                pose: Matrix,
                children: &[Shape],
            ) -> Matrix {
                assert!(custom);
                assert_eq!(i, self.finished);
                self.shapes
                    .push((i, children.iter().map(|c| c.kind).collect(), pose[12]));
                if children.is_empty() {
                    BoneTransform::IDENTITY.matrix()
                } else {
                    pose
                }
            }
            fn finish(&mut self, i: usize, offset: Vec3) {
                assert_eq!(i, self.finished);
                assert_eq!(offset.1, -0.5);
                assert_eq!(offset.0, self.shapes[i].2);
                self.finished += 1;
            }
            fn connect(&mut self, a: usize, b: usize, id: i32) {
                assert_eq!(self.finished, 4);
                self.joints.push((id, a, b))
            }
        }
        let mut built = Built::default();
        let source = |x| ShapeSource {
            scale: Vec3(1., 1., 1.),
            location: Vec3(x, 0., 0.),
            rotation: BoneTransform::IDENTITY.rotation,
        };
        let asset = Asset {
            parents: &[-1, 0, 0, 2],
            symmetry: &[2, 1, 0, 3],
            center: Vec3::ZERO,
            scale: 1.,
            custom: true,
        };
        assemble(
            asset,
            [
                (b"m head box".as_slice(), source(3.)),
                (b"head box".as_slice(), source(1.)),
                (b"ignored".as_slice(), source(42.)),
            ]
            .into_iter(),
            |name| {
                assert_eq!(name, c"head");
                Chain { tip: 0, length: 1 }
            },
            &mut built,
        );
        assert_eq!(
            built.shapes,
            [
                (0, vec![Kind::Box, Kind::Box], 2.),
                (1, vec![], 0.),
                (2, vec![Kind::Box], -3.),
                (3, vec![], 0.)
            ]
        );
        assert_eq!(
            built.joints,
            [(2, 0, 1), (3, 1, 2), (7, 0, 2), (7, 0, 3), (7, 2, 3)]
        );
    }
}
