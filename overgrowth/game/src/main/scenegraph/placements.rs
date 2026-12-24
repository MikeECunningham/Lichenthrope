//! Fixed-step group placement. The draw pass must not decide when a parent
//! moves a collider or a level-script trigger. Visit roots in scene-ID order,
//! and then each group's children in the order authored by the level.
use super::*;
use crate::objects::{envobject, group, hotspot};
use std::sync::atomic::{AtomicBool, Ordering};

const PREFAB: u32 = 43;
const PARENT: usize = 240;
static MOVED: AtomicBool = AtomicBool::new(false);

mod incremental;
pub(crate) use incremental::{PlacementRows, touched};
mod pages;
pub use pages::SceneryCache;
pub(crate) use pages::{collisions_changed, world_changed};
mod mounts;
pub(crate) use controlled as fixed_fitting;
pub(crate) use controlled as fixed_mounts;
pub(crate) use controlled as fixed_updates;
pub(crate) use controlled as fixed_hotspots;
pub(super) use controlled as separate_lights;
pub(crate) use mounts::{Drawing, preview};

pub(crate) use crate::timeline::active as controlled;
pub fn changed() {
    incremental::invalidate();
    MOVED.store(true, Ordering::Release);
}
unsafe fn is_group(obj: Ptr) -> bool {
    !obj.is_null() && matches!(unsafe { ffi::object_get_type(obj) }, GROUP | PREFAB)
}
pub(crate) unsafe fn settle(scene: Ptr) {
    if scene.is_null() || !controlled() {
        return;
    }
    if fixed_mounts() {
        unsafe { mounts::update(scene) };
    }
    if !MOVED.swap(false, Ordering::AcqRel) {
        return;
    }
    unsafe {
        let all = view::elements::<8>(scene.add(SCENE_GRAPH_OBJECTS));
        let mut roots = Vec::new();
        for i in 0..all.len() {
            let object = all.get(i).cast::<Ptr>().read();
            if is_group(object) && !is_group(object.add(PARENT).cast::<Ptr>().read()) {
                roots.push((ffi::object_get_id(object), object));
            }
        }
        roots.sort_by_key(|&(id, _)| id);
        let mut stack = Vec::new();
        for (_, root) in roots {
            stack.push(root);
            while let Some(node) = stack.pop() {
                group::resolve_placement(node);
                let children = view::elements::<48>(node.add(648));
                for j in (0..children.len()).rev() {
                    let child = children.get(j).cast::<Ptr>().read();
                    if is_group(child) {
                        stack.push(child);
                    }
                }
            }
        }
    }
}

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Mutex;

// Earlier recordings only observed groups, triggers and dynamically
// spawned scenery. Index every authored prop as well, even when a movie
// is opened in a scene that has already been loaded.
type Index = BTreeMap<(usize, i32), bool>;
static TRACKED: Mutex<Index> = Mutex::new(BTreeMap::new());
fn index() -> std::sync::MutexGuard<'static, Index> {
    TRACKED.lock().unwrap_or_else(|e| e.into_inner())
}

// The ID registry expires on unlink. Keeping only IDs also makes a cached
// checkpoint independent of allocation addresses and scene traversal order.
pub(super) unsafe fn link(graph: Ptr, object: Ptr, spawned: bool) {
    unsafe {
        let id = ffi::object_get_id(object);
        let kind = ffi::object_get_type(object);
        let group = matches!(kind, GROUP | PREFAB);
        if group {
            changed();
        }
        if (0..effects::FIRST).contains(&id)
            && (group || kind == HOTSPOT_OBJECT || kind == ENV_OBJECT)
        {
            incremental::invalidate();
            index().insert((graph.addr(), id), spawned || kind != ENV_OBJECT);
        }
    }
}
pub(super) fn forget(graph: Ptr, id: i32) {
    if index().remove(&(graph.addr(), id)).is_some() {
        incremental::invalidate();
    }
}
pub(super) fn clear(graph: Ptr) {
    incremental::reset();
    index().retain(|&(scene, _), _| scene != graph.addr());
}

#[derive(Serialize, Deserialize, Clone, Eq, PartialEq, Debug)]
struct Local {
    id: i32,
    // relative translation, quaternion and scale, with no object pointer
    value: [u32; 10],
}

#[derive(Serialize, Deserialize, Clone, Eq, PartialEq, Debug)]
struct Placement {
    kind: u32,
    enabled: bool,
    colliding: bool,
    motion: Option<envobject::plants::Motion>,
    world: [u32; 10],
    children: Vec<Local>,
    update_children: bool,
    update_parent: bool,
}

#[derive(Serialize, Deserialize, Clone, Eq, PartialEq, Default, Debug)]
pub(super) struct Layout(BTreeMap<i32, Placement>);

pub(crate) unsafe fn object(scene: Ptr, id: i32) -> Ptr {
    unsafe { get_id_to_object_map_value(scene.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP), id) }
}

// The same ordered walk feeds the persistent visitor and the per-tick
// checksum. The latter writes directly into the Bevy observation buffer,
// without allocating a map and a Vec for every group on every frame.
#[derive(Clone, Copy)]
struct Node {
    id: i32,
    object: Ptr,
    kind: u32,
}

#[derive(Default)]
struct Walk {
    nodes: Vec<Node>,
    by_id: Vec<usize>,
}

thread_local! {
    static WALK: std::cell::Cell<Walk> = std::cell::Cell::default();
}

impl Walk {
    // Most levels number objects consecutively. Groups can refer to scenery
    // already in the index. Skip those duplicates in linear time, without
    // assuming a mod's largest ID is a reasonable allocation size.
    fn index(&mut self) -> bool {
        let max = self.nodes.iter().map(|n| n.id).max().unwrap_or(-1);
        if max as usize >= self.nodes.len().saturating_mul(3) {
            return false;
        }
        self.by_id.clear();
        self.by_id.resize(max as usize + 1, usize::MAX);
        for (i, node) in self.nodes.iter().enumerate() {
            let Some(slot) = self.by_id.get_mut(node.id as usize) else {
                return false;
            };
            if *slot != usize::MAX && self.nodes[*slot].object != node.object {
                return false;
            }
            *slot = i;
        }
        true
    }

    fn ordered(&mut self, mut read: impl FnMut(Node)) {
        if self.nodes.len() >= 32 && self.index() {
            for &index in &self.by_id {
                if index != usize::MAX {
                    read(self.nodes[index]);
                }
            }
        } else {
            self.nodes.sort_unstable_by_key(|n| n.id);
            self.nodes.dedup_by_key(|n| n.id);
            for &node in &self.nodes {
                read(node);
            }
        }
        self.nodes.clear();
    }
}

impl Node {
    unsafe fn children(self) -> impl Iterator<Item = (Ptr, Local)> {
        let rows = if matches!(self.kind, GROUP | PREFAB) {
            Some(unsafe { view::elements::<48>(self.object.add(648)) })
        } else {
            None
        };
        rows.into_iter().flat_map(|v| {
            (0..v.len()).filter_map(move |i| unsafe {
                let row = v.get(i);
                let child = row.cast::<Ptr>().read();
                if child.is_null() {
                    return None;
                }
                Some((
                    child,
                    Local {
                        id: ffi::object_get_id(child),
                        value: row.add(8).cast::<[u32; 10]>().read(),
                    },
                ))
            })
        })
    }

    unsafe fn collider(self) -> Ptr {
        match self.kind {
            ENV_OBJECT => unsafe {
                self.object
                    .add(envobject::ENV_OBJECT_BULLET_OBJECT)
                    .cast::<Ptr>()
                    .read()
            },
            HOTSPOT_OBJECT => unsafe { hotspot::collision_body(self.object) },
            _ => std::ptr::null_mut(),
        }
    }

    unsafe fn placement(self) -> Placement {
        unsafe {
            let group = matches!(self.kind, GROUP | PREFAB);
            Placement {
                kind: self.kind,
                colliding: !self.collider().is_null(),
                motion: if self.kind == ENV_OBJECT {
                    envobject::plants::Motion::capture(self.object)
                } else {
                    None
                },
                enabled: self.object.add(OBJECT_ENABLED).cast::<bool>().read(),
                world: crate::objects::object::placement(self.object),
                children: Vec::new(),
                update_children: group && self.object.add(672).cast::<bool>().read(),
                update_parent: group && self.object.add(673).cast::<bool>().read(),
            }
        }
    }
}

unsafe fn visit(scene: Ptr, include_scenery: bool, read: impl FnMut(Node)) {
    unsafe { gather(scene, include_scenery, |walk| walk.ordered(read)) }
}

unsafe fn gather(scene: Ptr, include_scenery: bool, consume: impl FnOnce(&mut Walk)) {
    if !controlled() {
        return;
    }
    let mut walk = WALK.take();
    let nodes = &mut walk.nodes;
    unsafe {
        for (&(_, id), &legacy) in index().range((scene.addr(), 0)..=(scene.addr(), effects::FIRST))
        {
            if !include_scenery && !legacy {
                continue;
            }
            let root = object(scene, id);
            if root.is_null() {
                continue;
            }
            let node = Node {
                id,
                object: root,
                kind: ffi::object_get_type(root),
            };
            nodes.push(node);
            // Nested groups have their own entries. Dedicated visitors
            // already account for characters, their rigs, and loose items.
            for (child, local) in node.children() {
                let kind = ffi::object_get_type(child);
                if !matches!(kind, GROUP | PREFAB | ITEM_OBJECT | MOVEMENT_OBJECT) {
                    nodes.push(Node {
                        id: local.id,
                        object: child,
                        kind,
                    });
                }
            }
        }
    }
    consume(&mut walk);
    WALK.set(walk);
}

impl Node {
    /// Emit the canonical row, both for full walks and isolated updates.
    unsafe fn append(self, out: &mut Vec<u32>) {
        unsafe {
            let p = self.placement();
            out.extend([
                self.id as u32,
                p.kind,
                (p.enabled as u32) | (u32::from(p.colliding) << 1),
                p.update_children as u32,
                p.update_parent as u32,
            ]);
            let count = out.len();
            out.push(0);
            out.extend(p.world);
            if p.kind == ENV_OBJECT {
                out.push(u32::from(p.motion.is_some()));
                if let Some(motion) = p.motion {
                    out.extend(motion.words());
                }
            }
            for (_, child) in self.children() {
                out[count] += 1;
                out.push(child.id as u32);
                out.extend(child.value);
            }
        }
    }
}

/// Register static colliders in both worlds by scene ID. Rebuilding a
/// prefab can insert its triggers in a different order. Using list position
/// as identity would restore a broadphase proxy onto the wrong trigger.
///
/// # Safety
/// Scene and Bullet ownership must be stable for the whole checkpoint.
pub unsafe fn scenery_colliders(graph: *mut std::ffi::c_void) -> Vec<(u32, *mut std::ffi::c_void)> {
    let mut result = Vec::new();
    unsafe {
        visit(graph.cast(), true, |node| {
            let shape = node.collider();
            if !shape.is_null() {
                result.push((node.id as u32, shape.cast()));
            }
        });
    }
    result
}

impl Layout {
    pub(super) unsafe fn capture(scene: Ptr) -> Self {
        let mut result = Self::default();
        unsafe {
            visit(scene, true, |node| {
                let mut p = node.placement();
                p.children.extend(node.children().map(|(_, c)| c));
                result.0.insert(node.id, p);
            });
        }
        result
    }

    pub(super) unsafe fn restore(&self, scene: Ptr) -> Result<(), &'static str> {
        if !controlled() {
            return Ok(());
        }
        let current = unsafe { Self::capture(scene) };
        unsafe { self.apply(scene, &current) }
    }

    // Both sides may omit identical groups of unparented scenery. Never
    // omit a hierarchy, which can invalidate a child outside its own page.
    unsafe fn apply(&self, scene: Ptr, current: &Self) -> Result<(), &'static str> {
        if self == current {
            return Ok(());
        }
        if self.0.len() != current.0.len() {
            return Err("scene placement count changed");
        }
        for (&id, want) in &self.0 {
            let actual = current.0.get(&id).ok_or("missing scene placement")?;
            if actual.kind != want.kind
                || actual.motion.is_some() != want.motion.is_some()
                || actual
                    .children
                    .iter()
                    .map(|p| p.id)
                    .ne(want.children.iter().map(|p| p.id))
            {
                return Err("scene placement hierarchy changed");
            }
            if !want
                .world
                .iter()
                .chain(want.children.iter().flat_map(|child| &child.value))
                .all(|&v| f32::from_bits(v).is_finite())
            {
                return Err("invalid scene transform");
            }
        }
        // Spring motion can change on every speculative tick. Rewinding a
        // bush must refresh its page and checksum, but its unchanged rigid
        // collider does not invalidate the entire map's physics snapshot.
        let flat = self.0.values().all(|v| v.kind == ENV_OBJECT);
        if !flat {
            incremental::invalidate();
        }
        unsafe {
            // Apply moves before resetting group flags, since moving a
            // child can invalidate its parent.
            for (&id, want) in &self.0 {
                let actual = &current.0[&id];
                if flat && want == actual {
                    continue;
                }
                let obj = object(scene, id);
                if obj.is_null() {
                    return Err("retired scene placement");
                }
                if flat {
                    touched(obj);
                    if want.enabled != actual.enabled
                        || want.world != actual.world
                        || want.colliding != actual.colliding
                    {
                        collisions_changed();
                    }
                }
                if want.enabled != actual.enabled {
                    // Group::SetEnabled fans out to all descendants. Each
                    // has a separately saved state and may override its parent.
                    if matches!(want.kind, GROUP | PREFAB) {
                        obj.add(OBJECT_ENABLED).cast::<bool>().write(want.enabled);
                    } else {
                        group::enable_placement(obj, want.enabled);
                    }
                }
                let moved = want.world != actual.world;
                if moved {
                    crate::objects::object::restore_placement(obj, want.world);
                }
                // Collision may also be toggled without hiding the object.
                if want.kind == HOTSPOT_OBJECT {
                    if hotspot::collision_body(obj).is_null() == want.colliding {
                        hotspot::as_set_collision_enabled(obj, want.colliding);
                        if hotspot::collision_body(obj).is_null() == want.colliding {
                            return Err("could not restore hotspot collision");
                        }
                    }
                } else if want.kind == ENV_OBJECT {
                    let node = Node {
                        id,
                        object: obj,
                        kind: want.kind,
                    };
                    if want.motion != actual.motion
                        && let Some(motion) = &want.motion
                    {
                        motion.restore(obj)?;
                    }
                    if node.collider().is_null() == want.colliding {
                        envobject::env_object_set_collision_enabled(obj, want.colliding);
                        if node.collider().is_null() == want.colliding {
                            return Err("could not restore scenery collision");
                        }
                    }
                    // Object::Moved refreshes render data. Script setters also
                    // move the static Bullet body. Do this before restoring the
                    // broadphase or a regenerated floor can be drawn at the
                    // right spot while its collider stays at the prefab origin.
                    if want.colliding
                        && (moved || !current.0[&id].colliding)
                        && !envobject::env_object_update_physics_transform(obj)
                    {
                        return Err("could not move scenery collider");
                    }
                }
            }
            for (&id, want) in &self.0 {
                if !matches!(want.kind, GROUP | PREFAB) {
                    continue;
                }
                let obj = object(scene, id);
                if obj.is_null() {
                    return Err("retired scene group");
                }
                let list = view::elements::<48>(obj.add(648));
                if list.len() != want.children.len() as u64 {
                    return Err("group child count changed");
                }
                for (i, local) in want.children.iter().enumerate() {
                    list.get(i as u64)
                        .add(8)
                        .cast::<[u32; 10]>()
                        .write(local.value);
                }
                obj.add(672).cast::<bool>().write(want.update_children);
                obj.add(673).cast::<bool>().write(want.update_parent);
                if want.update_children || want.update_parent {
                    changed();
                }
            }
        }
        Ok(())
    }
}

#[test]
fn placement_order_is_stable_for_dense_sparse_and_reused_ids() {
    let mut walk = Walk::default();
    for extra in [5, 12, i32::MAX, -2, 0] {
        let mut expected: Vec<_> = (0..80).rev().chain(16..64).chain([extra]).collect();
        walk.nodes.extend(expected.iter().map(|&id| Node {
            id,
            object: std::ptr::null_mut(),
            kind: ENV_OBJECT,
        }));
        let mut actual = Vec::new();
        walk.ordered(|node| actual.push(node.id));
        expected.sort_unstable();
        expected.dedup();
        assert_eq!(actual, expected);
        assert!(walk.nodes.is_empty());
        assert!(walk.by_id.len() <= 80);
    }
}
