// SPDX-License-Identifier: Apache-2.0
//! Environment instance formats used by Overgrowth and by legacy mods.
//! An entire draw, including its translations, fits in a single reservation.
//! The shader cache is valid only for adjacent batches from the same pass.
#![forbid(unsafe_code)]
use crate::graphics::vertex_layout::Source;
use std::{cell::Cell, sync::LazyLock};

#[derive(Default)]
struct Scratch {
    key: Vec<u8>,
    data: Vec<f32>,
}
thread_local! { static SPARE: Cell<Scratch> = Cell::default(); }

pub(crate) struct Pass {
    scratch: Scratch,
    program: Option<i32>,
    pub(crate) uploads: Uploads,
}

impl Default for Pass {
    fn default() -> Self {
        Self {
            scratch: SPARE.take(),
            program: None,
            uploads: Uploads::default(),
        }
    }
}
impl Drop for Pass {
    fn drop(&mut self) {
        // Reuse CPU capacity, never the graphics context's previous binding.
        SPARE.set(std::mem::take(&mut self.scratch));
    }
}

impl Pass {
    pub(super) fn retain_upload(&mut self, group: Group, binding: Binding) {
        self.uploads.remember(group, binding, &self.scratch.data);
    }
    pub(super) fn program(&self, key: &[u8]) -> Option<i32> {
        self.program.filter(|_| self.scratch.key == key)
    }
    pub(super) fn remember(&mut self, key: &[u8], program: i32) {
        if self.program.is_none() || self.scratch.key != key {
            self.scratch.key.clear();
            self.scratch.key.extend_from_slice(key);
        }
        self.program = Some(program);
    }
    pub(crate) fn invalidate(&mut self) {
        self.program = None;
    }
    pub(super) fn prepare(&mut self, layout: Layout, count: usize) -> Batch<'_> {
        let floats = match layout {
            Layout::Attributes => 18, // xyz, xyz, quaternion, tint, detail
            Layout::Uniform => 19,    // std140 4 vec4s, followed by xyz
            Layout::Legacy => 36,     // mat4, 3 rotation columns, tint, detail
        };
        self.scratch.data.resize(floats * count, 0.);
        Batch {
            layout,
            count,
            data: &mut self.scratch.data,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Layout {
    Attributes,
    Uniform,
    Legacy,
}
impl Layout {
    pub(super) fn limit(self, configured: usize, block_bytes: usize) -> usize {
        match self {
            Self::Attributes => configured,
            Self::Uniform => configured.min(block_bytes / 64),
            Self::Legacy => configured.min(block_bytes / 144),
        }
    }
}

/// Frame-ring allocations remain live through the end of the display frame.
/// Store only bindings, never mapped addresses. The owner is one ordered
/// visibility list, reused once for the matching camera's color pass.
#[derive(Default)]
pub(crate) struct Uploads {
    frame: Option<u64>,
    writing: bool,
    entries: Vec<(Group, Binding)>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Group {
    pub start: usize,
    pub count: usize,
    pub model: usize,
    pub layout: Layout,
}
#[derive(Clone, Copy)]
pub(super) struct Binding {
    pub buffer: u32,
    pub offset: u32,
    pub uniform: u32,
    pub streams: [Source; 5],
    pub check: Option<blake3::Hash>,
}
static SKIP: LazyLock<bool> =
    LazyLock::new(|| std::env::var_os("LICH_DISABLE_INSTANCE_REUSE").is_some());
static CHECK: LazyLock<bool> = LazyLock::new(|| std::env::var_os("LICH_CHECK_CULLING").is_some());
impl Uploads {
    pub(crate) fn clear(&mut self) {
        self.entries.clear();
        self.frame = None;
        self.writing = false;
    }
    pub(crate) fn begin(&mut self, prepass: bool) {
        if !*SKIP {
            self.begin_at(
                prepass,
                crate::graphics::vboringcontainer::frame_ring_frame(),
            );
        }
    }
    fn begin_at(&mut self, prepass: bool, frame: u64) {
        if prepass || self.frame != Some(frame) {
            self.clear();
        }
        self.writing = prepass;
        if prepass {
            self.frame = Some(frame);
        }
    }
    pub(super) fn remember(&mut self, key: Group, binding: Binding, data: &[f32]) {
        if self.writing {
            debug_assert!(
                self.entries
                    .last()
                    .is_none_or(|(prev, _)| prev.start < key.start)
            );
            self.entries.push((
                key,
                Binding {
                    check: (*CHECK).then(|| blake3::hash(bytemuck::cast_slice(data))),
                    ..binding
                },
            ));
        }
    }
    pub(super) fn get(&self, key: Group) -> Option<Binding> {
        if self.writing || self.entries.is_empty() {
            return None;
        }
        // A shader can skip a batch or reflect a smaller uniform block.
        // Search by range in this list instead of relying on draw order.
        self.entries
            .binary_search_by_key(&key.start, |(g, _)| g.start)
            .ok()
            .map(|index| self.entries[index])
            .filter(|(g, _)| *g == key)
            .map(|(_, binding)| binding)
    }
}

pub(super) struct Surface {
    pub tint: [f32; 4],
    pub detail: [f32; 4],
}

pub(super) fn detail(factor: f32, scales: impl Iterator<Item = f32>) -> [f32; 4] {
    let mut fields = [1.; 4];
    for (field, scale) in fields.iter_mut().zip(scales) {
        *field = factor * scale;
    }
    fields
}

pub(super) struct Batch<'a> {
    layout: Layout,
    count: usize,
    pub data: &'a mut [f32],
}
impl Batch<'_> {
    pub(super) fn modern(
        &mut self,
        i: usize,
        position: [f32; 3],
        scale: [f32; 3],
        rotation: [f32; 4],
        surface: Surface,
    ) {
        let n = self.count;
        let data = &mut *self.data;
        if self.layout == Layout::Attributes {
            for (offset, values) in [(0, position), (3, scale)] {
                let start = offset * n + 3 * i;
                data[start..start + 3].copy_from_slice(&values);
            }
            for (offset, values) in [(6, rotation), (10, surface.tint), (14, surface.detail)] {
                let start = offset * n + 4 * i;
                data[start..start + 4].copy_from_slice(&values);
            }
        } else {
            let start = 16 * n + 3 * i;
            data[start..start + 3].copy_from_slice(&position);
            let item = &mut data[16 * i..][..16];
            item[..3].copy_from_slice(&scale);
            item[3] = 0.; // std140 vec3 padding cannot inherit a prior batch.
            item[4..8].copy_from_slice(&rotation);
            item[8..12].copy_from_slice(&surface.tint);
            item[12..].copy_from_slice(&surface.detail);
        }
    }
    pub(super) fn legacy(
        &mut self,
        i: usize,
        transform: &[f32; 16],
        rotation: &[f32; 12],
        surface: Surface,
    ) {
        let item = &mut self.data[i * 36..][..36];
        item[..16].copy_from_slice(transform);
        item[16..28].copy_from_slice(rotation);
        item[28..32].copy_from_slice(&surface.tint);
        item[32..].copy_from_slice(&surface.detail);
    }
    pub(super) fn uniform_bytes(&self) -> u32 {
        match self.layout {
            Layout::Attributes => 0,
            Layout::Uniform => self.count as u32 * 64,
            Layout::Legacy => self.count as u32 * 144,
        }
    }
    pub(super) fn streams(&self, name: u32, offset: u32) -> [Source; 5] {
        let mut streams = [Source::default(); 5];
        let columns: &[usize] = match self.layout {
            Layout::Attributes => &[0, 3, 6, 10, 14],
            Layout::Uniform => &[16],
            Layout::Legacy => &[],
        };
        for (stream, &column) in streams.iter_mut().zip(columns) {
            *stream = Source::packed(
                name,
                u64::from(offset) + (4 * column * self.count) as u64,
                0,
            );
        }
        streams
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streams_are_local_to_one_list_and_frame_and_match_reflected_ranges() {
        let mut uploads = Uploads::default();
        let key = Group {
            start: 8,
            model: 15,
            count: 12,
            layout: Layout::Uniform,
        };
        let binding = Binding {
            buffer: 7,
            offset: 0,
            uniform: 768,
            streams: [Source::default(); 5],
            check: None,
        };
        uploads.begin_at(true, 9);
        uploads.remember(key, binding, &[]);
        uploads.remember(Group { start: 104, ..key }, binding, &[]);
        assert!(uploads.get(key).is_none());
        uploads.begin_at(false, 9);
        assert_eq!(uploads.get(key).unwrap().buffer, 7);
        assert_eq!(
            uploads.get(Group { start: 104, ..key }).unwrap().uniform,
            768
        );
        for different in [
            Group {
                layout: Layout::Attributes,
                ..key
            },
            Group { count: 6, ..key },
            Group {
                start: 104,
                model: 16,
                ..key
            },
            Group { start: 56, ..key },
        ] {
            assert!(uploads.get(different).is_none());
        }
        uploads.begin_at(false, 10);
        assert!(uploads.get(key).is_none());
        uploads.begin_at(true, 12);
        uploads.remember(key, binding, &[]);
        uploads.clear();
        uploads.begin_at(false, 12);
        assert!(uploads.get(key).is_none());
    }

    fn surface() -> Surface {
        Surface {
            tint: [1., 2., 3., 4.],
            detail: [5., 6., 7., 8.],
        }
    }
    #[test]
    fn adjacent_materials_can_reuse_a_program_but_a_new_pass_cannot() {
        let mut pass = Pass::default();
        pass.remember(b"env", 2);
        assert_eq!(pass.program(b"env"), Some(2));
        assert_eq!(pass.program(b"env #shadow"), None);
        pass.invalidate();
        assert_eq!(pass.program(b"env"), None);
        pass.remember(b"env", 7);
        drop(pass);
        assert_eq!(Pass::default().program(b"env"), None);
    }
    #[test]
    fn full_and_partial_batches_preserve_each_shader_layout() {
        let mut pass = Pass::default();
        for n in [1, 2, 100, 256, 2048, 3] {
            for layout in [Layout::Attributes, Layout::Uniform, Layout::Legacy] {
                let mut batch = pass.prepare(layout, n);
                batch.data.fill(f32::NAN);
                for i in 0..n {
                    let v = i as f32;
                    if layout == Layout::Legacy {
                        batch.legacy(i, &[v; 16], &[11.; 12], surface());
                    } else {
                        batch.modern(i, [v; 3], [9.; 3], [10.; 4], surface());
                    }
                }
                assert!(batch.data.iter().all(|x| x.is_finite()));
                let streams = batch.streams(42, 512);
                for i in 0..n {
                    let v = i as f32;
                    let data = &*batch.data;
                    match layout {
                        Layout::Attributes => {
                            assert_eq!(batch.uniform_bytes(), 0);
                            assert_eq!(streams[4], Source::packed(42, 512 + 56 * n as u64, 0));
                            assert_eq!(data[3 * i], v);
                            assert_eq!(data[3 * n + 3 * i], 9.);
                            assert_eq!(data[6 * n + 4 * i], 10.);
                            assert_eq!(data[10 * n + 4 * i], 1.);
                            assert_eq!(data[14 * n + 4 * i + 3], 8.);
                        }
                        Layout::Uniform => {
                            assert_eq!(streams[0], Source::packed(42, 512 + 64 * n as u64, 0));
                            assert_eq!(data[16 * n + 3 * i], v);
                            assert_eq!(
                                &data[16 * i..][..16],
                                &[
                                    9., 9., 9., 0., 10., 10., 10., 10., 1., 2., 3., 4., 5., 6., 7.,
                                    8.
                                ]
                            );
                        }
                        Layout::Legacy => {
                            assert_eq!(streams, [Source::default(); 5]);
                            assert_eq!(data[36 * i], v);
                            assert_eq!(data[36 * i + 27], 11.);
                            assert_eq!(data[36 * i + 28], 1.);
                            assert_eq!(data[36 * i + 35], 8.);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn reflected_blocks_bound_draws_and_extra_detail_scales_are_ignored() {
        assert_eq!(Layout::Uniform.limit(1024, 16384), 256);
        assert_eq!(Layout::Legacy.limit(100, 14400), 100);
        assert_eq!(Layout::Legacy.limit(100, 143), 0);
        assert_eq!(Layout::Attributes.limit(2048, 0), 2048);
        assert_eq!(detail(2., [4., 3.].into_iter()), [8., 6., 1., 1.]);
        assert_eq!(
            detail(2., [4., 3., 2., 1., 0.].into_iter()),
            [8., 6., 4., 2.]
        );
    }
}
