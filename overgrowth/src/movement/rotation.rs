// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Conversions shared by the pose, animation clip, constraint and ragdoll paths.
use super::{BoneTransform, Quaternion, Vec3};

pub fn normalize(q: Quaternion) -> Quaternion {
    let length = (q.axis.dot(q.axis) + q.w * q.w).sqrt();
    Quaternion {
        axis: q.axis / length,
        w: q.w / length,
    }
}

/// QuaternionFromMat4 in Source/Math/quaternions.cpp. Keep the component
/// signs and normalization order: q and -q do not average identically.
pub fn relative_rotation(m: &[f32; 16]) -> Quaternion {
    let trace = m[0] + m[5] + m[10];
    let (x, y, z, w, t) = if trace > 0.0 {
        let t = trace + 1.0;
        (m[6] - m[9], m[8] - m[2], m[1] - m[4], t, t)
    } else if m[0] > m[5] && m[0] > m[10] {
        let t = m[0] - m[5] - m[10] + 1.0;
        (t, m[1] + m[4], m[8] + m[2], m[6] - m[9], t)
    } else if m[5] > m[10] {
        let t = -m[0] + m[5] - m[10] + 1.0;
        (m[1] + m[4], t, m[6] + m[9], m[8] - m[2], t)
    } else {
        let t = -m[0] - m[5] + m[10] + 1.0;
        (m[8] + m[2], m[6] + m[9], t, m[1] - m[4], t)
    };
    let scale = t.sqrt() * 0.5;
    normalize(Quaternion {
        axis: Vec3(x, y, z) * scale,
        w: w * scale,
    })
}

/// Mat4FromQuaternion uses the supplied quaternion directly. Some clips have
/// non-unit rotations, so normalizing before this conversion changes the pose.
pub fn matrix_from_quaternion(rotation: Quaternion) -> [f32; 16] {
    let Vec3(x, y, z) = rotation.axis;
    let w = rotation.w;
    let (x2, y2, z2) = (x + x, y + y, z + z);
    let (xx, yy, zz) = (x * x2, y * y2, z * z2);
    let (xy, xz, yz) = (x * y2, x * z2, y * z2);
    let (wx, wy, wz) = (w * x2, w * y2, w * z2);
    [
        1.0 - yy - zz,
        xy + wz,
        xz - wy,
        0.0,
        xy - wz,
        1.0 - xx - zz,
        yz + wx,
        0.0,
        xz + wy,
        yz - wx,
        1.0 - xx - yy,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
    ]
}

/// Evaluate one bone in the original root-to-tip order. A complete pose can
/// reuse an already computed prefix. Bound the walk on malformed parent cycles.
pub fn world_bone(
    local: &[BoneTransform],
    parents: &[i32],
    id: usize,
    solved: &[BoneTransform],
    path: &mut Vec<usize>,
) -> BoneTransform {
    path.clear();
    let mut bone = id;
    let mut current = loop {
        let Some(&transform) = local.get(bone) else {
            return BoneTransform::IDENTITY;
        };
        let Some(&parent) = parents.get(bone) else {
            return BoneTransform::IDENTITY;
        };
        if parent == -1 {
            break transform;
        }
        if let Some(value) = solved.get(parent as usize) {
            break value.compose(transform);
        }
        if path.len() == local.len() {
            return BoneTransform::IDENTITY;
        }
        path.push(bone);
        bone = parent as usize;
    };
    while let Some(child) = path.pop() {
        current = current.compose(local[child]);
    }
    current
}
