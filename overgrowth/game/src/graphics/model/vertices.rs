// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Model import keeps two permutations so that a morph has precisely the same
//! vertex and skinning layout as its base. All streams use the same gather.
#![forbid(unsafe_code)]
use crate::view::order::indices::permutation;

/// Group positions lexicographically. UV seams and, when computing tangents,
/// split normals must stay independent. The engine's permutation preserves
/// the original representative of ties, which matters for morph targets.
pub(super) fn collapse(
    positions: &[f32],
    normals: &[f32],
    uvs: &[f32],
    faces: &mut [u32],
) -> Option<Vec<i32>> {
    let (positions, tail) = positions.as_chunks::<3>();
    let count = positions.len();
    if count == 0
        || count > i32::MAX as usize
        || !tail.is_empty()
        || (!normals.is_empty() && normals.len() < count * 3)
        || (!uvs.is_empty() && uvs.len() < count * 2)
        || faces.iter().any(|&i| i as usize >= count)
    {
        return None;
    }
    let mut keys = Vec::with_capacity(count);
    for (i, &point) in positions.iter().enumerate() {
        let mut key = [0.0; 8];
        key[..3].copy_from_slice(&point);
        if !normals.is_empty() {
            key[3..6].copy_from_slice(&normals[3 * i..3 * i + 3]);
        }
        if !uvs.is_empty() {
            key[6..].copy_from_slice(&uvs[2 * i..2 * i + 2]);
        }
        if !key.iter().all(|v| v.is_finite()) {
            return None;
        }
        keys.push(key);
    }
    let sorted = permutation(count, false, None, |a, b| keys[a] < keys[b]);
    let mut unique = Vec::with_capacity(count);
    let mut remap = vec![0_u32; count];
    let mut previous = None;
    for old in sorted {
        if previous != Some(keys[old]) {
            unique.push(old as i32);
            previous = Some(keys[old]);
        }
        remap[old] = unique.len() as u32 - 1;
    }
    for face in faces {
        *face = remap[*face as usize];
    }
    Some(unique)
}

/// Validate every parallel stream before writing any of them. Empty streams
/// are allowed for OBJ imports and for position-only morph targets.
pub(super) fn reorder<const N: usize>(
    mut streams: [(&mut [f32], usize); N],
    indices: &[i32],
) -> bool {
    let mut required = indices.len();
    for &i in indices {
        if i < 0 {
            return false;
        }
        required = required.max(i as usize + 1);
    }
    if streams
        .iter()
        .any(|(data, width)| *width == 0 || (!data.is_empty() && data.len() / width < required))
    {
        return false;
    }
    let mut tmp = Vec::with_capacity(indices.len() * 4);
    for (data, stride) in &mut streams {
        if data.is_empty() {
            continue;
        }
        tmp.clear();
        for &index in indices {
            let begin = index as usize * *stride;
            tmp.extend_from_slice(&data[begin..begin + *stride]);
        }
        data[..tmp.len()].copy_from_slice(&tmp);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seams_and_normals_follow_tangent_settings() {
        let points = [2., 0., 0., -0., 0., 0., 0., 0., 0., 0., 0., 0.];
        let uvs = [0., 0., 1., 0., 1., 0., 0., 0.];
        let normals = [0., 0., 1., 0., 1., 0., 0., 0., 1., 0., 1., 0.];
        let mut indices = [0, 1, 2, 2, 3, 0];
        let unique = collapse(&points, &[], &uvs, &mut indices).unwrap();
        assert_eq!(unique, [3, 1, 0]);
        assert_eq!(indices, [2, 1, 1, 1, 0, 2]);
        let unique = collapse(&points, &normals, &uvs, &mut indices).unwrap();
        assert_eq!(unique, [2, 3, 1, 0]);
    }

    #[test]
    fn permute_morph_uv_and_weights_in_lockstep() {
        let mut morph = [1., 2., 3., 4., 5., 6., 7., 8., 9.];
        let mut uv = [0., 1., 2., 3., 4., 5.];
        let mut weights = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0.];
        assert!(reorder(
            [
                (&mut morph, 3),
                (&mut uv, 2),
                (&mut weights, 4),
                (&mut [], 3)
            ],
            &[2, 0]
        ));
        assert_eq!(&morph[..6], &[7., 8., 9., 1., 2., 3.]);
        assert_eq!(&uv[..4], &[4., 5., 0., 1.]);
        assert_eq!(&weights[..8], &[0., 0., 1., 0., 1., 0., 0., 0.]);
    }

    #[test]
    fn invalid_geometry_cannot_partially_reorder_a_model() {
        let mut morph = [1., 2., 3., 4., 5., 6.];
        let old = morph;
        assert!(!reorder([(&mut morph, 3), (&mut [0., 0.], 2)], &[1, 0]));
        assert!(!reorder([(&mut morph, 3)], &[-1]));
        assert_eq!(morph, old);
        assert!(collapse(&morph, &[], &[], &mut [0, 2, 1]).is_none());
        assert!(collapse(&morph, &[0.], &[], &mut [0, 1, 1]).is_none());
    }
}
