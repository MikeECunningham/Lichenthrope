// SPDX-License-Identifier: Apache-2.0
//! Late-latched frustum culling. Each render-world page stores four spheres
//! per lane group, ordered by material. It is independent of the view that
//! will use it. Engine pointers are resolved only on the graphics thread.
use super::Ptr;
use std::{cell::RefCell, sync::Arc};
mod changes;
mod gather;
mod issue;

mod visibility;
pub(crate) use visibility::in_draw_range;
use visibility::{Instance, LateBounds, PAGE};
pub use visibility::{MeshInput, MeshPage};

impl MeshInput {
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
        POOL.with_borrow_mut(DrawList::clear);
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
        POOL.with_borrow_mut(DrawList::clear);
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
    POOL.with_borrow_mut(DrawList::clear);
    ACTIVE.with_borrow_mut(|current| current.scene = std::ptr::null_mut());
}

pub(crate) fn moved(object: Ptr) {
    // An attached view can patch the affected rows. Structural changes
    // still invalidate the lease and force a complete extraction.
    changes::moved(object.addr());
}

/// A prepass can lend the ordered list to the color pass of the same
/// render lease. Matching layouts can also keep the prepass's frame-local
/// instance bindings. Any rebuild discards both together.
#[derive(Clone, Copy, PartialEq)]
struct View {
    planes: [[f32; 4]; 6],
    eye: [f32; 3],
    blend: bool,
    revision: u64,
}

#[derive(Default)]
struct DrawList {
    prepass: Option<View>,
    uploads: crate::objects::envobject::instances::Uploads,
    instances: Vec<Ptr>,
    ends: Vec<usize>,
    last: Option<u32>,
    fallback: Vec<Instance>,
    bounds: LateBounds,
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
    fn clear(&mut self) {
        self.prepass = None;
        self.uploads.clear();
        self.instances.clear();
        self.ends.clear();
        self.last = None;
    }
    fn recycle(mut self) {
        if self.prepass.is_none() {
            self.clear();
        }
        POOL.with_borrow_mut(|p| *p = self)
    }
}

pub(super) use issue::{color, depth};

#[cfg(test)]
mod tests {
    use super::*;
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
