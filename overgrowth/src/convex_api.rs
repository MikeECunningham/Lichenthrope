// Altered Rust translation of btConvexConvexAlgorithm, Bullet 2.89.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Object, Pointers, Raw, read},
    bullet_array::{Array, method},
    casts::api::sweep_pair,
    clipping::api as clipping,
    dynamics::{self, bodies::State},
    gjk::api::Detector,
    manifold::{
        self,
        algorithms::Info,
        api::{BREAKING, Manifold, Output, Wrapper},
        simplex::api::new_solver,
    },
    polyhedron::api::{self as hull, Hull},
    shapes::{api::sphere_shape, vector},
};
use super::*;
type Body = *const Wrapper;
type ResultPtr = *mut Output;
type Cache = *mut Manifold;
#[repr(C)]
struct Algorithm {
    table: *const (),
    dispatcher: Raw,
    depth: Raw,
    vertices: [Array<Vector>; 2],
    own: bool,
    manifold: Cache,
    low_detail: bool,
    iterations: i32,
    minimum: i32,
}
const _: () = assert!(size_of::<Algorithm>() == 120);

mod creator_base {
    use super::*;
    bt_meta!("30btCollisionAlgorithmCreateFunc");
}
pub(in super::super) mod factory {
    use super::*;
    #[repr(C)]
    pub(in super::super::super) struct Factory {
        table: *const (),
        swapped: bool,
        depth: Raw,
        pub iterations: i32,
        pub min: i32,
    }
    bt_class!("N23btConvexConvexAlgorithm10CreateFuncE","30btCollisionAlgorithmCreateFunc";3,[];0=>destroy,1=>dispose,2=>create);
    #[unsafe(export_name = "_ZN23btConvexConvexAlgorithm10CreateFuncC1EP30btConvexPenetrationDepthSolver")]
    pub(in super::super::super) unsafe extern "C" fn init(p: *mut Factory, depth: Raw) {
        unsafe {
            p.write(Factory {
                table: VIRTUALS,
                swapped: false,
                depth,
                iterations: 0,
                min: 3,
            })
        }
    }
    #[unsafe(export_name = "_ZN23btConvexConvexAlgorithm10CreateFuncC2EP30btConvexPenetrationDepthSolver")]
    unsafe extern "C" fn base(p: *mut Factory, depth: Raw) {
        unsafe { init(p, depth) }
    }
    #[unsafe(export_name = "_ZN23btConvexConvexAlgorithm10CreateFuncD0Ev")]
    unsafe extern "C" fn dispose(p: Raw) {
        unsafe { bt_abi::delete(p.cast(), 32) }
    }
    #[unsafe(export_name = "_ZN23btConvexConvexAlgorithm10CreateFuncD1Ev")]
    extern "C" fn destroy(_: Raw) {}
    #[unsafe(export_name = "_ZN23btConvexConvexAlgorithm10CreateFuncD2Ev")]
    extern "C" fn destroy_base(_: Raw) {}
    unsafe extern "C" fn create(f: &Factory, ci: &Info, a: Body, b: Body) -> Raw {
        unsafe {
            let p = method::<extern "C" fn(Raw, i32) -> Raw>(ci.dispatcher, 14)(ci.dispatcher, 120);
            super::init(
                p.cast(),
                ci.manifold,
                ci,
                a,
                b,
                f.depth,
                f.iterations,
                f.min,
            );
            p
        }
    }
}
struct Job {
    bodies: [Body; 2],
    shapes: [Object; 2],
    detector: Detector,
    out: ResultPtr,
    debug: Raw,
    vertices: *mut [Array<Vector>; 2],
    triangle: Array<Vector>,
}
impl Job {
    unsafe fn hull(&self, i: usize) -> &Hull {
        unsafe { &*read::<*const Hull>(self.shapes[i], 72) }
    }
}
unsafe fn emit(out: ResultPtr, n: &Vector, p: &Vector, d: f32) {
    unsafe {
        method::<extern "C" fn(ResultPtr, &Vector, &Vector, f32)>(out.cast(), 4)(out, n, p, d)
    }
}
extern "C" fn closest(
    ctx: Raw,
    a: &Transform,
    b: &Transform,
    d: f32,
    c: *const Correction,
    axis: *mut Axis,
) {
    unsafe {
        let j = &mut *ctx.cast::<Job>();
        let [a, b] = [a, b].map(|x| *ptr::from_ref(x).cast::<dynamics::Transform>());
        if let Some((n, x, depth)) = j.detector.limited(a, b, d, j.debug) {
            let mut hit = Hit {
                normal: Vector::new(n.xyz),
                point: Vector::new(x.xyz),
                depth,
            };
            if !c.is_null() {
                lich_convex_adjust(&*c, &mut hit);
                if !axis.is_null() {
                    axis.write(Axis {
                        normal: Vector::new(n.xyz),
                        depth: hit.depth,
                        found: true,
                    })
                }
            }
            emit(j.out, &Vector::new(n.xyz), &hit.point, hit.depth)
        }
        if c.is_null() {
            (*axis).normal = Vector::new(j.detector.axis.xyz)
        }
    }
}
extern "C" fn features(ctx: Raw, features: &TriangleFeatures) {
    unsafe {
        let j = &mut *ctx.cast::<Job>();
        let s = j.shapes[1].cast_mut();
        let poly = Hull::create();
        for i in 0..3 {
            j.triangle.push(features.world[i]);
            (*poly).vertices.push(read(s, 80 + 16 * ((i + 2) % 3)));
            (*poly).edges.push(vector(features.edges[i].0))
        }
        for (face, indices) in [[0, 1, 2], [0, 2, 1]].iter().enumerate() {
            hull::face(poly.cast(), indices.as_ptr(), 3, &features.planes[face]);
        }
        hull::init_bounds(poly);
        method::<extern "C" fn(Raw, *const Hull)>(s, 24)(s, poly);
        hull::dispose(poly)
    }
}
extern "C" fn axis(ctx: Raw, n: *mut Vector) -> bool {
    unsafe {
        let j = &*ctx.cast::<Job>();
        let [a, b] = j.bodies.map(|x| &*(*x).world.cast());
        clipping::find(j.hull(0), j.hull(1), a, b, n.cast(), j.out.cast())
    }
}
extern "C" fn clip(ctx: Raw, tri: bool, normal: &Vector, lo: f32, hi: f32) {
    unsafe {
        let j = &mut *ctx.cast::<Job>();
        let [a, b] = j.bodies.map(|x| &*(*x).world.cast());
        let [u, v] = &mut *j.vertices;
        let n = ptr::from_ref(normal).cast();
        let first = ptr::from_mut(u).cast();
        let second = ptr::from_mut(v).cast();
        if tri {
            v.len = 0;
            let triangle = (&raw mut j.triangle).cast();
            clipping::face(n, j.hull(0), a, triangle, second, lo, hi, j.out.cast())
        } else {
            u.len = 0;
            clipping::hulls(
                n,
                j.hull(0),
                j.hull(1),
                a,
                b,
                lo,
                hi,
                first,
                second,
                j.out.cast(),
            )
        }
    }
}
extern "C" fn count(ctx: Raw) -> i32 {
    unsafe { (*(*(*ctx.cast::<Job>()).out).manifold).count }
}
extern "C" fn radii(ctx: Raw, a: *mut f32, b: *mut f32) -> f32 {
    unsafe {
        let [d, e] = (*ctx.cast::<Job>())
            .shapes
            .map(|s| method::<extern "C" fn(Object) -> f32>(s, 4)(s));
        a.write(d);
        b.write(e);
        BREAKING.get()
    }
}
extern "C" fn refresh(ctx: Raw) {
    unsafe { (*(*ctx.cast::<Job>()).out).refresh() }
}
static API: Api = Api {
    closest,
    features,
    separating_axis: axis,
    clip,
    count,
    radii,
    refresh,
};

unsafe fn fast_pair(
    bodies: [Body; 2],
    shapes: [Object; 2],
    kinds: [i32; 2],
    m: Cache,
    out: ResultPtr,
) {
    unsafe {
        let [a, b] = [0, 1].map(|i| {
            let s = shapes[i];
            let (up, half_height, radius) = if kinds[i] == 10 {
                let u = read::<i32>(s, 68) as usize;
                (u, read(s, 44 + 4 * u), read(s, 44 + 4 * ((u + 2) % 3)))
            } else {
                (1, 0., read::<f32>(s, 44) * read::<f32>(s, 28))
            };
            let t = &*(*bodies[i]).world.cast::<Transform>();
            let [x, y, z] = t.rows.map(|r| r.0[up]);
            let [a, b, c] = t.origin.0;
            manifold::Capsule {
                center: manifold::V::new(a, b, c),
                axis: manifold::V::new(x, y, z),
                half_height,
                radius,
            }
        });
        let mut hit = MaybeUninit::uninit();
        if manifold::lich_manifold_capsules(
            &a,
            &b,
            (*m).breaking + (*out).threshold,
            hit.as_mut_ptr(),
        ) {
            let h = &*hit.as_ptr().cast::<Hit>();
            emit(out, &h.normal, &h.point, h.depth)
        }
        (*out).refresh()
    }
}
#[unsafe(export_name = "_ZN23btConvexConvexAlgorithm16processCollisionEPK24btCollisionObjectWrapperS2_RK16btDispatcherInfoP16btManifoldResult")]
unsafe extern "C" fn process(p: *mut Algorithm, a: Body, b: Body, info: Object, out: ResultPtr) {
    unsafe {
        if (*p).manifold.is_null() {
            let d = (*p).dispatcher;
            (*p).manifold = method::<extern "C" fn(Raw, *const State, *const State) -> Cache>(d, 3)(
                d,
                (*a).body,
                (*b).body,
            );
            (*p).own = true;
        }
        let m = (*p).manifold;
        (*out).manifold = m;
        let bodies = [a, b];
        let shapes = bodies.map(|x| (*x).shape);
        let kinds = shapes.map(|x| read::<i32>(x, 8));
        if matches!(kinds, [10, 10 | 8] | [8, 10]) {
            return fast_pair(bodies, shapes, kinds, m, out);
        }
        let [x, y] = shapes;
        let mut simplex = new_solver();
        let mut job = Job {
            bodies,
            shapes,
            detector: Detector::new(x, y, &raw mut simplex, (*p).depth),
            out,
            debug: read(info, 24),
            vertices: &raw mut (*p).vertices,
            triangle: Array::default(),
        };
        let poly = kinds.iter().all(|k| *k < 7);
        let [hull_a, hull_b] = shapes.map(|s| poly && !read::<Object>(s, 72).is_null());
        let [margin_a, margin_b] = shapes.map(|s| method::<extern "C" fn(Object) -> f32>(s, 12)(s));
        let query = Query {
            a: (*a).world.cast(),
            b: (*b).world.cast(),
            triangle: if poly && kinds[1] == 1 {
                y.byte_add(80).cast()
            } else {
                ptr::null()
            },
            margin_a,
            margin_b,
            breaking: (*m).breaking,
            closest: (*out).threshold,
            iterations: (*p).iterations,
            minimum: (*p).minimum,
            owned: (*p).own,
            sat: read(info, 32),
            hull_a,
            hull_b,
            box_a: kinds[0] == 0,
            box_b: kinds[1] == 0,
        };
        query.solve((&raw mut job).cast(), &API);
        job.triangle.clear()
    }
}
#[unsafe(export_name = "_ZN23btConvexConvexAlgorithm19setLowLevelOfDetailEb")]
unsafe extern "C" fn detail(p: *mut Algorithm, v: bool) {
    unsafe { (*p).low_detail = v }
}
type Bodies = [*mut State; 2];
extern "C" fn cast(ctx: Raw, sphere_a: bool, d: *mut f32) -> bool {
    unsafe {
        let [a, b] = *ctx.cast::<Bodies>();
        let mut sphere = MaybeUninit::<[u64; 9]>::uninit();
        sphere_shape(
            sphere.as_mut_ptr().cast(),
            (*if sphere_a { a } else { b }).radius,
        );
        let mut shapes = [a, b].map(|p| (*p).shape.cast_const());
        shapes[(!sphere_a) as usize] = sphere.as_ptr().cast();
        let frames = [
            &raw const (*a).world,
            &raw const (*a).previous,
            &raw const (*b).world,
            &raw const (*b).previous,
        ]
        .map(|t| &*t.cast());
        if let Some((v, _, _)) = sweep_pair(shapes, frames, 1e18, 0., true) {
            d.write(v);
            true
        } else {
            false
        }
    }
}
extern "C" fn fraction(ctx: Raw, b: bool) -> f32 {
    unsafe { (*(*ctx.cast::<Bodies>())[b as usize]).hit }
}
extern "C" fn update(ctx: Raw, b: bool, x: f32) {
    unsafe { (*(*ctx.cast::<Bodies>())[b as usize]).hit = x }
}
static CAST: CastApi = CastApi {
    cast,
    fraction,
    update,
};
#[unsafe(export_name = "_ZN23btConvexConvexAlgorithm21calculateTimeOfImpactEP17btCollisionObjectS1_RK16btDispatcherInfoP16btManifoldResult")]
unsafe extern "C" fn impact(
    _p: *const Algorithm,
    a: *mut State,
    b: *mut State,
    _: Object,
    _: ResultPtr,
) -> f32 {
    unsafe {
        let mut bodies = [a, b];
        let [x, y] = bodies.map(|s| Motion {
            from: Vector::new((*s).world.origin.xyz),
            to: Vector::new((*s).previous.origin.xyz),
            threshold: (*s).motion_limit * (*s).motion_limit,
        });
        lich_convex_time(
            (&raw mut bodies).cast(),
            &CAST,
            &x,
            &y,
            DISABLED.load(crate::physics::tuning::ORDER),
        )
    }
}
#[unsafe(export_name = "_ZN23btConvexConvexAlgorithmC1EP20btPersistentManifoldRK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS7_P30btConvexPenetrationDepthSolverii")]
unsafe extern "C" fn init(
    p: *mut Algorithm,
    m: Cache,
    ci: &Info,
    _: Body,
    _: Body,
    depth: Raw,
    iterations: i32,
    minimum: i32,
) {
    unsafe {
        p.write(Algorithm {
            table: VIRTUALS,
            dispatcher: ci.dispatcher,
            depth,
            vertices: Default::default(),
            own: false,
            manifold: m,
            low_detail: false,
            iterations,
            minimum,
        })
    }
}
#[unsafe(export_name = "_ZN23btConvexConvexAlgorithmC2EP20btPersistentManifoldRK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS7_P30btConvexPenetrationDepthSolverii")]
unsafe extern "C" fn base(
    p: *mut Algorithm,
    m: Cache,
    ci: &Info,
    a: Body,
    b: Body,
    d: Raw,
    n: i32,
    mn: i32,
) {
    unsafe { init(p, m, ci, a, b, d, n, mn) }
}
#[unsafe(export_name = "_ZN23btConvexConvexAlgorithmD0Ev")]
unsafe extern "C" fn dispose(p: *mut Algorithm) {
    unsafe {
        destroy(p);
        bt_abi::delete(p.cast(), 120)
    }
}
#[unsafe(export_name = "_ZN23btConvexConvexAlgorithmD1Ev")]
unsafe extern "C" fn destroy(p: *mut Algorithm) {
    unsafe {
        if (*p).own && !(*p).manifold.is_null() {
            let d = (*p).dispatcher;
            method::<extern "C" fn(Raw, Cache)>(d, 4)(d, (*p).manifold)
        }
        (*p).vertices[1].clear();
        (*p).vertices[0].clear()
    }
}
#[unsafe(export_name = "_ZN23btConvexConvexAlgorithmD2Ev")]
unsafe extern "C" fn destroy_base(p: *mut Algorithm) {
    unsafe { destroy(p) }
}
#[unsafe(export_name = "disableCcd")]
static DISABLED: crate::physics::tuning::AtomicBool =
    crate::physics::tuning::AtomicBool::new(false);
unsafe extern "C" fn list(p: &Algorithm, dst: &mut Array<Cache>) {
    if p.own && !p.manifold.is_null() {
        unsafe { dst.push(p.manifold) }
    }
}
bt_class!("23btConvexConvexAlgorithm","30btActivatingCollisionAlgorithm";5,[];0=>destroy,1=>dispose,2=>process,3=>impact,4=>list);

#[cfg(feature = "game")]
pub(in super::super) unsafe fn contact_slot(
    p: Raw,
) -> Option<(*mut bool, *mut *mut Manifold, bool)> {
    unsafe {
        if p.cast::<*const ()>().read() != VIRTUALS {
            return None;
        }
        let alg = p.cast::<Algorithm>();
        Some((&raw mut (*alg).own, &raw mut (*alg).manifold, false))
    }
}
