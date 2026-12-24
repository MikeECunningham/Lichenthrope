// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Borrowed views of model data for this extraction only. Cache entries
//! keep asset identities and device allocations, never pointers to a Vec.
use super::device::{Buffer, Commands, Context};
use super::{Ptr, vk};
use crate::view;
use vk::BufferUsageFlags as Usage;

pub(super) struct Model<'a> {
    pub id: usize,
    path: &'a [u8],
    vertices: &'a [f32],
    indices: &'a [u32],
    uv: &'a [f32],
    aux: &'a [f32],
    ids: &'a [[f32; 4]],
    weights: &'a [[f32; 4]],
    morphs: &'a [[f32; 3]],
    pub count: u32,
    pub faces: u32,
}
impl<'a> Model<'a> {
    /// The model's vector storage must remain frozen during extraction.
    pub unsafe fn borrow(p: Ptr, pose: Option<&'a [[f32; 3]]>) -> Option<Self> {
        if p.is_null() {
            return None;
        }
        let vertices: &[f32] = unsafe { view::elements::<4>(p.add(8)).read_slice() };
        let indices: &[u32] = unsafe { view::elements::<4>(p.add(200)).read_slice() };
        let count = vertices.len() / 3;
        let faces = indices.len() / 3;
        if count == 0 || faces == 0 {
            return None;
        }
        let (ids, weights, morphs): (&[[f32; 4]], &[[f32; 4]], &[[f32; 3]]) =
            if let Some(changes) = pose {
                unsafe {
                    (
                        view::elements::<16>(p.add(248)).read_slice(),
                        view::elements::<16>(p.add(224)).read_slice(),
                        changes,
                    )
                }
            } else {
                (&[], &[], &[])
            };
        if pose.is_some() && (ids.len() < count || weights.len() < count) {
            return None;
        }
        Some(Self {
            id: p as usize,
            path: unsafe { view::characters(p.add(664)).read_slice() },
            vertices: &vertices[..count * 3],
            indices: &indices[..faces * 3],
            uv: unsafe { view::elements::<4>(p.add(128)).read_slice() },
            aux: if pose.is_some() {
                &[]
            } else {
                unsafe { view::elements::<4>(p.add(176)).read_slice() }
            },
            ids,
            weights,
            morphs,
            count: count.try_into().ok()?,
            faces: faces.try_into().ok()?,
        })
    }
    pub fn morphs(&self) -> Option<&[[f32; 3]]> {
        self.morphs.get(..self.count as usize)
    }
}

#[derive(PartialEq, Eq)]
pub(super) struct Shape {
    path: Box<[u8]>,
    pub count: u32,
    pub faces: u32,
}
impl Shape {
    pub fn matches(&self, model: &Model<'_>) -> bool {
        self.count == model.count && self.faces == model.faces && self.path.as_ref() == model.path
    }
}
#[derive(Copy, Clone)]
pub(super) struct Streams {
    pub vertices: u64,
    pub indices: u64,
    pub uv: u64,
    pub aux: u64,
    pub weights: u64,
}
pub(super) struct Geometry {
    pub shape: Shape,
    pub streams: Streams,
    _input: Buffer,
    staging: Option<Buffer>,
}
pub(super) fn usage() -> Usage {
    Usage::ACCELERATION_STRUCTURE_BUILD_INPUT_READ_ONLY_KHR | Usage::STORAGE_BUFFER
}
#[derive(Debug, PartialEq, Eq)]
struct Offsets {
    aux: u64,
    weights: u64,
    indices: u64,
    uv: u64,
    total: u64,
}
impl Offsets {
    fn for_model(vertices: u32, faces: u32, skin: bool) -> Self {
        let positions = 12 * u64::from(vertices);
        let bone_bytes = 16 * u64::from(vertices);
        let ids = positions.next_multiple_of(16);
        let indices = if skin { ids + bone_bytes * 2 } else { ids };
        let uv = (indices + 12 * u64::from(faces)).next_multiple_of(16);
        let end = uv + 8 * u64::from(vertices);
        let aux = if skin { ids } else { end.next_multiple_of(16) };
        Self {
            aux,
            weights: if skin { ids + bone_bytes } else { 0 },
            indices,
            uv,
            total: if skin { end } else { aux + positions },
        }
    }
}

impl Geometry {
    pub fn allocate(ctx: &Context, m: &Model<'_>, skin: bool) -> Option<Self> {
        let n = m.count as usize;
        let offsets = Offsets::for_model(m.count, m.faces, skin);
        let input = ctx.buffer(offsets.total, usage() | Usage::TRANSFER_DST, false)?;
        let mut staging = ctx.buffer(offsets.total, Usage::TRANSFER_SRC, true)?;
        staging.put(0, m.vertices);
        staging.put(offsets.indices, m.indices);
        staging.write(offsets.uv, n * 8, Some(bytemuck::cast_slice(m.uv)));
        if skin {
            staging.put(offsets.aux, m.ids.get(..n)?);
            staging.put(offsets.weights, m.weights.get(..n)?);
        } else {
            staging.write(offsets.aux, n * 12, Some(bytemuck::cast_slice(m.aux)));
        }
        let base = input.address;
        let streams = Streams {
            vertices: base,
            indices: base + offsets.indices,
            uv: base + offsets.uv,
            aux: base + offsets.aux,
            weights: base + offsets.weights,
        };
        let shape = Shape {
            path: m.path.into(),
            count: m.count,
            faces: m.faces,
        };
        Some(Self {
            shape,
            streams,
            _input: input,
            staging: Some(staging),
        })
    }
    pub fn uploaded(&self) -> bool {
        self.staging.is_none()
    }
    pub fn upload(&mut self, c: &Commands<'_>) -> bool {
        if let Some(staging) = self.staging.take() {
            c.copy(&staging, &self._input);
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Offsets;
    #[test]
    fn mesh_streams_align_bindless_loads_and_never_overlap() {
        for n in 1..512 {
            for faces in [1, 2, 3, 117, 429] {
                for skin in [false, true] {
                    let o = Offsets::for_model(n, faces, skin);
                    for offset in [o.aux, o.indices, o.uv, o.weights] {
                        assert_eq!(offset % 16, 0)
                    }
                    let n = u64::from(n);
                    assert!(o.indices >= n * 12 && o.uv >= o.indices + u64::from(faces) * 12);
                    if skin {
                        assert!(
                            o.aux >= n * 12
                                && o.weights >= o.aux + n * 16
                                && o.indices >= o.weights + n * 16
                        );
                        assert_eq!(o.total, o.uv + 8 * n);
                    } else {
                        assert!(o.aux >= o.uv + n * 8);
                        assert_eq!(o.total, o.aux + 12 * n);
                    }
                }
            }
        }
    }
}
