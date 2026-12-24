// Altered Rust port of Bullet 2.89 state handling. See ../BULLET-LICENSE.txt.
//! Physics at a complete tick. Body and constraint numbers are assigned in
//! actor, skeleton and item order. Restore activation and solver order before
//! rebuilding contact pairs. Addresses are local lookup keys only. A cached
//! key is never dereferenced and never enters the archive.
use super::{
    bullet_abi::Raw,
    bullet_array::{Array, method},
    bullet_world::api::Discrete,
    dbvt,
    dynamics::{
        Transform, Vector,
        bodies::{INITIAL, Rigid},
    },
    joints::api::Joint,
};
pub type Result<T> = std::result::Result<T, &'static str>;

/// Physics records use little-endian scalars, ordered object indices and
/// known-size initialized spans. The owner of the checkpoint controls the
/// byte budget, storage and error reporting.
pub trait Archive {
    /// Byte offset for reusing a verified table prefix. A visitor without
    /// contiguous storage can always take the full serialization path.
    fn position(&self) -> Option<usize> {
        None
    }
    fn loading(&self) -> bool;
    fn data(&mut self, bytes: &mut [u8]) -> Result<()>;

    /// # Safety
    /// The visitor supplies initialized primitive storage that is writable
    /// while loading. The archive must never retain the address.
    unsafe fn field(&mut self, cell: *mut std::ffi::c_void, size: usize) -> Result<()>;

    fn word(&mut self, n: u32) -> Result<u32> {
        let mut bytes = n.to_le_bytes();
        self.data(&mut bytes)?;
        Ok(u32::from_le_bytes(bytes))
    }
    #[track_caller]
    fn matches(&mut self, n: u32) -> Result<()> {
        if self.word(n)? != n {
            return Err("incompatible physics layout");
        }
        Ok(())
    }
    fn size(&mut self, n: usize, limit: usize) -> Result<usize> {
        let size = self.word(n.try_into().map_err(|_| "container too large")?)? as usize;
        if size > limit {
            return Err("invalid container length");
        }
        Ok(size)
    }
}
// These tables only map local body addresses to ordinals. The saved
// sequence always comes from the scene and the physics arrays themselves.
use bevy_platform::collections::{HashMap, hash_map::Entry};
use std::{ptr, sync::Arc};

pub(super) trait Field {
    fn field(&mut self, arc: &mut impl Archive) -> Result<()>;

    fn group<const N: usize>(items: &mut [Self; N], arc: &mut impl Archive) -> Result<()>
    where
        Self: Sized,
    {
        for item in items {
            item.field(arc)?;
        }
        Ok(())
    }
}
macro_rules! number {
    ($($t:ty),*)=>{$(
        impl Field for $t {
            fn field(&mut self, arc:&mut impl Archive)->Result<()>{
                let mut bytes=self.to_le_bytes();
                arc.data(&mut bytes)?;
                if arc.loading(){*self=Self::from_le_bytes(bytes);}
                Ok(())
            }

            // The on-disk representation is a sequence of little-endian
            // words. Submit all lanes with one archive call.
            fn group<const N: usize>(items: &mut [Self; N], arc: &mut impl Archive) -> Result<()> {
                let mut bytes = items.map(Self::to_le_bytes);
                arc.data(bytes.as_flattened_mut())?;
                if arc.loading() {
                    *items = bytes.map(Self::from_le_bytes);
                }
                Ok(())
            }
        }
    )*};
}
number!(i16, i32, f32);
impl Field for bool {
    fn field(&mut self, arc: &mut impl Archive) -> Result<()> {
        let mut value = [u8::from(*self)];
        arc.data(&mut value)?;
        if value[0] > 1 {
            return Err("invalid physics flag");
        }
        if arc.loading() {
            *self = value[0] != 0;
        }
        Ok(())
    }
}
impl<const N: usize, T: Field> Field for [T; N] {
    fn field(&mut self, arc: &mut impl Archive) -> Result<()> {
        T::group(self, arc)
    }
}
impl Field for Vector {
    fn field(&mut self, arc: &mut impl Archive) -> Result<()> {
        // Exclude the unused SIMD lane.
        self.xyz.field(arc)?;
        if arc.loading() {
            *self = Self::new(self.xyz)
        }
        Ok(())
    }
}
impl Field for Transform {
    fn field(&mut self, arc: &mut impl Archive) -> Result<()> {
        // Keep the historical three rows followed by the translation.
        // A raw Transform copy would read uninitialized SIMD padding.
        let [a, b, c] = self.basis;
        let mut rows = [a.xyz, b.xyz, c.xyz, self.origin.xyz].map(|v| v.map(f32::to_le_bytes));
        arc.data(rows.as_flattened_mut().as_flattened_mut())?;
        if arc.loading() {
            let [a, b, c, p] = rows.map(|r| Vector::new(r.map(f32::from_le_bytes)));
            self.basis = [a, b, c];
            self.origin = p;
        }
        Ok(())
    }
}

/// Scene-local identities and the two operations that require the game
/// object owner. Neither the allocator nor BulletWorld is part of the tape.
pub struct Physics {
    bodies: Ids,
    joints: Ids,
    order: Option<Arc<dbvt::checkpoint::FixedOrder>>,
    resize: unsafe fn(Raw, usize),
    resize_pairs: unsafe fn(Raw, usize),
    set_link: unsafe fn(Raw, Raw, bool),
}

// Only look addresses up. Neither iteration order nor the allocator is
// part of the checkpoint. The deterministic traversal assigns dense IDs.
#[derive(Default)]
struct Ids {
    local: HashMap<usize, u32>,
    // The contiguous run between actors and other physics bodies. Keep its
    // indices relative so a new actor doesn't invalidate every tree and rock.
    scenery: Option<Scenery>,
    base: u32,
}

#[derive(Clone)]
pub struct Scenery(Arc<HashMap<usize, u32>>);

impl Ids {
    fn len(&self) -> usize {
        self.local.len() + self.scenery.as_ref().map_or(0, |v| v.0.len())
    }
    fn get(&self, address: usize) -> Option<u32> {
        self.scenery
            .as_ref()
            .and_then(|v| v.0.get(&address))
            .map(|i| self.base + i)
            .or_else(|| self.local.get(&address).copied())
    }
    fn attach(&mut self, ids: Scenery) -> Result<()> {
        if self.scenery.is_some() || self.local.keys().any(|k| ids.0.contains_key(k)) {
            return Err("duplicate scenery body");
        }
        self.base = self.local.len() as u32;
        self.scenery = Some(ids);
        Ok(())
    }
    fn register<T>(&mut self, ptr: *mut T) -> bool {
        self.intern(ptr).1
    }
    fn intern<T>(&mut self, ptr: *mut T) -> (u32, bool) {
        if let Some(id) = self.scenery.as_ref().and_then(|v| v.0.get(&ptr.addr())) {
            return (self.base + id, false);
        }
        let next = self.len() as u32;
        match self.local.entry(ptr.addr()) {
            Entry::Vacant(v) => (*v.insert(next), true),
            Entry::Occupied(v) => (*v.get(), false),
        }
    }
    // Do not partially overwrite an array if the saved permutation is bad.
    // Distinct ordinal keys are required, including for the live input.
    fn ordered<T, U: Copy>(
        &mut self,
        arc: &mut impl Archive,
        items: &mut [U],
        key: impl FnMut(U) -> *mut T,
    ) -> Result<()> {
        self.permutation(items, key, false, arc.loading(), |_, id| arc.word(id))
    }

    fn permutation<T, U: Copy>(
        &mut self,
        items: &mut [U],
        mut key: impl FnMut(U) -> *mut T,
        register: bool,
        loading: bool,
        mut ordinal: impl FnMut(usize, u32) -> Result<u32>,
    ) -> Result<()> {
        if items.is_empty() {
            return Ok(());
        }
        // A handful of moving bodies can follow tens of thousands of
        // scenery IDs. Avoid clearing a map-sized array for each small
        // permutation. Only look up keys, never iterate them to emit IDs.
        let sparse = self.scenery.is_some() && items.len() < self.len() / 16;
        let mut available = vec![u32::MAX; if sparse { 0 } else { self.len() }];
        let mut active = HashMap::with_capacity(if sparse { items.len() } else { 0 });
        let mut order = Vec::new();
        if loading {
            order.reserve(items.len());
        }
        for (i, &item) in items.iter().enumerate() {
            // Register a new body and emit its ordinal in the same pass.
            // Existing scenery then needs only one lookup per permutation.
            let p = key(item);
            if p.is_null() {
                return Err("null physics entry");
            }
            let id = if register {
                self.intern(p).0
            } else {
                self.get(p.addr())
                    .ok_or("unknown object in physics order")?
            };
            let slot = if sparse {
                active.entry(id).or_insert(u32::MAX)
            } else {
                if id as usize == available.len() {
                    available.push(u32::MAX);
                }
                &mut available[id as usize]
            };
            if std::mem::replace(slot, i as u32) != u32::MAX {
                return Err("duplicate object in physics order");
            }
            let saved = ordinal(i, id)?;
            if loading {
                order.push(saved);
            }
        }
        if loading {
            let result = order
                .into_iter()
                .map(|id| {
                    let slot = if sparse {
                        active.get_mut(&id)
                    } else {
                        available.get_mut(id as usize)
                    }
                    .ok_or("unknown physics ordinal")?;
                    items
                        .get(std::mem::replace(slot, u32::MAX) as usize)
                        .copied()
                        .ok_or("duplicate in physics order")
                })
                .collect::<Result<Vec<_>>>()?;
            items.copy_from_slice(&result);
        }
        Ok(())
    }
    unsafe fn array<T>(
        &mut self,
        arc: &mut impl Archive,
        list: &mut Array<*mut T>,
        new_bodies: bool,
    ) -> Result<()> {
        unsafe { self.array_parts(arc, list, new_bodies, &mut Terrain::Combined) }
    }

    // On a cold restore the current list can be interleaved, even if the
    // recorded one had a fixed prefix. Validate the entire permutation
    // before changing the list. On a hot restore only the tail can differ.
    unsafe fn array_parts<T, A: Archive>(
        &mut self,
        arc: &mut A,
        list: &mut Array<*mut T>,
        new_bodies: bool,
        terrain: &mut Terrain<A>,
    ) -> Result<()> {
        if list.len < 0
            || list.len > list.cap
            || list.len > 1 << 20
            || terrain.count() > list.len as usize
        {
            return Err("invalid physics table size");
        }
        arc.matches(list.len as u32)?;
        if list.len == 0 {
            return Ok(());
        }
        if list.data.is_null() {
            return Err("unallocated physics table");
        }
        let values = unsafe { std::slice::from_raw_parts_mut(list.data, list.len as usize) };
        let values = &mut values[terrain.skip()..];
        self.permutation(
            values,
            |p| p,
            new_bodies,
            arc.loading(),
            |i, id| match terrain {
                Terrain::Separate(n, fixed) if i < *n => fixed.word(id),
                _ => arc.word(id),
            },
        )
    }
}

macro_rules! fields {
    ($arc:expr, $item:ident, $($field:ident),+ $(,)?)=>{$(
        $item.$field.field($arc)?;
    )+};
}

unsafe fn rigid(arc: &mut impl Archive, b: *mut Rigid) -> Result<()> {
    unsafe {
        let body = &mut *b;
        let co = &mut body.co;
        fields!(
            arc,
            co,
            world,
            previous,
            interp_lin,
            interp_ang,
            flags,
            activation,
            elapsed,
            friction,
            restitution,
            hit
        );
        fields!(
            arc,
            body,
            tensor,
            linear,
            angular,
            inv_mass,
            factor,
            gravity,
            acceleration,
            inv_local,
            force,
            torque,
            lin_drag,
            ang_drag,
            ang_factor,
            axes,
            options,
            delta_l,
            delta_a,
            push,
            turn
        );
        let state = body.motion;
        arc.matches(u32::from(!state.is_null()))?;
        if !state.is_null() {
            let mut pose = INITIAL;
            if !arc.loading() {
                method::<extern "C" fn(Raw, *mut Transform)>(state, 2)(state, &mut pose);
            }
            pose.field(arc)?;
            if arc.loading() {
                method::<extern "C" fn(Raw, &Transform)>(state, 3)(state, &pose);
            }
        }
    }
    Ok(())
}

// A group can be moved and rescaled several times as a level is assembled.
// The renderer's decomposed transform can be a few ULPs away from the last
// values applied to Bullet. Keep those exact bits alongside the scene ID.
// Restore the broadphase separately, after all colliders are in place.
unsafe fn scenery_pose(arc: &mut impl Archive, world: &mut Transform, shape: Raw) -> Result<()> {
    if shape.is_null() {
        return Err("missing scenery shape");
    }
    // SAFETY: the owning body holds this shape for the whole traversal.
    // Copy the scale before invoking the setter, which can rebuild the mesh.
    let scale = unsafe { super::game::scaling(shape.cast()).cast::<Vector>().read() };
    let mut saved = scale;
    let mut pose = *world;
    pose.field(arc)?;
    saved.field(arc)?;
    if arc.loading() {
        if !pose
            .basis
            .iter()
            .chain([&pose.origin, &saved])
            .all(|v| v.xyz.iter().all(|x| x.is_finite()))
        {
            return Err("invalid scenery collision transform");
        }
        if scale.xyz.map(f32::to_bits) != saved.xyz.map(f32::to_bits) {
            unsafe { super::game::set_scaling(shape.cast(), (&raw mut saved).cast()) };
        }
        *world = pose;
    }
    Ok(())
}

// Borrow only fields whose offsets are checked by the game adapter. C++ owns
// the vector storage, including multiplication and growth on resize.
type Mat = [f32; 16];
#[repr(C)]
struct History {
    data: *mut Mat,
    end: *mut Mat,
    capacity: *mut Mat,
}
#[repr(C)]
struct Object {
    transform: Mat,
    old: Mat,
    history: History,
    body: *mut Rigid,
    _shape: std::mem::MaybeUninit<[u8; 28]>,
    center: [f32; 3],
    group: i16,
    flags: i16,
    _owner: std::mem::MaybeUninit<[u8; 25]>,
    keep: bool,
    // Derived from the live world lists. Link/unlink maintains this locally,
    // including when restoring a previously detached ragdoll.
    membership: u8,
}
#[repr(C)]
struct World {
    _prefix: std::mem::MaybeUninit<[u8; 128]>,
    simulation: *mut Discrete,
    _resources: std::mem::MaybeUninit<[u8; 32]>,
    dynamic: List,
    fixed: List,
    transient: runtime::Registry,
    attached: runtime::Registry,
}
#[repr(C)]
struct List {
    next: *mut Node,
    prev: *mut Node,
    len: usize,
}
#[repr(C)]
struct Node {
    next: *mut Node,
    prev: *mut Node,
    value: *mut Object,
}
const _: () = {
    use std::mem::offset_of;
    assert!(offset_of!(World, dynamic) == 168 && offset_of!(World, fixed) == 192);
    assert!(offset_of!(World, transient) == 216 && offset_of!(World, attached) == 240);
    assert!(offset_of!(Object, body) == 152 && offset_of!(Object, center) == 188);
    assert!(offset_of!(Object, group) == 200 && offset_of!(Object, keep) == 229);
    assert!(offset_of!(Object, membership) == 230);
};
impl List {
    // std::list in the host ABI has a circular sentinel and a node count.
    // Preserve nodes and allocator ownership, permuting just their values.
    unsafe fn nodes(&mut self) -> Result<Vec<*mut Node>> {
        let sentinel = ptr::from_mut(self).cast::<Node>();
        if self.len > 1 << 20 {
            return Err("too many game bodies");
        }
        let mut order = Vec::with_capacity(self.len);
        let mut p = self.next;
        for _ in 0..self.len {
            if p.is_null() || p == sentinel || unsafe { (*p).value.is_null() } {
                return Err("invalid game body list");
            }
            order.push(p);
            p = unsafe { (*p).next };
        }
        if p != sentinel {
            return Err("stale game body list");
        }
        Ok(order)
    }
}

impl Physics {
    unsafe fn body(&mut self, arc: &mut impl Archive, obj: *mut Object) -> Result<()> {
        unsafe {
            let Some(obj) = obj.as_mut().filter(|o| !o.body.is_null()) else {
                return arc.matches(0);
            };
            arc.matches(1)?;
            if !self.bodies.register(obj.body) {
                return Ok(());
            }
            fields!(arc, obj, transform, old, center, group, flags, keep);
            let h = &mut obj.history;
            let len = h.end.addr().wrapping_sub(h.data.addr()) / size_of::<Mat>();
            let n = arc.size(len, 1 << 20)?;
            if arc.loading() && len != n {
                (self.resize)(ptr::from_mut(h).cast(), n);
            }
            if n != 0 {
                if h.data.is_null() {
                    return Err("invalid transform history");
                }
                arc.field(h.data.cast(), n * size_of::<Mat>())?;
            }
            rigid(arc, obj.body)
        }
    }

    unsafe fn joint(&mut self, arc: &mut impl Archive, joint: *mut Joint) -> Result<()> {
        arc.matches(u32::from(!joint.is_null()))?;
        if joint.is_null() {
            return Ok(());
        }
        self.joints.register(joint);
        let j = unsafe { &mut *joint };
        arc.matches(j.kind as u32)?;
        fields!(arc, j, enabled, applied);
        match j.kind {
            4 => unsafe { super::joints::api::pivot::checkpoint(arc, joint) },
            6 => unsafe { super::joints::six::public::checkpoint(arc, joint) },
            _ => Ok(()),
        }
    }

    unsafe fn world<A: Archive>(
        &mut self,
        arc: &mut A,
        world: *mut World,
        mut terrain: Terrain<A>,
    ) -> Result<()> {
        unsafe {
            arc.matches(u32::from(!world.is_null()))?;
            let Some(world) = world.as_mut() else {
                return Ok(());
            };
            let nodes = world.dynamic.nodes()?;
            arc.matches(nodes.len() as u32)?;
            let mut values = Vec::with_capacity(nodes.len());
            for &node in &nodes {
                let obj = (*node).value;
                self.body(arc, obj)?;
                values.push(obj);
            }
            self.bodies.ordered(arc, &mut values, |p| (*p).body)?;
            if arc.loading() {
                for (node, value) in nodes.into_iter().zip(values) {
                    (*node).value = value;
                }
            }

            let simulation = world.simulation;
            arc.matches(u32::from(!simulation.is_null()))?;
            let Some(d) = simulation.as_mut() else {
                return Ok(());
            };
            // A prop disabled on a speculative tick may have been reinserted
            // at the end of the list. First recover the list permutation,
            // then the separate world-array permutation used by the BVH.
            if terrain.count() != 0 && terrain.count() != world.fixed.len {
                return Err("fixed physics table changed");
            }
            let fixed = match &mut terrain {
                Terrain::Combined => Some(&mut *arc),
                Terrain::Separate(_, part) => Some(&mut **part),
                Terrain::Reused(_) | Terrain::Rebalanced(_, _) => None,
            };
            if let Some(fixed) = fixed {
                let nodes = world.fixed.nodes()?;
                fixed.matches(nodes.len() as u32)?;
                let mut values: Vec<_> = nodes.iter().map(|&node| (*node).value).collect();
                self.bodies.permutation(
                    &mut values,
                    |p| (*p).body,
                    true,
                    fixed.loading(),
                    |_, id| fixed.word(id),
                )?;
                if fixed.loading() {
                    for (node, value) in nodes.into_iter().zip(values) {
                        (*node).value = value;
                    }
                }
            }
            self.bodies
                .array_parts(arc, &mut d.scene.objects, true, &mut terrain)?;
            self.bodies.array(arc, &mut d.dynamic, true)?;
            // The game can add point holds or six-DOF pins in the middle of
            // a level. Rebuild them before matching the solver permutation.
            self.runtime(arc, world)?;
            let d = &mut *simulation;
            // A constraint needs a stable identity and saved solver state
            // before this permutation can be replayed. Its current position
            // in the array is not an identity across different histories.
            self.joints.array(arc, &mut d.joints, false)?;
            if arc.loading() {
                for i in terrain.skip()..d.scene.objects.len as usize {
                    (**d.scene.objects.data.add(i)).index = i as i32;
                }
            }
            fields!(arc, d, local, fixed);
            if arc.loading() {
                method::<extern "C" fn(Raw)>(simulation.cast(), 2)(simulation.cast());
            }
            self.order = dbvt::checkpoint::checkpoint(arc, simulation.cast(), terrain)?;
            Ok(())
        }
    }
}
impl Physics {
    /// # Safety
    /// The callbacks must resize a live transform history, resize a vector of
    /// (object, joint) pointer pairs and change a body's world membership
    /// without freeing it, respectively.
    pub unsafe fn new(
        resize: unsafe fn(Raw, usize),
        resize_pairs: unsafe fn(Raw, usize),
        set_link: unsafe fn(Raw, Raw, bool),
    ) -> Self {
        Self {
            bodies: Ids::default(),
            joints: Ids::default(),
            order: None,
            resize,
            resize_pairs,
            set_link,
        }
    }

    /// # Safety
    /// Pass a live joint, or null. The simulation must be
    /// quiescent and every referenced allocation must survive the visit.
    pub unsafe fn constraint(&mut self, arc: &mut impl Archive, obj: Raw) -> Result<()> {
        unsafe { self.joint(arc, obj.cast()) }
    }
    /// # Safety
    /// Pass a live BulletObject, or null. The simulation must be
    /// quiescent and every referenced allocation must survive the visit.
    pub unsafe fn object(&mut self, arc: &mut impl Archive, obj: Raw) -> Result<()> {
        unsafe { self.body(arc, obj.cast()) }
    }
    /// # Safety
    /// Each entry must point to the live BulletObject of the corresponding
    /// scene ID. Register in ID order, before visiting either game world.
    pub unsafe fn scenery(&mut self, arc: &mut impl Archive, objects: &[(u32, Raw)]) -> Result<()> {
        arc.matches(objects.len() as u32)?;
        let mut ids = HashMap::with_capacity(objects.len());
        for &(id, ptr) in objects {
            arc.matches(id)?;
            let obj = unsafe { ptr.cast::<Object>().as_ref() }.ok_or("missing scenery collider")?;
            if obj.body.is_null() || ids.insert(obj.body.addr(), ids.len() as u32).is_some() {
                return Err("missing or duplicate scenery body");
            }
            let co = unsafe { &mut (*obj.body).co };
            unsafe { scenery_pose(arc, &mut co.world, co.shape)? };
        }
        self.bodies.attach(Scenery(Arc::new(ids)))
    }

    pub fn scenery_ids(&self) -> Option<Scenery> {
        self.bodies.scenery.clone()
    }

    pub fn reuse_scenery(&mut self, ids: Scenery) -> Result<()> {
        self.bodies.attach(ids)
    }

    /// # Safety
    /// Pass a live BulletWorld, or null. The simulation must be
    /// quiescent and every referenced allocation must survive the visit.
    pub unsafe fn scene(&mut self, arc: &mut impl Archive, obj: Raw) -> Result<()> {
        unsafe { self.world(arc, obj.cast(), Terrain::Combined) }
    }

    /// Visit the map, keeping its fixed tree separate from active physics.
    /// # Safety
    /// Same requirements as [Self::scene]. A reused prefix requires
    /// [Self::compatible] and [Self::reuse] at the same tick barrier.
    pub unsafe fn landscape<A: Archive>(
        &mut self,
        arc: &mut A,
        obj: Raw,
        terrain: Terrain<A>,
    ) -> Result<()> {
        unsafe { self.world(arc, obj.cast(), terrain) }
    }
    /// # Safety
    /// Pass a live BulletObject and its owning BulletWorld, or null. The simulation must be
    /// quiescent and every referenced allocation must survive the visit.
    pub unsafe fn link(&mut self, arc: &mut impl Archive, obj: Raw, world: Raw) -> Result<()> {
        unsafe {
            let Some(body) = obj.cast::<Object>().as_ref().and_then(|o| o.body.as_ref()) else {
                return arc.matches(0);
            };
            arc.matches(1)?;
            let linked = !body.co.proxy.is_null();
            let mut desired = linked;
            desired.field(arc)?;
            if desired != linked {
                if world.is_null() {
                    return Err("missing link world");
                }
                (self.set_link)(world, obj, desired)
            }
            Ok(())
        }
    }
}

#[path = "physics_runtime.rs"]
mod runtime;

/// For a large landscape the fixed tree can be addressed independently.
/// The moving tree, constraints, contacts and clocks always travel live.
pub enum Terrain<'a, A> {
    Combined,
    Separate(usize, &'a mut A),
    Reused(usize),
    Rebalanced(&'a FixedWorld, &'a mut A),
}

impl<A> Terrain<'_, A> {
    pub(super) fn count(&self) -> usize {
        match *self {
            Self::Combined => 0,
            Self::Separate(n, _) | Self::Reused(n) => n,
            Self::Rebalanced(previous, _) => previous.stamp.fixed,
        }
    }
    pub(super) fn skip(&self) -> usize {
        match self {
            Self::Reused(_) | Self::Rebalanced(_, _) => self.count(),
            _ => 0,
        }
    }
}

/// Only an in-process acceleration record. The addresses are opaque keys
/// in a reverse lookup table and never become archive data or pointers.
#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Stationary {
    world: usize,
    scene_revision: u64,
    tree_revision: u64,
    prefix: usize,
    fixed: usize,
}

impl Stationary {
    pub fn count(self) -> usize {
        self.fixed
    }
}

pub struct FixedWorld {
    stamp: Stationary,
    ids: HashMap<usize, u32>,
    pub(super) order: Option<Arc<dbvt::checkpoint::FixedOrder>>,
}

impl Physics {
    /// # Safety
    /// The caller holds the world at a tick barrier from the start of this
    /// visit through capture. Only registered static scenery may be skipped.
    pub unsafe fn stationary(&self, world: Raw, scene_revision: u64) -> Option<Stationary> {
        unsafe {
            let w = world.cast::<World>().as_mut()?;
            let d = w.simulation.as_ref()?;
            let tree_revision = dbvt::checkpoint::fixed_revision(&d.scene, w.fixed.len)?;
            // A ragdoll uses the actor's already numbered bodies. Refuse
            // reuse for unregistered dynamic props, whose ordinal could
            // otherwise alter every following static body ID.
            for node in w.dynamic.nodes().ok()? {
                self.bodies.get((*(*node).value).body.addr())?;
            }
            for i in w.fixed.len..d.scene.objects.len as usize {
                self.bodies.get((*d.scene.objects.data.add(i)).addr())?;
            }
            Some(Stationary {
                world: world.addr(),
                scene_revision,
                tree_revision,
                // Also queried just after a cold restore, once the map and
                // other fixed objects have already registered their IDs.
                prefix: if self.bodies.scenery.is_some() {
                    self.bodies.base as usize
                } else {
                    self.bodies.len()
                },
                fixed: w.fixed.len,
            })
        }
    }

    /// Only the non-scenery ordinals are specific to this visit. The large
    /// table stays shared even when a weapon or joint enters the simulation.
    pub fn freeze(&self, stamp: Stationary) -> FixedWorld {
        FixedWorld {
            stamp,
            ids: self.bodies.local.clone(),
            order: self.order.clone(),
        }
    }

    pub fn compatible(&self, stamp: Stationary, previous: &FixedWorld) -> bool {
        // Actors and rig bodies are numbered before the map. A change to
        // their IDs can change every following saved body permutation.
        stamp == previous.stamp
            && self
                .bodies
                .local
                .iter()
                .all(|(ptr, n)| previous.ids.get(ptr) == Some(n))
    }

    pub fn reuse(&mut self, previous: &FixedWorld) {
        self.bodies.local.clone_from(&previous.ids);
    }

    /// Body membership, array order and static proxies can all survive
    /// tree balancing. Only the tree's exact traversal then needs a rewrite.
    pub fn unchanged_prefix(&self, mut stamp: Stationary, previous: &FixedWorld) -> Option<usize> {
        stamp.tree_revision = previous.stamp.tree_revision;
        if !self.compatible(stamp, previous) {
            return None;
        }
        previous.order.as_ref()?.prefix()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // One region per group, no access to pointers or to SIMD padding.
    struct Packet {
        read: bool,
        bytes: Vec<u8>,
        calls: usize,
    }
    impl Archive for Packet {
        fn loading(&self) -> bool {
            self.read
        }
        fn data(&mut self, data: &mut [u8]) -> Result<()> {
            self.calls += 1;
            if self.read {
                if data.len() > self.bytes.len() {
                    return Err("short fixture");
                }
                data.copy_from_slice(&self.bytes[..data.len()]);
                self.bytes.drain(..data.len());
            } else {
                self.bytes.extend_from_slice(data);
            }
            Ok(())
        }
        unsafe fn field(&mut self, _: Raw, _: usize) -> Result<()> {
            panic!("unexpected native storage")
        }
    }

    #[test]
    fn scenery_ids_rebase_when_the_actor_roster_changes() {
        let mut cells = [1, 2, 3, 4];
        let [a, b, rock, item] = cells.each_mut().map(ptr::from_mut);
        let scenery = Scenery(Arc::new(HashMap::from([(rock.addr(), 0)])));
        for roster in [&[a][..], &[b, a], &[]] {
            let mut bodies = Ids::default();
            for actor in roster {
                assert!(bodies.register(*actor));
            }
            bodies.attach(scenery.clone()).unwrap();
            assert!(!bodies.register(rock));
            assert!(bodies.register(item));
            assert_eq!(bodies.get(rock.addr()), Some(roster.len() as u32));
            assert_eq!(bodies.get(item.addr()), Some(roster.len() as u32 + 1));
            assert_eq!(bodies.len(), roster.len() + 2);
        }
        let mut ids = Ids::default();
        assert!(ids.register(rock));
        assert!(ids.attach(scenery).is_err());
    }

    #[test]
    fn reuse_requires_the_same_body_ordinals_and_both_revisions() {
        let visit = || Physics {
            bodies: Ids::default(),
            joints: Ids::default(),
            order: None,
            resize: |_, _| unreachable!(),
            resize_pairs: |_, _| unreachable!(),
            set_link: |_, _, _| unreachable!(),
        };
        let mut cells = [1, 2, 3, 4];
        let [a, b, rock, item] = cells.each_mut().map(ptr::from_mut);
        let stamp = Stationary {
            world: 1,
            scene_revision: 9,
            tree_revision: 3,
            prefix: 2,
            fixed: 1,
        };
        let mut old = visit();
        for body in [a, b, rock] {
            assert!(old.bodies.register(body));
        }
        let frozen = old.freeze(stamp);
        let mut changed = visit();
        changed.bodies.register(b);
        changed.bodies.register(a);
        assert!(!changed.compatible(stamp, &frozen));
        let mut live = visit();
        live.bodies.register(a);
        live.bodies.register(b);
        assert!(!live.compatible(
            Stationary {
                scene_revision: 10,
                ..stamp
            },
            &frozen
        ));
        assert!(!live.compatible(
            Stationary {
                tree_revision: 4,
                ..stamp
            },
            &frozen
        ));
        assert!(live.compatible(stamp, &frozen));
        live.reuse(&frozen);
        assert!(!live.bodies.register(rock));
        assert!(live.bodies.register(item));
        assert_eq!(live.bodies.get(item.addr()), Some(3));
        assert_eq!(live.bodies.get(rock.addr()), Some(2));
        assert_eq!(old.bodies.get(item.addr()), None);
        assert_eq!(frozen.ids.len(), 3);
    }

    #[test]
    fn restored_props_use_scene_identity_even_if_the_last_collider_was_recreated_first() {
        // IDs 10 and 20. The list held them in scene order when saved,
        // and in reverse order after a speculative hide and show.
        let mut old = [1, 2];
        let [a, b] = old.each_mut().map(ptr::from_mut);
        let mut before = Ids::default();
        before.register(a);
        before.register(b);
        let mut packet = Packet {
            read: false,
            bytes: vec![],
            calls: 0,
        };
        before.ordered(&mut packet, &mut [a, b], |p| p).unwrap();

        let mut live = [3, 4];
        let [new_b, new_a] = live.each_mut().map(ptr::from_mut);
        let mut after = Ids::default();
        after.register(new_a);
        after.register(new_b);
        let mut fixed = [new_b, new_a];
        packet.read = true;
        after.ordered(&mut packet, &mut fixed, |p| p).unwrap();
        assert_eq!(fixed, [new_a, new_b]);
        packet.bytes = vec![0; 8];
        assert!(after.ordered(&mut packet, &mut fixed, |p| p).is_err());
        assert_eq!(fixed, [new_a, new_b]);
    }

    #[test]
    fn restored_scenery_keeps_bullet_precision_across_group_reconstruction() {
        use crate::physics::game;
        let mut packet = Packet {
            read: false,
            bytes: vec![],
            calls: 0,
        };
        let scale = [1.0f32.next_down(), 1., 1.0f32.next_up()];
        let shape = game::ellipsoid_part(0.5, scale);
        let mut original = INITIAL;
        original.origin.xyz = [4., -13.0f32.next_up(), 50.];
        let mut rebuilt = INITIAL;
        rebuilt.origin.xyz = [4., -13., 50.];
        let other = game::ellipsoid_part(0.5, [1.; 3]);
        // SAFETY: these two isolated, unlinked shapes belong to this test.
        unsafe {
            scenery_pose(&mut packet, &mut original, shape.cast()).unwrap();
            assert_eq!(packet.bytes.len(), 15 * 4);
            packet.read = true;
            scenery_pose(&mut packet, &mut rebuilt, other.cast()).unwrap();
            let result = game::scaling(other).cast::<Vector>().read().xyz;
            game::delete(shape);
            game::delete(other);
            assert_eq!(scale, result);
            assert_eq!(original.origin.xyz, rebuilt.origin.xyz);
        }
    }

    #[test]
    fn checkpoint_groups_preserve_float_bits_and_omit_simd_padding() {
        let mut packet = Packet {
            read: false,
            bytes: vec![],
            calls: 0,
        };
        let words = [
            1, 0x80000000, 0x7f800000, 4, 5, 6, 7, 8, 9, 0xffff0001, 0x40000000, 0,
        ];
        let v = |i: usize| Vector::new(std::array::from_fn(|j| f32::from_bits(words[i + j])));
        let mut transform = Transform {
            basis: [v(0), v(3), v(6)],
            origin: v(9),
        };
        transform.field(&mut packet).unwrap();
        assert_eq!(packet.calls, 1);
        assert_eq!(packet.bytes, words.map(u32::to_le_bytes).as_flattened());
        packet.read = true;
        let mut restored = INITIAL;
        restored.field(&mut packet).unwrap();
        let [x, y, z] = restored.basis;
        assert_eq!(
            [x, y, z, restored.origin]
                .map(|v| v.xyz.map(f32::to_bits))
                .as_flattened(),
            words
        );
        packet.read = false;
        packet.bytes.clear();
        [i16::MIN, -8, 0, 0x2345].field(&mut packet).unwrap();
        assert_eq!(packet.bytes, [0, 128, 248, 255, 0, 0, 69, 35]);
        assert_eq!(packet.calls, 3);
    }
}
