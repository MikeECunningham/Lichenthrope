// Altered Rust port of btCollisionDispatcher and btCollisionDispatcherMt
// (Bullet 2.89). Copyright Erwin Coumans et al. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Object, Pointers, Raw, field, read},
    bullet_array::{Array, method},
    bullet_memory,
    bullet_threads::{lock, parallel, unlock},
    dynamics::bodies::State,
    manifold::{
        algorithms::Info,
        api::{BREAKING, Manifold, Output, Wrapper},
    },
    pair_cache::Pair,
};
use super::{configuration::Pool, tables::*, *};
use std::ptr::{self, null, null_mut};
type Owner = *mut Dispatcher;
type Near = unsafe extern "C" fn(*mut Pair, Owner, Raw);
type Body = *const Wrapper;
type Cache = *mut Manifold;
type List = Array<Cache>;
#[repr(C)]
pub(in super::super) struct Dispatcher {
    table: *const (),
    flags: i32,
    pub manifolds: List,
    default_result: Output,
    callback: Near,
    algorithms: *mut Pool,
    contacts: *mut Pool,
    collision: [Raw; 1296],
    distance: [Raw; 1296],
    config: Raw,
}
#[repr(C)]
pub(in crate::physics) struct Multi {
    base: Dispatcher,
    batch: bool,
    grain: i32,
}
const _: () = assert!(size_of::<Dispatcher>() == 20872 && size_of::<Multi>() == 20880);

// The pool is also accessed by native callers, so its 32-bit mutex is
// shared. Never borrow the free list across allocation or destruction.
extern "C" fn take(s: Raw, _: i32) -> Raw {
    unsafe {
        let p = s.cast::<Pool>();
        let mutex = &(*p).mutex;
        lock(mutex);
        let obj = (*p).head;
        if !obj.is_null() {
            (*p).head = obj.cast::<Raw>().read_unaligned();
            (*p).remaining -= 1
        }
        unlock(mutex);
        obj
    }
}
extern "C" fn recycle(s: Raw, obj: Raw) {
    unsafe {
        let p = s.cast::<Pool>();
        let mutex = &(*p).mutex;
        lock(mutex);
        obj.cast::<Raw>().write_unaligned((*p).head);
        (*p).head = obj;
        (*p).remaining += 1;
        unlock(mutex)
    }
}
extern "C" fn heap(n: i32) -> Raw {
    unsafe { bullet_memory::allocate(n as usize, 16).cast() }
}
extern "C" fn free(obj: Raw) {
    unsafe { bullet_memory::release(obj.cast()) }
}
unsafe fn pool(p: *mut Pool) -> tables::Pool {
    unsafe {
        tables::Pool {
            allocator: p.cast(),
            start: (*p).start,
            size: (*p).size,
            count: (*p).count,
            take,
            recycle,
            heap,
            free,
        }
    }
}
extern "C" fn relative(p: Object, d: f32) -> f32 {
    unsafe {
        let s = (*p.cast::<State>()).shape;
        method::<extern "C" fn(Raw, f32) -> f32>(s, 5)(s, d)
    }
}
extern "C" fn renumber(m: Raw, i: i32) {
    unsafe { (*m.cast::<Manifold>()).index = i }
}
unsafe fn acquire(p: Owner, a: *const State, b: *const State, batch: bool) -> Cache {
    unsafe {
        let limits = lich_bt_thresholds(
            (*p).flags & 2 != 0,
            BREAKING.get(),
            a.cast(),
            b.cast(),
            (*a).threshold,
            (*b).threshold,
            relative,
        );
        let m: Cache = lich_bt_pool_acquire(
            &pool((*p).contacts),
            size_of::<Manifold>() as i32,
            (*p).flags & 4 == 0,
        )
        .cast();
        if !m.is_null() {
            Manifold::reset(
                m,
                [a.cast_mut().cast(), b.cast_mut().cast()],
                limits.breaking,
                limits.processing,
            );
            if !batch {
                (*m).index = (*p).manifolds.len;
                (*p).manifolds.push(m)
            }
        }
        m
    }
}
unsafe fn remove(p: Owner, m: Cache, batch: bool) {
    unsafe {
        method::<extern "C" fn(Owner, Cache)>(p.cast(), 5)(p, m);
        if !batch {
            let list = &mut (*p).manifolds;
            if lich_bt_detach_manifold(
                list.data.cast(),
                list.len as usize,
                m.cast(),
                (*m).index,
                renumber,
            ) != 0
            {
                list.len -= 1
            }
        }
        lich_bt_pool_return(&pool((*p).contacts), m.cast())
    }
}
#[unsafe(export_name = "_ZN21btCollisionDispatcher13clearManifoldEP20btPersistentManifold")]
unsafe extern "C" fn clear(_: Owner, m: Cache) {
    unsafe { Manifold::clear(m) }
}
#[unsafe(export_name = "_ZN21btCollisionDispatcher13findAlgorithmEPK24btCollisionObjectWrapperS2_P20btPersistentManifold22ebtDispatcherQueryType")]
unsafe extern "C" fn find(p: Owner, a: Body, b: Body, m: Cache, query: i32) -> Raw {
    unsafe {
        let f = lich_bt_lookup(
            (&raw const (*p).collision).cast(),
            (&raw const (*p).distance).cast(),
            read((*a).shape, 8),
            read((*b).shape, 8),
            query,
        );
        if f.is_null() {
            return null_mut();
        }
        let ci = Info {
            dispatcher: p.cast(),
            manifold: m,
        };
        method::<extern "C" fn(Raw, &Info, Body, Body) -> Raw>(f, 2)(f, &ci, a, b)
    }
}
#[unsafe(export_name = "_ZN21btCollisionDispatcher13needsResponseEPK17btCollisionObjectS2_")]
unsafe extern "C" fn response(_: Owner, a: *const State, b: *const State) -> bool {
    unsafe { lich_bt_response((*a).flags, (*b).flags) != 0 }
}
#[unsafe(export_name = "_ZN21btCollisionDispatcher14getNewManifoldEPK17btCollisionObjectS2_")]
unsafe extern "C" fn create(p: Owner, a: *const State, b: *const State) -> Cache {
    unsafe { acquire(p, a, b, false) }
}
extern "C" fn accepts(x: Raw, y: Raw) -> i32 {
    unsafe {
        i32::from(
            (*x.cast::<State>()).check == 0
                || method::<extern "C" fn(Raw, Raw) -> bool>(x, 3)(x, y),
        )
    }
}
#[unsafe(export_name = "_ZN21btCollisionDispatcher14needsCollisionEPK17btCollisionObjectS2_")]
unsafe extern "C" fn needs(_: Owner, a: *mut State, b: *mut State) -> bool {
    unsafe {
        let [x, y] = [a, b].map(|p| !matches!((*p).activation, 2 | 5));
        lich_bt_needs_pair(a.cast(), b.cast(), x, y, accepts) != 0
    }
}
#[unsafe(export_name = "_ZN21btCollisionDispatcher15releaseManifoldEP20btPersistentManifold")]
unsafe extern "C" fn release(p: Owner, m: Cache) {
    unsafe { remove(p, m, false) }
}

struct Query {
    pair: *mut Pair,
    d: Owner,
    info: Raw,
    body: [Wrapper; 2],
}
extern "C" fn find_child(ctx: Raw) -> bool {
    unsafe {
        let q = &*ctx.cast::<Query>();
        let [a, b] = &q.body;
        let f = method::<extern "C" fn(Owner, Body, Body, Cache, i32) -> Raw>(q.d.cast(), 2);
        (*q.pair).algorithm = f(q.d, a, b, null_mut(), 1);
        !(*q.pair).algorithm.is_null()
    }
}
extern "C" fn process(ctx: Raw) {
    unsafe {
        let q = &*ctx.cast::<Query>();
        let [a, b] = &q.body;
        let algo = (*q.pair).algorithm;
        let mut out = Output::new(a, b);
        method::<extern "C" fn(Raw, Body, Body, Raw, *mut Output)>(algo, 2)(
            algo, a, b, q.info, &mut out,
        )
    }
}
extern "C" fn sweep(ctx: Raw) -> f32 {
    unsafe {
        let q = &*ctx.cast::<Query>();
        let [a, b] = &q.body;
        let mut out = Output::new(a, b);
        let algo = (*q.pair).algorithm;
        method::<extern "C" fn(Raw, *mut State, *mut State, Raw, *mut Output) -> f32>(algo, 3)(
            algo,
            a.body.cast_mut(),
            b.body.cast_mut(),
            q.info,
            &mut out,
        )
    }
}
#[unsafe(export_name = "_ZN21btCollisionDispatcher19defaultNearCallbackER16btBroadphasePairRS_RK16btDispatcherInfo")]
unsafe extern "C" fn near(pair: *mut Pair, d: Owner, info: Raw) {
    unsafe {
        let [a, b] = [(*pair).a, (*pair).b].map(|p| (*p).client.cast::<State>());
        if !method::<extern "C" fn(Owner, *mut State, *mut State) -> bool>(d.cast(), 6)(d, a, b) {
            return;
        }
        let body = [a, b].map(|x| Wrapper {
            parent: null(),
            shape: (*x).shape,
            body: x,
            world: (&raw const (*x).world).cast(),
            pre_transform: null(),
            part: -1,
            index: -1,
        });
        let mut q = Query {
            pair,
            d,
            info,
            body,
        };
        lich_bt_near(
            (&raw mut q).cast(),
            !(*pair).algorithm.is_null(),
            read::<i32>(info, 8) == 1,
            find_child,
            process,
            sweep,
            field(info, 12),
        )
    }
}
#[unsafe(export_name = "_ZN21btCollisionDispatcher22freeCollisionAlgorithmEPv")]
unsafe extern "C" fn deallocate(p: Owner, a: Raw) {
    unsafe { lich_bt_pool_return(&pool((*p).algorithms), a) }
}
#[repr(C)]
struct PairCallback {
    table: *const (),
    info: Raw,
    d: Owner,
}
extern "C" fn noop(_: Raw) {}
unsafe extern "C" fn visit(cb: &PairCallback, pair: *mut Pair) -> bool {
    unsafe { ((*cb.d).callback)(pair, cb.d, cb.info) }
    false
}
static VISIT: Pointers<3> = Pointers([noop as *const (), noop as *const (), visit as *const ()]);
#[unsafe(export_name = "_ZN21btCollisionDispatcher25dispatchAllCollisionPairsEP22btOverlappingPairCacheRK16btDispatcherInfoP12btDispatcher")]
unsafe extern "C" fn dispatch(d: Owner, cache: Raw, info: Raw, dispatcher: Raw) {
    let mut cb = PairCallback {
        table: VISIT.0.as_ptr().cast(),
        info,
        d,
    };
    unsafe {
        method::<extern "C" fn(Raw, *mut PairCallback, Raw, Raw)>(cache, 13)(
            cache, &mut cb, dispatcher, info,
        )
    }
}
#[unsafe(export_name = "_ZN21btCollisionDispatcher26allocateCollisionAlgorithmEi")]
unsafe extern "C" fn allocate(p: Owner, n: i32) -> Raw {
    unsafe { lich_bt_pool_acquire(&pool((*p).algorithms), n, true) }
}
#[unsafe(export_name = "_ZN21btCollisionDispatcher27registerCollisionCreateFuncEiiP30btCollisionAlgorithmCreateFunc")]
pub(in super::super) unsafe extern "C" fn set_contact(p: Raw, a: i32, b: i32, f: Raw) {
    unsafe {
        lich_bt_register_factory(
            (&raw mut (*p.cast::<Dispatcher>()).collision).cast(),
            a,
            b,
            f,
        )
    }
}
#[unsafe(export_name = "_ZN21btCollisionDispatcher31registerClosestPointsCreateFuncEiiP30btCollisionAlgorithmCreateFunc")]
unsafe extern "C" fn set_closest(p: Owner, a: i32, b: i32, f: Raw) {
    unsafe { lich_bt_register_factory((&raw mut (*p).distance).cast(), a, b, f) }
}
extern "C" fn lookup(config: Raw, a: i32, b: i32, distance: bool) -> Raw {
    unsafe {
        method::<extern "C" fn(Raw, i32, i32) -> Raw>(config, 4 + distance as usize)(config, a, b)
    }
}
#[unsafe(export_name = "_ZN21btCollisionDispatcherC1EP24btCollisionConfiguration")]
pub(in crate::physics) unsafe extern "C" fn init(p: Owner, config: Raw) {
    unsafe {
        (*p).table = VIRTUALS;
        (*p).flags = 2;
        (&raw mut (*p).manifolds).write(List::default());
        (&raw mut (*p).default_result).write(Output::new(null(), null()));
        (*p).callback = near;
        (*p).config = config;
        (*p).algorithms = method::<extern "C" fn(Raw) -> *mut Pool>(config, 3)(config);
        (*p).contacts = method::<extern "C" fn(Raw) -> *mut Pool>(config, 2)(config);
        lich_bt_tables(
            (&raw mut (*p).collision).cast(),
            (&raw mut (*p).distance).cast(),
            config,
            lookup,
        )
    }
}
#[unsafe(export_name = "_ZN21btCollisionDispatcherC2EP24btCollisionConfiguration")]
unsafe extern "C" fn base(p: Owner, c: Raw) {
    unsafe { init(p, c) }
}
#[unsafe(export_name = "_ZN21btCollisionDispatcherD0Ev")]
unsafe extern "C" fn dispose(p: Owner) {
    unsafe {
        destroy(p);
        bt_abi::delete(p.cast(), 20872)
    }
}
#[unsafe(export_name = "_ZN21btCollisionDispatcherD1Ev")]
unsafe extern "C" fn destroy(p: Owner) {
    unsafe { (*p).manifolds.clear() }
}
#[unsafe(export_name = "_ZN21btCollisionDispatcherD2Ev")]
unsafe extern "C" fn destroy_base(p: Owner) {
    unsafe { destroy(p) }
}
unsafe extern "C" fn count(p: Owner) -> i32 {
    unsafe { (*p).manifolds.len }
}
unsafe extern "C" fn get(p: Owner, i: i32) -> Cache {
    unsafe { *(*p).manifolds.data.add(i as usize) }
}
unsafe extern "C" fn data(p: Owner) -> *mut Cache {
    unsafe {
        if (*p).manifolds.len == 0 {
            null_mut()
        } else {
            (*p).manifolds.data
        }
    }
}
unsafe extern "C" fn allocator(p: Owner) -> *mut Pool {
    unsafe { (*p).contacts }
}
bt_class!("21btCollisionDispatcher","12btDispatcher";16,[];0=>destroy,1=>dispose,2=>find,3=>create,4=>release,5=>clear,6=>needs,7=>response,8=>dispatch,
    9=>count,10=>get,11=>data,12=>allocator,13=>allocator,14=>allocate,15=>deallocate);

pub(in crate::physics) mod multi {
    use super::*;
    type D = *mut Multi;
    #[unsafe(export_name = "_ZN23btCollisionDispatcherMt14getNewManifoldEPK17btCollisionObjectS2_")]
    unsafe extern "C" fn create(d: D, a: *const State, b: *const State) -> Cache {
        unsafe { acquire(d.cast(), a, b, (*d).batch) }
    }
    #[unsafe(export_name = "_ZN23btCollisionDispatcherMt15releaseManifoldEP20btPersistentManifold")]
    unsafe extern "C" fn release(d: D, m: Cache) {
        unsafe { remove(d.cast(), m, (*d).batch) }
    }
    #[repr(C)]
    struct Batch {
        table: *const (),
        d: D,
        callback: Near,
        cache: Raw,
        info: Raw,
        n: i32,
        pairs: *mut Pair,
    }
    extern "C" fn visit(ctx: Raw, i: i32) {
        unsafe {
            let w = &*ctx.cast::<Batch>();
            (w.callback)(w.pairs.add(i as usize), w.d.cast(), w.info)
        }
    }
    extern "C" fn range(ctx: Raw, a: i32, b: i32) {
        lich_bt_dispatch_range(ctx, a, b, visit)
    }
    static RUN: Pointers<3> = Pointers([noop as *const (), noop as *const (), range as *const ()]);
    unsafe fn pairs(c: Raw) -> *mut Pair {
        unsafe { method::<extern "C" fn(Raw) -> *mut Pair>(c, 5)(c) }
    }
    extern "C" fn run(ctx: Raw, concurrent: bool) {
        unsafe {
            let w = ctx.cast::<Batch>();
            let d = (*w).d;
            (*d).batch = true;
            if concurrent {
                parallel(0, (*w).n, (*d).grain, ctx)
            } else {
                range(ctx, 0, (*w).n)
            }
            (*d).batch = false;
            (*d).base.manifolds.len = 0;
            (*w).pairs = pairs((*w).cache)
        }
    }
    extern "C" fn collect(ctx: Raw, i: i32) {
        unsafe {
            let w = &*ctx.cast::<Batch>();
            let a = (*w.pairs.add(i as usize)).algorithm;
            if !a.is_null() {
                method::<extern "C" fn(Raw, *mut List)>(a, 4)(a, &raw mut (*w.d).base.manifolds)
            }
        }
    }
    extern "C" fn size(ctx: Raw) -> i32 {
        unsafe { (*(*ctx.cast::<Batch>()).d).base.manifolds.len }
    }
    extern "C" fn index(ctx: Raw, i: i32) {
        unsafe {
            let d = (*ctx.cast::<Batch>()).d;
            (**(*d).base.manifolds.data.add(i as usize)).index = i
        }
    }
    #[unsafe(export_name = "_ZN23btCollisionDispatcherMt25dispatchAllCollisionPairsEP22btOverlappingPairCacheRK16btDispatcherInfoP12btDispatcher")]
    unsafe extern "C" fn dispatch(d: D, cache: Raw, info: Raw, _: Raw) {
        unsafe {
            let n = method::<extern "C" fn(Raw) -> i32>(cache, 9)(cache);
            if n == 0 {
                return;
            }
            let callback = (*d).base.callback;
            let mut w = Batch {
                table: RUN.0.as_ptr().cast(),
                d,
                callback,
                cache,
                info,
                n,
                pairs: pairs(cache),
            };
            lich_bt_dispatch_batch(
                (&raw mut w).cast(),
                n,
                read::<i32>(info, 8) == 1,
                ptr::fn_addr_eq(callback, near as Near),
                run,
                collect,
                size,
                index,
            )
        }
    }
    #[unsafe(export_name = "_ZN23btCollisionDispatcherMtC1EP24btCollisionConfigurationi")]
    pub(in crate::physics) unsafe extern "C" fn init(d: D, c: Raw, grain: i32) {
        unsafe {
            super::init(d.cast(), c);
            (*d).base.table = VIRTUALS;
            (*d).batch = false;
            (*d).grain = grain
        }
    }
    #[unsafe(export_name = "_ZN23btCollisionDispatcherMtC2EP24btCollisionConfigurationi")]
    unsafe extern "C" fn base(d: D, c: Raw, grain: i32) {
        unsafe { init(d, c, grain) }
    }
    unsafe extern "C" fn dispose(d: D) {
        unsafe {
            destroy(d.cast());
            bt_abi::delete(d.cast(), 20880)
        }
    }
    bt_class!("23btCollisionDispatcherMt","21btCollisionDispatcher";16,super::SLOTS;1=>dispose,3=>create,4=>release,8=>dispatch);
}

#[cfg(all(test, feature = "game"))]
#[test]
fn private_rig_pools_overflow_and_recycle_without_changing_level_defaults() {
    use crate::physics::game::{delete, new_config, new_dispatcher, new_query_config};
    for (config, count) in [(new_query_config(), 32), (new_config(), 4096)] {
        // SAFETY: no broadphase or worker can access this dispatcher. Return
        // all slots before releasing the dispatcher and then its configuration.
        unsafe {
            let dispatcher = new_dispatcher(config).cast::<Dispatcher>();
            for raw in [(*dispatcher).contacts, (*dispatcher).algorithms] {
                let slots = pool(raw);
                assert_eq!(slots.count, count);
                if count == 32 {
                    let mut live = Vec::new();
                    for _ in 0..80 {
                        let slot = lich_bt_pool_acquire(&slots, slots.size, (*dispatcher).flags & 4 == 0);
                        assert!(!slot.is_null() && slot.addr().is_multiple_of(16));
                        assert!(!live.contains(&slot));
                        live.push(slot);
                    }
                    assert_eq!((*raw).remaining, 0);
                    for slot in live {
                        lich_bt_pool_return(&slots, slot);
                    }
                    assert_eq!((*raw).remaining, count);
                }
            }
            delete(dispatcher.cast());
            delete(config);
        }
    }
}
