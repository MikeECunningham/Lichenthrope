// SPDX-License-Identifier: Apache-2.0
//! Late-latched frustum culling. Each render-world page stores four spheres
//! per lane group, ordered by material. It is independent of the view that
//! will use it. Engine pointers are resolved only on the graphics thread.
use super::Ptr;
use glam::Vec4;
use std::{cell::RefCell, sync::Arc};
mod changes;
mod gather;
mod issue;

#[derive(Copy, Clone, PartialEq, Default, Debug)]
struct Instance {
    center: [f32; 3],
    radius: f32,
    slot: u32,
    batch: u32,
}

/// Copyable data, consumed by the render sub-app after script pre-draw.
/// A pass can use it for a shadow cascade, water reflection or split view.
#[derive(Default)]
pub struct MeshInput {
    objects: Vec<Instance>,
    serial: u64,
    dirty: Vec<bool>,
}

const PAGE: usize = 256;
impl MeshInput {
    pub fn pages(&self) -> usize {
        self.objects.len().div_ceil(PAGE)
    }

    /// Pack into an owned slot on a Bevy worker. All views borrow the same
    /// immutable batch for a frame, never a borrowed scene pointer.
    pub fn update(&self, page: usize, packed: &mut MeshPage) -> bool {
        let src = self.objects.chunks(PAGE).nth(page).unwrap_or_default();
        if packed.source == src {
            return false;
        }
        packed.source.clear();
        packed.source.extend_from_slice(src);
        packed.spheres.clear();
        packed.spheres.extend(src.chunks(4).map(Spheres::pack));
        true
    }

    pub fn dirty_pages(&self) -> impl Iterator<Item = usize> + '_ {
        self.dirty
            .iter()
            .enumerate()
            .filter_map(|(index, &dirty)| dirty.then_some(index))
    }

    pub fn page_changed(&self, page: usize) -> bool {
        self.dirty.get(page).copied().unwrap_or(false)
    }

    pub(crate) unsafe fn gather(&mut self, scene: Ptr) {
        if scene.is_null() {
            self.objects.clear();
            self.dirty.clear();
            self.serial = 0;
        } else {
            // SAFETY: the frame owns the scene throughout extraction.
            unsafe { gather::refresh(scene, self) }
        }
    }
}

#[derive(Default, Clone)]
pub struct MeshPage {
    source: Vec<Instance>,
    spheres: Vec<Spheres>,
}

#[derive(Clone, Default)]
struct Spheres {
    x: Vec4,
    y: Vec4,
    z: Vec4,
    outside: Vec4,
    lanes: u32,
}

impl Spheres {
    fn pack(items: &[Instance]) -> Self {
        let mut block = Self::default();
        for (i, item) in items.iter().enumerate() {
            [block.x[i], block.y[i], block.z[i]] = item.center;
            block.outside[i] = -item.radius;
        }
        block.lanes = (1 << items.len()) - 1;
        block
    }

    #[inline]
    fn visible(&self, planes: &[[f32; 4]]) -> u32 {
        let mut mask = self.lanes;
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

impl MeshPage {
    fn visible(&self, planes: &[[f32; 4]], mut emit: impl FnMut(Instance)) {
        for (block, spheres) in self.spheres.iter().enumerate() {
            let mut mask = spheres.visible(planes);
            while mask != 0 {
                emit(self.source[block * 4 + mask.trailing_zeros() as usize]);
                mask &= mask - 1;
            }
        }
    }
}

#[derive(Default)]
struct Active {
    scene: Ptr,
    count: usize,
    epoch: u64,
    pages: Option<Arc<Vec<MeshPage>>>,
}

thread_local! {
    // Deep engine callbacks also draw previews outside the scheduled passes.
    // Never borrow these cells through a callback or across a frame boundary.
    static ACTIVE: RefCell<Active> = RefCell::default();
    static POOL: RefCell<DrawList> = RefCell::default();
}

/// The lease is intentionally !Send. No scene handle reaches a task pool.
pub(crate) struct Lease(Ptr);

impl Lease {
    pub(crate) unsafe fn attach(scene: Ptr, pages: Arc<Vec<MeshPage>>) -> Self {
        let count = unsafe { gather::object_count(scene) };
        ACTIVE.with_borrow_mut(|current| {
            current.pages = Some(pages);
            current.count = count;
            current.epoch = changes::epoch();
            current.scene = scene;
        });
        Self(scene)
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        ACTIVE.with_borrow_mut(|current| {
            if current.scene == self.0 || current.scene.is_null() {
                current.scene = std::ptr::null_mut();
                current.pages = None;
            }
        });
    }
}

pub(crate) fn invalidate() {
    changes::invalidate();
    ACTIVE.with_borrow_mut(|current| current.scene = std::ptr::null_mut());
}

pub(crate) fn moved(object: Ptr) {
    changes::moved(object.addr());
    ACTIVE.with_borrow_mut(|current| current.scene = std::ptr::null_mut());
}

#[derive(Default)]
struct DrawList {
    instances: Vec<Ptr>,
    ends: Vec<usize>,
    last: Option<u32>,
    fallback: Vec<Instance>,
}

impl DrawList {
    fn add(&mut self, group: u32, object: Ptr) {
        if self.last != Some(group) {
            if self.last.is_some() {
                self.ends.push(self.instances.len());
            }
            self.last = Some(group);
        }
        self.instances.push(object);
    }
    fn batches(&self) -> impl Iterator<Item = &[Ptr]> {
        let mut begin = 0;
        self.ends
            .iter()
            .copied()
            .chain([self.instances.len()])
            .filter_map(move |end| {
                let batch = &self.instances[begin..end];
                begin = end;
                (!batch.is_empty()).then_some(batch)
            })
    }
    fn recycle(mut self) {
        self.instances.clear();
        self.ends.clear();
        self.last = None;
        POOL.with_borrow_mut(|p| *p = self)
    }
}

pub(super) use issue::{color, depth};

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn culled_groups_and_empty_lists_do_not_emit_empty_draws() {
        let mut list = DrawList::default();
        assert_eq!(list.batches().count(), 0);
        for group in [0, 0, 3, 3, 3, 8] {
            list.add(group, std::ptr::null_mut());
        }
        assert_eq!(
            list.batches().map(<[_]>::len).collect::<Vec<_>>(),
            [2, 3, 1]
        );
    }
}
