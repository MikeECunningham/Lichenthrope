// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Static collision shapes, visited in scene order. A key is local to the
//! walk. Only the referenced geometry and transform enter the cache identity.
#![forbid(unsafe_code)]
use crate::movement::{
    Vec3,
    affine::{Matrix, point},
};
use std::collections::HashMap;

pub(super) const BOX_VERTICES: [f32; 24] = [
    0.5, -0.5, -0.5, 0.5, -0.5, 0.5, -0.5, -0.5, 0.5, -0.5, -0.5, -0.5, 0.5, 0.5, -0.5, 0.5, 0.5,
    0.5, -0.5, 0.5, 0.5, -0.5, 0.5, -0.5,
];
pub(super) const BOX_FACES: [u32; 36] = [
    0, 1, 3, 4, 7, 5, 0, 4, 1, 1, 5, 2, 2, 6, 3, 4, 0, 7, 1, 2, 3, 7, 6, 5, 4, 5, 1, 5, 6, 2, 6, 7,
    3, 0, 3, 7,
];

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub(super) enum Model {
    Prop(i32),
    Terrain(usize),
    Hint,
}

pub(super) struct Shape<'a> {
    pub model: Model,
    pub vertices: &'a [f32],
    pub indices: &'a [u32],
    pub transform: Matrix,
}

#[derive(Default)]
pub(super) struct Fingerprint {
    data: blake3::Hasher,
    seen: HashMap<Model, blake3::Hash>,
}

impl Fingerprint {
    pub fn field<T: bytemuck::Pod>(&mut self, values: &[T]) {
        let bytes = bytemuck::cast_slice(values);
        self.data
            .update(&(bytes.len() as u64).to_le_bytes())
            .update(bytes);
    }

    pub fn include(&mut self, shape: Shape<'_>) {
        let model = *self.seen.entry(shape.model).or_insert_with(|| {
            let mut raw = blake3::Hasher::new();
            raw.update(&(shape.vertices.len() as u64).to_le_bytes());
            raw.update(bytemuck::cast_slice(shape.vertices));
            raw.update(bytemuck::cast_slice(shape.indices));
            raw.finalize()
        });
        self.field(model.as_bytes());
        self.field(&shape.transform);
    }

    pub fn finish(self) -> [u8; 16] {
        self.data.finalize().as_bytes()[..16].try_into().unwrap()
    }
}

#[derive(Default)]
pub(super) struct Geometry {
    pub vertices: Vec<f32>,
    pub faces: Vec<u32>,
    remap: HashMap<Model, Option<Vec<u32>>>,
}

// Weld in model space, as in the editor. Preserve the lowest *referenced*
// index for each coordinate and the original triangle order. Four qsorts
// and a set of unchecked remap arrays used to run on every instance.
fn weld(vertices: &[f32], faces: &[u32]) -> Option<Vec<u32>> {
    if faces.is_empty() || !faces.len().is_multiple_of(3) || !vertices.len().is_multiple_of(3) {
        return None;
    }
    let mut used = vec![u32::MAX; vertices.len() / 3];
    for &i in faces {
        *used.get_mut(i as usize)? = i;
    }
    let mut first = HashMap::with_capacity(used.len().min(faces.len()));
    for (v, i) in vertices.chunks_exact(3).zip(&mut used) {
        if !v.iter().all(|n| n.is_finite()) {
            return None;
        }
        if *i == u32::MAX {
            continue;
        }
        let key: [u32; 3] = std::array::from_fn(|k| if v[k] == 0. { 0 } else { v[k].to_bits() });
        *i = *first.entry(key).or_insert(*i);
    }
    Some(faces.iter().map(|&i| used[i as usize]).collect())
}

impl Geometry {
    pub fn append(&mut self, shape: Shape<'_>) -> bool {
        let start = self.vertices.len();
        let Some(indices) = self
            .remap
            .entry(shape.model)
            .or_insert_with(|| weld(shape.vertices, shape.indices))
            .as_ref()
        else {
            return false;
        };
        if !shape.transform.iter().all(|f| f.is_finite())
            || start.saturating_add(shape.vertices.len()) > i32::MAX as usize
            || self.faces.len().saturating_add(indices.len()) > i32::MAX as usize
        {
            return false;
        }
        self.vertices.reserve(shape.vertices.len());
        for p in shape.vertices.chunks_exact(3) {
            let Vec3(x, y, z) = point(&shape.transform, Vec3(p[0], p[1], p[2]));
            self.vertices.extend_from_slice(&[x, y, z]);
        }
        let base = (start / 3) as u32;
        self.faces.extend(indices.iter().map(|&i| i + base));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movement::affine::IDENTITY;
    const XYZ: [f32; 12] = [0., 0., 0., 0., 1., 0., 1., 0., 0., -0., 0., 0.];

    #[test]
    fn malformed_unreferenced_and_duplicate_vertices() {
        assert_eq!(weld(&XYZ, &[3, 1, 2]), Some(vec![3, 1, 2]));
        assert_eq!(
            weld(&XYZ, &[3, 1, 2, 0, 2, 1]),
            Some(vec![0, 1, 2, 0, 2, 1])
        );
        assert!(weld(&[], &[]).is_none());
        assert!(weld(&XYZ, &[0, 1, 7]).is_none());
        assert!(weld(&XYZ, &[2, 1]).is_none());
        assert!(weld(&[f32::NAN; 9], &[0, 1, 2]).is_none());
    }

    #[test]
    fn collisions_and_placements_invalidate_the_key_but_load_order_ids_do_not() {
        let key = |id, height: f32, shift: f32| {
            let mut hash = Fingerprint::default();
            let mut transform = IDENTITY;
            transform[12] = shift;
            let mut vertices = XYZ;
            vertices[4] = height;
            hash.include(Shape {
                model: Model::Prop(id),
                vertices: &vertices,
                indices: &[0, 1, 2],
                transform,
            });
            hash.finish()
        };
        let a = key(11, 1., 0.);
        assert_eq!(a, key(19, 1., 0.));
        assert_ne!(a, key(11, 1.25, 0.));
        assert_ne!(a, key(11, 1., -0.1));
    }

    #[test]
    fn repeated_model_reuses_topology_with_independent_transforms() {
        let mut mesh = Geometry::default();
        for shift in [1., 5.] {
            let mut transform = IDENTITY;
            transform[12] = shift;
            assert!(mesh.append(Shape {
                model: Model::Prop(8),
                vertices: &XYZ,
                indices: &[3, 1, 2],
                transform
            }));
        }
        assert_eq!(mesh.remap.len(), 1);
        assert_eq!(mesh.faces, [3, 1, 2, 7, 5, 6]);
        assert_eq!(mesh.vertices[0], 1.);
        assert_eq!(mesh.vertices[12], 5.);
    }
}
