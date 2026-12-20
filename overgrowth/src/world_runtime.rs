// Altered Rust translation of Bullet 2.89 btDiscreteDynamicsWorld,
// btCollisionWorld and btRigidBody. Copyright Erwin Coumans and contributors.
// See ../BULLET-LICENSE.txt.
//! The two registries share the native pointer arrays. Keep storage allocation
//! and virtual calls in the owner, including reentrant callbacks that can
//! inspect world indices or append a new action. No pointer is used as a key
//! for sorting, and no borrowed array spans a call that can resize it.
use super::bullet_world::{lich_bt_activation, lich_bt_speculative_restitution};
use super::dispatcher::lich_bt_object_slot;
use super::dynamics::{Basis, Transform, V, add, apply, lich_bt_sleep, rows, transpose};
use crate::collision::{cross, sub};
use std::{
    array::from_fn,
    ffi::c_void,
    sync::atomic::{AtomicI32, Ordering},
};
type Ptr = *mut c_void;
type Read = extern "C" fn(Ptr, i32) -> Ptr;

#[repr(C)]
pub(super) struct Proxy {
    pub(super) value: Ptr,
    pub(super) group: i32,
    pub(super) mask: i32,
}
#[repr(C)]
pub(super) struct ProxyHooks {
    pub(super) handles: extern "C" fn(Ptr) -> Proxy,
    pub(super) push: extern "C" fn(Ptr, Ptr),
    pub(super) pop: extern "C" fn(Ptr),
    pub(super) set_index: extern "C" fn(Ptr, i32),
    pub(super) clean: extern "C" fn(Ptr, Ptr),
    pub(super) destroy: extern "C" fn(Ptr, Ptr),
    pub(super) create: extern "C" fn(Ptr, Ptr, i32, i32) -> Ptr,
    pub(super) set: extern "C" fn(Ptr, Ptr),
}

fn release(w: Ptr, o: Ptr, h: &ProxyHooks) {
    let p = (h.handles)(o).value;
    if !p.is_null() {
        (h.clean)(w, p);
        (h.destroy)(w, p);
        (h.set)(o, std::ptr::null_mut());
    }
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_bt_proxy_clear(world: Ptr, h: &ProxyHooks, n: i32, entry: Read) {
    // Destruction does not swap the last object into each released slot.
    // The order of callbacks into the pair cache is the insertion order.
    for i in 0..n {
        release(world, entry(world, i), h);
    }
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_bt_proxy_create(
    world: Ptr,
    h: &ProxyHooks,
    o: Ptr,
    n: i32,
    group: i32,
    mask: i32,
    refresh: bool,
) {
    let old = (h.handles)(o);
    let (group, mask) = if refresh {
        if old.value.is_null() {
            return;
        }
        // refreshBroadphaseProxy preserves both the index and filter and
        // delegates pair cleanup to destroyProxy, just like Bullet 2.89.
        (h.destroy)(world, old.value);
        (old.group, old.mask)
    } else {
        if !old.value.is_null() {
            return;
        }
        (h.set_index)(o, n);
        (h.push)(world, o);
        (group, mask)
    };
    let p = (h.create)(world, o, group, mask);
    (h.set)(o, p);
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_bt_proxy_remove(
    world: Ptr,
    h: &ProxyHooks,
    objects: *mut Ptr,
    n: i32,
    o: Ptr,
    hint: i32,
) {
    // Validate membership before touching the broadphase, even for a stale
    // hint or an object belonging to a different live world.
    let index = unsafe { lich_bt_object_slot(objects, n, o, hint) };
    if index < 0 {
        return;
    }
    release(world, o, h);
    // Bullet forbids changing the object list inside a pair-cache callback.
    let moved = if index < n - 1 {
        let previous = unsafe { objects.add((n - 1) as usize).read() };
        unsafe {
            objects.add(index as usize).write(previous);
        }
        Some(previous)
    } else {
        None
    };
    (h.pop)(world);
    if let Some(p) = moved {
        (h.set_index)(p, index)
    }
    (h.set_index)(o, -1);
}

// A multiset for actions and world constraints, a set for the individual
// body's constraint references. The latter must keep one ignore entry per
// *constraint*, since several can link the same pair of bodies.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_bt_registry_edit(
    items: *mut Ptr,
    n: i32,
    item: Ptr,
    insert: bool,
    unique: bool,
) -> bool {
    if insert && !unique {
        return true;
    }
    let slot = unsafe { lich_bt_object_slot(items, n, item, -1) };
    if insert {
        return slot < 0;
    }
    if slot < 0 {
        return false;
    }
    if slot < n - 1 {
        unsafe {
            let tail = items.add((n - 1) as usize).read();
            items.add(slot as usize).write(tail);
        }
    }
    true
}

// The native body debug id is diagnostic only. Concurrent world creation
// must not race the global counter or use the result to order the solver.
#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_bt_debug_id() -> i32 {
    static NEXT: AtomicI32 = AtomicI32::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_bt_actions(
    w: Ptr,
    dt: f32,
    read: Read,
    tick: extern "C" fn(Ptr, Ptr, f32),
) {
    let mut i = 0;
    loop {
        // Re-read on every iteration. In particular an action added by
        // another action is processed during the current substep.
        let action = read(w, i);
        if action.is_null() {
            break;
        }
        tick(action, w, dt);
        i += 1;
    }
}

#[repr(C)]
#[derive(Default)]
pub(super) struct Rest {
    pub(super) time: f32,
    pub(super) linear_threshold: f32,
    pub(super) angular_threshold: f32,
    pub(super) state: i32,
    pub(super) flags: i32,
    pub(super) linear: *const V,
    pub(super) angular: *const V,
}
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_bt_deactivate(
    world: Ptr,
    n: i32,
    dt: f32,
    timeout: f32,
    disable: bool,
    read: extern "C" fn(Ptr, i32, &mut Rest) -> Ptr,
    commit: extern "C" fn(Ptr, f32, i32, bool),
) {
    for i in 0..n {
        let mut b = Rest::default();
        let body = read(world, i, &mut b);
        if body.is_null() {
            continue;
        }
        let sleep = lich_bt_sleep(
            &mut b.state,
            &mut b.time,
            unsafe { &*b.linear },
            unsafe { &*b.angular },
            b.linear_threshold,
            b.angular_threshold,
            dt,
            timeout,
            disable,
        );
        let state = lich_bt_activation(b.state, sleep, b.flags);
        commit(body, b.time, state, state == 2 && b.flags & 3 == 0);
    }
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_bt_predictive_local(t: &Transform, point: &V, out: &mut V) {
    // btTransform::inverse() * point, not invXform(point). The translation
    // and rotated point round independently.
    let inv = transpose(rows(&t.basis));
    *out = add(apply(inv, *point), apply(inv, t.origin.xyz.map(|x| -x)));
}

#[repr(C)]
#[derive(Default)]
pub(super) struct ImpulseBody {
    pub(super) mass: f32, // inverse mass
    pub(super) origin: *const V,
    pub(super) tensor: *const Basis,
    pub(super) linear_factor: *const V,
    pub(super) angular_factor: *const V,
    pub(super) linear: *mut V,
    pub(super) angular: *mut V,
}
impl ImpulseBody {
    // btRigidBody::applyImpulse writes directly into the existing velocities
    // and does not increment the object's transform revision counter.
    unsafe fn apply(&self, impulse: V, point: V) {
        if self.mass == 0. {
            return;
        }
        unsafe {
            let arm = sub(point, *self.origin);
            let impulse = from_fn(|i| impulse[i] * (*self.linear_factor)[i]);
            let torque = apply(rows(&*self.tensor), cross(arm, impulse));
            for i in 0..3 {
                (*self.linear)[i] += impulse[i] * self.mass;
                (*self.angular)[i] += torque[i] * (*self.angular_factor)[i];
            }
        }
    }
}
#[repr(C)]
#[derive(Default)]
pub(super) struct Contact {
    pub(super) normal: *const V,
    pub(super) positions: [*const V; 2],
    pub(super) applied: f32,
    pub(super) restitution: f32,
}
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_bt_restitute(
    world: Ptr,
    count: i32,
    pair: extern "C" fn(Ptr, i32, &mut [ImpulseBody; 2]) -> Ptr,
    point: extern "C" fn(Ptr, i32, &mut Contact) -> bool,
) {
    for i in 0..count {
        let mut bodies = Default::default();
        let manifold = pair(world, i, &mut bodies);
        if manifold.is_null() {
            continue;
        }
        let mut j = 0;
        loop {
            let mut c = Contact::default();
            if !point(manifold, j, &mut c) {
                break;
            }
            j += 1;
            let mut impulse = [0.; 3];
            if lich_bt_speculative_restitution(
                unsafe { &*c.normal },
                c.applied,
                c.restitution,
                &mut impulse,
            ) != 0
            {
                unsafe {
                    bodies[0].apply(impulse, *c.positions[0]);
                    bodies[1].apply(impulse.map(|x| -x), *c.positions[1]);
                }
            }
        }
    }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_bt_retire_contacts(
    dispatcher: Ptr,
    list: *const Ptr,
    n: i32,
    release: extern "C" fn(Ptr, Ptr),
) {
    for i in 0..n {
        release(dispatcher, unsafe { list.add(i as usize).read() });
    }
}
