// SPDX-License-Identifier: Apache-2.0
//! After a rig has built or read its detail cache, only multi-step targets
//! are ever written again. Their interpolated output and all weights belong
//! to the actor. The individual source shapes can share exact LOD matches.
use super::*;
use std::{cell::RefCell, collections::BTreeMap};

// The full resolution source is already interned by asset and base model.
// Use it to nominate a candidate, never as proof of matching reductions.
type Key = (i32, usize);
struct Leaf {
    model: i32,
    owners: usize,
}
#[derive(Default)]
struct Pool(BTreeMap<Key, Leaf>);

impl Pool {
    fn acquire(&mut self, key: Key, fresh: i32, same: impl FnOnce(i32) -> bool) -> i32 {
        let Some(entry) = self.0.get_mut(&key) else {
            self.0.insert(
                key,
                Leaf {
                    model: fresh,
                    owners: 1,
                },
            );
            return fresh;
        };
        if !same(entry.model) {
            return fresh;
        }
        entry.owners += 1;
        entry.model
    }

    /// True for a private allocation or the last user of a shared one.
    fn retire(&mut self, key: Key, model: i32) -> bool {
        if let Some(entry) = self.0.get_mut(&key)
            && entry.model == model
        {
            entry.owners -= 1;
            if entry.owners != 0 {
                return false;
            }
            self.0.remove(&key);
        }
        true
    }
}

// Like the model registry, acquisitions and retirements run on the game
// thread only. Reduction workers operate on copies, with no model handles.
thread_local! {
    static LEAVES: RefCell<Pool> = RefCell::default();
    static SOURCES: RefCell<BTreeMap<i32, Changes>> = RefCell::default();
}

pub(crate) fn clear() {
    LEAVES.with_borrow_mut(|pool| pool.0.clear());
    SOURCES.with_borrow_mut(BTreeMap::clear);
}

// Full-resolution inputs are immutable in the model registry. Compute their
// sparse blend lists once, including when a countdown prepares the source.
#[derive(Default)]
struct Changes {
    positions: Vec<i32>,
    uvs: Vec<i32>,
}

fn changed<const N: usize>(values: &[f32], count: usize) -> Vec<i32> {
    values
        .chunks_exact(N)
        .take(count)
        .enumerate()
        .filter(|(_, v)| v.iter().any(|c| c.abs() > crate::math::scalar::EPSILON))
        .map(|(i, _)| i as i32)
        .collect()
}

impl Changes {
    unsafe fn scan(model: Ptr) -> Self {
        unsafe {
            let positions = view::elements::<4>(model.add(MODEL_VERTICES)).read_slice::<f32>();
            let uvs = view::elements::<4>(model.add(MODEL_TEX_COORDS)).read_slice::<f32>();
            let count = positions.len() / 3;
            Self {
                positions: changed::<3>(positions, count),
                uvs: changed::<2>(uvs, count),
            }
        }
    }

    unsafe fn install(&self, target: Ptr, level: usize, count: usize) {
        for (indices, flags, changes) in [
            (
                MORPH_TARGET_MODIFIED_VERTS,
                MORPH_TARGET_VERTS_MODIFIED,
                &self.positions,
            ),
            (
                MORPH_TARGET_MODIFIED_TC,
                MORPH_TARGET_TC_MODIFIED,
                &self.uvs,
            ),
        ] {
            unsafe {
                view::vector::assign_copy::<4, i32>(target.add(indices + level * 24), changes);
                // Only the reduced meshes serialize dense masks into .lod_cache.
                if level != 0 {
                    let mask = target.add(flags + level * 24);
                    view::records::BYTE.resize(mask, count as u64);
                    let bits = view::elements::<1>(mask).write_slice::<u8>();
                    bits.fill(0);
                    for &i in changes {
                        bits[i as usize] = 1;
                    }
                }
            }
        }
    }
}

pub(crate) unsafe fn remember(id: i32, model: Ptr) {
    let changes = unsafe { Changes::scan(model) };
    SOURCES.with_borrow_mut(|sources| {
        sources.insert(id, changes);
    });
}

fn union(indices: &mut Vec<i32>, count: usize) {
    indices.retain(|&i| (i as usize) < count);
    indices.sort_unstable();
    indices.dedup();
}

pub(super) unsafe fn modified(target: Ptr, level: usize) {
    unsafe {
        let id = target.add(MORPH_TARGET_MODEL_ID).cast::<[i32; 4]>().read()[level];
        let children = view::elements::<496>(target.add(MORPH_TARGET_MORPH_TARGETS));
        if level == 0
            && children.is_empty()
            && SOURCES.with_borrow(|sources| {
                let Some(changes) = sources.get(&id) else {
                    return false;
                };
                changes.install(target, 0, 0);
                true
            })
        {
            return;
        }
        let model = ffi::models_get_model(ffi::models_instance(), id);
        let count = view::elements::<4>(model.add(MODEL_VERTICES)).len() as usize / 3;
        if children.is_empty() {
            Changes::scan(model).install(target, level, count);
            return;
        }
        let mut result = Changes::default();
        for part in children.iter() {
            // Load already populated each child's full-resolution list.
            if level != 0 {
                modified(part, level);
            }
            for (offset, dest) in [
                (MORPH_TARGET_MODIFIED_VERTS, &mut result.positions),
                (MORPH_TARGET_MODIFIED_TC, &mut result.uvs),
            ] {
                let values = view::elements::<4>(part.add(offset + level * 24));
                dest.extend_from_slice(values.read_slice::<i32>());
            }
        }
        union(&mut result.positions, count);
        union(&mut result.uvs, count);
        result.install(target, level, count);
    }
}

#[derive(Default)]
struct Stats {
    sources: usize,
    shared: usize,
    bytes: usize,
}

pub(super) unsafe fn finish(targets: Ptr) {
    let mut stats = Stats::default();
    unsafe {
        for target in view::elements::<496>(targets).iter() {
            finish_one(target, false, &mut stats);
        }
    }
    if std::env::var_os("LICH_TRACE_SPAWN").is_some() {
        eprintln!(
            "Spawn expressions sources {} shared {} bytes {}",
            stats.sources, stats.shared, stats.bytes
        );
    }
}

// Dense flags and child indices are only used to build the top-level
// sparse blend lists. This runs after the last cache read or write.
unsafe fn discard(vector: Ptr, width: usize) {
    unsafe {
        view::element::Ops::plain(width).free(vector);
        view::owners::vector(vector);
    }
}

unsafe fn finish_one(target: Ptr, child: bool, stats: &mut Stats) {
    unsafe {
        let children = view::elements::<496>(target.add(MORPH_TARGET_MORPH_TARGETS));
        let owned = target
            .add(MORPH_TARGET_MODEL_COPY)
            .cast::<[bool; 4]>()
            .read();
        let ids = target.add(MORPH_TARGET_MODEL_ID).cast::<i32>();
        let base = ids.read();
        let input = children.is_empty() && !owned[0] && base >= 0;
        for (level, &copied) in owned.iter().enumerate() {
            for mask in [MORPH_TARGET_VERTS_MODIFIED, MORPH_TARGET_TC_MODIFIED] {
                discard(target.add(mask + level * 24), 1);
            }
            if child {
                for indices in [MORPH_TARGET_MODIFIED_VERTS, MORPH_TARGET_MODIFIED_TC] {
                    discard(target.add(indices + level * 24), 4);
                }
            }
            let id = ids.add(level).read();
            if !input || level == 0 || !copied || id < 0 {
                continue;
            }
            stats.sources += 1;
            let models = ffi::models_instance();
            let mut bytes = 0;
            let shared = LEAVES.with_borrow_mut(|pool| {
                pool.acquire((base, level), id, |candidate| {
                    let a = ffi::models_get_model(models, id);
                    let b = ffi::models_get_model(models, candidate);
                    [MODEL_VERTICES, MODEL_TEX_COORDS]
                        .into_iter()
                        .all(|channel| {
                            let source = view::elements::<4>(a.add(channel)).read_slice::<u32>();
                            bytes += size_of_val(source);
                            source == view::elements::<4>(b.add(channel)).read_slice::<u32>()
                        })
                })
            });
            if shared != id {
                stats.shared += 1;
                stats.bytes += bytes;
                ids.add(level).write(shared);
                ffi::models_delete_model(models, id);
            }
        }
        for part in children.iter() {
            finish_one(part, true, stats);
        }
    }
}

pub(super) unsafe fn release(target: Ptr) {
    unsafe {
        let ids = target.add(MORPH_TARGET_MODEL_ID).cast::<[i32; 4]>().read();
        let flags = target.add(MORPH_TARGET_MODEL_COPY).cast::<[bool; 4]>();
        let owned = flags.replace([false; 4]);
        for (level, id) in ids.into_iter().enumerate() {
            if owned[level]
                && id >= 0
                && LEAVES.with_borrow_mut(|pool| pool.retire((ids[0], level), id))
            {
                ffi::models_delete_model(ffi::models_instance(), id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Pool;

    #[test]
    fn expression_lists_match_the_dense_mask_in_vertex_order() {
        let e = crate::math::scalar::EPSILON;
        assert_eq!(
            super::changed::<3>(&[0., e, -e, f32::NAN, -e * 2., 0., 0., 0., e * 2.], 3),
            [1, 2]
        );
        assert_eq!(super::changed::<2>(&[0., -e * 2., e, e, 3., 0.], 2), [0]);
        let mut all = vec![1, 4, 2, 4, 5, 0, 2];
        super::union(&mut all, 5);
        assert_eq!(all, [0, 1, 2, 4]);
    }

    #[test]
    fn one_actor_can_change_outfits_without_freeing_anothers_expression() {
        let mut pool = Pool::default();
        assert_eq!(pool.acquire((9, 1), 41, |_| panic!()), 41);
        assert_eq!(pool.acquire((9, 1), 42, |id| id == 41), 41);
        // Same source, different reduction, so keep this actor's version.
        assert_eq!(pool.acquire((9, 1), 43, |_| false), 43);
        assert_eq!(pool.acquire((9, 2), 44, |_| panic!()), 44);
        assert_eq!(pool.acquire((8, 1), 45, |_| panic!()), 45);
        assert!(!pool.retire((9, 1), 41));
        assert!(pool.retire((9, 1), 43));
        assert_eq!(pool.acquire((9, 1), 46, |id| id == 41), 41);
        assert!(!pool.retire((9, 1), 41));
        assert!(pool.retire((9, 1), 41));
        assert!(pool.retire((9, 2), 44));
        assert!(pool.retire((8, 1), 45));
        assert!(pool.0.is_empty());
    }
}
