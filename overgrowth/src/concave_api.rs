// Altered Rust port of Bullet 2.89 btConvexConcaveCollisionAlgorithm.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Object, Pointers, Raw, read},
    bullet_array::{Array, method},
    casts::api::sweep_pair,
    dynamics::bodies::State,
    manifold::{
        algorithms::Info,
        api::{Manifold, Output, Wrapper},
    },
    sdf,
    shapes::{
        api::{sphere_shape, triangle_shape},
        vector,
    },
};
use super::*;
use std::ptr::{null, null_mut};
type Body = *const Wrapper;
type Query = *mut Output;
type Cache = *mut Manifold;
#[repr(C)]
struct Callback {
    table: *const (),
    bounds: Bounds<Vector>,
    convex: Body,
    mesh: Body,
    out: Query,
    dispatcher: Raw,
    info: Object,
    margin: f32,
    count: i32,
    manifold: Cache,
}
#[repr(C)]
struct Algorithm {
    table: *const (),
    dispatcher: Raw,
    callback: Callback,
    swapped: bool,
}
const _: () = assert!(size_of::<Callback>() == 96 && size_of::<Algorithm>() == 120);
unsafe fn walk(shape: Object, callback: Raw, bounds: &Bounds<Vector>) {
    unsafe {
        method::<extern "C" fn(Object, Raw, &Vector, &Vector)>(shape, 16)(
            shape,
            callback,
            &bounds.min,
            &bounds.max,
        )
    }
}
extern "C" fn bounds(shape: Object, t: &Transform, b: *mut Bounds<Vector>) {
    unsafe {
        method::<extern "C" fn(Object, &Transform, *mut Vector, *mut Vector)>(shape, 2)(
            shape,
            t,
            &raw mut (*b).min,
            &raw mut (*b).max,
        )
    }
}
mod triangles {
    use super::*;
    bt_class!("24btConvexTriangleCallback","18btTriangleCallback";3,[];0=>destroy,1=>dispose,2=>process);
    #[unsafe(export_name = "_ZN24btConvexTriangleCallback10clearCacheEv")]
    pub(super) unsafe extern "C" fn clear(p: *mut Callback) {
        unsafe {
            let d = (*p).dispatcher;
            method::<extern "C" fn(Raw, Cache)>(d, 5)(d, (*p).manifold)
        }
    }
    #[unsafe(export_name = "_ZN24btConvexTriangleCallback15processTriangleEP9btVector3ii")]
    unsafe extern "C" fn process(p: *mut Callback, vertices: &[Vector; 3], part: i32, index: i32) {
        unsafe {
            let out = (*p).out;
            let a = (*p).convex;
            let b = (*p).mesh;
            let task = lich_mesh_triangle_task(
                vertices,
                &(*p).bounds.min,
                &(*p).bounds.max,
                (*out).threshold,
            );
            if task == 0 || read::<i32>((*a).shape, 8) >= 20 {
                return;
            }
            let mut tri = MaybeUninit::<[u64; 16]>::uninit();
            triangle_shape(
                tri.as_mut_ptr().cast(),
                vertices.as_ptr().cast(),
                (*p).margin,
            );
            let body = Wrapper {
                parent: b,
                shape: tri.as_ptr().cast(),
                body: (*b).body,
                world: (*b).world,
                pre_transform: null(),
                part,
                index,
            };
            let d = (*p).dispatcher;
            let find = method::<extern "C" fn(Raw, Body, Body, Cache, i32) -> Raw>(d, 2);
            let algo = find(
                d,
                a,
                &body,
                if task == 2 { null_mut() } else { (*p).manifold },
                task,
            );
            let slot = usize::from((*(*out).bodies[0]).body != (*b).body);
            let previous = (*out).bodies[slot];
            (*out).bodies[slot] = &body;
            method::<extern "C" fn(Query, i32, i32)>(out.cast(), slot + 2)(out, part, index);
            method::<extern "C" fn(Raw, Body, Body, Object, Query)>(algo, 2)(
                algo,
                a,
                &body,
                (*p).info,
                out,
            );
            let slot = usize::from((*(*out).bodies[0]).body != (*b).body);
            (*out).bodies[slot] = previous;
            method::<extern "C" fn(Raw)>(algo, 0)(algo);
            method::<extern "C" fn(Raw, Raw)>(d, 15)(d, algo);
            method::<extern "C" fn(Raw)>(tri.as_ptr().cast(), 0)(tri.as_mut_ptr().cast())
        }
    }
    #[unsafe(export_name = "_ZN24btConvexTriangleCallback22setTimeStepAndCountersEfRK16btDispatcherInfoPK24btCollisionObjectWrapperS5_P16btManifoldResult")]
    pub(super) unsafe extern "C" fn prepare(
        p: *mut Callback,
        margin: f32,
        info: Object,
        a: Body,
        b: Body,
        out: Query,
    ) {
        unsafe {
            (*p).convex = a;
            (*p).mesh = b;
            (*p).out = out;
            (*p).info = info;
            (*p).margin = margin;
            lich_mesh_convex_bounds(
                &*(*a).world.cast(),
                &*(*b).world.cast(),
                (*a).shape,
                bounds,
                margin,
                (*out).threshold,
                &raw mut (*p).bounds,
            )
        }
    }
    #[unsafe(export_name = "_ZN24btConvexTriangleCallbackC1EP12btDispatcherPK24btCollisionObjectWrapperS4_b")]
    pub(super) unsafe extern "C" fn init(p: *mut Callback, d: Raw, a: Body, b: Body, swap: bool) {
        unsafe {
            p.write_bytes(0, 1);
            let [x, y] = if swap { [b, a] } else { [a, b] };
            (*p).table = VIRTUALS;
            (*p).dispatcher = d;
            (*p).convex = x;
            (*p).mesh = y;
            (*p).manifold = method::<extern "C" fn(Raw, *const State, *const State) -> Cache>(d, 3)(
                d,
                (*x).body,
                (*y).body,
            );
            clear(p)
        }
    }
    #[unsafe(export_name = "_ZN24btConvexTriangleCallbackC2EP12btDispatcherPK24btCollisionObjectWrapperS4_b")]
    unsafe extern "C" fn base(p: *mut Callback, d: Raw, a: Body, b: Body, s: bool) {
        unsafe { init(p, d, a, b, s) }
    }
    #[unsafe(export_name = "_ZN24btConvexTriangleCallbackD0Ev")]
    unsafe extern "C" fn dispose(p: *mut Callback) {
        unsafe {
            destroy(p);
            bt_abi::delete(p.cast(), 96)
        }
    }
    #[unsafe(export_name = "_ZN24btConvexTriangleCallbackD1Ev")]
    pub(super) unsafe extern "C" fn destroy(p: *mut Callback) {
        unsafe {
            clear(p);
            let d = (*p).dispatcher;
            method::<extern "C" fn(Raw, Cache)>(d, 4)(d, (*p).manifold)
        }
    }
    #[unsafe(export_name = "_ZN24btConvexTriangleCallbackD2Ev")]
    unsafe extern "C" fn destroy_base(p: *mut Callback) {
        unsafe { destroy(p) }
    }
}

struct Pair {
    a: Body,
    b: Body,
    callback: *mut Callback,
    info: Object,
    out: Query,
}
extern "C" fn start(ctx: Raw, sdf: bool) {
    unsafe {
        let p = &*ctx.cast::<Pair>();
        let m = (*p.callback).manifold;
        (*p.out).manifold = m;
        if !sdf {
            let s = (*p.b).shape;
            triangles::prepare(
                p.callback,
                method::<extern "C" fn(Object) -> f32>(s, 12)(s),
                p.info,
                p.a,
                p.b,
                p.out,
            );
            (*m).bodies = [p.a, p.b].map(|x| (*x).body.cast_mut().cast())
        }
    }
}
extern "C" fn visit(ctx: Raw) {
    unsafe {
        let p = &*ctx.cast::<Pair>();
        let b = (*p.callback).bounds;
        walk((*p.b).shape, p.callback.cast(), &b)
    }
}
extern "C" fn finish(ctx: Raw, sdf: bool) {
    unsafe {
        let p = &*ctx.cast::<Pair>();
        (*p.out).refresh();
        if !sdf {
            (*p.callback).convex = null();
            (*p.callback).mesh = null()
        }
    }
}
extern "C" fn sample(ctx: Raw, x: &Vector, d: *mut f32, n: *mut Vector) -> bool {
    unsafe { sdf::abi::query((*(*ctx.cast::<Pair>()).b).shape.cast_mut(), x, d, n) }
}
extern "C" fn submit(ctx: Raw, n: &Vector, x: &Vector, d: f32) {
    unsafe {
        let out = (*ctx.cast::<Pair>()).out;
        method::<extern "C" fn(Query, &Vector, &Vector, f32)>(out.cast(), 4)(out, n, x, d)
    }
}
static API: PairApi = PairApi {
    prepare: start,
    triangles: visit,
    finish,
    sample,
    submit,
};

#[unsafe(export_name = "_ZN33btConvexConcaveCollisionAlgorithm10clearCacheEv")]
unsafe extern "C" fn clear(p: *mut Algorithm) {
    unsafe { triangles::clear(&raw mut (*p).callback) }
}
#[unsafe(export_name = "_ZN33btConvexConcaveCollisionAlgorithm16processCollisionEPK24btCollisionObjectWrapperS2_RK16btDispatcherInfoP16btManifoldResult")]
unsafe extern "C" fn process(p: *mut Algorithm, a: Body, b: Body, info: Object, out: Query) {
    unsafe {
        let [a, b] = if (*p).swapped { [b, a] } else { [a, b] };
        let mut pair = Pair {
            a,
            b,
            callback: &raw mut (*p).callback,
            info,
            out,
        };
        let s = (*a).shape;
        let kind = read::<i32>(s, 8);
        let other = read::<i32>((*b).shape, 8);
        if !(21..30).contains(&other) || kind >= 20 {
            return;
        }
        let sdf = other == 29;
        let sphere = sdf && kind == 8;
        let mut points = Vec::new();
        if sdf && kind < 7 {
            let count = method::<extern "C" fn(Object) -> i32>(s, 25);
            let vertex = method::<extern "C" fn(Object, i32, *mut Vector)>(s, 28);
            for i in 0..count(s) {
                let mut v = MaybeUninit::uninit();
                vertex(s, i, v.as_mut_ptr());
                points.push(v.assume_init())
            }
        }
        let radius = if sphere {
            points.push(vector([0.; 3]));
            read::<f32>(s, 44) * read::<f32>(s, 28)
        } else {
            0.
        };
        lich_mesh_collide(
            (&raw mut pair).cast(),
            &API,
            (*a).world.cast(),
            (*b).world.cast(),
            sdf,
            points.as_ptr(),
            points.len() as i32,
            sphere,
            radius,
        )
    }
}
#[repr(C)]
struct Sweep {
    table: *const (),
    motion: *mut Motion,
}
extern "C" fn noop(_: Raw) {}
unsafe extern "C" fn sweep(cb: &Sweep, v: *const Vector, _: i32, _: i32) {
    unsafe {
        let motion = &mut *cb.motion;
        let mut sphere = MaybeUninit::<[u64; 9]>::uninit();
        let mut tri = MaybeUninit::<[u64; 16]>::uninit();
        sphere_shape(sphere.as_mut_ptr().cast(), motion.radius);
        triangle_shape(tri.as_mut_ptr().cast(), v.cast(), 0.04);
        let id = Transform {
            rows: [
                vector([1., 0., 0.]),
                vector([0., 1., 0.]),
                vector([0., 0., 1.]),
            ],
            origin: vector([0.; 3]),
        };
        if let Some((d, _, _)) = sweep_pair(
            [sphere.as_ptr().cast(), tri.as_ptr().cast()],
            [&motion.from, &motion.to, &id, &id],
            motion.fraction,
            0.,
            false,
        ) {
            motion.fraction = lich_mesh_fraction(motion.fraction, d)
        }
    }
}
static SWEEP: Pointers<3> = Pointers([noop as *const (), noop as *const (), sweep as *const ()]);
#[unsafe(export_name = "_ZN33btConvexConcaveCollisionAlgorithm21calculateTimeOfImpactEP17btCollisionObjectS1_RK16btDispatcherInfoP16btManifoldResult")]
unsafe extern "C" fn impact(
    p: &Algorithm,
    a: *mut State,
    b: *mut State,
    _: Object,
    _: Query,
) -> f32 {
    unsafe {
        let [a, b] = if p.swapped { [b, a] } else { [a, b] };
        let s = (*b).shape;
        if !(21..30).contains(&read::<i32>(s, 8)) {
            return 1.;
        }
        let mut motion = MaybeUninit::uninit();
        let limit = (*a).motion_limit;
        if !lich_mesh_motion(
            &*(&raw const (*a).world).cast(),
            &*(&raw const (*a).previous).cast(),
            &*(&raw const (*b).world).cast(),
            limit * limit,
            (*a).radius,
            (*a).hit,
            motion.as_mut_ptr(),
        ) {
            return 1.;
        }
        let mut motion = motion.assume_init();
        let mut sweep = Sweep {
            table: SWEEP.0.as_ptr().cast(),
            motion: &raw mut motion,
        };
        let region = motion.bounds;
        walk(s, (&raw mut sweep).cast(), &region);
        if motion.fraction < (*a).hit {
            (*a).hit = motion.fraction;
            return motion.fraction;
        }
    }
    1.
}
#[unsafe(export_name = "_ZN33btConvexConcaveCollisionAlgorithm22getAllContactManifoldsER20btAlignedObjectArrayIP20btPersistentManifoldE")]
unsafe extern "C" fn list(p: &Algorithm, dst: &mut Array<Cache>) {
    if !p.callback.manifold.is_null() {
        unsafe { dst.push(p.callback.manifold) }
    }
}
#[unsafe(export_name = "_ZN33btConvexConcaveCollisionAlgorithmC1ERK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS5_b")]
unsafe extern "C" fn init(p: *mut Algorithm, ci: &Info, a: Body, b: Body, swap: bool) {
    unsafe {
        (*p).table = VIRTUALS;
        (*p).dispatcher = ci.dispatcher;
        triangles::init(&raw mut (*p).callback, ci.dispatcher, a, b, swap);
        (*p).swapped = swap
    }
}
#[unsafe(export_name = "_ZN33btConvexConcaveCollisionAlgorithmC2ERK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS5_b")]
unsafe extern "C" fn base(p: *mut Algorithm, ci: &Info, a: Body, b: Body, swap: bool) {
    unsafe { init(p, ci, a, b, swap) }
}
#[unsafe(export_name = "_ZN33btConvexConcaveCollisionAlgorithmD0Ev")]
unsafe extern "C" fn dispose(p: *mut Algorithm) {
    unsafe {
        destroy(p);
        bt_abi::delete(p.cast(), 120)
    }
}
#[unsafe(export_name = "_ZN33btConvexConcaveCollisionAlgorithmD1Ev")]
unsafe extern "C" fn destroy(p: *mut Algorithm) {
    unsafe { triangles::destroy(&raw mut (*p).callback) }
}
#[unsafe(export_name = "_ZN33btConvexConcaveCollisionAlgorithmD2Ev")]
unsafe extern "C" fn destroy_base(p: *mut Algorithm) {
    unsafe { destroy(p) }
}
bt_class!("33btConvexConcaveCollisionAlgorithm","30btActivatingCollisionAlgorithm";5,[];0=>destroy,1=>dispose,2=>process,3=>impact,4=>list);

pub(in super::super) unsafe fn create(mem: Raw, ci: &Info, a: Body, b: Body, swap: bool) {
    unsafe { init(mem.cast(), ci, a, b, swap) }
}
