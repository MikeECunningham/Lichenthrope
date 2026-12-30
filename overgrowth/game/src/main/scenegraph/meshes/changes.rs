// SPDX-License-Identifier: Apache-2.0
//! Render-thread index of the last static-mesh extract. Changes to a bound
//! are cheap and frequent (e.g. armor following a character). Structural
//! edits change material runs and require a new ordered extraction.
//! No address in this table is dereferenced. Consumers resolve slot indices
//! against the current scene, and the render world receives plain values.
#![forbid(unsafe_code)]

use super::{Instance, PAGE};
use bevy_platform::collections::HashMap;
use std::{
    cell::RefCell,
    sync::atomic::{AtomicU64, Ordering},
};

static EPOCH: AtomicU64 = AtomicU64::new(1);

// One bit per four-lane sphere group. A page only takes the incremental
// path when its contents match the immediately preceding version of that
// exact page. Versions belong to the render cache, never the simulation.
const _: () = assert!(PAGE == u64::BITS as usize * 4);

#[derive(Default, Clone, Copy)]
pub(super) struct Change {
    pub previous: u64,
    pub current: u64,
    pub groups: u64,
}

#[derive(Default)]
pub(super) struct Pages {
    pub(super) changes: Vec<Change>,
    pub(super) pending: Vec<usize>,
}

impl Pages {
    pub(super) fn clear(&mut self) {
        self.pending.clear();
        self.changes.clear();
    }

    pub(super) fn rebuild(&mut self, count: usize) {
        self.clear();
        let first = versions(count);
        self.changes.extend((0..count).map(|i| Change {
            previous: 0,
            current: first + i as u64,
            groups: u64::MAX,
        }));
        self.pending.extend(0..count);
    }

    pub(super) fn begin(&mut self) {
        for page in self.pending.drain(..) {
            self.changes[page].groups = 0;
        }
    }

    pub(super) fn mark(&mut self, row: usize) {
        let page = row / PAGE;
        let change = &mut self.changes[page];
        if change.groups == 0 {
            self.pending.push(page);
            change.previous = change.current;
            change.current = versions(1);
        }
        change.groups |= 1 << ((row % PAGE) / 4);
    }
}

// A previous frame, another render world and a newly loaded scene may
// all still have buffers in flight. Reserve disjoint stamps for each.
fn versions(count: usize) -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(count as u64, Ordering::Relaxed)
}


#[derive(Default)]
struct Index {
    scene: usize,
    length: usize,
    epoch: u64,
    serial: u64,
    rows: HashMap<usize, usize>,
    marked: Vec<bool>,
    pending: Vec<usize>,
    revision: u64,
}

impl Index {
    fn accepts(&self, scene: usize, length: usize, epoch: u64, serial: u64) -> bool {
        self.scene == scene && self.length == length && self.epoch == epoch && self.serial == serial
    }
    fn track(
        &mut self,
        scene: usize,
        length: usize,
        epoch: u64,
        keys: impl Iterator<Item = usize>,
    ) -> u64 {
        self.scene = scene;
        self.length = length;
        self.epoch = epoch;
        self.serial = self.serial.wrapping_add(1).max(1);
        self.revision = self.revision.wrapping_add(1);
        self.pending.clear();
        self.rows.clear();
        self.rows.reserve(keys.size_hint().0);
        self.marked.clear();
        for (row, key) in keys.enumerate() {
            if self.rows.insert(key, row).is_some() {
                // A preview can submit the same object twice. Use a full
                // extraction until membership is unique.
                self.epoch = 0;
            }
            self.marked.push(false);
        }
        self.serial
    }
    fn mark(&mut self, key: usize) {
        if let Some(&row) = self.rows.get(&key) {
            // Moving twice between extraction and color changes visibility
            // even when the row is already on the late update list.
            self.revision = self.revision.wrapping_add(1);
            if !std::mem::replace(&mut self.marked[row], true) {
                self.pending.push(row);
            }
        }
    }
    fn apply(
        &mut self,
        rows: &mut [Instance],
        pages: &mut Pages,
        mut bounds: impl FnMut(usize) -> ([f32; 3], f32),
    ) {
        pages.begin();
        for row in self.pending.drain(..) {
            self.marked[row] = false;
            let item = &mut rows[row];
            let (center, radius) = bounds(item.slot as usize);
            if item.center != center || item.radius != radius {
                item.center = center;
                item.radius = radius;
                pages.mark(row);
            }
        }
    }
}

thread_local! {
    static INDEX: RefCell<Index> = RefCell::default();
}

pub(super) fn epoch() -> u64 {
    EPOCH.load(Ordering::Acquire)
}

pub(super) fn invalidate() {
    EPOCH.fetch_add(1, Ordering::Release);
}

pub(super) fn moved(key: usize) {
    INDEX.with_borrow_mut(|index| {
        // A worker without the context owner's index can invalidate the
        // snapshot but cannot edit it or borrow any graphics state.
        if index.serial == 0 {
            invalidate();
        } else {
            index.mark(key);
        }
    })
}

// Edits made after extraction still belong to the next frame. Copy the
// affected row numbers without draining them or holding the registry
// through a culling task. A duplicate key or changed scene needs a full walk.
pub(super) fn late(scene: usize, length: usize, rows: &mut Vec<usize>) -> Option<u64> {
    INDEX.with_borrow(|i| {
        if i.scene != scene || i.length != length || i.epoch != epoch() {
            return None;
        }
        rows.clone_from(&i.pending);
        rows.sort_unstable();
        Some(i.revision)
    })
}

pub(super) fn track(scene: usize, length: usize, keys: impl Iterator<Item = usize>) -> u64 {
    INDEX.with_borrow_mut(|i| i.track(scene, length, epoch(), keys))
}

pub(super) fn refresh(
    serial: u64,
    scene: usize,
    length: usize,
    rows: &mut [Instance],
    pages: &mut Pages,
    bounds: impl FnMut(usize) -> ([f32; 3], f32),
) -> bool {
    INDEX.with_borrow_mut(|i| {
        if !i.accepts(scene, length, epoch(), serial) {
            return false;
        }
        i.apply(rows, pages, bounds);
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_changed_pages_need_packing_even_when_attachment_moved_twice() {
        let mut cache = Index::default();
        let count = PAGE * 6;
        let mut items: Vec<_> = (0..count)
            .rev()
            .map(|i| Instance {
                slot: i as u32,
                ..Instance::default()
            })
            .collect();
        let serial = cache.track(1, count, 11, items.iter().map(|r| r.slot as usize + 20));
        let mut pages = Pages::default();
        pages.rebuild(6);
        cache.mark(0); // invisible mesh
        cache.mark(20);
        cache.mark(20);
        cache.mark(count + 19);
        assert_eq!(cache.pending.len(), 2);
        cache.apply(&mut items, &mut pages, |slot| ([slot as f32, 0., 2.], 1.));
        assert_eq!(pages.pending, [5, 0]);
        assert_eq!(pages.changes[5].groups, 1 << 63);
        assert_eq!(pages.changes[0].groups, 1);
        assert_eq!(items[0].center[0], (count - 1) as f32);
        cache.mark(20);
        cache.apply(&mut items, &mut pages, |slot| ([slot as f32, 0., 2.], 1.));
        assert!(pages.pending.is_empty());
        // Same-sized replacement, replay seek or another scene must force
        // fresh extraction before any old row index can be consumed.
        assert!(cache.accepts(1, count, 11, serial));
        assert!(!cache.accepts(2, count, 11, serial));
        assert!(!cache.accepts(1, count + 1, 11, serial));
        assert!(!cache.accepts(1, count, 12, serial));
        cache.mark(20);
        cache.track(1, count, 11, 0..count);
        assert!(cache.pending.is_empty());
        assert!(!cache.accepts(1, count, 11, serial));
    }
}
