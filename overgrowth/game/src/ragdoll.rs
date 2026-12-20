// Copyright 2022 Wolfire Games LLC
// Modified by Overgrowth Online (crxhvrd). Rust port for Lichenthrope.
// SPDX-License-Identifier: Apache-2.0

//! RiggedObject's active ragdoll, distributed forces and measurements.
//! Each reduction consumes one pose in skeleton order. Body handles are
//! opaque identity keys. Iteration order never depends on their values.
use super::movement::{Quaternion, Vec3};
use crate::movement::rotation::{normalize, relative_rotation};
use std::collections::BTreeMap;
pub mod transition;

/// Every body contributes equally, whether or not linked to the scene.
pub(crate) fn position(bodies: impl Iterator<Item = Vec3>) -> Vec3 {
    let mut sum = Vec3::ZERO;
    let mut count = 0;
    for position in bodies {
        sum = sum + position;
        count += 1;
    }
    sum / count as f32
}

/// Only the animation frame guards against a zero mass. Preserve the
/// physical velocity getter's non-finite result for an empty rig.
pub(crate) fn weighted_mean(bodies: impl Iterator<Item = (Vec3, f32)>, frame: bool) -> Vec3 {
    let mut sum = Vec3::ZERO;
    let mut total = 0.0;
    for (value, mass) in bodies {
        sum = sum + value * mass;
        total += mass;
    }
    if frame && total == 0.0 {
        sum
    } else {
        sum / total
    }
}

pub(crate) fn rotation(bodies: impl Iterator<Item = ([f32; 16], f32)>) -> Quaternion {
    // The C++ default quaternion already contributes one unit of identity.
    let mut sum = Quaternion {
        axis: Vec3::ZERO,
        w: 1.0,
    };
    for (matrix, mass) in bodies {
        let q = relative_rotation(&matrix);
        sum.axis = sum.axis + q.axis * mass;
        sum.w += q.w * mass;
    }
    normalize(sum)
}

/// Fixed or missing bones are excluded before this pass. Resolve the
/// complete force distribution before writing to any body. Do not
/// normalize the line direction, even if supplied by a script.
pub(crate) fn distribute<B>(
    bodies: impl Iterator<Item = (B, Vec3, f32)>,
    force: Vec3,
    point: Vec3,
    line: Option<Vec3>,
    mut apply: impl FnMut(B, Vec3),
) {
    let mut weights = Vec::with_capacity(bodies.size_hint().1.unwrap_or(0));
    let mut total = 0.0;
    for (body, position, mass) in bodies {
        let delta = if let Some(dir) = line {
            let d = position - point;
            d - dir * dir.dot(d)
        } else {
            point - position
        };
        let weight = (1.0 / (delta.dot(delta) + 0.01)) * mass;
        weights.push((body, weight));
        total += weight;
    }
    for (body, weight) in weights {
        apply(body, force * weight / total);
    }
}

/// Incomplete animation tracks give full strength to every joint.
/// A missing endpoint selects bone zero, like std::map::operator[].
/// Keep the last occurrence of repeated bodies, including null bodies.
pub(crate) fn joints<B: Ord, J>(
    bodies: impl Iterator<Item = B>,
    joints: impl Iterator<Item = J>,
    ends: impl Fn(&J) -> [B; 2],
    frame_bones: usize,
    weights: &[f32],
    strength: f32,
    mut apply: impl FnMut(J, f32),
) {
    if weights.len() < frame_bones {
        for joint in joints {
            apply(joint, strength);
        }
        return;
    }
    let mut indices = BTreeMap::new();
    for (i, body) in bodies.enumerate() {
        indices.insert(body, i);
    }
    for joint in joints {
        let [left, right] = ends(&joint).map(|id| {
            let i = indices.get(&id).copied().unwrap_or(0);
            weights.get(i).copied().unwrap_or(1.0)
        });
        // std::max keeps its first operand on ties and unordered comparisons.
        let w = if left < right { right } else { left };
        apply(joint, w * strength);
    }
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Ragdoll",
        velocity_is_mass_weighted_and_position_is_not,
        only_the_animation_frame_guards_against_zero_mass,
        averaged_rotation_starts_at_identity,
        point_and_line_forces_exclude_the_skipped_bone,
        joint_weights_use_last_duplicate_and_first_missing_body,
    );
    use super::*;

    fn bones() -> impl Iterator<Item = (usize, Vec3, f32)> {
        [(0, Vec3::UP, 1.0), (2, Vec3(2.0, 1.0, 0.0), 3.0)].into_iter()
    }

    #[cfg_attr(test, test)]
    fn velocity_is_mass_weighted_and_position_is_not() {
        assert_eq!(position(bones().map(|(_, p, _)| p)), Vec3(1.0, 1.0, 0.0));
        assert_eq!(
            weighted_mean(bones().map(|(_, p, m)| (p, m)), false),
            Vec3(1.5, 1.0, 0.0)
        );
    }

    #[cfg_attr(test, test)]
    fn only_the_animation_frame_guards_against_zero_mass() {
        assert_eq!(weighted_mean(std::iter::empty(), true), Vec3::ZERO);
        let out = weighted_mean(std::iter::empty(), false);
        assert!(out.0.is_nan() && out.1.is_nan() && out.2.is_nan());
    }

    #[cfg_attr(test, test)]
    fn averaged_rotation_starts_at_identity() {
        let q = rotation((0..3).map(|i| {
            let mut m = [0.0; 16];
            m[0] = if i == 0 { 1.0 } else { -1.0 };
            m[5] = if i == 1 { 1.0 } else { -1.0 };
            m[10] = if i == 2 { 1.0 } else { -1.0 };
            (m, 1.0)
        }));
        assert_eq!(q.axis, Vec3(0.5, 0.5, 0.5));
        assert_eq!(q.w, 0.5);
    }

    #[cfg_attr(test, test)]
    fn point_and_line_forces_exclude_the_skipped_bone() {
        let force = Vec3(8.0, 4.0, -4.0);
        let mut point = Vec::new();
        distribute(bones(), force, Vec3::UP, None, |i, v| point.push((i, v)));
        assert_eq!((point[0].0, point[1].0), (0, 2));
        assert!(point[0].1.0 > 7.9);
        assert!((point[0].1.0 + point[1].1.0 - 8.0).abs() < 1.0e-6);
        let line = Vec3(1.0, 0.0, 0.0);
        point.clear();
        distribute(bones(), force, Vec3::UP, Some(line), |i, v| {
            point.push((i, v))
        });
        assert_eq!(point, [(0, force * 0.25), (2, force * 0.75)]);
    }

    #[cfg_attr(test, test)]
    fn joint_weights_use_last_duplicate_and_first_missing_body() {
        let strengths = |weights: &[f32]| {
            let mut out = Vec::new();
            joints(
                [0, 1, 1].into_iter(),
                [[1, 7], [2, 7]].into_iter().enumerate(),
                |&(_, e)| e,
                3,
                weights,
                0.5,
                |(i, _), v| {
                    assert_eq!(i, out.len());
                    out.push(v)
                },
            );
            out
        };
        assert_eq!(strengths(&[0.25, 1.0, 0.5]), [0.25, 0.125]);
        assert_eq!(strengths(&[0.25, 1.0]), [0.5, 0.5]);
    }
}
