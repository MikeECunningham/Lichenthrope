// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! AngelScript rig operations. Limb matching rotates the entire segment with
//! the first bone's correction, preserving the second bone's existing bend.
use super::{Chain, Matrix};
use crate::movement::{BoneTransform, Quaternion, Vec3};
use crate::physics::scalar;

fn aim(from: Vec3, to: Vec3) -> Quaternion {
    let axis = from.cross(to).normalized();
    let up = from.normalized();
    let right = up.cross(axis);
    let target = to.normalized();
    let half = scalar::atan2(-target.dot(right), target.dot(up)) / 2.0;
    Quaternion {
        axis: axis * scalar::sin(half),
        w: scalar::cos(half),
    }
}

pub(crate) fn match_limb(
    frame: &mut [BoneTransform],
    start: Vec3,
    end: Vec3,
    first: i32,
    second: i32,
    weight: f32,
) {
    let Some(upper) = frame.get_mut(first as usize) else {
        return;
    };
    let joint = if second == -1 {
        end
    } else {
        let alpha = 1.0 - weight;
        start * (1.0 - alpha) + end * alpha
    };
    upper.origin = (start + joint) * 0.5;
    let correction = aim(upper.rotation.rotate(Vec3(0., 0., 1.)), joint - start);
    upper.rotation = correction.multiply(upper.rotation);
    if let Some(lower) = frame.get_mut(second as usize) {
        lower.origin = (joint + end) * 0.5;
        lower.rotation = correction.multiply(lower.rotation);
    }
}

/// Stop at the first missing body. Cap malformed loops at the size of
/// the parent table, even if a script supplies an excessive chain length.
fn samples<T>(
    parents: &[i32],
    chain: Chain,
    mut read: impl FnMut(usize) -> Option<T>,
) -> impl Iterator<Item = T> {
    let mut index = chain.tip;
    (0..parents.len().min(chain.length.max(0) as usize)).map_while(move |_| {
        let i = index as usize;
        index = *parents.get(i)?;
        read(i)
    })
}

pub(crate) fn average_matrix(
    parents: &[i32],
    chain: Chain,
    read: impl FnMut(usize) -> Option<Matrix>,
) -> Matrix {
    let mut mat = [0.0; 16];
    let mut total = 0.0f32;
    for m in samples(parents, chain, read) {
        for (dst, v) in mat.iter_mut().zip(m) {
            *dst += v
        }
        total += 1.0;
    }
    // The original mat4 scalar operator multiplies by a reciprocal.
    if total <= 1.0 {
        mat
    } else {
        mat.map(|v| v * (1.0 / total))
    }
}

pub(crate) fn average_point(
    parents: &[i32],
    chain: Chain,
    read: impl FnMut(usize) -> Option<Vec3>,
) -> Vec3 {
    let mut pos = Vec3::ZERO;
    let mut total = 0.0f32;
    for p in samples(parents, chain, read) {
        pos = pos + p;
        total += 1.0
    }
    if total == 0.0 { pos } else { pos / total }
}
#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Inverse kinematics",
        lower_limb_keeps_its_twist_while_both_segments_move,
        short_chain_uses_only_available_bodies,
        missing_body_ends_chain_and_cycles_are_bounded,
    );
    use super::*;
    #[cfg_attr(test, test)]
    fn lower_limb_keeps_its_twist_while_both_segments_move() {
        let mut frame = [BoneTransform::IDENTITY; 2];
        let twist = Quaternion {
            axis: Vec3(0., 0., 1.),
            w: 0.,
        };
        frame[1].rotation = twist;
        match_limb(&mut frame, Vec3::ZERO, Vec3(4., 0., 0.), 0, 1, 0.25);
        assert_eq!(frame[0].origin, Vec3(1.5, 0., 0.));
        assert_eq!(frame[1].origin, Vec3(3.5, 0., 0.));
        assert_eq!(frame[1].rotation, frame[0].rotation.multiply(twist));
        assert!((frame[0].rotation.rotate(Vec3(0., 0., 1.)).0 - 1.).abs() < 0.00001);
    }
    #[cfg_attr(test, test)]
    fn short_chain_uses_only_available_bodies() {
        let parents = [-1, 0, 1, 2];
        let matrix = average_matrix(&parents, Chain { tip: 2, length: 5 }, |i| {
            Some([i as f32; 16])
        });
        let point = average_point(&parents, Chain { tip: 3, length: 2 }, |i| {
            Some(Vec3(i as f32, 0., 0.))
        });
        assert_eq!(matrix[12], 1.0);
        assert_eq!(point, Vec3(2.5, 0., 0.));
    }
    #[cfg_attr(test, test)]
    fn missing_body_ends_chain_and_cycles_are_bounded() {
        let cycle = Chain {
            tip: 2,
            length: i32::MAX,
        };
        let mut visits = Vec::new();
        let p = average_point(&[2, 0, 1], cycle, |i| {
            visits.push(i);
            Some(Vec3::UP)
        });
        assert_eq!(visits, [2, 1, 0]);
        assert_eq!(p, Vec3::UP);
        let p = average_point(&[-1, 0, 1], cycle, |i| {
            (i != 1).then_some(Vec3(i as f32, 0., 0.))
        });
        assert_eq!(p, Vec3(2., 0., 0.));
        assert_eq!(average_matrix(&[-1], cycle, |_| unreachable!()), [0.; 16]);
    }
}
