// Altered Rust port of Bullet 2.89 btSimulationIslandManager.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Pointers, Raw, read},
    bullet_array::{Array, method},
    collision_world::World,
    dynamics::bodies::State,
    manifold::api::Manifold,
    pair_cache::Pair,
};
use super::*;
use std::ptr::null_mut;

#[repr(C)]
pub(in super::super) struct Manager {
    pub table: *const (),
    pub tree: Array<Element>,
    contacts: Array<*mut Manifold>,
    bodies: Array<*mut State>,
    pub split: bool,
}
type M = *mut Manager;
type W = *mut World;
type Body = *mut State;
type Bodies = *mut Body;
type Contacts = *mut *mut Manifold;
const _: () = assert!(size_of::<Manager>() == 112);
bt_class!("25btSimulationIslandManager";4,[];0=>destroy,1=>dispose,2=>update,3=>store);

#[unsafe(export_name = "_ZN25btSimulationIslandManagerC1Ev")]
pub(in super::super) unsafe extern "C" fn init(p: M) {
    unsafe {
        p.write(Manager {
            table: VIRTUALS,
            tree: Array::default(),
            contacts: Array::default(),
            bodies: Array::default(),
            split: true,
        })
    }
}
#[unsafe(export_name = "_ZN25btSimulationIslandManagerC2Ev")]
unsafe extern "C" fn base(p: M) {
    unsafe { init(p) }
}
#[unsafe(export_name = "_ZN25btSimulationIslandManagerD0Ev")]
unsafe extern "C" fn dispose(p: M) {
    unsafe {
        destroy(p);
        bt_abi::delete(p.cast(), size_of::<Manager>())
    }
}
#[unsafe(export_name = "_ZN25btSimulationIslandManagerD1Ev")]
pub(in super::super) unsafe extern "C" fn destroy(p: M) {
    unsafe {
        (*p).table = VIRTUALS;
        (*p).bodies.clear();
        (*p).contacts.clear();
        (*p).tree.clear()
    }
}
#[unsafe(export_name = "_ZN25btSimulationIslandManagerD2Ev")]
unsafe extern "C" fn destroy_base(p: M) {
    unsafe { destroy(p) }
}

#[unsafe(export_name = "_ZN25btSimulationIslandManager13initUnionFindEi")]
unsafe extern "C" fn reset(p: M, n: i32) {
    unsafe {
        let a = (*p).tree.resize_raw(n);
        lich_bt_union_reset(a, n as usize)
    }
}
#[unsafe(export_name = "_ZN25btSimulationIslandManager10findUnionsEP12btDispatcherP16btCollisionWorld")]
unsafe extern "C" fn find(p: M, _dispatcher: Raw, w: W) {
    unsafe {
        let cache = World::pair_cache(w);
        let n = method::<extern "C" fn(Raw) -> i32>(cache, 9)(cache);
        if n == 0 {
            return;
        }
        let pairs = method::<extern "C" fn(Raw) -> *mut Pair>(cache, 5)(cache);
        for i in 0..n as usize {
            let pair = pairs.add(i);
            let a = (*(*pair).a).client.cast::<State>();
            let b = (*(*pair).b).client.cast::<State>();
            if !a.is_null() && !b.is_null() && ((*a).flags | (*b).flags) & 7 == 0 {
                lich_bt_unite(
                    (*p).tree.data,
                    (*p).tree.len as usize,
                    (*a).island,
                    (*b).island,
                )
            }
        }
    }
}
#[unsafe(export_name = "_ZN25btSimulationIslandManager21updateActivationStateEP16btCollisionWorldP12btDispatcher")]
unsafe extern "C" fn update(p: M, w: W, d: Raw) {
    unsafe {
        let mut n = 0;
        // Static bodies never consume a union index. Their temporary
        // companion value is discarded before the solver reads it.
        for i in (*w).passive as usize..(*w).objects.len as usize {
            let b = *(*w).objects.data.add(i);
            if (*b).flags & 3 == 0 {
                (*b).island = n;
                n += 1
            }
            (*b).companion = -1;
            (*b).hit = 1.;
        }
        reset(p, n);
        find(p, d, w)
    }
}
#[unsafe(export_name = "_ZN25btSimulationIslandManager26storeIslandActivationStateEP16btCollisionWorld")]
unsafe extern "C" fn store(p: M, w: W) {
    unsafe {
        let mut n = 0;
        for i in (*w).passive as usize..(*w).objects.len as usize {
            let b = *(*w).objects.data.add(i);
            if (*b).flags & 3 == 0 {
                (*b).island =
                    lich_bt_store_root((*p).tree.data, (*p).tree.len as usize, n, i as i32);
                (*b).companion = -1;
                n += 1;
            } else {
                (*b).island = -1;
                (*b).companion = -2;
            }
        }
    }
}
extern "C" fn actor(objects: Ptr, i: i32) -> Actor {
    unsafe {
        let b = *objects.cast::<Body>().add(i as usize);
        Actor {
            tag: (*b).island,
            state: (*b).activation,
        }
    }
}
extern "C" fn activate(objects: Ptr, i: i32, s: i32) {
    unsafe {
        let b = *objects.cast::<Body>().add(i as usize);
        (*b).set_activation(s);
        if s == WANTS_SLEEP {
            (*b).elapsed = 0.
        }
    }
}
extern "C" fn get_contact(d: Ptr, i: i32) -> ContactPair {
    unsafe {
        let m = method::<extern "C" fn(Raw, i32) -> *mut Manifold>(d, 10)(d, i);
        let [a, b] = (*m).bodies;
        ContactPair {
            a,
            b,
            manifold: m.cast(),
            count: (*m).count,
        }
    }
}
extern "C" fn state(b: Ptr) -> i32 {
    unsafe { (*b.cast::<State>()).activation }
}
extern "C" fn flags(b: Ptr) -> i32 {
    unsafe { (*b.cast::<State>()).flags }
}
extern "C" fn wake(b: Ptr) {
    unsafe { (*b.cast::<State>()).wake(false) }
}
extern "C" fn responds(d: Ptr, a: Ptr, b: Ptr) -> i32 {
    unsafe { method::<extern "C" fn(Raw, Raw, Raw) -> bool>(d, 7)(d, a, b) as i32 }
}
extern "C" fn push(p: Ptr, m: Ptr) {
    unsafe { (*p.cast::<Manager>()).contacts.push(m.cast()) }
}
unsafe fn count(d: Raw) -> i32 {
    unsafe { method::<extern "C" fn(Raw) -> i32>(d, 9)(d) }
}
unsafe fn settle_world(p: M, w: W) {
    unsafe {
        let tree = &(*p).tree;
        lich_bt_sort_islands(tree.data, tree.len as usize);
        lich_bt_settle(
            tree.data,
            tree.len as usize,
            (*w).objects.data.cast(),
            actor,
            activate,
        );
    }
}
#[unsafe(export_name = "_ZN25btSimulationIslandManager12buildIslandsEP12btDispatcherP16btCollisionWorld")]
unsafe extern "C" fn build(p: M, d: Raw, w: W) {
    unsafe {
        (*p).contacts.len = 0;
        settle_world(p, w);
        lich_bt_collect_contacts(
            d,
            count(d),
            (*w).info.deterministic,
            (*p).split,
            p.cast(),
            get_contact,
            state,
            flags,
            wake,
            responds,
            push,
        )
    }
}
type Process = extern "C" fn(Raw, Bodies, i32, Contacts, i32, i32);
struct Pass {
    p: M,
    objects: Bodies,
    callback: Raw,
}
extern "C" fn key(m: Ptr, ids: bool) -> SortKey {
    unsafe {
        let [a, b] = (*m.cast::<Manifold>()).bodies.map(|b| b.cast::<State>());
        let id = |b: Body| if ids { read((*b).proxy, 16) } else { 0 };
        SortKey {
            island: if (*a).island >= 0 {
                (*a).island
            } else {
                (*b).island
            },
            a: id(a),
            b: id(b),
        }
    }
}
extern "C" fn append(s: Ptr, i: i32) -> i32 {
    unsafe {
        let s = s.cast::<Pass>();
        let b = *(*s).objects.add(i as usize);
        (*(*s).p).bodies.push(b);
        (!matches!((*b).activation, SLEEPING | SIMULATION_DISABLED)) as i32
    }
}
extern "C" fn end_group(s: Ptr, awake: i32, tag: i32, first: i32, n: i32) {
    unsafe {
        let s = s.cast::<Pass>();
        let p = (*s).p;
        let cb = (*s).callback;
        if awake != 0 {
            let contacts = if n > 0 {
                (*p).contacts.data.add(first as usize)
            } else {
                null_mut()
            };
            method::<Process>(cb, 2)(cb, (*p).bodies.data, (*p).bodies.len, contacts, n, tag);
        }
        (*p).bodies.len = 0;
    }
}
#[unsafe(export_name = "_ZN25btSimulationIslandManager14processIslandsEP12btDispatcherP16btCollisionWorldPNS_14IslandCallbackE")]
unsafe extern "C" fn process(p: M, d: Raw, w: W, callback: Raw) {
    unsafe {
        let n = (*w).objects.len;
        let objects = if n > 0 { (*w).objects.data } else { null_mut() };
        if !(*p).split {
            method::<Process>(callback, 2)(
                callback,
                objects,
                n,
                method::<extern "C" fn(Raw) -> Contacts>(d, 11)(d),
                count(d),
                -1,
            );
            return;
        }
        let mut pass = Pass {
            p,
            objects,
            callback,
        };
        lich_bt_process_islands(
            (*p).tree.data,
            (*p).tree.len as usize,
            (*p).contacts.data.cast(),
            (*p).contacts.len as usize,
            (*w).info.deterministic,
            (&raw mut pass).cast(),
            key,
            append,
            end_group,
        );
    }
}
#[unsafe(export_name = "_ZN25btSimulationIslandManager22buildAndProcessIslandsEP12btDispatcherP16btCollisionWorldPNS_14IslandCallbackE")]
pub(in super::super) unsafe extern "C" fn build_and_process(p: M, d: Raw, w: W, callback: Raw) {
    unsafe {
        build(p, d, w);
        process(p, d, w, callback)
    }
}

#[path = "island_mt.rs"]
pub(in super::super) mod mt;
