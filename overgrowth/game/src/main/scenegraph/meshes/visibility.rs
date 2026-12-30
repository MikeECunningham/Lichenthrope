// SPDX-License-Identifier: Apache-2.0
//! Plain, ordered render data for all cameras. Workers read only bounds
//! and write disjoint bitsets. Slot lookup and draw calls stay on the
//! graphics thread. Material order never depends on worker completion.
#![forbid(unsafe_code)]
use bevy_tasks::{ComputeTaskPool, TaskPool};
use glam::Vec4;

#[derive(Copy, Clone, PartialEq, Default, Debug)]
pub(super) struct Instance {
    pub(super) center: [f32; 3],
    pub(super) radius: f32,
    pub(super) slot: u32,
    pub(super) batch: u32,
    pub(super) distance_squared: [f32; 2],
}

impl Instance {
    pub(super) fn in_range(&self, eye: [f32; 3], blend: bool) -> bool {
        in_draw_range(eye, self.center, self.radius, self.distance_squared, blend)
    }
}

/// The depth, colour and ray passes select the same levels of detail.
/// During a crossfade both meshes are eligible, even outside the frustum.
#[inline]
pub(crate) fn in_draw_range(
    eye: [f32; 3],
    center: [f32; 3],
    radius: f32,
    distance_squared: [f32; 2],
    blend: bool,
) -> bool {
    use crate::generated::{HIDE_SMALL, LOD_BAND};
    let [mut start, mut end] = distance_squared;
    if start == 0. && end == 0. {
        if !blend {
            return true;
        }
        end = (radius * HIDE_SMALL).powi(2);
    }
    if blend {
        start *= (1. - LOD_BAND).powi(2);
        end *= (1. + LOD_BAND).powi(2);
    }
    let [x, y, z] = std::array::from_fn(|i| center[i] - eye[i]);
    let d = x * x + y * y + z * z;
    d >= start && (end == 0. || d < end)
}

/// Copyable data, consumed by the render sub-app after script pre-draw.
/// A pass can use it for a shadow cascade, water reflection or split view.
#[derive(Default)]
pub struct MeshInput {
    pub(super) objects: Vec<Instance>,
    pub(super) serial: u64,
    pub(super) dirty: super::changes::Pages,
}

pub(super) const PAGE: usize = 256;
impl MeshInput {
    pub fn pages(&self) -> usize {
        self.objects.len().div_ceil(PAGE)
    }

    /// Pack into an owned slot on a Bevy worker. All views borrow the same
    /// immutable batch for a frame, never a borrowed scene pointer.
    pub fn update(&self, page: usize, packed: &mut MeshPage) -> bool {
        let src = self.objects.chunks(PAGE).nth(page).unwrap_or_default();
        let change = self.dirty.changes.get(page).copied().unwrap_or_default();
        let previous = std::mem::replace(&mut packed.version, change.current);
        // A movement notification cannot affect material order, mesh IDs or
        // the number of objects. Rebuild just its SIMD group, including the
        // final partial group. Skipped frames and new pages take the full path.
        if previous != 0 && previous == change.previous
            && change.groups != 0 && change.groups != u64::MAX
            && packed.source.len() == src.len()
        {
            let mut mask = change.groups;
            while mask != 0 {
                let group = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                let first = group * 4;
                let range = first..(first + 4).min(src.len());
                let items = &src[range.clone()];
                packed.source[range].copy_from_slice(items);
                packed.spheres[group] = Spheres::pack(items);
            }
            return true;
        }
        if packed.source == src {
            return false;
        }
        packed.source.clear();
        packed.source.extend_from_slice(src);
        packed.spheres.clear();
        packed.spheres.extend(src.chunks(4).map(Spheres::pack));
        true
    }

    pub fn dirty_pages(&self) -> &[usize] {
        &self.dirty.pending
    }

    pub fn page_changed(&self, page: usize) -> bool {
        self.dirty.changes.get(page).is_some_and(|entry| entry.groups != 0)
    }
}

#[derive(Default, Clone)]
pub struct MeshPage {
    version: u64,
    source: Vec<Instance>,
    spheres: Vec<Spheres>,
}

#[repr(align(64))]
#[derive(Clone, Default)]
struct Spheres {
    x: Vec4,
    y: Vec4,
    z: Vec4,
    outside: Vec4,
}

impl Spheres {
    fn pack(items: &[Instance]) -> Self {
        let mut block = Self::default();
        for (i, item) in items.iter().enumerate() {
            [block.x[i], block.y[i], block.z[i]] = item.center;
            block.outside[i] = -item.radius;
        }
        block
    }

    #[inline]
    fn visible(&self, planes: &[[f32; 4]]) -> u32 {
        let mut mask = 0xf;
        for &[x, y, z, d] in planes {
            // Preserve the original dot product and the exact tangent test.
            let dist = ((self.x * x + self.y * y) + self.z * z) + Vec4::splat(d);
            mask &= !dist.cmple(self.outside).bitmask();
            if mask == 0 {
                break;
            }
        }
        mask
    }
}

// A page's visibility fits into 32 bytes. Four spheres and their radii
// fit into a single cache line, with no per-block padding for lane counts.
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub(super) struct Mask([u64; PAGE / 64]);

impl MeshPage {
    fn visible(&self, planes: &[[f32; 4]], mut emit: impl FnMut(Instance)) {
        for (block, spheres) in self.spheres.iter().enumerate() {
            let base = block * 4;
            let mut mask = spheres.visible(planes);
            if mask == 15
                && let Some(quad) = self.source.get(base..base + 4)
            {
                quad.iter().copied().for_each(&mut emit);
                continue;
            }
            while mask != 0 {
                let index = base + mask.trailing_zeros() as usize;
                let Some(item) = self.source.get(index) else {
                    break;
                };
                emit(*item);
                mask &= mask - 1;
            }
        }
    }

    fn mask(&self, planes: &[[f32; 4]]) -> Mask {
        let mut result = Mask::default();
        for (word, spheres) in result.0.iter_mut().zip(self.spheres.chunks(16)) {
            for (i, lane) in spheres.iter().enumerate() {
                *word |= u64::from(lane.visible(planes)) << (i * 4);
            }
        }
        let count = self.source.len();
        if !count.is_multiple_of(64) {
            result.0[count / 64] &= (1u64 << (count % 64)) - 1;
        }
        result
    }

    fn emit(&self, mask: &Mask, mut draw: impl FnMut(Instance)) {
        for (index, &word) in mask.0.iter().enumerate() {
            let mut word = word;
            while word != 0 {
                draw(self.source[index * 64 + word.trailing_zeros() as usize]);
                word &= word - 1;
            }
        }
    }
}

fn parallel(pool: &TaskPool, pages: &[MeshPage], masks: &mut [Mask], planes: &[[f32; 4]]) {
    let grain = pages.len().div_ceil(pool.thread_num() + 1);
    let run = |pages: &[MeshPage], masks: &mut [Mask]| {
        for (page, mask) in pages.iter().zip(masks) {
            *mask = page.mask(planes);
        }
    };
    let (first, rest) = pages.split_at(grain);
    let (owner, others) = masks.split_at_mut(grain);
    pool.scope(|scope| {
        for (part, dest) in rest.chunks(grain).zip(others.chunks_mut(grain)) {
            scope.spawn(async move { run(part, dest) });
        }
        run(first, owner);
    });
}

pub(super) fn cull(
    pages: &[MeshPage],
    masks: &mut Vec<Mask>,
    planes: &[[f32; 4]],
    mut draw: impl FnMut(Instance),
) {
    if planes.is_empty() {
        for page in pages {
            page.source.iter().copied().for_each(&mut draw)
        }
    // The task barrier can cost more than the dot products on smaller
    // levels. Keep those passes and very short clip lists on the caller.
    } else if pages.len() >= 128
        && planes.len() >= 4
        && let Some(pool) = ComputeTaskPool::try_get()
        && pool.thread_num() >= 2
    {
        masks.resize_with(pages.len(), Mask::default);
        parallel(pool, pages, masks, planes);
        for (page, mask) in pages.iter().zip(masks) {
            page.emit(mask, &mut draw);
        }
    } else {
        for page in pages {
            page.visible(planes, &mut draw);
        }
    }
}
/// A render callback may move a mesh after Bevy prepared its bounds.
/// Keep those bounds local to this view. Copy at most one page at a time
/// and let all untouched runs use the original SIMD and parallel paths.
#[derive(Default)]
pub(super) struct LateBounds {
    pub rows: Vec<usize>,
    scratch: MeshPage,
    masks: Vec<Mask>,
}

impl LateBounds {
    pub fn cull(
        &mut self,
        pages: &[MeshPage],
        planes: &[[f32; 4]],
        mut bounds: impl FnMut(usize) -> ([f32; 3], f32),
        mut emit: impl FnMut(Instance),
    ) {
        let mut start = 0;
        for rows in self.rows.chunk_by(|a, b| a / PAGE == b / PAGE) {
            let index = rows[0] / PAGE;
            cull(&pages[start..index], &mut self.masks, planes, &mut emit);
            let page = &pages[index];
            let mut updated = false;
            for &row in rows {
                let i = row % PAGE;
                let item = &page.source[i];
                let (center, radius) = bounds(item.slot as usize);
                if item.center == center && item.radius == radius {
                    continue;
                }
                if !updated {
                    self.scratch.source.clone_from(&page.source);
                    self.scratch.spheres.clone_from(&page.spheres);
                    updated = true;
                }
                let scratch = &mut self.scratch;
                scratch.source[i].center = center;
                scratch.source[i].radius = radius;
                let block = i / 4;
                scratch.spheres[block] = Spheres::pack(
                    &scratch.source[block * 4..scratch.source.len().min(block * 4 + 4)],
                );
            }
            let live = if updated { &self.scratch } else { page };
            live.visible(planes, &mut emit);
            start = index + 1;
        }
        cull(&pages[start..], &mut self.masks, planes, emit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn late_moves_cross_the_frustum_without_changing_extracted_pages_or_draw_order() {
        let mut input = MeshInput {
            objects: (0..PAGE * 4 + 2)
                .map(|i| Instance {
                    slot: (2 * i) as u32,
                    center: [if i % 2 == 0 { 2. } else { -2. }, 0., 0.],
                    radius: 0.5,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        };
        let pages: Vec<_> = (0..input.pages())
            .map(|i| {
                let mut page = MeshPage::default();
                input.update(i, &mut page);
                page
            })
            .collect();
        let mut late = LateBounds {
            rows: vec![0, 1, 2, PAGE * 2, PAGE * 4 + 1],
            ..Default::default()
        };
        let originals = input.objects.clone();
        for &row in &late.rows {
            input.objects[row].center[0] *= -1.;
        }
        for source in [&input.objects, &originals] {
            let mut actual = Vec::new();
            late.cull(
                &pages,
                &[[1., 0., 0., 0.]],
                |slot| {
                    let item = source[slot / 2];
                    (item.center, item.radius)
                },
                |v| actual.push(v),
            );
            assert_eq!(
                actual,
                source
                    .iter()
                    .copied()
                    .filter(|v| v.center[0] > 0.)
                    .collect::<Vec<_>>()
            );
        }
        assert!(pages.iter().flat_map(|page| &page.source).eq(&originals));
    }

    #[test]
    fn natural_views_crossfade_crowns_and_skip_distant_pebbles() {
        let near = Instance {
            distance_squared: [0., 3600.],
            ..Instance::default()
        };
        let far = Instance {
            distance_squared: [3600., 0.],
            ..Instance::default()
        };
        let rock = Instance {
            radius: 0.2,
            ..Instance::default()
        };
        for x in [49., 60., 72.] {
            assert!(near.in_range([x, 0., 0.], true));
            assert!(far.in_range([x, 0., 0.], true));
        }
        assert!(!near.in_range([75., 0., 0.], true));
        assert!(!far.in_range([45., 0., 0.], true));
        assert!(rock.in_range([30., 0., 0.], true));
        assert!(!rock.in_range([60., 0., 0.], true));
        assert!(rock.in_range([60., 0., 0.], false));
    }

    #[test]
    fn a_distance_boundary_selects_exactly_one_crown_per_camera() {
        let crowns =
            [[0., 3600.], [3600., 32400.], [32400., 0.]].map(|distance_squared| Instance {
                distance_squared,
                ..Instance::default()
            });
        for (x, index) in [
            (0., 0),
            (59.99, 0),
            (60., 1),
            (179.99, 1),
            (180., 2),
            (500., 2),
        ] {
            let visible: Vec<_> = crowns
                .iter()
                .enumerate()
                .filter_map(|(i, c)| c.in_range([x, 0., 0.], false).then_some(i))
                .collect();
            assert_eq!(visible, [index]);
        }
    }

    #[test]
    fn shared_camera_masks_preserve_order_for_partial_and_hidden_pages() {
        assert_eq!(size_of::<Spheres>(), 64);
        let mut input = MeshInput::default();
        for slot in 0..(PAGE as u32 * 129 + 65) {
            input.objects.push(Instance {
                center: [(slot % 19) as f32, (slot % 7) as f32, (slot % 43) as f32],
                radius: (slot % 3) as f32,
                slot,
                distance_squared: [0.; 2],
                batch: slot / 11,
            });
        }
        let pages: Vec<_> = (0..input.pages())
            .map(|i| {
                let mut page = MeshPage::default();
                input.update(i, &mut page);
                page
            })
            .collect();
        let mut masks = vec![Mask::default(); pages.len()];
        let pool = bevy_tasks::TaskPoolBuilder::new().num_threads(3).build();
        for d in [5., -19., 0., -2., f32::NAN] {
            let planes = [
                [1., 0., 0., d],
                [0., 1., 0., d],
                [0., 0., 1., d],
                [-1., 0., 0., d + 10.],
            ];
            let mut expected = Vec::new();
            for page in &pages {
                page.visible(&planes, |item| expected.push((item.slot, item.batch)));
            }
            parallel(&pool, &pages, &mut masks, &planes);
            let mut actual = Vec::new();
            for (page, mask) in pages.iter().zip(&masks) {
                page.emit(mask, |item| actual.push((item.slot, item.batch)));
            }
            assert_eq!(actual, expected);
        }
        for n in 0..=PAGE {
            input.objects.truncate(PAGE);
            input.objects.resize(n, Instance::default());
            let mut page = MeshPage::default();
            input.update(0, &mut page);
            let mut count = 0;
            page.emit(&page.mask(&[]), |_| count += 1);
            assert_eq!(count, n);
        }
    }

    #[test]
    fn visibility_matches_scalar_for_tangents_partial_lanes_and_page_edges() {
        let mut input = MeshInput::default();
        for slot in 0..773 {
            input.objects.push(Instance {
                center: [
                    (slot % 23) as f32 - 11.,
                    (slot % 13) as f32 - 6.,
                    (slot % 9) as f32 - 4.,
                ],
                radius: (slot % 5) as f32 * 0.5,
                slot,
                distance_squared: [0.; 2],
                batch: slot / 8,
            });
        }
        let planes = [
            [1., 0., 0., 0.],
            [0., -1., 0., 2.],
            [0.1, 0.4, 0.7, 0.6],
            [0., 0., -1., 1.],
        ];
        for count in 0..=planes.len() {
            let planes = &planes[..count];
            let mut seen = Vec::new();
            for idx in 0..input.pages() {
                let mut page = MeshPage::default();
                assert!(input.update(idx, &mut page));
                assert!(!input.update(idx, &mut page));
                page.visible(planes, |o| seen.push(o.slot));
            }
            let expected = input
                .objects
                .iter()
                .filter(|o| {
                    planes.iter().all(|[a, b, c, d]| {
                        let [x, y, z] = o.center;
                        a * x + b * y + c * z + d > -o.radius
                    })
                })
                .map(|o| o.slot)
                .collect::<Vec<_>>();
            assert_eq!(seen, expected);
        }
    }

    #[test]
    fn sparse_groups_match_full_repacking_after_skips_and_page_reuse() {
        let mut input = MeshInput::default();
        input.objects.extend((0..PAGE * 2 + 3).map(|i| Instance {
            slot: i as u32,
            center: [i as f32, 0., 0.],
            radius: 1.,
            ..Default::default()
        }));
        input.dirty.rebuild(input.pages());
        let mut pages = vec![MeshPage::default(); input.pages()];
        for (i, page) in pages.iter_mut().enumerate() {
            input.update(i, page);
        }
        let mut skipped = pages[0].clone();
        for tick in 1..=3 {
            input.dirty.begin();
            for row in [tick, 4 * tick, PAGE - 1, 2 * PAGE + 2] {
                input.objects[row].center[0] = -(tick as f32);
                input.objects[row].radius = 0.25;
                input.dirty.mark(row);
            }
            assert_eq!(input.dirty_pages(), [0, 2]);
            for &i in input.dirty_pages() {
                let mut full = MeshPage::default();
                input.update(i, &mut full);
                let page = &mut pages[i];
                assert!(input.update(i, page));
                assert_eq!(page.source, full.source);
                for (a, b) in page.spheres.iter().zip(&full.spheres) {
                    assert_eq!([a.x,a.y,a.z,a.outside], [b.x,b.y,b.z,b.outside]);
                }
                assert!(!input.update(i, page));
            }
        }
        input.update(0, &mut skipped);
        assert_eq!(skipped.source, pages[0].source);
        // Equal-sized buffer from a different page cannot take the patch path.
        input.update(0, &mut pages[1]);
        assert_eq!(pages[0].source, pages[1].source);
        input.objects.swap(0, 1);
        input.dirty.rebuild(input.pages());
        input.update(0, &mut pages[0]);
        assert_eq!(pages[0].source[0].slot, 1);
    }

    #[test]
    fn replacing_or_clearing_a_page_preserves_in_flight_draws() {
        let mut input = MeshInput::default();
        input.objects.resize(2, Instance::default());
        let mut page = MeshPage::default();
        input.update(0, &mut page);
        let original = Arc::new(vec![page]);
        let mut batch = Arc::clone(&original);
        input.objects[0].slot = 22;
        let page = &mut Arc::make_mut(&mut batch)[0];
        assert!(input.update(0, page));
        assert_eq!(original[0].source[0].slot, 0);
        assert_eq!(page.source[0].slot, 22);
        input.objects.clear();
        assert!(input.update(0, page));
        assert!(page.source.is_empty() && page.spheres.is_empty());
    }
}
