// Altered Rust port of Bullet 2.89 btDbvtBroadphase.
// Copyright Nathanael Presson and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Pointers, Raw, read},
    bullet_array::{Array, method, new_array},
    bullet_memory::release,
    pair_cache::{Pair as Overlap, api as cache, lich_pairs_deferred},
};
use super::{api::Dbvt, stages::*, *};
use std::ptr::null_mut;
#[repr(C)]
pub(in crate::physics) struct World {
    pub(super) table: *const (),
    pub(super) trees: [Dbvt; 2],
    pub(super) roots: [Item; 3],
    pub(super) cache: Raw,
    pub(super) prediction: f32,
    pub(super) stage: i32,
    pub(super) fixed_rate: i32,
    pub(super) dynamic_rate: i32,
    pub(super) cleanup_rate: i32,
    pub(super) new_pairs: i32,
    pub(super) fixed_left: i32,
    pub(super) calls: u32,
    pub(super) updates: u32,
    pub(super) ratio: f32,
    pub(super) pid: i32,
    pub(super) cursor: i32,
    pub(super) uid: i32,
    pub(super) own: bool,
    pub(super) deferred: bool,
    pub(super) dirty: bool,
    pub(super) rays: Array<Array<Link>>,
}
type W = *mut World;
// Never serialized. Large worlds share an invalidation clock, so changing
// another large tree can at worst cause an extra capture. No ABI fields
// or callback pointers are reserved on Bullet objects.
static LANDSCAPE_REVISION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
#[cfg(feature = "game")]
pub(super) fn revision() -> u64 {
    LANDSCAPE_REVISION.load(std::sync::atomic::Ordering::Acquire)
}
pub(super) fn changing(world: &World) {
    if world.trees[1].leaves >= 1024 {
        LANDSCAPE_REVISION.fetch_add(1, std::sync::atomic::Ordering::Release);
    }
}
const _: () = assert!(size_of::<World>() == 256 && std::mem::offset_of!(World, rays) == 224);
#[unsafe(export_name = "gDbvtMargin")]
static MARGIN: crate::physics::tuning::Float = crate::physics::tuning::Float::new(0.05);
unsafe fn reset_counts(p: W) {
    unsafe {
        (*p).deferred = false;
        (*p).dirty = true;
        (*p).stage = 0;
        (*p).fixed_left = 0;
        (*p).fixed_rate = 1;
        (*p).dynamic_rate = 0;
        (*p).cleanup_rate = 10;
        (*p).new_pairs = 1;
        (*p).calls = 0;
        (*p).updates = 0;
        (*p).ratio = 0.;
        (*p).uid = 0;
        (*p).pid = 0;
        (*p).cursor = 0;
        (*p).roots = [null_mut(); 3]
    }
}
#[unsafe(export_name = "_ZN16btDbvtBroadphaseC1EP22btOverlappingPairCache")]
pub(in crate::physics) unsafe extern "C" fn init(p: W, mut c: Raw) {
    unsafe {
        (*p).table = VIRTUALS;
        for i in 0..2 {
            api::create(&raw mut (*p).trees[i])
        }
        reset_counts(p);
        (*p).prediction = 0.;
        (*p).own = c.is_null();
        if c.is_null() {
            let q = new_array(1);
            cache::init(q);
            c = q.cast()
        }
        (*p).cache = c;
        let mut stacks = Array::default();
        stacks.reserve(64);
        for _ in 0..64 {
            stacks.push(Array::default())
        }
        (&raw mut (*p).rays).write(stacks);
    }
}
#[unsafe(export_name = "_ZN16btDbvtBroadphaseC2EP22btOverlappingPairCache")]
unsafe extern "C" fn base(p: W, c: Raw) {
    unsafe { init(p, c) }
}
#[unsafe(export_name = "_ZN16btDbvtBroadphaseD0Ev")]
unsafe extern "C" fn dispose(p: W) {
    unsafe {
        destroy(p);
        bt_abi::delete(p.cast(), 256)
    }
}
#[unsafe(export_name = "_ZN16btDbvtBroadphaseD1Ev")]
unsafe extern "C" fn destroy(p: W) {
    unsafe {
        #[cfg(feature = "game")]
        if (*p).trees[1].leaves >= 1024 {
            super::checkpoint::forget_order(None);
        }
        changing(&*p);
        if (*p).own {
            let c = (*p).cache;
            method::<extern "C" fn(Raw)>(c, 0)(c);
            release(c.cast())
        }
        for i in 0..(*p).rays.len as usize {
            (*(*p).rays.data.add(i)).clear()
        }
        (*p).rays.clear();
        for i in [1, 0] {
            api::destroy(&mut (*p).trees[i])
        }
    }
}
#[unsafe(export_name = "_ZN16btDbvtBroadphaseD2Ev")]
unsafe extern "C" fn destroy_base(p: W) {
    unsafe { destroy(p) }
}
#[unsafe(export_name = "_ZN16btDbvtBroadphase10printStatsEv")]
extern "C" fn stats(_: W) {}
#[unsafe(export_name = "_ZN16btDbvtBroadphase9benchmarkEP21btBroadphaseInterface")]
extern "C" fn benchmark(_: Raw) {}
#[unsafe(export_name = "_ZN16btDbvtBroadphase9resetPoolEP12btDispatcher")]
unsafe extern "C" fn reset(p: W, _: Raw) {
    unsafe {
        if (*p).trees[0].leaves == 0 && (*p).trees[1].leaves == 0 {
            for i in 0..2 {
                api::clear(&mut (*p).trees[i])
            }
            reset_counts(p)
        }
    }
}
#[unsafe(export_name = "_ZN16btDbvtBroadphase8optimizeEv")]
unsafe extern "C" fn optimize(p: W) {
    unsafe {
        changing(&*p);
        for i in 0..2 {
            api::top_down(&mut (*p).trees[i], 128)
        }
    }
}
#[unsafe(export_name = "_ZN16btDbvtBroadphase23getOverlappingPairCacheEv")]
unsafe extern "C" fn pair_cache(p: W) -> Raw {
    unsafe { (*p).cache }
}
#[unsafe(export_name = "_ZNK16btDbvtBroadphase23getOverlappingPairCacheEv")]
unsafe extern "C" fn pair_cache_const(p: W) -> Raw {
    unsafe { (*p).cache }
}

extern "C" fn emit(world: Raw, a: Link, b: Link) {
    if a == b {
        return;
    }
    unsafe {
        let p = world.cast::<World>();
        let [x, y] = [a, b].map(|v| (*v).child[0].cast::<Proxy>());
        let c = (*p).cache;
        method::<extern "C" fn(Raw, Item, Item) -> *mut Overlap>(c, 2)(c, x, y);
        (*p).new_pairs = (*p).new_pairs.wrapping_add(1)
    }
}
extern "C" fn resize(tree: Raw, n: i32) -> *mut Pair {
    unsafe { (*tree.cast::<Dbvt>()).stack.resize_raw(n) }
}
unsafe fn overlap(p: W, i: usize, b: Link) {
    unsafe {
        let tree = &raw mut (*p).trees[i];
        lich_dbvt_pairs(tree.cast(), (*tree).root, b, p.cast(), resize, emit)
    }
}
extern "C" fn insert(w: Raw, i: i32, b: &Volume, p: Item) -> Link {
    unsafe { api::insert(&mut (*w.cast::<World>()).trees[i as usize], b, p.cast()) }
}
extern "C" fn remove(w: Raw, i: i32, v: Link) {
    unsafe { api::remove(&mut (*w.cast::<World>()).trees[i as usize], v) }
}
struct Candidate {
    world: Raw,
    other: Link,
}
extern "C" fn report(ctx: Raw, node: Link) {
    unsafe {
        let c = &*ctx.cast::<Candidate>();
        emit(c.world, node, c.other)
    }
}
extern "C" fn query(w: Raw, i: i32, b: &Volume, p: Item) {
    unsafe {
        let mut ctx = Candidate {
            world: w,
            other: (*p).leaf,
        };
        lich_dbvt_query(
            (*w.cast::<World>()).trees[i as usize].root,
            b,
            (&raw mut ctx).cast(),
            report,
        )
    }
}
unsafe fn stages(p: W) -> Stages {
    unsafe {
        Stages {
            world: p.cast(),
            roots: (&raw mut (*p).roots).cast(),
            insert,
            remove,
            query,
        }
    }
}
#[unsafe(export_name = "_ZN16btDbvtBroadphase11createProxyERK9btVector3S2_iPviiP12btDispatcher")]
unsafe extern "C" fn create(
    p: W,
    a: &Axis,
    b: &Axis,
    _: i32,
    client: Raw,
    group: i32,
    mask: i32,
    _: Raw,
) -> Item {
    unsafe {
        // New proxies always append to the moving tree.
        let q = new_array::<Proxy>(1);
        q.write(Proxy {
            client,
            group,
            mask,
            uid: 0,
            bounds: Volume { lo: *a, hi: *b },
            leaf: null_mut(),
            links: [null_mut(); 2],
            stage: 0,
        });
        (*p).uid = (*p).uid.wrapping_add(1);
        lich_dbvt_attach(&stages(p), q, (*p).stage, (*p).uid, (*p).deferred);
        q
    }
}
#[unsafe(export_name = "_ZN16btDbvtBroadphase12destroyProxyEP17btBroadphaseProxyP12btDispatcher")]
unsafe extern "C" fn erase(p: W, q: Item, d: Raw) {
    unsafe {
        // A cached fixed prefix cannot be reordered by removing a
        // moving object from the suffix (Bullet uses a swap removal).
        if (*q).stage == 2 {
            #[cfg(feature = "game")]
            if (*p).trees[1].leaves >= 1024 {
                super::checkpoint::forget_order(Some(q));
            }
            changing(&*p);
        }
        lich_dbvt_detach(&stages(p), q);
        let c = (*p).cache;
        method::<extern "C" fn(Raw, Item, Raw)>(c, 4)(c, q, d);
        release(q.cast());
        (*p).dirty = true
    }
}
#[unsafe(export_name = "_ZNK16btDbvtBroadphase17getBroadphaseAabbER9btVector3S1_")]
unsafe extern "C" fn region(p: W, lo: *mut Axis, hi: *mut Axis) {
    unsafe {
        let mut v = MaybeUninit::uninit();
        lich_dbvt_union((*p).trees[0].root, (*p).trees[1].root, v.as_mut_ptr());
        let b = v.assume_init();
        lo.write(b.lo);
        hi.write(b.hi)
    }
}
#[unsafe(export_name = "_ZNK16btDbvtBroadphase7getAabbEP17btBroadphaseProxyR9btVector3S3_")]
unsafe extern "C" fn get(_: W, p: Item, lo: *mut Axis, hi: *mut Axis) {
    unsafe {
        lo.write((*p).bounds.lo);
        hi.write((*p).bounds.hi)
    }
}
extern "C" fn deliver(cb: Raw, node: Link) {
    unsafe {
        method::<extern "C" fn(Raw, Item) -> bool>(cb, 2)(cb, (*node).child[0].cast());
    }
}
#[unsafe(export_name = "_ZN16btDbvtBroadphase7rayTestERK9btVector3S2_R23btBroadphaseRayCallbackS2_S2_")]
unsafe extern "C" fn ray(p: W, from: &Axis, _: *const Axis, cb: Raw, lo: &Axis, hi: &Axis) {
    unsafe {
        for i in 0..2 {
            let r = Ray {
                from: from.v,
                inverse: read(cb, 8),
                signs: read(cb, 24),
                limit: read(cb, 36),
                min: lo.v,
                max: hi.v,
            };
            lich_dbvt_ray((*p).trees[i].root, &r, cb, deliver)
        }
    }
}
#[unsafe(export_name = "_ZN16btDbvtBroadphase8aabbTestERK9btVector3S2_R24btBroadphaseAabbCallback")]
unsafe extern "C" fn aabb(p: W, lo: &Axis, hi: &Axis, cb: Raw) {
    let bounds = Volume { lo: *lo, hi: *hi };
    unsafe {
        for i in 0..2 {
            lich_dbvt_query((*p).trees[i].root, &bounds, cb, deliver)
        }
    }
}

struct Update {
    p: W,
    q: Item,
    next: Volume,
}
extern "C" fn wake(ctx: Raw) {
    unsafe {
        let c = &*ctx.cast::<Update>();
        let p = c.p;
        let q = c.q;
        #[cfg(feature = "game")]
        if (*p).trees[1].leaves >= 1024 {
            super::checkpoint::forget_order(Some(q));
        }
        changing(&*p);
        api::remove(&mut (*p).trees[1], (*q).leaf);
        (*q).leaf = api::insert(&mut (*p).trees[0], &c.next, q.cast())
    }
}
extern "C" fn move_leaf(ctx: Raw, v: *const [f32; 3]) -> i32 {
    unsafe {
        let c = &*ctx.cast::<Update>();
        let p = c.p;
        let q = c.q;
        let mut b = c.next;
        (*p).calls = (*p).calls.wrapping_add(1);
        if v.is_null() {
            api::update(&mut (*p).trees[0], (*q).leaf, &mut b)
        } else if !(*p).trees[0].change((*q).leaf, &mut b, v, &MARGIN.get()) {
            return 0;
        }
        (*p).updates = (*p).updates.wrapping_add(1);
        1
    }
}
extern "C" fn restage(ctx: Raw, changed: i32) {
    unsafe {
        let c = &*ctx.cast::<Update>();
        let p = c.p;
        lich_dbvt_restage((&raw mut (*p).roots).cast(), c.q, (*p).stage, &c.next);
        if changed != 0 {
            (*p).dirty = true
        }
    }
}
extern "C" fn intersect(ctx: Raw, i: i32) {
    unsafe {
        let c = &*ctx.cast::<Update>();
        overlap(c.p, i as usize, (*c.q).leaf)
    }
}
unsafe fn update(p: W, q: Item, lo: &Axis, hi: &Axis, force: bool) {
    unsafe {
        let mut x = Update {
            p,
            q,
            next: Volume { lo: *lo, hi: *hi },
        };
        let hooks = ProxyUpdate {
            context: (&raw mut x).cast(),
            wake,
            move_leaf,
            restage,
            collide: intersect,
        };
        lich_dbvt_set_bounds(
            &hooks,
            &raw const (*(*q).leaf).bounds,
            &x.next,
            &raw const (*q).bounds.lo.v,
            &raw const (*q).bounds.hi.v,
            (*p).prediction,
            (*q).stage == 2,
            force,
            (*p).deferred,
        )
    }
}
#[unsafe(export_name = "_ZN16btDbvtBroadphase18setAabbForceUpdateEP17btBroadphaseProxyRK9btVector3S4_P12btDispatcher")]
unsafe extern "C" fn force(p: W, q: Item, a: &Axis, b: &Axis, _: Raw) {
    unsafe { update(p, q, a, b, true) }
}
#[unsafe(export_name = "_ZN16btDbvtBroadphase7setAabbEP17btBroadphaseProxyRK9btVector3S4_P12btDispatcher")]
unsafe extern "C" fn set(p: W, q: Item, a: &Axis, b: &Axis, _: Raw) {
    unsafe { update(p, q, a, b, false) }
}
struct Cleanup {
    pairs: *mut Array<Overlap>,
    cache: Raw,
    d: Raw,
}
impl Cleanup {
    unsafe fn new(cache: Raw, d: Raw) -> Self {
        let pairs = unsafe { method::<extern "C" fn(Raw) -> *mut Array<Overlap>>(cache, 7)(cache) };
        Self { pairs, cache, d }
    }
    unsafe fn pair(&self, i: i32) -> *mut Overlap {
        unsafe { (*self.pairs).data.add(i as usize) }
    }
}
extern "C" fn leaves(ctx: Raw, i: i32) -> Pair {
    unsafe {
        let p = (*ctx.cast::<Cleanup>()).pair(i);
        Pair(
            (*(*p).a.cast::<Proxy>()).leaf,
            (*(*p).b.cast::<Proxy>()).leaf,
        )
    }
}
extern "C" fn remove_pair(ctx: Raw, i: i32) -> i32 {
    unsafe {
        let c = &*ctx.cast::<Cleanup>();
        let p = c.pair(i);
        method::<extern "C" fn(Raw, Item, Item, Raw) -> Raw>(c.cache, 3)(
            c.cache,
            (*p).a.cast(),
            (*p).b.cast(),
            c.d,
        );
        (*c.pairs).len
    }
}
extern "C" fn clean_pair(ctx: Raw, i: i32) {
    unsafe {
        let c = &*ctx.cast::<Cleanup>();
        method::<extern "C" fn(Raw, *mut Overlap, Raw)>(c.cache, 8)(c.cache, c.pair(i), c.d)
    }
}
#[unsafe(export_name = "_ZN16btDbvtBroadphase22performDeferredRemovalEP12btDispatcher")]
unsafe extern "C" fn deferred(p: W, d: Raw) {
    unsafe {
        let cache = (*p).cache;
        if !method::<extern "C" fn(Raw) -> bool>(cache, 15)(cache) {
            return;
        }
        let mut c = Cleanup::new(cache, d);
        let arr = c.pairs;
        if (*arr).len > 0 {
            (*arr).len = lich_pairs_deferred(
                (*arr).data,
                (*arr).len,
                (&raw mut c).cast(),
                leaves,
                clean_pair,
            )
        }
    }
}
struct Stage {
    p: W,
    d: Raw,
}
extern "C" fn incremental(ctx: Raw, i: i32, n: i32) {
    unsafe {
        let p = (*ctx.cast::<Stage>()).p;
        if i == 1 {
            changing(&*p);
        }
        api::optimize(&mut (*p).trees[i as usize], n)
    }
}
extern "C" fn migrate(ctx: Raw, stage: i32) -> i32 {
    unsafe {
        let p = (*ctx.cast::<Stage>()).p;
        (*p).stage = stage;
        if !promote((*p).roots.as_mut_ptr(), stage, |item| {
            api::settle(&mut (*p).trees, (*item).leaf, (*item).bounds);
        }) {
            return -1;
        }
        changing(&*p);
        (*p).dirty = true;
        (*p).fixed_left = (*p).trees[1].leaves;
        (*p).fixed_left
    }
}
extern "C" fn intersect_tree(ctx: Raw, i: i32) {
    unsafe {
        let p = (*ctx.cast::<Stage>()).p;
        overlap(p, 0, (*p).trees[i as usize].root)
    }
}
extern "C" fn cleanup(ctx: Raw) {
    unsafe {
        let s = &*ctx.cast::<Stage>();
        let p = s.p;
        let mut c = Cleanup::new((*p).cache, s.d);
        (*p).cursor = lich_dbvt_clean(
            (&raw mut c).cast(),
            (*c.pairs).len,
            (*p).cursor,
            (*p).new_pairs,
            (*p).cleanup_rate,
            leaves,
            remove_pair,
        )
    }
}
#[unsafe(export_name = "_ZN16btDbvtBroadphase7collideEP12btDispatcher")]
unsafe extern "C" fn collide(p: W, d: Raw) {
    unsafe {
        let mut s = Stage { p, d };
        let mut pass = Broadphase {
            scene: (&raw mut s).cast(),
            optimize: incremental,
            migrate,
            collide: intersect_tree,
            cleanup,
            dynamic_leaves: (*p).trees[0].leaves,
            fixed_leaves: (*p).trees[1].leaves,
            dynamic_percent: (*p).dynamic_rate,
            fixed_percent: (*p).fixed_rate,
            stage: (*p).stage,
            fixed_left: (*p).fixed_left,
            deferred: (*p).deferred.into(),
            cleanup_due: (*p).dirty.into(),
            calls: (*p).calls,
            updates: (*p).updates,
            ratio: 0.,
        };
        lich_dbvt_collide(&mut pass);
        (*p).fixed_left = pass.fixed_left;
        (*p).pid = (*p).pid.wrapping_add(1);
        (*p).new_pairs = 1;
        (*p).dirty = false;
        (*p).ratio = pass.ratio;
        (*p).updates = pass.updates;
        (*p).calls = pass.calls;
    }
}
#[unsafe(export_name = "_ZN16btDbvtBroadphase25calculateOverlappingPairsEP12btDispatcher")]
unsafe extern "C" fn calculate(p: W, d: Raw) {
    unsafe {
        collide(p, d);
        deferred(p, d)
    }
}
mod root {
    use super::*;
    bt_meta!("21btBroadphaseInterface");
}
bt_class!("16btDbvtBroadphase","21btBroadphaseInterface";14,[];0=>destroy,1=>dispose,2=>create,3=>erase,4=>set,5=>get,6=>ray,7=>aabb,
    8=>calculate,9=>pair_cache,10=>pair_cache_const,11=>region,12=>reset,13=>stats);
