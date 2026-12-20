// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Display bones, skinned positions, attachments and sparse morphs. The
//! display-matrix script runs between the bind-pose and inflation passes.

use super::{Matrix, point, product, translated};
use crate::movement::affine::inverse_view;
use crate::movement::{BoneTransform, Vec3};

use std::array::from_fn;

use crate::movement::affine::IDENTITY;

fn shift(mut m: Matrix, Vec3(x, y, z): Vec3) -> Matrix {
    m[12] += x;
    m[13] += y;
    m[14] += z;
    m
}

pub(crate) fn bind(
    initial: &Matrix,
    pivot: Vec3,
    scale: f32,
    rotation: &Matrix,
    position: Vec3,
) -> Matrix {
    let inverse = from_fn(|i| initial[(i % 4) * 4 + i / 4]);
    let rest = translated(IDENTITY, pivot * -1.0 / scale);
    shift(product(rotation, &product(&inverse, &rest)), position)
}

pub(crate) fn inflate(
    m: &mut Matrix,
    scale: f32,
    inflate: f32,
    rotation: &Matrix,
    position: Vec3,
) -> BoneTransform {
    // Armor follows the pose after scripting but before local inflation.
    let bone = BoneTransform::from_matrix(m);
    let mut scaling = IDENTITY;
    scaling[0] = inflate * scale;
    scaling[5] = inflate * scale;
    scaling[10] = scale;
    let local = product(&inverse_view(*rotation), &shift(*m, position * -1.0));
    *m = shift(product(rotation, &product(&scaling, &local)), position);
    bone
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Mount {
    pub bone: i32,
    pub weight: i32,
    pub relative: Matrix,
}

pub(crate) fn mount(poses: &[BoneTransform], mounts: &[Mount; 4]) -> Matrix {
    let total: i64 = mounts.iter().map(|m| i64::from(m.weight)).sum();
    let mut out = [0.0; 16];
    if total == 0 {
        return out;
    }
    for mount in mounts.iter().filter(|m| m.weight != 0) {
        let Some(pose) = poses.get(mount.bone as usize) else {
            continue;
        };
        let frame = pose.matrix();
        let weight = mount.weight as f32 / total as f32;
        for (dst, v) in out.iter_mut().zip(product(&frame, &mount.relative)) {
            *dst += v * weight;
        }
    }
    out
}

pub(crate) struct Clip {
    pub animation: Matrix,
    pub parent: Option<Matrix>,
    pub target: Matrix,
    pub weight: f32,
}
pub(crate) fn item(
    body: &Matrix,
    mut local: Matrix,
    scale: f32,
    grip: bool,
    clip: Option<Clip>,
) -> Matrix {
    for coord in &mut local[12..15] {
        *coord *= scale;
    }
    let mut out = product(body, &local);
    if let Some(Clip {
        animation,
        parent,
        target,
        weight,
    }) = clip
    {
        let pose = parent.map_or(animation, |m| product(&m, &animation));
        for (v, anim) in out.iter_mut().zip(product(&pose, &target)) {
            *v = *v * (1.0 - weight) + anim * weight;
        }
    }
    if grip {
        super::swap_axes(&mut out, false);
    }
    out
}

pub(crate) fn lod(
    pos: &Vec3,
    camera: &Vec3,
    fov: f32,
    scale: f32,
    online: bool,
    models: &[i32; 4],
) -> i32 {
    let delta = *pos - *camera;
    let distance = delta.dot(delta);
    let zoom = 90.0 / fov;
    let threshold = 20.0 * zoom * zoom * scale * scale;
    let level = if online {
        0
    } else if distance > threshold * 16.0 {
        3
    } else if distance > threshold * 4.0 {
        2
    } else if distance > threshold {
        1
    } else {
        0
    };
    if models[level] == -1 { 0 } else { level as i32 }
}

pub(crate) fn skin(bones: &[Matrix], vert: Vec3, ids: &[f32; 4], weights: &[f32; 4]) -> Vec3 {
    let mut out = Vec3::ZERO;
    for (&id, &weight) in ids.iter().zip(weights) {
        if weight > 0.0
            && id >= 0.0
            && let Some(m) = bones.get(id as usize)
        {
            out = out + point(m, vert) * weight;
        }
    }
    out
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Display pose",
        inflation_respects_the_script_pose_but_leaves_mounts_uninflated,
        weighted_mount_and_vertex_transforms_follow_only_valid_links,
        held_items_apply_relative_clip_before_retarget_and_change_basis,
        motion_blur_resolves_fixed_bones_without_altering_momentum,
        stream_blur_tracks_joint_displacement_and_rejects_cuts,
    );
    use super::*;
    use crate::movement::Quaternion;
    use crate::movement::rotation::matrix_from_quaternion;

    #[cfg_attr(test, test)]
    fn inflation_respects_the_script_pose_but_leaves_mounts_uninflated() {
        let pos = Vec3(3.0, 0.0, 0.0);
        let mut frame = bind(&IDENTITY, Vec3(2., 0., 0.), 2., &IDENTITY, pos);
        assert_eq!(frame[12], 2.0);
        frame[13] = 1.0;
        let mount = inflate(&mut frame, 2., 1.5, &IDENTITY, pos);
        assert_eq!(mount.origin, Vec3(2.0, 1.0, 0.0));
        assert_eq!([frame[0], frame[5], frame[10]], [3.0, 3.0, 2.0]);
        assert_eq!(point(&frame, Vec3::ZERO), Vec3(0.0, 3.0, 0.0));
    }
    #[cfg_attr(test, test)]
    fn weighted_mount_and_vertex_transforms_follow_only_valid_links() {
        let mut a = BoneTransform::IDENTITY;
        a.origin = Vec3(2.0, 0.0, 0.0);
        let mut b = BoneTransform::IDENTITY;
        b.origin = Vec3(0.0, 2.0, 0.0);
        let poses = [a, b];
        let mounts = from_fn(|i| Mount {
            bone: i as i32,
            weight: [1, 3, 0, 0][i],
            relative: IDENTITY,
        });
        let transform = mount(&poses, &mounts);
        assert_eq!(point(&transform, Vec3::ZERO), Vec3(0.5, 1.5, 0.0));
        let matrices = [
            translated(IDENTITY, a.origin),
            translated(IDENTITY, b.origin),
        ];
        let pos = skin(
            &matrices,
            Vec3::UP,
            &[0., 1., 7., 0.],
            &[0.25, 0.75, 1., -1.],
        );
        assert_eq!(pos, Vec3(0.5, 2.5, 0.0));
    }
    #[cfg_attr(test, test)]
    fn held_items_apply_relative_clip_before_retarget_and_change_basis() {
        let body = translated(IDENTITY, Vec3(1.0, 2.0, 3.0));
        let clip = translated(IDENTITY, Vec3::UP);
        let parent = matrix_from_quaternion(Quaternion {
            axis: Vec3(1.0, 0.0, 0.0),
            w: 0.0,
        });
        let result = item(
            &body,
            clip,
            2.,
            true,
            Some(Clip {
                animation: clip,
                parent: Some(parent),
                target: clip,
                weight: 0.5,
            }),
        );
        assert_eq!(point(&result, Vec3::ZERO), Vec3(0.5, 1.0, 1.5));
        let result = item(&body, clip, 1., true, None);
        assert_eq!([result[6], result[9]], [1.0, -1.0]);
        let result = item(&body, clip, 1., false, None);
        assert_eq!([result[5], result[10]], [1.0, 1.0]);
    }
}

// Fixed twist bones follow their nearest physical ancestor for motion blur.
// This is a sampling rule. Writing the inferred velocity to a Bullet body
// during a draw made physics depend on camera visibility and refresh rate.
#[derive(Clone, Copy)]
pub(crate) struct BlurBone {
    pub velocity: Vec3,
    pub parent: i32, // -1 for an independent body
}

fn blur_source(bones: &[BlurBone], mut i: usize) -> Vec3 {
    for _ in 0..bones.len() {
        let Some(b) = bones.get(i) else {
            return Vec3::ZERO;
        };
        if b.parent < 0 {
            return b.velocity;
        }
        i = b.parent as usize;
    }
    // A modded rig can contain a cyclic parent chain.
    Vec3::ZERO
}

/// Kinematic bodies have no meaningful Bullet velocity. Follow the actual
/// joint, including rotations around the bind pose, across displayed frames.
pub(crate) fn stream_velocity(
    previous: &Matrix,
    current: &Matrix,
    bind: Vec3,
    scale: f32,
    dt: f32,
) -> Vec3 {
    if !(dt > 0.0001 && dt <= 0.125 && scale > 0.) {
        return Vec3::ZERO;
    }
    let pivot = bind / scale;
    let displacement = point(current, pivot) - point(previous, pivot);
    if displacement.dot(displacement) < 4. {
        displacement / dt
    } else {
        Vec3::ZERO
    }
}

#[cfg_attr(test, test)]
fn stream_blur_tracks_joint_displacement_and_rejects_cuts() {
    let mut rotated = IDENTITY;
    rotated[0] = 0.;
    rotated[1] = 1.;
    rotated[4] = -1.;
    rotated[5] = 0.;
    let pivot = Vec3(1., 0., 0.);
    assert_eq!(
        stream_velocity(&IDENTITY, &rotated, pivot, 2., 0.0625),
        Vec3(-8., 8., 0.)
    );
    for dt in [0., -1., 0.2, f32::NAN] {
        assert_eq!(
            stream_velocity(&IDENTITY, &rotated, pivot, 2., dt),
            Vec3::ZERO
        );
    }
    assert_eq!(
        stream_velocity(&IDENTITY, &rotated, pivot, 0., 0.0625),
        Vec3::ZERO
    );
    rotated[12] = 4.;
    assert_eq!(
        stream_velocity(&IDENTITY, &rotated, pivot, 2., 0.0625),
        Vec3::ZERO
    );
}

pub(crate) fn skin_velocities(
    bones: &[BlurBone],
    ids: &[[f32; 4]],
    weights: &[[f32; 4]],
    out: &mut [Vec3],
    velocities: &mut Vec<Vec3>,
) {
    velocities.clear();
    velocities.extend((0..bones.len()).map(|i| blur_source(bones, i)));
    for ((indices, influence), point) in ids.iter().zip(weights).zip(out) {
        let mut v = Vec3::ZERO;
        for (&id, &w) in indices.iter().zip(influence) {
            if w > 0.
                && id >= 0.
                && let Some(&speed) = velocities.get(id as usize)
            {
                v = v + speed * w;
            }
        }
        *point = v;
    }
}

#[cfg_attr(test, test)]
fn motion_blur_resolves_fixed_bones_without_altering_momentum() {
    let bones = [
        BlurBone {
            parent: -1,
            velocity: Vec3::UP,
        },
        BlurBone {
            parent: 0,
            velocity: Vec3(9., 0., 4.),
        },
        BlurBone {
            parent: 1,
            velocity: Vec3(3., 5., 7.),
        },
        BlurBone {
            parent: -1,
            velocity: Vec3(8., 0., 0.),
        },
        BlurBone {
            parent: 4,
            velocity: Vec3::UP,
        },
    ];
    let ids = [[2., 3., 4., 0.]];
    let weights = [[0.75, 0.25, 0., 0.]];
    let mut vertex = Vec3::ZERO;
    skin_velocities(
        &bones,
        &ids,
        &weights,
        std::slice::from_mut(&mut vertex),
        &mut Vec::new(),
    );
    assert_eq!(vertex, Vec3(2., 0.75, 0.));
    assert_eq!(bones[2].velocity, Vec3(3., 5., 7.));
    assert_eq!(blur_source(&bones, 4), Vec3::ZERO);
}
