// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Retarget animated and mirrored poses between character skeletons. Bind
//! matrices stay in the read-only asset cache. No scratch data is shared
//! between workers or recursive samples of synchronized animation groups.

use super::PoseMut;
use crate::movement::affine::inverse_view;
use crate::movement::rotation::matrix_from_quaternion;
use crate::movement::rotation::relative_rotation;
use crate::movement::{BoneTransform, Quaternion, Vec3};
use crate::physics::scalar;

type Matrix = [f32; 16];
pub(crate) struct Skeleton<'a> {
    pub bind: &'a [Matrix],
    pub points: &'a [Vec3],
    pub ends: &'a [[i32; 2]],
    pub hierarchy: &'a [i32],
    pub bone_parents: &'a [i32],
    pub symmetry: &'a [i32],
    pub center: Vec3,
    pub left_leg: i32,
    pub right_leg: i32,
    pub leg_depth: i32,
    pub torso: i32,
    pub tail: i32,
    pub tail_depth: i32,
}

impl Skeleton<'_> {
    fn axis(&self, bone: usize) -> Option<(Vec3, Vec3)> {
        let &[a, b] = self.ends.get(bone)?;
        let points = self.points;
        Some((*points.get(a as usize)?, *points.get(b as usize)?))
    }
    fn leg_length(&self) -> Option<f32> {
        let mut id = self.left_leg as usize;
        let mut length = 0.0;
        let parents = self.hierarchy;
        for _ in 1..(self.leg_depth.max(0) as usize).min(parents.len() + 1) {
            let (a, b) = self.axis(id)?;
            length += (a - b).dot(a - b).sqrt();
            id = *parents.get(id)? as usize;
        }
        Some(length)
    }
    fn root_offset(&self) -> Option<Vec3> {
        let p = self.bone_parents;
        let hip = *p.get(*p.get(self.torso as usize)? as usize)?;
        Some(self.axis(hip as usize)?.0 + self.center)
    }
    fn parent(&self, i: usize) -> Option<usize> {
        usize::try_from(*self.hierarchy.get(i)?).ok()
    }
}

fn conjugate(mut q: Quaternion) -> Quaternion {
    q.axis = q.axis * -1.0;
    q
}

fn from_matrix(m: &Matrix) -> BoneTransform {
    BoneTransform {
        origin: Vec3(m[12], m[13], m[14]),
        rotation: relative_rotation(m),
    }
}
fn flip(b: &mut BoneTransform) {
    b.rotation.axis.0 = -b.rotation.axis.0;
    b.rotation.w = -b.rotation.w;
    b.origin.0 = -b.origin.0;
}
#[allow(clippy::approx_constant)]
fn toe_flip() -> Quaternion {
    // Original corrective half turn uses 3.14 radians deliberately.
    Quaternion {
        axis: Vec3(0.0, 0.0, scalar::sin(3.14 / 2.0)),
        w: scalar::cos(3.14 / 2.0),
    }
}

pub(crate) fn mirror_transform(bone: &mut BoneTransform, xy: bool) {
    bone.origin.0 = -bone.origin.0;
    bone.rotation.axis.1 = -bone.rotation.axis.1;
    bone.rotation.axis.2 = -bone.rotation.axis.2;
    if xy {
        let mut m = matrix_from_quaternion(bone.rotation);
        for entry in &mut m[..8] {
            *entry = -*entry;
        }
        bone.rotation = relative_rotation(&m);
    }
}

fn depth_order(target: &Skeleton<'_>) -> Vec<usize> {
    let n = target.bind.len();
    let mut order: Vec<_> = (0..n)
        .map(|i| {
            let mut depth = 0;
            let mut id = i;
            while let Some(p) = target.parent(id) {
                if depth >= n {
                    break;
                }
                depth += 1;
                id = p;
            }
            (depth, i)
        })
        .collect();
    // Depth ties are independent siblings. Break them consistently by ID.
    order.sort_unstable();
    order.into_iter().map(|(_, i)| i).collect()
}
fn parent(parents: &[i32], bone: usize) -> Option<usize> {
    usize::try_from(*parents.get(bone)?).ok()
}

fn fit(
    source: &Skeleton<'_>,
    target: &Skeleton<'_>,
    parents: &[i32],
    bones: &mut [BoneTransform],
    order: &[usize],
    offset: Vec3,
    ratio: f32,
) {
    let bind = target.bind;
    let old = source.bind;
    for &id in order {
        let Some(bone) = bones.get_mut(id) else {
            continue;
        };
        if target.parent(id).is_none() {
            bone.origin = (bone.origin + offset) * ratio;
        }
        let explicit = parent(parents, id);
        let Some(p) = explicit.or_else(|| target.parent(id)) else {
            continue;
        };
        let Some(parent_bind) = bind.get(p) else {
            continue;
        };
        let child_rot = relative_rotation(&bind[id]);
        // Preserve the strict comparison in the engine. The first added
        // bone keeps its initialized rotation, later links use the bind pose.
        if id > old.len() && explicit.is_some() {
            let reference = old.get(p).unwrap_or(parent_bind);
            bone.rotation = conjugate(relative_rotation(reference)).multiply(child_rot);
        }
        let Some((start, end)) = target.axis(id) else {
            continue;
        };
        let Some((a, b)) = target.axis(p) else {
            continue;
        };
        let inv = conjugate(relative_rotation(parent_bind));
        let from_parent = if explicit.is_some() {
            inv.rotate((b - a) * 0.5 + (start - b))
        } else {
            inv.rotate(b - a) * 0.5
        };
        let child = bone
            .rotation
            .multiply(conjugate(child_rot))
            .rotate(end - start);
        bone.origin = from_parent + child * 0.5;
    }
}

fn swap_pairs<T>(values: &mut [T], symmetry: &[i32]) {
    for (i, &j) in symmetry.iter().enumerate() {
        if j > i as i32 && (j as usize) < values.len() {
            values.swap(i, j as usize);
        }
    }
}

fn mirror_pose(
    skeleton: &Skeleton<'_>,
    parents: &[i32],
    order: &[usize],
    bones: &mut [BoneTransform],
    weights: &mut [f32],
) {
    // Convert local bones to world, mirror in the binding frame, then
    // unravel from the tips. Inverting the matrix first matters for
    // non-orthonormal bind transforms and for the sign of the quaternion.
    for &i in order {
        if let Some(p) = parent(parents, i)
            && p < bones.len()
            && i < bones.len()
        {
            bones[i] = bones[p].compose(bones[i]);
        }
    }
    let bind = skeleton.bind;
    for (bone, m) in bones.iter_mut().zip(bind) {
        *bone = bone.compose(from_matrix(&inverse_view(*m)));
    }
    for bone in bones.iter_mut() {
        flip(bone);
    }
    let sym = skeleton.symmetry;
    swap_pairs(bones, sym);
    for (bone, m) in bones.iter_mut().zip(bind) {
        *bone = bone.compose(from_matrix(m));
    }
    for &i in order.iter().rev() {
        if let Some(p) = parent(parents, i)
            && p < bones.len()
            && i < bones.len()
        {
            bones[i] = bones[p].inverse().compose(bones[i]);
        }
    }
    swap_pairs(weights, sym);
}

fn mirror_ik(s: &Skeleton<'_>, bone: &mut BoneTransform, path: &mut [i32], leg: bool) {
    let bind = s.bind;
    let Some(m) = path.first().and_then(|&i| bind.get(i as usize)) else {
        return;
    };
    *bone = bone.compose(from_matrix(m));
    flip(bone);
    for id in path.iter_mut() {
        if let Some(&j) = s.symmetry.get(*id as usize)
            && j != -1
        {
            *id = j;
        }
    }
    if let Some(m) = bind.get(path[0] as usize) {
        *bone = bone.compose(from_matrix(&inverse_view(*m)));
    }
    if leg {
        bone.rotation = bone.rotation.multiply(toe_flip());
    }
}

pub(crate) struct Ik<'a> {
    pub transform: &'a mut BoneTransform,
    pub path: &'a mut [i32],
    pub left: bool,
    pub right: bool,
}
pub(crate) struct Tracks<'a, I> {
    pub items: &'a mut [BoneTransform],
    pub relative: &'a mut [i32],
    pub ik: I,
}
/// The mirror skeleton may be a third rig, even when the animation is
/// already authored for the destination. Keep this independent of `same`.
pub(crate) struct Rigs<'a> {
    pub source: &'a Skeleton<'a>,
    pub target: &'a Skeleton<'a>,
    pub mirror: Option<&'a Skeleton<'a>>,
    pub same: bool,
}

/// The pose and tracks borrow disjoint parts of the destination. No input
/// can be resized while a path is active. No locks or foreign callbacks
/// run inside the transform algorithm.
pub(crate) fn apply<'a>(
    rigs: Rigs<'_>,
    parents: &[i32],
    output: PoseMut<'_>,
    center: &mut Vec3,
    tracks: Tracks<'a, impl Iterator<Item = Ik<'a>>>,
) {
    let Rigs {
        source,
        target,
        mirror,
        same,
    } = rigs;
    let PoseMut {
        bones,
        physics: weights,
    } = output;
    if let Some(extra) = weights.get_mut(source.bind.len()..) {
        extra.fill(0.0);
    }
    let old_leg = source.leg_length().unwrap_or(0.0);
    let ratio = if old_leg > 0.0 {
        target.leg_length().unwrap_or(old_leg) / old_leg
    } else {
        1.0
    };
    let offset = source.root_offset().unwrap_or(Vec3::ZERO);
    let order = depth_order(target);
    fit(source, target, parents, bones, &order, offset, ratio);
    *center = *center * ratio;
    if let Some(s) = mirror {
        mirror_pose(s, parents, &order, bones, weights);
        for item in tracks.items {
            mirror_transform(item, true);
        }
        for id in tracks.relative {
            if let Some(&j) = s.symmetry.get(*id as usize) {
                *id = j;
            }
        }
        center.0 = -center.0;
    }
    let mut corrections = 0;
    for id in [target.right_leg, target.left_leg] {
        let id = id as usize;
        let Some(old) = source.bind.get(id) else {
            continue;
        };
        let Some(new) = target.bind.get(id) else {
            continue;
        };
        let relative = relative_rotation(old).multiply(conjugate(relative_rotation(new)));
        if relative.rotate(Vec3::UP).1 < 0.0
            && let Some(bone) = bones.get_mut(id)
        {
            bone.rotation = bone.rotation.multiply(toe_flip());
            corrections += 1;
        }
    }
    for ik in tracks.ik {
        let bone = ik.transform;
        bone.origin = (bone.origin + offset) * ratio;
        if let Some(s) = mirror {
            mirror_ik(s, bone, ik.path, ik.left || ik.right);
        }
        // The legacy correction always addresses the left leg path, even
        // when it was the right bind pose which needed the toe flipped.
        if ik.left {
            for _ in 0..corrections {
                bone.rotation = bone.rotation.multiply(toe_flip());
            }
        }
    }
    if mirror.is_some() != same {
        let mut id = target.tail as usize;
        for _ in 0..(target.tail_depth.max(0) as usize).min(bones.len()) {
            let Some(bone) = bones.get_mut(id) else {
                break;
            };
            bone.rotation.axis.0 = -bone.rotation.axis.0;
            bone.rotation.w = -bone.rotation.w;
            let Some(next) = target.parent(id) else {
                break;
            };
            id = next;
        }
    }
}
