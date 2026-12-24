// SPDX-License-Identifier: Apache-2.0
//! Read-only snapshots of large, flat landscapes. The scene thread owns
//! the lookup table. Only immutable, pointer-free pages leave the thread.
use super::*;
use std::{
    collections::{BTreeSet, HashMap},
    ops::Range,
    sync::{Arc, OnceLock},
};

type Page = Arc<[u8]>;
const ROWS: usize = 256;

// A plant's spring and a collider's transform are independent. Keep a
// separate revision for the latter, including explicit script resyncs.
use std::sync::atomic::AtomicU64;
static COLLISIONS: AtomicU64 = AtomicU64::new(1);
static WORLD: AtomicU64 = AtomicU64::new(1);

// Temporary skeleton bodies and query worlds can change the order of
// the physics arrays without affecting any scene object's pose or ID.
pub(crate) fn world_changed() {
    WORLD.fetch_add(1, Ordering::Release);
}

pub(crate) fn collisions_changed() {
    COLLISIONS.fetch_add(1, Ordering::Release);
    world_changed();
}

#[derive(Default)]
pub struct SceneryCache {
    owner: u64,
    scene: usize,
    /// The groups are split at the boundary between opted-in and live
    /// objects, even if the last group on either side is only partly full.
    groups: Vec<Vec<i32>>,
    mounted: Arc<[Range<i32>]>,
    mounted_pages: usize,
    // A spring can move and settle between two checkpoints. An edit
    // notification is sufficient to revoke that page's declaration.
    edited: Vec<usize>,
    // Addresses are lookup keys, never dereferenced after a visit.
    slots: HashMap<usize, usize>,
    triggers: BTreeSet<usize>,
    pages: Vec<Page>,
}

impl SceneryCache {
    /// Register the authored scene at the load barrier. Mod-created objects,
    /// triggers and actors never inherit the map's static hint. Later edits
    /// still go through the usual journal, including animation and collision.
    ///
    /// # Safety
    /// The caller holds the loaded graph and its level's live ScriptParams
    /// on the scene thread, before the first playable tick.
    pub unsafe fn mount(
        &mut self,
        graph: *mut std::ffi::c_void,
        params: *mut std::ffi::c_void,
        initial: &mut Vec<Page>,
    ) -> bool {
        use crate::{parameters, view::fields::object_get_script_params};
        let scene: Ptr = graph.cast();
        let mut ranges: Vec<Range<i32>> = Vec::new();
        unsafe {
            let level = &*scene
                .add(SCENE_GRAPH_LEVEL_PATH)
                .cast::<crate::internal::path::AssetPath>();
            let declared = std::str::from_utf8(level.requested())
                .ok()
                .and_then(crate::generated::fixed_scenery);
            let by_level = parameters::replay_flag(params.cast(), b"Replay Static Scenery");
            for (&(_, id), &runtime) in
                index().range((scene.addr(), 0)..=(scene.addr(), effects::FIRST))
            {
                if runtime {
                    continue;
                }
                let mesh = object(scene, id);
                if mesh.is_null() || ffi::object_get_type(mesh) != ENV_OBJECT {
                    continue;
                }
                let default = by_level.unwrap_or_else(|| {
                    declared.as_ref().is_some_and(|ranges| contains(ranges, id))
                });
                let sp = object_get_script_params(mesh);
                let enabled = if parameters::empty(sp) {
                    default
                } else {
                    parameters::replay_flag(sp, b"Replay Static").unwrap_or(default)
                };
                if enabled {
                    if let Some(last) = ranges.last_mut()
                        && last.end == id
                    {
                        last.end += 1;
                    } else {
                        ranges.push(id..id + 1);
                    }
                }
            }
        }
        if ranges.is_empty() {
            return false;
        }
        self.mounted = ranges.into();
        if !unsafe { self.capture(scene, initial) } {
            return false;
        }
        initial.truncate(self.mounted_pages);
        self.mounted_pages > 0 && self.mounted_pages == self.pages.len()
    }

    /// Rebuild the same partition for diagnostics from live objects without
    /// borrowing any of the placements being verified.
    pub fn fresh(&self) -> Self {
        Self {
            mounted: self.mounted.clone(),
            ..Self::default()
        }
    }

    fn add(&mut self, node: Node, new_group: bool) {
        if new_group || self.groups.last().is_none_or(|rows| rows.len() == ROWS) {
            self.groups.push(Vec::with_capacity(ROWS));
        }
        let page = self.groups.len() - 1;
        self.groups[page].push(node.id);
        self.slots.insert(node.object.addr(), page);
        if node.kind == HOTSPOT_OBJECT {
            self.triggers.insert(page);
        }
    }

    /// Only pure scenery uses this fast path. A trigger's collision state
    /// may change inside its script, independently of mesh notifications.
    pub fn collision_revision(&self) -> Option<(u64, u64)> {
        (!self.pages.is_empty() && self.triggers.is_empty() && incremental::current(self.owner))
            .then(|| {
                (
                    COLLISIONS.load(Ordering::Acquire),
                    WORLD.load(Ordering::Acquire),
                )
            })
    }

    /// Number of placement pages still belonging solely to authored props.
    pub fn authored_pages(&self) -> usize {
        self.mounted_pages
    }

    pub fn edited_pages(&self) -> &[usize] {
        &self.edited
    }

    unsafe fn index(&mut self, scene: Ptr) -> bool {
        self.scene = scene.addr();
        self.groups.clear();
        self.mounted_pages = 0;
        self.slots.clear();
        self.triggers.clear();
        self.pages.clear();
        unsafe {
            gather(scene, true, |walk| {
                let eligible = (walk.nodes.len() >= 1024 || !self.mounted.is_empty())
                    && walk
                        .nodes
                        .iter()
                        .all(|n| matches!(n.kind, ENV_OBJECT | HOTSPOT_OBJECT));
                if !eligible {
                    walk.nodes.clear();
                    return;
                }
                self.slots.reserve(walk.nodes.len());
                if self.mounted.is_empty() {
                    walk.ordered(|node| self.add(node, false));
                } else {
                    // An object created by a mod can reuse the ID of a
                    // removed map prop. Never pass on the original promise.
                    let registry = index();
                    let mut live = Vec::new();
                    walk.ordered(|node| {
                        if node.kind == ENV_OBJECT
                            && contains(&self.mounted, node.id)
                            && registry.get(&(scene.addr(), node.id)) == Some(&false)
                        {
                            self.add(node, false);
                        } else {
                            live.push(node);
                        }
                    });
                    self.mounted_pages = self.groups.len();
                    for (i, node) in live.into_iter().enumerate() {
                        self.add(node, i == 0);
                    }
                }
            });
        }
        !self.groups.is_empty()
            && self.slots.len() == self.groups.iter().map(Vec::len).sum::<usize>()
    }

    fn changed_pages(&mut self, keys: &BTreeSet<usize>) -> BTreeSet<usize> {
        // Translate addresses using the previous index before replacing it.
        // Triggers have no mesh notifications and need a visit every time.
        let mut dirty = self.triggers.clone();
        dirty.extend(keys.iter().filter_map(|k| self.slots.get(k).copied()));
        self.edited
            .extend(dirty.range(..self.mounted_pages).copied());
        dirty
    }

    unsafe fn refresh(
        &mut self,
        scene: Ptr,
        changes: Option<&BTreeSet<usize>>,
        rebuild: bool,
    ) -> Option<()> {
        self.edited.clear();
        let changed = changes
            .filter(|_| self.scene == scene.addr())
            .map(|keys| self.changed_pages(keys));
        let dirty = match changed.filter(|_| !rebuild) {
            Some(dirty) => dirty,
            None => {
                if !unsafe { self.index(scene) } {
                    return None;
                }
                (0..self.groups.len()).collect()
            }
        };
        if dirty.is_empty() {
            return Some(());
        }
        let mut rows = Vec::with_capacity(ROWS);
        let mut buffer = Vec::new();
        for page in dirty {
            rows.clear();
            for &id in &self.groups[page] {
                let object = unsafe { object(scene, id) };
                if object.is_null() || self.slots.get(&object.addr()) != Some(&page) {
                    return None;
                }
                let kind = unsafe { ffi::object_get_type(object) };
                if !matches!(kind, ENV_OBJECT | HOTSPOT_OBJECT) {
                    return None;
                }
                let node = Node { id, object, kind };
                rows.push((id, unsafe { node.placement() }));
            }
            buffer.clear();
            rmp_serde::encode::write(&mut buffer, &rows).ok()?;
            if page == self.pages.len() {
                self.pages.push(Arc::from(buffer.as_slice()));
            } else if *self.pages[page] != buffer {
                self.pages[page] = Arc::from(buffer.as_slice());
            }
        }
        Some(())
    }

    pub(in super::super) unsafe fn capture(&mut self, scene: Ptr, out: &mut Vec<Page>) -> bool {
        if !controlled()
            || (self.mounted.is_empty()
                && unsafe { view::elements::<8>(scene.add(SCENE_GRAPH_OBJECTS)).len() } < 1024)
        {
            return false;
        }
        let mut owner = self.owner;
        let ok = incremental::capture(&mut owner, |dirty, rebuild| unsafe {
            self.refresh(scene, dirty, rebuild)
        });
        self.owner = owner;
        if ok.is_none() {
            return false;
        }
        static VERIFY: OnceLock<bool> = OnceLock::new();
        if *VERIFY.get_or_init(|| std::env::var_os("LICH_CHECK_PLACEMENTS").is_some()) {
            let (recorded, _) = difference(&self.pages, &[]).expect("invalid local scenery");
            assert_eq!(
                recorded,
                unsafe { Layout::capture(scene) },
                "stale scenery checkpoint"
            );
        }
        out.extend_from_slice(&self.pages);
        true
    }

    pub(in super::super) unsafe fn restore(
        &mut self,
        scene: Ptr,
        wanted: &[Page],
    ) -> Result<(), &'static str> {
        // Reconciliation may just have retired, moved or spawned a prop.
        let mut current = Vec::new();
        let cached = unsafe { self.capture(scene, &mut current) };
        let (target, now) = difference(wanted, &current)?;
        if cached {
            unsafe { target.apply(scene, &now) }
        } else {
            unsafe { target.restore(scene) }
        }
    }
}

fn contains(ranges: &[Range<i32>], id: i32) -> bool {
    let i = ranges.partition_point(|range| range.end <= id);
    ranges.get(i).is_some_and(|range| range.contains(&id))
}

fn difference(wanted: &[Page], current: &[Page]) -> Result<(Layout, Layout), &'static str> {
    let changed = |left: &[Page], right: &[Page]| {
        let mut layout = Layout::default();
        for (index, page) in left.iter().enumerate() {
            if right.get(index) == Some(page) {
                continue;
            }
            let rows: Vec<(i32, Placement)> =
                rmp_serde::from_slice(page).map_err(|_| "invalid scenery page")?;
            if rows.is_empty() || rows.len() > ROWS {
                return Err("invalid scenery page size");
            }
            for (id, row) in rows {
                if !matches!(row.kind, ENV_OBJECT | HOTSPOT_OBJECT)
                    || !row.children.is_empty()
                    || layout.0.insert(id, row).is_some()
                {
                    return Err("invalid scenery page member");
                }
            }
        }
        Ok(layout)
    };
    Ok((changed(wanted, current)?, changed(current, wanted)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reindexing_retires_the_previous_page_once_for_each_transient_edit() {
        let mut cache = SceneryCache {
            slots: HashMap::from([(10, 3), (11, 3), (12, 4)]),
            mounted_pages: 4,
            triggers: BTreeSet::from([5]),
            ..Default::default()
        };
        // A new object's address is unknown. Two old edits share a page,
        // and the live prop and trigger have no promise to revoke.
        let dirty = cache.changed_pages(&BTreeSet::from([10, 11, 12, 13]));
        cache.slots.clear();
        assert_eq!(dirty, BTreeSet::from([3, 4, 5]));
        assert_eq!(cache.edited_pages(), &[3]);
    }

    fn page(id: i32, kind: u32, x: u32) -> Page {
        let row = Placement {
            kind,
            enabled: true,
            colliding: true,
            motion: None,
            world: [x; 10],
            children: Vec::new(),
            update_children: false,
            update_parent: false,
        };
        Page::from(rmp_serde::to_vec(&[(id, row)]).unwrap())
    }

    #[test]
    fn a_seek_ignores_equal_pages_and_compares_members_of_changed_pages() {
        let first = page(12, ENV_OBJECT, 0);
        let before = [first.clone(), page(287, ENV_OBJECT, 1)];
        let after = [first, page(287, ENV_OBJECT, 2)];
        let (want, now) = difference(&before, &after).unwrap();
        assert_eq!((want.0.len(), now.0.len()), (1, 1));
        assert_eq!(want.0[&287].world[0], 1);
        assert_eq!(now.0[&287].world[0], 2);
        assert!(difference(&[page(42, GROUP, 0)], &[]).is_err());
        assert!(difference(&[page(1, ENV_OBJECT, 0), page(1, ENV_OBJECT, 0)], &[]).is_err());
    }
}
