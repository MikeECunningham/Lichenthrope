// Altered Rust port of Bullet 2.89 state handling. See ../BULLET-LICENSE.txt.
//! Physics at a complete tick. Body and constraint numbers are assigned in
//! actor, skeleton and item order. Restore activation and solver order before
//! rebuilding contact pairs. Addresses exist only during this traversal.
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
use std::{collections::BTreeMap, ptr};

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
    resize: unsafe fn(Raw, usize),
    resize_pairs: unsafe fn(Raw, usize),
    set_link: unsafe fn(Raw, Raw, bool),
}

#[derive(Default)]
struct Ids(BTreeMap<usize, u32>);
impl Ids {
    fn register<T>(&mut self, ptr: *mut T) -> bool {
        let next = self.0.len() as u32;
        if let std::collections::btree_map::Entry::Vacant(v) = self.0.entry(ptr.addr()) {
            v.insert(next);
            true
        } else {
            false
        }
    }
    // Do not partially overwrite an array if the saved permutation is bad.
    // Distinct ordinal keys are required, including for the live input.
    fn ordered<T, U: Copy>(
        &self,
        arc: &mut impl Archive,
        items: &mut [U],
        mut key: impl FnMut(U) -> *mut T,
    ) -> Result<()> {
        let mut available = BTreeMap::new();
        let mut order = Vec::with_capacity(items.len());
        for &item in items.iter() {
            let id = self
                .0
                .get(&key(item).addr())
                .copied()
                .ok_or("unknown object in physics order")?;
            if available.insert(id, item).is_some() {
                return Err("duplicate object in physics order");
            }
            order.push(arc.word(id)?);
        }
        if arc.loading() {
            let result = order
                .into_iter()
                .map(|id| available.remove(&id).ok_or("duplicate in physics order"))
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
        if list.len < 0 || list.len > list.cap || list.len > 1 << 20 {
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
        for &p in values.iter() {
            if p.is_null() {
                return Err("null physics entry");
            }
            if new_bodies {
                self.register(p);
            } else if !self.0.contains_key(&p.addr()) {
                return Err("unregistered physics joint");
            }
        }
        self.ordered(arc, values, |p| p)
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

    unsafe fn world(&mut self, arc: &mut impl Archive, world: *mut World) -> Result<()> {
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
            let nodes = world.fixed.nodes()?;
            arc.matches(nodes.len() as u32)?;
            let mut values = Vec::with_capacity(nodes.len());
            for &node in &nodes {
                let obj = (*node).value;
                self.bodies.register((*obj).body);
                values.push(obj);
            }
            self.bodies.ordered(arc, &mut values, |p| (*p).body)?;
            if arc.loading() {
                for (node, value) in nodes.into_iter().zip(values) {
                    (*node).value = value;
                }
            }
            self.bodies.array(arc, &mut d.scene.objects, true)?;
            self.bodies.array(arc, &mut d.dynamic, true)?;
            // The game can add point holds or six-DOF pins in the middle of
            // a level. Rebuild them before matching the solver permutation.
            self.runtime(arc, world)?;
            let d = &mut *simulation;
            // A constraint needs a stable identity and saved solver state
            // before this permutation can be replayed. Its current position
            // in the array is not an identity across different histories.
            self.joints.array(arc, &mut d.joints, false)?;
            for i in 0..d.scene.objects.len {
                let body = *d.scene.objects.data.add(i as usize);
                if arc.loading() {
                    (*body).index = i
                }
            }
            fields!(arc, d, local, fixed);
            if arc.loading() {
                method::<extern "C" fn(Raw)>(simulation.cast(), 2)(simulation.cast());
            }
            dbvt::checkpoint::checkpoint(arc, simulation.cast())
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
        for &(id, ptr) in objects {
            arc.matches(id)?;
            let obj = unsafe { ptr.cast::<Object>().as_ref() }.ok_or("missing scenery collider")?;
            if obj.body.is_null() || !self.bodies.register(obj.body) {
                return Err("missing or duplicate scenery body");
            }
            let co = unsafe { &mut (*obj.body).co };
            unsafe { scenery_pose(arc, &mut co.world, co.shape)? };
        }
        Ok(())
    }

    /// # Safety
    /// Pass a live BulletWorld, or null. The simulation must be
    /// quiescent and every referenced allocation must survive the visit.
    pub unsafe fn scene(&mut self, arc: &mut impl Archive, obj: Raw) -> Result<()> {
        unsafe { self.world(arc, obj.cast()) }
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
