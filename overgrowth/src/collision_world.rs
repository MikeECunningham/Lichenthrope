// Altered Rust port of Bullet 2.89 btCollisionWorld.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::{
    bullet_abi::Raw,
    bullet_array::{Array, method},
    dynamics::bodies::State,
};

#[repr(C)]
pub(super) struct DispatchInfo {
    pub time: f32,
    pub step: i32,
    pub function: i32,
    pub impact: f32,
    pub continuous: bool,
    pub debug: Raw,
    pub sat: bool,
    pub spu: bool,
    pub epa: bool,
    pub penetration: f32,
    pub conservative: bool,
    pub threshold: f32,
    pub deterministic: bool,
}
#[repr(C)]
pub(super) struct World {
    pub table: *const (),
    pub objects: Array<*mut State>,
    pub dispatcher: Raw,
    pub info: DispatchInfo,
    pub broadphase: Raw,
    pub debug: Raw,
    pub force: bool,
    // Local to one discrete substep. Fits the tail of btCollisionWorld.
    pub passive: i32,
}
const _: () = assert!(size_of::<World>() == 128 && std::mem::offset_of!(World, force) == 120);
impl World {
    /// Large maps add scenery before the actors. Check those bodies once
    /// at the start of each step instead of walking them again in each of
    /// the kinematic, bounds and two island passes. A wake, kinematic
    /// conversion, exceptional hit fraction or pending island reset stops
    /// the run. Bodies stay in the broadphase and keep their array indices.
    pub(super) unsafe fn passive_prefix(&self) -> i32 {
        if self.force || self.info.function != 1 || self.objects.len < 1024 {
            return 0;
        }
        for i in 0..self.objects.len {
            let b = unsafe { &**self.objects.data.add(i as usize) };
            if b.flags & 3 != 1
                || b.activation != 2
                || b.island != -1
                || b.companion != -2
                || b.hit != 1.
            {
                return i;
            }
        }
        self.objects.len
    }

    pub(super) unsafe fn check_passive(&self) {
        static VERIFY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if self.passive > 0
            && *VERIFY.get_or_init(|| std::env::var_os("LICH_CHECK_PLACEMENTS").is_some())
        {
            assert!(
                self.passive <= unsafe { self.passive_prefix() },
                "sleeping geometry changed during step"
            );
        }
    }

    pub(super) unsafe fn pair_cache(p: *mut Self) -> Raw {
        unsafe {
            let bp = (*p).broadphase;
            method::<extern "C" fn(Raw) -> Raw>(bp, 9)(bp)
        }
    }
}
use super::{
    bullet_abi::{self as bt_abi, Object, Pointers, read},
    bullet_threads::Floating,
    dbvt, dispatcher,
    dynamics::bodies,
    manifold::api::{self as contacts, Manifold},
    pair_cache,
    shapes::{Bounds, Transform, Vector, api as shape, vector},
    world_runtime::*,
};
use std::{mem::MaybeUninit, ptr::null_mut};
type W = *mut World;
type Body = *mut State;
const ZERO: Vector = vector([0.; 3]);

bt_class!("16btCollisionWorld";14,[];0=>destroy,1=>dispose,2=>update,3=>compute,4=>set_debug,5=>debug,
 6=>draw,7=>draw_object,8=>ray,9=>add,10=>refresh,11=>remove,12=>detect,13=>serialize);
#[unsafe(export_name = "_ZN16btCollisionWorldC1EP12btDispatcherP21btBroadphaseInterfaceP24btCollisionConfiguration")]
pub(super) unsafe extern "C" fn init(w: W, d: Raw, bp: Raw, _config: Raw) {
    unsafe {
        w.write(World {
            table: VIRTUALS,
            objects: Array::default(),
            dispatcher: d,
            info: DispatchInfo {
                time: 0.,
                step: 0,
                function: 1,
                impact: 1.,
                continuous: true,
                debug: null_mut(),
                sat: false,
                spu: true,
                epa: true,
                penetration: 0.04,
                conservative: false,
                threshold: 0.,
                deterministic: false,
            },
            broadphase: bp,
            debug: null_mut(),
            force: true,
            passive: 0,
        })
    }
}
#[unsafe(export_name = "_ZN16btCollisionWorldC2EP12btDispatcherP21btBroadphaseInterfaceP24btCollisionConfiguration")]
unsafe extern "C" fn base(w: W, d: Raw, bp: Raw, c: Raw) {
    unsafe { init(w, d, bp, c) }
}
#[unsafe(export_name = "_ZN16btCollisionWorldD0Ev")]
unsafe extern "C" fn dispose(w: W) {
    unsafe {
        destroy(w);
        bt_abi::delete(w.cast(), size_of::<World>())
    }
}
#[unsafe(export_name = "_ZN16btCollisionWorldD1Ev")]
pub(super) unsafe extern "C" fn destroy(w: W) {
    unsafe {
        (*w).table = VIRTUALS;
        lich_bt_proxy_clear(w.cast(), &HOOKS, (*w).objects.len, entry);
        (*w).objects.clear()
    }
}
#[unsafe(export_name = "_ZN16btCollisionWorldD2Ev")]
unsafe extern "C" fn destroy_base(w: W) {
    unsafe { destroy(w) }
}
unsafe extern "C" fn set_debug(w: W, d: Raw) {
    unsafe { (*w).debug = d }
}
unsafe extern "C" fn debug(w: W) -> Raw {
    unsafe { (*w).debug }
}

extern "C" fn entry(w: Raw, i: i32) -> Raw {
    unsafe { (*(*w.cast::<World>()).objects.data.add(i as usize)).cast() }
}
extern "C" fn handles(b: Raw) -> Proxy {
    unsafe {
        let value = (*b.cast::<State>()).proxy;
        let p = value.cast::<pair_cache::Proxy>();
        if p.is_null() {
            Proxy {
                value,
                group: 0,
                mask: 0,
            }
        } else {
            Proxy {
                value,
                group: (*p).group,
                mask: (*p).mask,
            }
        }
    }
}
extern "C" fn push(w: Raw, b: Raw) {
    unsafe { (*w.cast::<World>()).objects.push(b.cast()) }
}
extern "C" fn pop(w: Raw) {
    unsafe { (*w.cast::<World>()).objects.len -= 1 }
}
extern "C" fn index(b: Raw, i: i32) {
    unsafe { (*b.cast::<State>()).index = i }
}
extern "C" fn set(b: Raw, p: Raw) {
    unsafe { (*b.cast::<State>()).proxy = p }
}
extern "C" fn clean(w: Raw, p: Raw) {
    unsafe {
        let w = w.cast::<World>();
        let cache = World::pair_cache(w);
        method::<extern "C" fn(Raw, Raw, Raw)>(cache, 10)(cache, p, (*w).dispatcher)
    }
}
extern "C" fn free(w: Raw, p: Raw) {
    unsafe {
        let w = w.cast::<World>();
        let bp = (*w).broadphase;
        method::<extern "C" fn(Raw, Raw, Raw)>(bp, 3)(bp, p, (*w).dispatcher)
    }
}
unsafe fn pose<'a>(body: Body) -> &'a Transform {
    unsafe { &*(&raw const (*body).world).cast::<Transform>() }
}
unsafe fn bounds(body: Body) -> Bounds {
    unsafe { shape::aabb((*body).shape, pose(body)) }
}
extern "C" fn create(w: Raw, b: Raw, group: i32, mask: i32) -> Raw {
    unsafe {
        let w = w.cast::<World>();
        let bp = (*w).broadphase;
        let [lo, hi] = bounds(b.cast());
        let kind = read::<i32>((*b.cast::<State>()).shape, 8);
        type Create = extern "C" fn(Raw, &Vector, &Vector, i32, Raw, i32, i32, Raw) -> Raw;
        method::<Create>(bp, 2)(bp, &lo, &hi, kind, b, group, mask, (*w).dispatcher)
    }
}
static HOOKS: ProxyHooks = ProxyHooks {
    handles,
    push,
    pop,
    set_index: index,
    clean,
    destroy: free,
    create,
    set,
};
#[unsafe(export_name = "_ZN16btCollisionWorld22refreshBroadphaseProxyEP17btCollisionObject")]
unsafe extern "C" fn refresh(w: W, b: Body) {
    unsafe { lich_bt_proxy_create(w.cast(), &HOOKS, b.cast(), (*w).objects.len, 0, 0, true) }
}
#[unsafe(export_name = "_ZN16btCollisionWorld18addCollisionObjectEP17btCollisionObjectii")]
pub(super) unsafe extern "C" fn add(w: W, b: Body, group: i32, mask: i32) {
    unsafe {
        lich_bt_proxy_create(
            w.cast(),
            &HOOKS,
            b.cast(),
            (*w).objects.len,
            group,
            mask,
            false,
        )
    }
}
#[unsafe(export_name = "_ZN16btCollisionWorld21removeCollisionObjectEP17btCollisionObject")]
pub(super) unsafe extern "C" fn remove(w: W, b: Body) {
    unsafe {
        // Swap removal can move an active object into the sleeping run.
        (*w).passive = 0;
        lich_bt_proxy_remove(
            w.cast(),
            &HOOKS,
            (*w).objects.data.cast(),
            (*w).objects.len,
            b.cast(),
            (*b).index,
        )
    }
}
#[unsafe(export_name = "_ZN16btCollisionWorld16updateSingleAabbEP17btCollisionObject")]
unsafe extern "C" fn update_aabb(w: W, b: Body) {
    unsafe {
        let [mut lo, mut hi] = bounds(b);
        let continuous = (*w).info.continuous && (*b).kind == 2 && (*b).flags & 3 == 0;
        let [a, z] = if continuous {
            shape::aabb((*b).shape, &*(&raw const (*b).previous).cast())
        } else {
            [ZERO; 2]
        };
        if dbvt::lich_bt_world_bounds(
            &mut lo.0,
            &mut hi.0,
            &a.0,
            &z.0,
            continuous,
            contacts::BREAKING.get(),
            (*b).flags & 1 != 0,
        ) {
            let bp = (*w).broadphase;
            method::<extern "C" fn(Raw, Raw, &Vector, &Vector, Raw)>(bp, 4)(
                bp,
                (*b).proxy,
                &lo,
                &hi,
                (*w).dispatcher,
            );
        } else {
            (*b).set_activation(5);
            static REPORTED: std::sync::atomic::AtomicBool =
                std::sync::atomic::AtomicBool::new(false);
            let d = (*w).debug;
            if !d.is_null() && !REPORTED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                method::<extern "C" fn(Raw, *const std::ffi::c_char)>(d, 11)(
                    d,
                    c"Overflow in AABB, object removed from simulation".as_ptr(),
                )
            }
        }
    }
}
extern "C" fn active(w: Raw, i: i32) -> i32 {
    unsafe { (!matches!((*entry(w, i).cast::<State>()).activation, 2 | 5)) as i32 }
}
extern "C" fn visit(w: Raw, i: i32) {
    unsafe { update_aabb(w.cast(), entry(w, i).cast()) }
}
#[unsafe(export_name = "_ZN16btCollisionWorld11updateAabbsEv")]
unsafe extern "C" fn update(w: W) {
    unsafe {
        (*w).check_passive();
        let first = if (*w).force { 0 } else { (*w).passive };
        dispatcher::object_bounds(w.cast(), first..(*w).objects.len, (*w).force, active, visit)
    }
}

#[test]
fn a_woken_or_modified_body_ends_the_sleeping_run_immediately() {
    // Plain headers, null callbacks and a borrowed read-only table. The
    // test exercises only classification, never the physics dispatcher.
    let mut world: World = unsafe { std::mem::zeroed() };
    let mut prop: State = unsafe { std::mem::zeroed() };
    prop.flags = 1;
    prop.activation = 2;
    prop.island = -1;
    prop.companion = -2;
    prop.hit = 1.;
    let mut items = vec![&raw mut prop; 2300];
    let mut changed: State = unsafe { std::mem::zeroed() };
    world.info.function = 1;
    for (flags, state, island, companion, hit, expected) in [
        (1, 2, -1, -2, 1., 2300),
        (1, 1, -1, -2, 1., 1120),
        (2, 2, -1, -2, 1., 1120),
        (0, 2, -1, -2, 1., 1120),
        (1, 2, 4, -2, 1., 1120),
        (1, 2, -1, -1, 1., 1120),
        (1, 2, -1, -2, 0.75, 1120),
        (1, 2, -1, -2, 1., 2300),
    ] {
        changed.flags = flags;
        changed.activation = state;
        changed.island = island;
        changed.companion = companion;
        changed.hit = hit;
        items[1120] = &raw mut changed;
        world.objects = unsafe { Array::borrowed(items.as_mut_ptr(), items.len() as i32) };
        assert_eq!(unsafe { world.passive_prefix() }, expected);
    }
    world.force = true;
    assert_eq!(unsafe { world.passive_prefix() }, 0);
}
#[unsafe(export_name = "_ZN16btCollisionWorld23computeOverlappingPairsEv")]
unsafe extern "C" fn compute(w: W) {
    unsafe {
        let bp = (*w).broadphase;
        method::<extern "C" fn(Raw, Raw)>(bp, 8)(bp, (*w).dispatcher)
    }
}
extern "C" fn update_all(w: Raw) {
    unsafe { method::<extern "C" fn(Raw)>(w, 2)(w) }
}
extern "C" fn compute_all(w: Raw) {
    unsafe { method::<extern "C" fn(Raw)>(w, 3)(w) }
}
extern "C" fn dispatch(w: Raw) {
    unsafe {
        let w = w.cast::<World>();
        let d = (*w).dispatcher;
        if !d.is_null() {
            method::<extern "C" fn(Raw, Raw, *const DispatchInfo, Raw)>(d, 8)(
                d,
                World::pair_cache(w),
                &raw const (*w).info,
                d,
            )
        }
    }
}
#[unsafe(export_name = "_ZN16btCollisionWorld33performDiscreteCollisionDetectionEv")]
unsafe extern "C" fn detect(w: W) {
    let _env = Floating::canonical();
    dispatcher::lich_bt_detect(w.cast(), update_all, compute_all, dispatch)
}
#[unsafe(export_name = "_ZN16btCollisionWorld25serializeCollisionObjectsEP12btSerializer")]
pub(super) unsafe extern "C" fn save_objects(w: W, s: Raw) {
    unsafe {
        let mut seen = std::collections::BTreeSet::new();
        for i in 0..(*w).objects.len as usize {
            let shape = (**(*w).objects.data.add(i)).shape;
            if seen.insert(shape) {
                shape::base::single(shape, s)
            }
        }
        for i in 0..(*w).objects.len as usize {
            let b = *(*w).objects.data.add(i);
            if (*b).kind == 1 {
                bodies::serialize_single(b.cast(), s, b"COBJ")
            }
        }
    }
}
#[unsafe(export_name = "_ZN16btCollisionWorld25serializeContactManifoldsEP12btSerializer")]
pub(super) unsafe extern "C" fn save_manifolds(w: W, s: Raw) {
    unsafe {
        if method::<extern "C" fn(Raw) -> i32>(s, 13)(s) & 8 == 0 {
            return;
        }
        let d = (*w).dispatcher;
        let n = method::<extern "C" fn(Raw) -> i32>(d, 9)(d);
        for i in 0..n as usize {
            let m = *method::<extern "C" fn(Raw) -> *mut *mut Manifold>(d, 11)(d).add(i);
            if (*m).count > 0 {
                contacts::save_single(m, s)
            }
        }
    }
}
#[unsafe(export_name = "_ZN16btCollisionWorld9serializeEP12btSerializer")]
unsafe extern "C" fn serialize(w: W, s: Raw) {
    unsafe {
        method::<extern "C" fn(Raw)>(s, 8)(s);
        save_objects(w, s);
        save_manifolds(w, s);
        method::<extern "C" fn(Raw)>(s, 9)(s);
    }
}

#[path = "world_cast.rs"]
pub(super) mod query;
use query::ray;
#[path = "collision_draw.rs"]
pub(super) mod display;
pub(super) use display::draw;
use display::draw_object;
