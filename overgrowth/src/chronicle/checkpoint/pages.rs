//! Immutable, directly addressable checkpoint pages. They contain values
//! only. No old frame, engine allocation or worker needs to stay alive.
use super::{Archive, LIMIT, Result};
use crate::host_abi::Handle;
use crate::physics::checkpoint::{FixedWorld, Physics, Scenery, Terrain};
use std::sync::{Arc, OnceLock};

pub(super) type Page = Arc<[u8]>;
pub(super) const MAX_PAGES: usize = 1 << 14;
pub(super) const MAX_PAGE: usize = 1 << 16;
const BLOCK: usize = 32 * 1024;

const POSES: usize = 0;
const BODIES: usize = 1;
pub(super) const QUERIES: usize = 2;
const ROSTER: usize = 3;

/// Owned by one session, separate from its seek anchors and rollback slot.
/// Dynamic fields (e.g. script arrays) must not shift scenery page boundaries.
#[derive(Default)]
pub(in super::super) struct Capture {
    pub(super) base: super::mounted::Base,
    scenery: lichenthrope_game::SceneryCache,
    flat: bool,
    scratch: Archive,
    previous: [Vec<Page>; 4],
    poses: Option<(u64, Scenery)>,
    fixed: Option<FixedWorld>,
}

fn share(bytes: &[u8], skip: usize, previous: &mut Vec<Page>, out: &mut Vec<Page>) {
    previous.truncate(skip + bytes.len().div_ceil(BLOCK));
    for (i, block) in bytes.chunks(BLOCK).enumerate() {
        if let Some(old) = previous.get_mut(skip + i) {
            // Includes all floating-point bits and the exact traversal order.
            if old.as_ref() != block {
                *old = Arc::from(block);
            }
        } else {
            previous.push(Arc::from(block));
        }
    }
    out.extend_from_slice(previous);
}

impl Archive {
    // The append-only tree visitor needs the logical position, but only
    // the boundary page may straddle the stable and changing parts.
    fn reuse_prefix(&mut self, pages: &[Page], length: usize) -> Result<usize> {
        if length > LIMIT || self.reading || self.cursor != 0 {
            return Err("invalid checkpoint prefix");
        }
        let skip = length / BLOCK;
        let bytes = length % BLOCK;
        if pages
            .get(..skip)
            .is_none_or(|full| full.iter().any(|p| p.len() != BLOCK))
        {
            return Err("truncated checkpoint prefix");
        }
        if bytes != 0 {
            let tail = pages
                .get(skip)
                .and_then(|p| p.get(..bytes))
                .ok_or("truncated checkpoint prefix")?;
            self.bytes.extend_from_slice(tail);
        }
        self.cursor = length;
        Ok(skip)
    }

    pub(super) fn size_in_bytes(&self) -> usize {
        self.bytes.len() + self.pages.iter().map(|p| p.len()).sum::<usize>()
    }

    pub(super) fn next_pages(&mut self, count: usize) -> Result<&[Page]> {
        let n = self.size(count, MAX_PAGES)?;
        let from = self.page_cursor;
        self.page_cursor += n;
        self.pages
            .get(from..self.page_cursor)
            .ok_or("truncated checkpoint pages")
    }
}

impl Capture {
    /// Capture only stable map tables during loading, before any input.
    /// A scene may opt in one prop, a subset, or a whole landscape.
    pub(in super::super) unsafe fn mount(&mut self) -> Result<()> {
        let timer =
            std::env::var_os("LICH_TRACE_CHECKPOINT_TIME").map(|_| std::time::Instant::now());
        *self = Self::default();
        let graph = unsafe { lichenthrope_game::SceneReference::graph()? };
        let level = unsafe { super::scene::level_parameters(graph.cast())? };
        let mut pages = Vec::new();
        let all = unsafe { self.scenery.mount(graph.cast(), level, &mut pages) };
        if pages.is_empty() {
            return Ok(());
        }
        let placements = pages.len();
        // A partial set of opted-in props can't stand in for unmarked
        // colliders. Keep the latter's complete, independently paged table.
        if all && let Some((revision, _)) = self.scenery.collision_revision() {
            let colliders = unsafe { lichenthrope_game::scenery_colliders(graph.cast()) };
            let mut physics = unsafe { super::scene::physics() };
            self.scratch.reset();
            unsafe { physics.scenery(&mut self.scratch, &colliders)? };
            share(
                &self.scratch.bytes,
                0,
                &mut self.previous[POSES],
                &mut pages,
            );
            self.poses = physics.scenery_ids().map(|ids| (revision, ids));
        }
        self.base = super::mounted::Base::new(pages, placements)?;
        if let Some(start) = timer {
            let (count, bytes) = self.base.size();
            eprintln!(
                "Mounted scenery {placements} placement pages, {} collider pages, {bytes} bytes in {} us",
                count - placements,
                start.elapsed().as_micros()
            );
        }
        Ok(())
    }

    pub(super) fn inspector(&self) -> Self {
        Self {
            scenery: self.scenery.fresh(),
            ..Self::default()
        }
    }

    /// # Safety
    /// The simulation owns the scene at a tick boundary. This is always
    /// the first table, before actors, script handles or physics.
    pub(super) unsafe fn roster(&mut self, a: &mut Archive, scene: Handle) -> Result<()> {
        let mut members = if a.loading() {
            lichenthrope_game::Roster::default()
        } else {
            unsafe {
                lichenthrope_game::Roster::capture(scene.cast(), &mut self.scenery, &mut a.pages)
            }
        };
        let count = a.next_pages(a.pages.len())?.len();
        self.flat = count != 0;
        if !a.loading() {
            self.base.restrict(
                self.scenery.authored_pages().min(count),
                count,
                self.scenery.edited_pages(),
            );
        }
        if self.flat {
            // The placement journal already split off the static rows.
            a.value(&mut members)?;
        } else {
            // A parent can move arbitrary children, including across page
            // boundaries. Observe the whole hierarchy, then share identical
            // blocks without relying on per-object change notifications.
            self.section(a, ROSTER, |part, _| part.value(&mut members))?;
        }
        if a.loading() {
            unsafe { members.restore(scene.cast(), &mut self.scenery, &a.pages[..count])? }
        }
        Ok(())
    }

    // On a restore, unchanged scene IDs alone do not prove an identical
    // broadphase order or full-precision collider transforms. Only skip a
    // table when we already have the exact incoming bytes.
    fn reuse(&self, a: &mut Archive, index: usize) -> Result<bool> {
        let pages = &self.previous[index];
        if a.loading() {
            let (cursor, page) = (a.cursor, a.page_cursor);
            if a.next_pages(0)? != pages {
                a.cursor = cursor;
                a.page_cursor = page;
                return Ok(false);
            }
        } else {
            a.pages.extend_from_slice(pages);
            a.next_pages(pages.len())?;
        }
        Ok(true)
    }

    /// # Safety
    /// Graph and world are the same quiescent scene as the actor pass.
    pub(super) unsafe fn environment(
        &mut self,
        a: &mut Archive,
        graph: Handle,
        world: Handle,
        physics: &mut Physics,
        sample: &mut super::timing::Sample,
    ) -> Result<()> {
        let revision = if self.flat {
            self.scenery.collision_revision()
        } else {
            None
        };
        let stamp = revision.and_then(|(_, epoch)| unsafe { physics.stationary(world, epoch) });
        let pose_revision = revision.map(|(poses, _)| poses);
        static VERIFY: OnceLock<bool> = OnceLock::new();
        let check = !a.loading()
            && *VERIFY.get_or_init(|| std::env::var_os("LICH_CHECK_PLACEMENTS").is_some());

        // Plants can sway, actors can join and swords can fall without
        // changing the colliders attached to the map itself.
        let old = self.fixed.take();
        let poses = self
            .poses
            .take()
            .filter(|(rev, _)| Some(*rev) == pose_revision);
        let can_share = poses.is_some();
        if let Some((rev, ids)) = poses
            && !check
            && self.reuse(a, POSES)?
        {
            physics.reuse_scenery(ids.clone())?;
            self.poses = Some((rev, ids));
            sample.mark("terrain");
        } else {
            let reference = (check && can_share).then(|| self.previous[POSES].clone());
            let colliders = unsafe { lichenthrope_game::scenery_colliders(graph.cast()) };
            sample.mark("colliders");
            self.section(a, POSES, |part, _| unsafe {
                physics.scenery(part, &colliders)
            })?;
            sample.mark("poses");
            if let Some(expected) = reference {
                assert!(self.previous[POSES] == expected, "stale collision poses");
            }
            self.poses = pose_revision.zip(physics.scenery_ids());
        }

        // The saved split, not the current layout, determines where to
        // read each permutation. Cold restores can change that layout.
        let count = a.size(stamp.map_or(0, |s| s.count()), 1 << 20)?;
        let mut reference = None;
        if let (Some(stamp), Some(saved)) = (stamp, old)
            && count == stamp.count()
            && can_share
        {
            if physics.compatible(stamp, &saved) {
                if check {
                    reference = Some((self.previous[BODIES].clone(), None));
                } else if self.reuse(a, BODIES)? {
                    physics.reuse(&saved);
                    unsafe { physics.landscape(a, world, Terrain::Reused(count))? };
                    self.fixed = Some(saved);
                    sample.mark("shared");
                    return Ok(());
                }
            } else if !a.loading()
                && let Some(start) = physics.unchanged_prefix(stamp, &saved)
            {
                if check {
                    reference = Some((self.previous[BODIES].clone(), Some(start)));
                } else {
                    physics.reuse(&saved);
                    self.section_after(a, BODIES, start, |part, live| unsafe {
                        physics.landscape(live, world, Terrain::Rebalanced(&saved, part))
                    })?;
                    self.fixed = Some(physics.freeze(stamp));
                    sample.mark("rebalanced");
                    return Ok(());
                }
            }
        }
        self.section(a, BODIES, |part, live| unsafe {
            if count == 0 {
                physics.scene(part, world)
            } else {
                physics.landscape(live, world, Terrain::Separate(count, part))
            }
        })?;
        sample.mark("bodies");
        if let Some((expected, prefix)) = reference {
            if let Some(length) = prefix {
                assert!(
                    self.scratch.bytes.get(..length).is_some_and(|prefix| prefix
                        .chunks(BLOCK)
                        .enumerate()
                        .all(|(i, chunk)| expected
                            .get(i)
                            .is_some_and(|page| page.starts_with(chunk)))),
                    "stale fixed body order"
                );
            } else {
                assert!(self.previous[BODIES] == expected, "stale landscape physics");
            }
        }
        // A cold restore installs a new tree and advances its revision.
        // Prime the next capture from the installed tables, never from the
        // world we inspected before the restore.
        let current = if a.loading() && count != 0 {
            revision.and_then(|(_, epoch)| unsafe { physics.stationary(world, epoch) })
        } else {
            stamp
        };
        if let Some(stamp) = current.filter(|s| s.count() == count) {
            self.fixed = Some(physics.freeze(stamp));
        }
        Ok(())
    }

    /// A change to one table's length must not move any other table.
    pub(super) fn section(
        &mut self,
        a: &mut Archive,
        index: usize,
        apply: impl FnOnce(&mut Archive, &mut Archive) -> Result<()>,
    ) -> Result<()> {
        self.section_after(a, index, 0, apply)
    }

    fn section_after(
        &mut self,
        a: &mut Archive,
        index: usize,
        prefix: usize,
        apply: impl FnOnce(&mut Archive, &mut Archive) -> Result<()>,
    ) -> Result<()> {
        let part = &mut self.scratch;
        part.reset();
        if a.loading() {
            let pages = a.next_pages(0)?;
            part.reading = true;
            for page in pages {
                part.bytes.extend_from_slice(page);
            }
            self.previous[index].clear();
            self.previous[index].extend_from_slice(pages);
            apply(part, a)?;
            if part.cursor != part.bytes.len() {
                return Err("trailing checkpoint page data");
            }
        } else {
            // The world can write its live clock into the main archive
            // while we build its pages. Reserve their count before it.
            let header = a.cursor;
            a.word(0)?;
            let skip = part.reuse_prefix(&self.previous[index], prefix)?;
            apply(part, a)?;
            if a.size_in_bytes() + part.cursor > LIMIT {
                return Err("checkpoint exceeds budget");
            }
            debug_assert_eq!(part.cursor, skip * BLOCK + part.bytes.len());
            share(&part.bytes, skip, &mut self.previous[index], &mut a.pages);
            let n = self.previous[index].len();
            a.bytes[header..header + 4].copy_from_slice(&(n as u32).to_le_bytes());
            a.page_cursor += n;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn balancing_replaces_only_the_suffix_even_when_the_tree_starts_midpage() {
        let mut cache = Capture::default();
        let mut first = Archive::default();
        cache
            .section(&mut first, BODIES, |part, _| {
                part.data(&mut vec![3; BLOCK * 3])
            })
            .unwrap();
        let mut updated = Archive::default();
        cache
            .section_after(&mut updated, BODIES, BLOCK + 5, |part, _| {
                assert_eq!((part.cursor, part.bytes.len()), (BLOCK + 5, 5));
                part.data(&mut [4; 8])
            })
            .unwrap();
        assert!(Arc::ptr_eq(&first.pages[0], &updated.pages[0]));
        assert_eq!(&*updated.pages[1], &[3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4, 4]);
        assert_eq!(first.pages[1][5], 3);
        assert!(
            Archive::default()
                .reuse_prefix(&updated.pages, BLOCK + 14)
                .is_err()
        );
        let mut aligned = Archive::default();
        cache
            .section_after(&mut aligned, BODIES, BLOCK, |part, _| {
                assert_eq!((part.cursor, part.bytes.len()), (BLOCK, 0));
                part.data(&mut [7; 12])
            })
            .unwrap();
        assert!(Arc::ptr_eq(&first.pages[0], &aligned.pages[0]));
        let mut read = aligned.into_reader();
        let mut body = vec![0; BLOCK + 12];
        cache
            .section(&mut read, BODIES, |part, _| part.data(&mut body))
            .unwrap();
        assert_eq!(&body[..BLOCK], &first.pages[0][..]);
        assert_eq!(&body[BLOCK..], &[7; 12]);
        assert!(
            Archive::default()
                .reuse_prefix(&[Page::from([3; 16])], BLOCK)
                .is_err()
        );
    }

    #[test]
    fn changing_the_roster_size_preserves_physics_blocks_and_read_order() {
        let mut cache = Capture::default();
        let mut record = |size| {
            let mut a = Archive::default();
            cache
                .section(&mut a, ROSTER, |part, _| part.data(&mut vec![5; size]))
                .unwrap();
            cache
                .section(&mut a, BODIES, |part, live| {
                    live.word(90)?;
                    part.data(&mut [17; 128])
                })
                .unwrap();
            a
        };
        let first = record(67);
        let second = record(BLOCK + 900);
        assert_eq!((first.pages.len(), second.pages.len()), (2, 3));
        assert!(Arc::ptr_eq(&first.pages[1], &second.pages[2]));
        for (a, size) in [(second, BLOCK + 900), (first, 67)] {
            let mut a = a.into_reader();
            let mut loaded = vec![0; size];
            cache
                .section(&mut a, ROSTER, |part, _| part.data(&mut loaded))
                .unwrap();
            assert!(loaded.iter().all(|&b| b == 5));
            cache
                .section(&mut a, BODIES, |part, live| {
                    live.matches(90)?;
                    let mut body = [0; 128];
                    part.data(&mut body)?;
                    assert_eq!(body, [17; 128]);
                    Ok(())
                })
                .unwrap();
            assert_eq!((a.cursor, a.page_cursor), (a.bytes.len(), a.pages.len()));
        }
    }

    #[test]
    fn hot_restore_requires_exact_bytes_and_leaves_a_cold_miss_readable() {
        let mut cache = Capture::default();
        cache.previous[0] = vec![Page::from([4, 5, 6]), Page::from([9])];
        cache.previous[1] = vec![Page::from([0, 1])];
        let mut a = Archive::default();
        assert!(cache.reuse(&mut a, 0).unwrap());
        assert!(cache.reuse(&mut a, 1).unwrap());
        let mut read = a.into_reader();
        // Matching disk pages need not share a particular Arc allocation.
        cache.previous[0][0] = Page::from([4, 5, 6]);
        cache.previous[1][0] = Page::from([0, 2]);
        assert!(cache.reuse(&mut read, 0).unwrap());
        assert!(!cache.reuse(&mut read, 1).unwrap());
        assert_eq!(&*read.next_pages(0).unwrap()[0], &[0, 1]);
        assert_eq!(read.cursor, read.bytes.len());
        assert_eq!(read.page_cursor, read.pages.len());
    }

    #[test]
    fn a_sparse_write_replaces_one_page_and_never_mutates_older_anchors() {
        let mut cache = vec![];
        let mut bytes = vec![7; BLOCK * 5 + 20];
        let mut start = vec![];
        share(&bytes, 0, &mut cache, &mut start);
        bytes[BLOCK * 2 + 4] = 9;
        let mut finish = vec![];
        share(&bytes, 0, &mut cache, &mut finish);
        assert_eq!(finish.len(), 6);
        for i in 0..6 {
            assert_eq!(Arc::ptr_eq(&start[i], &finish[i]), i != 2);
        }
        assert_eq!(start[2][4], 7);
        assert_eq!(finish[2][4], 9);
        share(&bytes[..BLOCK], 0, &mut cache, &mut vec![]);
        assert_eq!(cache.len(), 1);
        assert_eq!(&*start[5], &[7; 20]);
    }
}
