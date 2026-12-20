// Altered Rust port of Bullet 2.89 btOverlappingPairCache.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Object, Pointers, Raw, read},
    bullet_array::{Array, method},
    bullet_memory::release,
};
use super::*;
use std::ptr::null_mut;
type P = *mut Proxy;
type Link = *mut Pair;
#[repr(C)]
pub(in super::super) struct Hashed {
    table: *const (),
    pairs: Array<Pair>,
    filter: Raw,
    heads: Array<i32>,
    next: Array<i32>,
    ghost: Raw,
}
#[repr(C)]
struct Sorted {
    table: *const (),
    pairs: Array<Pair>,
    blocked: bool,
    deferred: bool,
    filter: Raw,
    ghost: Raw,
}
const _: () =
    assert!(size_of::<Hashed>() == 120 && size_of::<Sorted>() == 64 && size_of::<Pair>() == 32);
mod root {
    use super::*;
    bt_meta!("25btOverlappingPairCallback");
}
mod base_type {
    use super::*;
    bt_meta!("22btOverlappingPairCache", "25btOverlappingPairCallback");
}

unsafe fn accept(filter: Raw, a: P, b: P) -> bool {
    unsafe {
        if !filter.is_null() {
            return method::<extern "C" fn(Raw, P, P) -> bool>(filter, 2)(filter, a, b);
        }
        (*a).admits((*b).group, (*b).mask)
    }
}
extern "C" fn drop_algorithm(d: Raw, v: Raw) {
    unsafe {
        method::<extern "C" fn(Raw)>(v, 0)(v);
        method::<extern "C" fn(Raw, Raw)>(d, 15)(d, v);
    }
}
unsafe fn notify_add(g: Raw, a: P, b: P) {
    if !g.is_null() {
        unsafe {
            method::<extern "C" fn(Raw, P, P) -> Link>(g, 2)(g, a, b);
        }
    }
}
unsafe fn notify_remove(g: Raw, a: P, b: P, d: Raw) {
    if !g.is_null() {
        unsafe {
            method::<extern "C" fn(Raw, P, P, Raw) -> Raw>(g, 3)(g, a, b, d);
        }
    }
}
unsafe fn array(c: Raw) -> *mut Array<Pair> {
    unsafe { c.byte_add(8).cast() }
}
unsafe extern "C" fn entries(c: Raw) -> *mut Array<Pair> {
    unsafe { array(c) }
}
unsafe extern "C" fn data(c: Raw) -> Link {
    unsafe { (*array(c)).data }
}
unsafe extern "C" fn count(c: Raw) -> i32 {
    unsafe { (*array(c)).len }
}
unsafe fn clean(c: Raw, p: Link, d: Raw) {
    unsafe { method::<extern "C" fn(Raw, Link, Raw)>(c, 8)(c, p, d) }
}
unsafe fn remove(c: Raw, a: P, b: P, d: Raw) {
    unsafe {
        method::<extern "C" fn(Raw, P, P, Raw) -> Raw>(c, 3)(c, a, b, d);
    }
}
unsafe fn run(c: Raw, v: Raw, d: Raw) {
    unsafe { method::<extern "C" fn(Raw, Raw, Raw)>(c, 12)(c, v, d) }
}
struct Pass {
    cache: Raw,
    dispatcher: Raw,
    callback: Raw,
}
extern "C" fn visit<const HASH: bool>(ctx: Raw, i: i32) -> Visit {
    unsafe {
        let j = &*ctx.cast::<Pass>();
        let c = j.cache;
        let d = j.dispatcher;
        let cb = j.callback;
        let pairs = array(c);
        let p = (*pairs).data.add(i as usize);
        let removed = method::<extern "C" fn(Raw, Link) -> bool>(cb, 2)(cb, p);
        if removed {
            if HASH {
                remove(c, (*p).a, (*p).b, d)
            } else {
                clean(c, p, d);
                lich_sorted_erase((*pairs).data, (*pairs).len, i);
                (*pairs).len -= 1
            }
        }
        Visit {
            removed: removed.into(),
            size: (*pairs).len,
        }
    }
}
#[repr(C)]
struct Filter {
    table: *const (),
    cache: Raw,
    d: Raw,
    proxy: P,
    remove: bool,
}
extern "C" fn noop(_: Raw) {}
unsafe extern "C" fn omit(filter: &Filter, entry: Link) -> bool {
    unsafe {
        let action = lich_pair_filter(&*entry, filter.proxy, filter.remove);
        if action == 1 {
            clean(filter.cache, entry, filter.d)
        }
        action == 2
    }
}
static FILTER: Pointers<3> = Pointers([noop as *const (), noop as *const (), omit as *const ()]);
unsafe fn filter(cache: Raw, proxy: P, d: Raw, remove: bool) {
    let mut job = Filter {
        table: FILTER.0.as_ptr().cast(),
        cache,
        d,
        proxy,
        remove,
    };
    unsafe { run(cache, (&raw mut job).cast(), d) }
}
impl Hashed {
    fn view(&self) -> Table {
        Table {
            pairs: self.pairs.data,
            heads: self.heads.data,
            next: self.next.data,
            count: self.pairs.len,
            slots: self.heads.len,
            mask: (self.pairs.cap as u32).wrapping_sub(1),
        }
    }
}
type Cache = *mut Hashed;
#[unsafe(export_name = "_ZN28btHashedOverlappingPairCache10growTablesEv")]
unsafe extern "C" fn grow(c: &mut Hashed) {
    let n = c.pairs.cap;
    let old = c.heads.len;
    if n > old {
        unsafe {
            c.heads.resize_raw(n);
            c.next.resize_raw(n);
            let mut t = c.view();
            t.count = old;
            lich_pairs_grow(&mut t)
        }
    }
}
#[unsafe(export_name = "_ZN28btHashedOverlappingPairCache15internalAddPairEP17btBroadphaseProxyS1_")]
unsafe extern "C" fn insert(c: Cache, a: P, b: P) -> Link {
    unsafe {
        let table = (*c).view();
        let k = lich_pairs_find(&table, a, b);
        if k.index != NONE {
            return (*c).pairs.data.add(k.index as usize);
        }
        let i = table.count;
        (*c).pairs.push(Pair {
            a: k.a,
            b: k.b,
            algorithm: null_mut(),
            data: null_mut(),
        });
        notify_add((*c).ghost, k.a, k.b);
        if table.slots < (*c).pairs.cap {
            grow(&mut *c)
        }
        lich_pairs_insert(&mut (*c).view(), k.hash, i);
        (*c).pairs.data.add(i as usize)
    }
}
unsafe extern "C" fn add(c: Cache, a: P, b: P) -> Link {
    unsafe {
        if accept((*c).filter, a, b) {
            insert(c, a, b)
        } else {
            null_mut()
        }
    }
}
#[unsafe(export_name = "_ZN28btHashedOverlappingPairCache19cleanProxyFromPairsEP17btBroadphaseProxyP12btDispatcher")]
unsafe extern "C" fn clean_proxy(c: Raw, p: P, d: Raw) {
    unsafe { filter(c, p, d, false) }
}
#[unsafe(export_name = "_ZN28btHashedOverlappingPairCache20cleanOverlappingPairER16btBroadphasePairP12btDispatcher")]
unsafe extern "C" fn clean_pair(_: Raw, p: Link, d: Raw) {
    unsafe { lich_pair_cache_release(p, d, drop_algorithm) }
}
extern "C" fn rebuild(ctx: Raw, a: P, b: P, add: i32) {
    unsafe {
        let j = &*ctx.cast::<Pass>();
        if add != 0 {
            method::<extern "C" fn(Raw, P, P) -> Link>(j.cache, 2)(j.cache, a, b);
        } else {
            remove(j.cache, a, b, j.dispatcher)
        }
    }
}
#[unsafe(export_name = "_ZN28btHashedOverlappingPairCache20sortOverlappingPairsEP12btDispatcher")]
unsafe extern "C" fn sort(c: Cache, d: Raw) {
    unsafe {
        let mut ctx = Pass {
            cache: c.cast(),
            dispatcher: d,
            callback: null_mut(),
        };
        lich_pairs_sort(&(*c).view(), (&raw mut ctx).cast(), rebuild)
    }
}
#[unsafe(export_name = "_ZN28btHashedOverlappingPairCache21removeOverlappingPairEP17btBroadphaseProxyS1_P12btDispatcher")]
unsafe extern "C" fn erase(c: Cache, a: P, b: P, d: Raw) -> Raw {
    unsafe {
        let mut t = (*c).view();
        let key = lich_pairs_find(&t, a, b);
        if key.index == NONE {
            return null_mut();
        }
        let pair = t.pairs.add(key.index as usize);
        clean(c.cast(), pair, d);
        let value = (*pair).data;
        lich_pairs_unlink(&mut t, key.hash, key.index);
        notify_remove((*c).ghost, key.a, key.b, d);
        lich_pairs_fill_gap(&mut t, key.index);
        (*c).pairs.len -= 1;
        value
    }
}
#[unsafe(export_name = "_ZN28btHashedOverlappingPairCache26processAllOverlappingPairsEP17btOverlapCallbackP12btDispatcher")]
unsafe extern "C" fn all(c: Cache, cb: Raw, d: Raw) {
    unsafe {
        let mut ctx = Pass {
            cache: c.cast(),
            dispatcher: d,
            callback: cb,
        };
        lich_pairs_process(&(*c).view(), 0, (&raw mut ctx).cast(), visit::<true>)
    }
}
#[unsafe(export_name = "_ZN28btHashedOverlappingPairCache26processAllOverlappingPairsEP17btOverlapCallbackP12btDispatcherRK16btDispatcherInfo")]
unsafe extern "C" fn ordered(c: Cache, cb: Raw, d: Raw, info: Object) {
    unsafe {
        if !read::<bool>(info, 48) {
            return run(c.cast(), cb, d);
        }
        let mut ctx = Pass {
            cache: c.cast(),
            dispatcher: d,
            callback: cb,
        };
        lich_pairs_process(&(*c).view(), 1, (&raw mut ctx).cast(), visit::<true>)
    }
}
#[unsafe(export_name = "_ZN28btHashedOverlappingPairCache37removeOverlappingPairsContainingProxyEP17btBroadphaseProxyP12btDispatcher")]
unsafe extern "C" fn remove_proxy(c: Raw, p: P, d: Raw) {
    unsafe { filter(c, p, d, true) }
}
#[unsafe(export_name = "_ZN28btHashedOverlappingPairCache8findPairEP17btBroadphaseProxyS1_")]
unsafe extern "C" fn find(c: &Hashed, a: P, b: P) -> Link {
    unsafe {
        let key = lich_pairs_find(&c.view(), a, b);
        if key.index == NONE {
            null_mut()
        } else {
            c.pairs.data.add(key.index as usize)
        }
    }
}
#[unsafe(export_name = "_ZN28btHashedOverlappingPairCacheC1Ev")]
pub(in super::super) unsafe extern "C" fn init(c: Cache) {
    unsafe {
        c.write(Hashed {
            table: VIRTUALS,
            pairs: Array::default(),
            filter: null_mut(),
            heads: Array::default(),
            next: Array::default(),
            ghost: null_mut(),
        });
        (*c).pairs.reserve(2);
        grow(&mut *c)
    }
}
#[unsafe(export_name = "_ZN28btHashedOverlappingPairCacheC2Ev")]
unsafe extern "C" fn base(c: Cache) {
    unsafe { init(c) }
}
#[unsafe(export_name = "_ZN28btHashedOverlappingPairCacheD0Ev")]
unsafe extern "C" fn dispose(c: Cache) {
    unsafe {
        destroy(&mut *c);
        release(c.cast())
    }
}
#[unsafe(export_name = "_ZN28btHashedOverlappingPairCacheD1Ev")]
unsafe extern "C" fn destroy(c: &mut Hashed) {
    unsafe {
        c.next.clear();
        c.heads.clear();
        c.pairs.clear()
    }
}
#[unsafe(export_name = "_ZN28btHashedOverlappingPairCacheD2Ev")]
unsafe extern "C" fn destroy_base(c: &mut Hashed) {
    unsafe { destroy(c) }
}
extern "C" fn set_filter(c: &mut Hashed, f: Raw) {
    c.filter = f
}
extern "C" fn deferred(_: Raw) -> bool {
    false
}
extern "C" fn ghost(c: &mut Hashed, g: Raw) {
    c.ghost = g
}
bt_class!("28btHashedOverlappingPairCache","22btOverlappingPairCache";18,[];
    0=>destroy,1=>dispose,2=>add,3=>erase,4=>remove_proxy,5=>data,6=>data,7=>entries,8=>clean_pair,
    9=>count,10=>clean_proxy,11=>set_filter,12=>all,13=>ordered,14=>find,15=>deferred,16=>ghost,17=>sort);
mod sorted {
    use super::*;
    type S = *mut Sorted;
    #[unsafe(export_name = "_ZN28btSortedOverlappingPairCache18addOverlappingPairEP17btBroadphaseProxyS1_")]
    unsafe extern "C" fn add(c: S, a: P, b: P) -> Link {
        unsafe {
            if !accept((*c).filter, a, b) {
                return null_mut();
            }
            let (x, y) = if (*a).uid < (*b).uid { (a, b) } else { (b, a) };
            let i = (*c).pairs.len;
            (*c).pairs.push(Pair {
                a: x,
                b: y,
                algorithm: null_mut(),
                data: null_mut(),
            });
            notify_add((*c).ghost, a, b);
            (*c).pairs.data.add(i as usize)
        }
    }
    #[unsafe(export_name = "_ZN28btSortedOverlappingPairCache19cleanProxyFromPairsEP17btBroadphaseProxyP12btDispatcher")]
    unsafe extern "C" fn clean_proxy(c: Raw, p: P, d: Raw) {
        unsafe { filter(c, p, d, false) }
    }
    #[unsafe(export_name = "_ZN28btSortedOverlappingPairCache20cleanOverlappingPairER16btBroadphasePairP12btDispatcher")]
    unsafe extern "C" fn clean_pair(_: Raw, p: Link, d: Raw) {
        unsafe { lich_pair_cache_release(p, d, drop_algorithm) }
    }
    #[unsafe(export_name = "_ZN28btSortedOverlappingPairCache20sortOverlappingPairsEP12btDispatcher")]
    extern "C" fn sort(_: Raw, _: Raw) {}
    #[unsafe(export_name = "_ZN28btSortedOverlappingPairCache21removeOverlappingPairEP17btBroadphaseProxyS1_P12btDispatcher")]
    unsafe extern "C" fn erase(c: S, a: P, b: P, d: Raw) -> Raw {
        unsafe {
            if method::<extern "C" fn(S) -> bool>(c.cast(), 15)(c) {
                return null_mut();
            }
            let t = &raw mut (*c).pairs;
            let i = lich_sorted_find((*t).data, (*t).len, a, b);
            if i < 0 {
                return null_mut();
            }
            let pair = (*t).data.add(i as usize);
            let value = (*pair).data;
            clean(c.cast(), pair, d);
            notify_remove((*c).ghost, a, b, d);
            lich_sorted_erase((*t).data, (*t).len, i);
            (*t).len -= 1;
            value
        }
    }
    #[unsafe(export_name = "_ZN28btSortedOverlappingPairCache26processAllOverlappingPairsEP17btOverlapCallbackP12btDispatcher")]
    unsafe extern "C" fn all(c: S, cb: Raw, d: Raw) {
        unsafe {
            let mut ctx = Pass {
                cache: c.cast(),
                dispatcher: d,
                callback: cb,
            };
            lich_sorted_process((*c).pairs.len, (&raw mut ctx).cast(), visit::<false>)
        }
    }
    unsafe extern "C" fn ordered(c: Raw, cb: Raw, d: Raw, _: Object) {
        unsafe { run(c, cb, d) }
    }
    #[unsafe(export_name = "_ZN28btSortedOverlappingPairCache37removeOverlappingPairsContainingProxyEP17btBroadphaseProxyP12btDispatcher")]
    unsafe extern "C" fn remove_proxy(c: Raw, p: P, d: Raw) {
        unsafe { filter(c, p, d, true) }
    }
    #[unsafe(export_name = "_ZN28btSortedOverlappingPairCache8findPairEP17btBroadphaseProxyS1_")]
    unsafe extern "C" fn find(c: &Sorted, a: P, b: P) -> Link {
        unsafe {
            if !accept(c.filter, a, b) {
                return null_mut();
            }
            let i = lich_sorted_find(c.pairs.data, c.pairs.len, a, b);
            if i < 0 {
                null_mut()
            } else {
                c.pairs.data.add(i as usize)
            }
        }
    }
    #[unsafe(export_name = "_ZN28btSortedOverlappingPairCacheC1Ev")]
    unsafe extern "C" fn init(c: S) {
        unsafe {
            c.write(Sorted {
                table: VIRTUALS,
                pairs: Array::default(),
                blocked: false,
                deferred: true,
                filter: null_mut(),
                ghost: null_mut(),
            });
            (*c).pairs.reserve(2)
        }
    }
    #[unsafe(export_name = "_ZN28btSortedOverlappingPairCacheC2Ev")]
    unsafe extern "C" fn base(c: S) {
        unsafe { init(c) }
    }
    #[unsafe(export_name = "_ZN28btSortedOverlappingPairCacheD0Ev")]
    unsafe extern "C" fn dispose(c: S) {
        unsafe {
            destroy(&mut *c);
            bt_abi::delete(c.cast(), 64)
        }
    }
    #[unsafe(export_name = "_ZN28btSortedOverlappingPairCacheD1Ev")]
    unsafe extern "C" fn destroy(c: &mut Sorted) {
        unsafe { c.pairs.clear() }
    }
    #[unsafe(export_name = "_ZN28btSortedOverlappingPairCacheD2Ev")]
    unsafe extern "C" fn destroy_base(c: &mut Sorted) {
        unsafe { destroy(c) }
    }
    extern "C" fn set_filter(c: &mut Sorted, f: Raw) {
        c.filter = f
    }
    extern "C" fn deferred(c: &Sorted) -> bool {
        c.deferred
    }
    extern "C" fn ghost(c: &mut Sorted, g: Raw) {
        c.ghost = g
    }
    bt_class!("28btSortedOverlappingPairCache","22btOverlappingPairCache";18,super::SLOTS;
        0=>destroy,1=>dispose,2=>add,3=>erase,4=>remove_proxy,8=>clean_pair,10=>clean_proxy,
        11=>set_filter,12=>all,13=>ordered,14=>find,15=>deferred,16=>ghost,17=>sort);
}
