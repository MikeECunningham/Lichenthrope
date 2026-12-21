// Altered Rust port of Bullet 2.89 btCompoundCollisionAlgorithm and
// btCompoundCompoundCollisionAlgorithm. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Object, Pointers, Raw, field, read},
    bullet_array::{Array, method, new_array},
    bullet_memory::release,
    dynamics::bodies::State,
    manifold::{
        algorithms::Info,
        api::{Manifold, Output, Wrapper},
    },
    pair_cache::{ChildPair, children as cache},
    shapes::api::aabb,
};
use super::api::Compound;
use super::*;
use lichenthrope_storage::Callback;
use std::ptr::{null, null_mut};
type Body = *const Wrapper;
type ResultPtr = *mut Output;
type List = Array<*mut Manifold>;
#[repr(C)]
struct Algorithm {
    table: *const (),
    dispatcher: Raw,
    stack: Array<Raw>,
    contacts: List,
    children: Array<Raw>,
    swapped: bool,
    shared: *mut Manifold,
    owns: bool,
    revision: i32,
}
#[repr(C)]
struct Double {
    base: Algorithm,
    pairs: *mut cache::Cache,
    remove: Array<ChildPair>,
    revision: [i32; 2],
}
const _: () = assert!(size_of::<Algorithm>() == 136 && size_of::<Double>() == 184);
struct Context {
    bodies: [Body; 2],
    alg: *mut Algorithm,
    output: ResultPtr,
    contacts: *mut List,
    pairs: *mut cache::Cache,
    info: Object,
}
unsafe fn destroy_algorithm(d: Raw, a: Raw) {
    unsafe {
        if !a.is_null() {
            method::<extern "C" fn(Raw)>(a, 0)(a);
            method::<extern "C" fn(Raw, Raw)>(d, 15)(d, a);
        }
    }
}
unsafe fn gather(a: Raw, dst: &mut List) {
    unsafe {
        if !a.is_null() {
            method::<extern "C" fn(Raw, &mut List)>(a, 4)(a, dst)
        }
    }
}
unsafe fn view(b: Body, compound: bool) -> View {
    unsafe {
        let s = (*b).shape.cast_mut();
        let mut v = View {
            shape: s,
            pose: (*b).world.cast(),
            root: null_mut(),
            list: null(),
            count: -1,
        };
        if compound {
            let c = &*s.cast::<Compound>();
            v.count = c.list.len;
            v.list = c.list.data;
            if !c.tree.is_null() {
                v.root = read(c.tree, 0)
            }
        }
        v
    }
}
extern "C" fn size(ctx: Raw) -> i32 {
    unsafe {
        let c = &*ctx.cast::<Context>();
        if c.pairs.is_null() {
            (*c.alg).children.len
        } else {
            (*c.pairs).pairs.len
        }
    }
}
extern "C" fn entry(ctx: Raw, i: i32, a: &mut i32, b: &mut i32) -> Raw {
    unsafe {
        let c = &*ctx.cast::<Context>();
        if c.pairs.is_null() {
            *a = i;
            *b = -1;
            *(*c.alg).children.data.add(i as usize)
        } else {
            let p = &*(*c.pairs).pairs.data.add(i as usize);
            *a = p.a;
            *b = p.b;
            p.data.assume_init()
        }
    }
}
extern "C" fn collect(ctx: Raw, algo: Raw) -> i32 {
    unsafe {
        let list = &mut *(*ctx.cast::<Context>()).contacts;
        list.len = 0;
        gather(algo, list);
        list.len
    }
}
extern "C" fn refresh(ctx: Raw, i: i32) {
    unsafe {
        let c = &*ctx.cast::<Context>();
        let m = *(*c.contacts).data.add(i as usize);
        if (*m).count > 0 {
            (*c.output).manifold = m;
            (*c.output).refresh();
            (*c.output).manifold = null_mut()
        }
    }
}
extern "C" fn free(ctx: Raw, a: Raw) {
    unsafe { destroy_algorithm((*(*ctx.cast::<Context>()).alg).dispatcher, a) }
}
extern "C" fn erase(ctx: Raw, a: i32, b: i32) {
    unsafe {
        let c = &*ctx.cast::<Context>();
        if c.pairs.is_null() {
            *(*c.alg).children.data.add(a as usize) = null_mut()
        } else {
            cache::remove(&mut *c.pairs, a, b);
        }
    }
}
extern "C" fn bounds(s: Raw, t: &Transform, out: &mut CacheBounds) {
    unsafe { out.0 = aabb(s, t) }
}
extern "C" fn lookup(ctx: Raw, a: i32, b: i32) -> Raw {
    unsafe {
        let c = &*ctx.cast::<Context>();
        if c.pairs.is_null() {
            *(*c.alg).children.data.add(a as usize)
        } else {
            let p = cache::find(&*c.pairs, a, b);
            if p.is_null() {
                null_mut()
            } else {
                (*p).data.assume_init()
            }
        }
    }
}
unsafe fn wrap(parent: Body, i: i32, t: *const Transform, pre: bool) -> Wrapper {
    unsafe {
        let shape = &*(*parent).shape.cast::<Compound>();
        let child = &*shape.list.data.add(i as usize);
        Wrapper {
            parent,
            shape: child.shape,
            body: (*parent).body,
            world: t.cast(),
            pre_transform: if pre {
                (&raw const child.transform).cast()
            } else {
                null()
            },
            part: -1,
            index: i,
        }
    }
}
unsafe fn find(alg: *const Algorithm, a: Body, b: Body, temporary: bool) -> Raw {
    unsafe {
        let d = (*alg).dispatcher;
        let m = if temporary { null_mut() } else { (*alg).shared };
        method::<extern "C" fn(Raw, Body, Body, *mut Manifold, i32) -> Raw>(d, 2)(
            d,
            a,
            b,
            m,
            if temporary { 2 } else { 1 },
        )
    }
}
unsafe fn identify(out: ResultPtr, side: usize, child: Body, i: i32) {
    unsafe {
        (*out).bodies[side] = child;
        method::<extern "C" fn(ResultPtr, i32, i32)>(out.cast(), 2 + side)(out, -1, i)
    }
}
extern "C" fn dispatch(ctx: Raw, a: i32, b: i32, poses: &Poses, mut algo: Raw, temp: bool) -> Raw {
    unsafe {
        let c = &*ctx.cast::<Context>();
        let [x, y] = c.bodies;
        let both = !c.pairs.is_null();
        let first = wrap(x, a, &poses.0[0], !both);
        let second = both.then(|| wrap(y, b, &poses.0[1], false));
        let other = second.as_ref().map_or(y, std::ptr::from_ref);
        if algo.is_null() {
            algo = find(c.alg, &first, other, temp);
            if !temp {
                if both {
                    (*cache::add(&mut *c.pairs, a, b)).data.write(algo);
                } else {
                    *(*c.alg).children.data.add(a as usize) = algo
                }
            }
        }
        let out = c.output;
        let saved = (*out).bodies;
        identify(
            out,
            usize::from(!both && (*saved[0]).body != (*x).body),
            &first,
            a,
        );
        if both {
            identify(out, 1, other, b)
        }
        method::<extern "C" fn(Raw, Body, Body, Object, ResultPtr)>(algo, 2)(
            algo, &first, other, c.info, out,
        );
        (*out).bodies = saved;
        algo
    }
}
static OPS: CacheOps = CacheOps {
    size,
    entry,
    collect,
    refresh,
    free,
    erase,
    bounds,
    lookup,
    dispatch,
};
impl Context {
    unsafe fn run(&mut self, filter: Option<Filter>) {
        unsafe {
            let views = [
                view(self.bodies[0], true),
                view(self.bodies[1], !self.pairs.is_null()),
            ];
            (*self.contacts).len = 0;
            let threshold = (*self.output).threshold;
            lich_compound_collide(
                std::ptr::from_mut(self).cast(),
                &OPS,
                &views,
                threshold,
                filter,
            );
            (*self.contacts).len = 0
        }
    }
}
#[unsafe(export_name = "_ZN28btCompoundCollisionAlgorithm16processCollisionEPK24btCollisionObjectWrapperS2_RK16btDispatcherInfoP16btManifoldResult")]
unsafe extern "C" fn process(p: *mut Algorithm, a: Body, b: Body, info: Object, output: ResultPtr) {
    unsafe {
        let bodies = if (*p).swapped { [b, a] } else { [a, b] };
        let c = &*(*bodies[0]).shape.cast::<Compound>();
        if c.revision != (*p).revision {
            remove(p);
            allocate(p, a, b);
            (*p).revision = c.revision
        }
        if (*p).children.len > 0 {
            Context {
                bodies,
                alg: p,
                output,
                contacts: &raw mut (*p).contacts,
                pairs: null_mut(),
                info,
            }
            .run(CHILD.load())
        }
    }
}
#[unsafe(export_name = "_ZN28btCompoundCollisionAlgorithm21calculateTimeOfImpactEP17btCollisionObjectS1_RK16btDispatcherInfoP16btManifoldResult")]
unsafe extern "C" fn impact(
    p: &Algorithm,
    a: *mut State,
    b: *mut State,
    info: Object,
    out: ResultPtr,
) -> f32 {
    unsafe {
        let [x, y] = if p.swapped { [b, a] } else { [a, b] };
        let c = &*(*x).shape.cast::<Compound>();
        let pose = (&raw mut (*x).world).cast::<Transform>();
        let revision = field::<i32>(x.cast(), 352);
        let mut t = 1.;
        for i in 0..p.children.len.min(c.list.len) as usize {
            let algo = *p.children.data.add(i);
            // A tree-backed compound only allocates overlapping pairs.
            if algo.is_null() {
                continue;
            }
            let saved = *pose;
            *revision = (*revision).wrapping_add(1);
            *pose = compose(&saved, &(*c.list.data.add(i)).transform);
            let hit = method::<extern "C" fn(Raw, *mut State, *mut State, Object, ResultPtr) -> f32>(
                algo, 3,
            )(algo, x, y, info, out);
            if hit < t {
                t = hit
            }
            *revision = (*revision).wrapping_add(1);
            *pose = saved
        }
        t
    }
}
#[unsafe(export_name = "_ZN28btCompoundCollisionAlgorithm21removeChildAlgorithmsEv")]
unsafe extern "C" fn remove(p: *mut Algorithm) {
    unsafe {
        for i in 0..(*p).children.len as usize {
            destroy_algorithm(
                (*p).dispatcher,
                (*p).children.data.add(i).replace(null_mut()),
            )
        }
    }
}
#[unsafe(export_name = "_ZN28btCompoundCollisionAlgorithm26preallocateChildAlgorithmsEPK24btCollisionObjectWrapperS2_")]
unsafe extern "C" fn allocate(p: *mut Algorithm, a: Body, b: Body) {
    unsafe {
        let [x, y] = if (*p).swapped { [b, a] } else { [a, b] };
        let c = &*(*x).shape.cast::<Compound>();
        let children = (*p).children.resize_raw(c.list.len);
        for i in 0..c.list.len {
            let child = if c.tree.is_null() {
                let w = wrap(x, i, (*x).world.cast(), false);
                find(p, &w, y, false)
            } else {
                null_mut()
            };
            children.add(i as usize).write(child)
        }
    }
}
#[unsafe(export_name = "_ZN28btCompoundCollisionAlgorithmC1ERK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS5_b")]
unsafe extern "C" fn init(p: *mut Algorithm, ci: &Info, a: Body, b: Body, swapped: bool) {
    unsafe {
        let x = if swapped { b } else { a };
        let revision = (*(*x).shape.cast::<Compound>()).revision;
        p.write(Algorithm {
            table: VIRTUALS,
            dispatcher: ci.dispatcher,
            stack: Array::default(),
            contacts: List::default(),
            children: Array::default(),
            swapped,
            shared: ci.manifold,
            owns: false,
            revision,
        });
        allocate(p, a, b)
    }
}
#[unsafe(export_name = "_ZN28btCompoundCollisionAlgorithmC2ERK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS5_b")]
unsafe extern "C" fn base(p: *mut Algorithm, ci: &Info, a: Body, b: Body, s: bool) {
    unsafe { init(p, ci, a, b, s) }
}
#[unsafe(export_name = "_ZN28btCompoundCollisionAlgorithmD0Ev")]
unsafe extern "C" fn dispose(p: *mut Algorithm) {
    unsafe {
        destroy(p);
        bt_abi::delete(p.cast(), 136)
    }
}
#[unsafe(export_name = "_ZN28btCompoundCollisionAlgorithmD1Ev")]
unsafe extern "C" fn destroy(p: *mut Algorithm) {
    unsafe {
        remove(p);
        (*p).children.clear();
        (*p).contacts.clear();
        (*p).stack.clear()
    }
}
#[unsafe(export_name = "_ZN28btCompoundCollisionAlgorithmD2Ev")]
unsafe extern "C" fn destroy_base(p: *mut Algorithm) {
    unsafe { destroy(p) }
}
#[unsafe(export_name = "gCompoundChildShapePairCallback")]
// SAFETY: the SDK slot contains a nullable C shape filter.
static CHILD: Callback<Filter> = unsafe { Callback::new(None) };
unsafe extern "C" fn list(p: &Algorithm, dst: &mut List) {
    unsafe {
        for i in 0..p.children.len as usize {
            gather(*p.children.data.add(i), dst)
        }
    }
}
bt_class!("28btCompoundCollisionAlgorithm","30btActivatingCollisionAlgorithm";5,[];0=>destroy,1=>dispose,2=>process,3=>impact,4=>list);

mod double {
    use super::*;
    #[unsafe(export_name = "_ZN36btCompoundCompoundCollisionAlgorithm16processCollisionEPK24btCollisionObjectWrapperS2_RK16btDispatcherInfoP16btManifoldResult")]
    unsafe extern "C" fn process(
        p: *mut Double,
        a: Body,
        b: Body,
        info: Object,
        output: ResultPtr,
    ) {
        unsafe {
            let bodies = [a, b];
            let s = bodies.map(|x| &*(*x).shape.cast::<Compound>());
            if s.iter().any(|x| x.tree.is_null()) {
                return super::process(p.cast(), a, b, info, output);
            }
            let revision = s.map(|x| x.revision);
            if revision != (*p).revision {
                remove(p);
                (*p).revision = revision
            }
            let mut local = List::default();
            Context {
                bodies,
                alg: p.cast(),
                output,
                contacts: &raw mut local,
                pairs: (*p).pairs,
                info,
            }
            .run(FILTER.load());
            local.clear()
        }
    }
    #[unsafe(export_name = "_ZN36btCompoundCompoundCollisionAlgorithm21calculateTimeOfImpactEP17btCollisionObjectS1_RK16btDispatcherInfoP16btManifoldResult")]
    extern "C" fn impact(_: Raw, _: Raw, _: Raw, _: Object, _: ResultPtr) -> f32 {
        0.
    }
    #[unsafe(export_name = "_ZN36btCompoundCompoundCollisionAlgorithm21removeChildAlgorithmsEv")]
    unsafe extern "C" fn remove(p: *mut Double) {
        unsafe {
            let pairs = &mut *(*p).pairs;
            for i in 0..pairs.pairs.len as usize {
                destroy_algorithm(
                    (*p).base.dispatcher,
                    (*pairs.pairs.data.add(i)).data.assume_init(),
                )
            }
            cache::clear(pairs)
        }
    }
    #[unsafe(export_name = "_ZN36btCompoundCompoundCollisionAlgorithm22getAllContactManifoldsER20btAlignedObjectArrayIP20btPersistentManifoldE")]
    unsafe extern "C" fn list(p: &Double, dst: &mut List) {
        unsafe {
            super::list(&p.base, dst);
            let pairs = &(*p.pairs).pairs;
            for i in 0..pairs.len as usize {
                gather((*pairs.data.add(i)).data.assume_init(), dst)
            }
        }
    }
    #[unsafe(export_name = "_ZN36btCompoundCompoundCollisionAlgorithmC1ERK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS5_b")]
    pub(super) unsafe extern "C" fn init(p: *mut Double, ci: &Info, a: Body, b: Body, swap: bool) {
        unsafe {
            super::init(p.cast(), ci, a, b, swap);
            (*p).base.table = VIRTUALS;
            let pairs = new_array(1);
            cache::create(pairs);
            (*p).pairs = pairs;
            (&raw mut (*p).remove).write(Array::default());
            (*p).revision = [a, b].map(|x| (*(*x).shape.cast::<Compound>()).revision)
        }
    }
    #[unsafe(export_name = "_ZN36btCompoundCompoundCollisionAlgorithmC2ERK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS5_b")]
    unsafe extern "C" fn base(p: *mut Double, ci: &Info, a: Body, b: Body, s: bool) {
        unsafe { init(p, ci, a, b, s) }
    }
    #[unsafe(export_name = "_ZN36btCompoundCompoundCollisionAlgorithmD0Ev")]
    unsafe extern "C" fn dispose(p: *mut Double) {
        unsafe {
            destroy(p);
            bt_abi::delete(p.cast(), 184)
        }
    }
    #[unsafe(export_name = "_ZN36btCompoundCompoundCollisionAlgorithmD1Ev")]
    unsafe extern "C" fn destroy(p: *mut Double) {
        unsafe {
            remove(p);
            cache::destroy(&mut *(*p).pairs);
            release((*p).pairs.cast());
            (*p).remove.clear();
            super::destroy(p.cast())
        }
    }
    #[unsafe(export_name = "_ZN36btCompoundCompoundCollisionAlgorithmD2Ev")]
    unsafe extern "C" fn destroy_base(p: *mut Double) {
        unsafe { destroy(p) }
    }
    #[unsafe(export_name = "gCompoundCompoundChildShapePairCallback")]
    // SAFETY: the SDK slot contains a nullable C shape filter.
    static FILTER: Callback<Filter> = unsafe { Callback::new(None) };
    bt_class!("36btCompoundCompoundCollisionAlgorithm","28btCompoundCollisionAlgorithm";5,super::SLOTS;0=>destroy,1=>dispose,2=>process,3=>impact,4=>list);
}

pub(in super::super) unsafe fn create(
    mem: Raw,
    ci: &Info,
    a: Body,
    b: Body,
    swap: bool,
    both: bool,
) {
    unsafe {
        if both {
            double::init(mem.cast(), ci, a, b, swap)
        } else {
            init(mem.cast(), ci, a, b, swap)
        }
    }
}

// A checkpoint must visit both kinds of child storage without replacing
// the broadphase, allocator, or parent-owned collision algorithms.
#[cfg(feature = "game")]
pub(in super::super) mod checkpoint {
    use super::*;
    pub(in super::super::super) unsafe fn kind(p: Raw) -> u32 {
        let v = unsafe { *p.cast::<*const ()>() };
        if v == double::VIRTUALS {
            3
        } else if v == VIRTUALS {
            2
        } else {
            1
        }
    }
    pub(in super::super::super) unsafe fn discard(d: Raw, p: Raw) {
        unsafe { destroy_algorithm(d, p) }
    }
    pub(in super::super::super) unsafe fn children(p: Raw) -> (*mut Array<Raw>, bool) {
        let alg = p.cast::<Algorithm>();
        unsafe { (&raw mut (*alg).children, (*alg).swapped) }
    }
    pub(in super::super::super) unsafe fn cached_pairs(p: Raw) -> *mut cache::Cache {
        unsafe { (*p.cast::<Double>()).pairs }
    }
    pub(in super::super::super) unsafe fn child(
        parent: Body,
        i: i32,
        world: &mut std::mem::MaybeUninit<Transform>,
    ) -> Option<Wrapper> {
        unsafe {
            let compound = &*(*parent).shape.cast::<Compound>();
            let child = compound.list.get(i as usize)?;
            let pose = compose(&*(*parent).world.cast::<Transform>(), &child.transform);
            // The contact constructor expects the already composed
            // transform, without applying the child transform a second time.
            Some(wrap(parent, i, world.write(pose), false))
        }
    }
}
