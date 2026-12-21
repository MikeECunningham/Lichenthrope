// Altered Rust port of Bullet 2.89 narrow-phase collision algorithms.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Object, Pointers, Raw, read},
    bullet_array::{Array, method},
    simple_pairs::{DiscretePair, lich_pair_acquire, lich_pair_process, lich_pair_release},
};
use super::api::{Manifold, Output, Wrapper};
use super::*;
type Body = *const Wrapper;
type CachePtr = *mut Manifold;
type ResultPtr = *mut Output;
#[repr(C)]
pub(in super::super) struct Info {
    pub dispatcher: Raw,
    pub manifold: CachePtr,
}
#[repr(C)]
pub(in super::super) struct Algorithm {
    pub table: *const (),
    pub dispatcher: Raw,
    pub own: bool,
    pub manifold: CachePtr,
}
extern "C" fn needs(d: Raw, a: Object, b: Object) -> bool {
    unsafe { method::<extern "C" fn(Raw, Object, Object) -> bool>(d, 6)(d, a, b) }
}
extern "C" fn acquire(d: Raw, a: Object, b: Object) -> Raw {
    unsafe { method::<extern "C" fn(Raw, Object, Object) -> Raw>(d, 3)(d, a, b) }
}
extern "C" fn release(d: Raw, m: Raw) {
    unsafe { method::<extern "C" fn(Raw, Raw)>(d, 4)(d, m) }
}
impl Algorithm {
    unsafe fn new(
        table: *const (),
        m: CachePtr,
        ci: &Info,
        a: Body,
        b: Body,
        filter: bool,
    ) -> Self {
        let mut own = false;
        let [a, b] = if m.is_null() {
            [a, b].map(|w| unsafe { (*w).body.cast() })
        } else {
            [ptr::null(); 2]
        };
        let manifold = lich_pair_acquire(
            m.cast(),
            ci.dispatcher,
            a,
            b,
            filter.then_some(needs),
            acquire,
            &mut own,
        );
        Algorithm {
            table,
            dispatcher: ci.dispatcher,
            own,
            manifold: manifold.cast(),
        }
    }
    fn clear(&self) {
        lich_pair_release(self.dispatcher, self.manifold.cast(), self.own, release)
    }
}
unsafe extern "C" fn list(this: &Algorithm, dst: &mut Array<CachePtr>) {
    if this.own && !this.manifold.is_null() {
        unsafe { dst.push(this.manifold) }
    }
}
extern "C" fn toi(_: Raw, _: Raw, _: Raw, _: Object, _: ResultPtr) -> f32 {
    1.
}
unsafe fn submit(out: Raw, hit: &Hit) {
    unsafe {
        method::<extern "C" fn(Raw, &V, &V, f32)>(out, 4)(out, &hit.normal, &hit.point, hit.depth)
    }
}
unsafe fn radius(s: Object) -> f32 {
    unsafe { read::<f32>(s, 44) * read::<f32>(s, 28) }
}
#[repr(C)]
struct Detector {
    table: *const (),
    shapes: [Object; 2],
}
#[repr(C)]
struct TrianglePair {
    detector: Detector,
    threshold: f32,
}
extern "C" fn empty(_: Raw) {}
unsafe extern "C" fn delete<const N: usize>(p: Raw) {
    unsafe { bt_abi::delete(p.cast(), N) }
}
#[unsafe(export_name = "_Z18SegmentSqrDistanceRK9btVector3S1_S1_RS_")]
unsafe extern "C" fn segment_dist(a: &V, b: &V, c: &V, p: *mut V) -> f32 {
    unsafe { lich_manifold_segment(a, b, c, p) }
}
#[unsafe(export_name = "_ZN22SphereTriangleDetector12facecontainsERK9btVector3PS1_RS0_")]
extern "C" fn contains(_: Raw, p: &V, v: &[V; 3], n: &V) -> bool {
    lich_manifold_contains(v, n, p)
}
#[unsafe(export_name = "_ZN22SphereTriangleDetector15pointInTriangleEPK9btVector3RS1_PS0_")]
extern "C" fn point_in(_: Raw, v: &[V; 3], n: &V, p: &V) -> bool {
    lich_manifold_contains(v, n, p)
}
mod sphere_face {
    use super::*;
    bt_class!("22SphereTriangleDetector","36btDiscreteCollisionDetectorInterface";3,[];0=>empty,1=>delete::<32>,2=>closest);
    #[unsafe(export_name = "_ZN22SphereTriangleDetector16getClosestPointsERKN36btDiscreteCollisionDetectorInterface17ClosestPointInputERNS0_6ResultEP12btIDebugDrawb")]
    unsafe extern "C" fn closest(
        p: &TrianglePair,
        transforms: &[Transform; 2],
        out: Raw,
        _: Raw,
        swap: bool,
    ) {
        unsafe {
            detect(
                p.detector.shapes,
                &transforms[0],
                &transforms[1],
                p.threshold,
                swap,
                out,
            )
        }
    }
    pub(super) unsafe fn detect(
        [sphere, tri]: [Object; 2],
        a: &Transform,
        b: &Transform,
        threshold: f32,
        swap: bool,
        out: Raw,
    ) {
        unsafe {
            let mut hit = MaybeUninit::uninit();
            if lich_manifold_triangle_world(
                &a.origin,
                b,
                &*tri.byte_add(80).cast(),
                radius(sphere),
                threshold,
                swap,
                hit.as_mut_ptr(),
            ) {
                submit(out, hit.assume_init_ref())
            }
        }
    }
    #[unsafe(export_name = "_ZN22SphereTriangleDetector7collideERK9btVector3RS0_S3_RfS4_f")]
    unsafe extern "C" fn collide(
        p: &TrianglePair,
        center: &V,
        q: *mut V,
        n: *mut V,
        d: *mut f32,
        _: *mut f32,
        threshold: f32,
    ) -> bool {
        unsafe {
            let [sphere, tri] = p.detector.shapes;
            if let Some(hit) = triangle(
                *center,
                &*tri.byte_add(80).cast(),
                radius(sphere),
                threshold,
            ) {
                q.write(hit.point);
                n.write(hit.normal);
                d.write(hit.depth);
                true
            } else {
                false
            }
        }
    }
    #[unsafe(export_name = "_ZN22SphereTriangleDetectorC1EP13btSphereShapeP15btTriangleShapef")]
    unsafe extern "C" fn init(p: *mut TrianglePair, a: Object, b: Object, threshold: f32) {
        unsafe {
            p.write(TrianglePair {
                detector: Detector {
                    table: VIRTUALS,
                    shapes: [a, b],
                },
                threshold,
            })
        }
    }
    #[unsafe(export_name = "_ZN22SphereTriangleDetectorC2EP13btSphereShapeP15btTriangleShapef")]
    unsafe extern "C" fn base(p: *mut TrianglePair, a: Object, b: Object, t: f32) {
        unsafe { init(p, a, b, t) }
    }
}
mod box_face {
    use super::*;
    bt_class!("16btBoxBoxDetector","36btDiscreteCollisionDetectorInterface";3,[];0=>empty,1=>delete::<24>,2=>closest);
    #[unsafe(export_name = "_Z11cullPoints2iPfiiPi")]
    unsafe extern "C" fn cull(n: i32, xy: *const [f32; 2], m: i32, i: i32, out: *mut i32) {
        unsafe { boxes::lich_box_cull(n, xy, m, i, out) }
    }
    #[unsafe(export_name = "_Z20dLineClosestApproachRK9btVector3S1_S1_S1_PfS2_")]
    unsafe extern "C" fn lines(a: &V, u: &V, b: &V, v: &V, x: *mut f32, y: *mut f32) {
        unsafe { boxes::lich_box_lines(a, u, b, v, x, y) }
    }
    #[unsafe(export_name = "_Z8dBoxBox2RK9btVector3PKfS1_S1_S3_S1_RS_PfPiiP12dContactGeomiRN36btDiscreteCollisionDetectorInterface6ResultE")]
    unsafe extern "C" fn contacts(
        a: &V,
        ra: &[V; 3],
        sa: &V,
        b: &V,
        rb: &[V; 3],
        sb: &V,
        n: *mut V,
        d: *mut f32,
        code: *mut i32,
        limit: i32,
        _: Raw,
        _: i32,
        out: Raw,
    ) -> i32 {
        unsafe {
            let mut c = MaybeUninit::uninit();
            let len = boxes::lich_manifold_boxes(a, ra, sa, b, rb, sb, limit, c.as_mut_ptr());
            let c = c.assume_init();
            if c.code != 0 {
                n.write(c.normal);
                d.write(c.depth)
            }
            for hit in &c.hits[..len as usize] {
                submit(out, hit)
            }
            if len > 0 {
                code.write(c.code)
            }
            len
        }
    }
    pub(super) unsafe fn detect(shapes: [Object; 2], a: &Transform, b: &Transform, out: Raw) {
        unsafe {
            let [sa, sb] = shapes.map(|s| {
                let m = method::<extern "C" fn(Object) -> f32>(s, 12)(s);
                (read::<V>(s, 44) + V::new(m, m, m)) * 2.
            });
            let mut n = V::X;
            contacts(
                &a.origin,
                &a.rows,
                &sa,
                &b.origin,
                &b.rows,
                &sb,
                &mut n,
                &mut 0.,
                &mut 0,
                4,
                ptr::null_mut(),
                0,
                out,
            );
        }
    }
    #[unsafe(export_name = "_ZN16btBoxBoxDetector16getClosestPointsERKN36btDiscreteCollisionDetectorInterface17ClosestPointInputERNS0_6ResultEP12btIDebugDrawb")]
    unsafe extern "C" fn closest(p: &Detector, t: &[Transform; 2], out: Raw, _: Raw, _: bool) {
        unsafe { detect(p.shapes, &t[0], &t[1], out) }
    }
    #[unsafe(export_name = "_ZN16btBoxBoxDetectorC1EPK10btBoxShapeS2_")]
    unsafe extern "C" fn init(p: *mut Detector, a: Object, b: Object) {
        unsafe {
            p.write(Detector {
                table: VIRTUALS,
                shapes: [a, b],
            })
        }
    }
    #[unsafe(export_name = "_ZN16btBoxBoxDetectorC2EPK10btBoxShapeS2_")]
    unsafe extern "C" fn base(p: *mut Detector, a: Object, b: Object) {
        unsafe { init(p, a, b) }
    }
}
extern "C" fn bind(out: Raw, m: Raw) {
    unsafe { (*out.cast::<Output>()).manifold = m.cast() }
}
extern "C" fn refresh(out: Raw) {
    unsafe { (*out.cast::<Output>()).refresh() }
}
extern "C" fn detect<const TRI: bool>(
    a: Object,
    b: Object,
    out: Raw,
    _: Raw,
    _: f32,
    t: f32,
    swap: bool,
) {
    unsafe {
        let [x, y] = [a, b].map(|w| &*w.cast::<Wrapper>());
        let shapes = [x.shape, y.shape];
        if TRI {
            sphere_face::detect(shapes, &*x.world, &*y.world, t, swap, out)
        } else {
            box_face::detect(shapes, &*x.world, &*y.world, out)
        }
    }
}
unsafe fn discrete<const TRI: bool>(
    p: &Algorithm,
    a: Body,
    b: Body,
    swap: bool,
    info: Object,
    out: ResultPtr,
) {
    unsafe {
        let m = p.manifold;
        if m.is_null() {
            return;
        }
        let pair = DiscretePair {
            manifold: m.cast(),
            result: out.cast(),
            bodies: [a.cast(), b.cast()],
            debug: read(info, 24),
            breaking: if TRI { (*m).breaking } else { 0. },
            distance: if TRI { (*out).threshold } else { 0. },
            swapped: swap,
            owned: p.own,
        };
        lich_pair_process(&pair, bind, detect::<TRI>, refresh)
    }
}
mod spheres_algo {
    use super::*;
    bt_class!("32btSphereSphereCollisionAlgorithm","30btActivatingCollisionAlgorithm";5,[];0=>destroy,1=>dispose,2=>process,3=>impact,4=>list);
    #[unsafe(export_name = "_ZN32btSphereSphereCollisionAlgorithm16processCollisionEPK24btCollisionObjectWrapperS2_RK16btDispatcherInfoP16btManifoldResult")]
    unsafe extern "C" fn process(p: *const Algorithm, a: Body, b: Body, _: Object, out: ResultPtr) {
        unsafe {
            let m = (*p).manifold;
            if m.is_null() {
                return;
            }
            (*out).manifold = m;
            Manifold::clear(m);
            if let Some(h) = spheres(
                (*(*a).world).origin,
                (*(*b).world).origin,
                radius((*a).shape),
                radius((*b).shape),
                (*out).threshold,
            ) {
                submit(out.cast(), &h)
            }
        }
    }
    #[unsafe(export_name = "_ZN32btSphereSphereCollisionAlgorithm21calculateTimeOfImpactEP17btCollisionObjectS1_RK16btDispatcherInfoP16btManifoldResult")]
    extern "C" fn impact(p: Raw, a: Raw, b: Raw, info: Object, r: ResultPtr) -> f32 {
        toi(p, a, b, info, r)
    }
    #[unsafe(export_name = "_ZN32btSphereSphereCollisionAlgorithmC1EP20btPersistentManifoldRK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS7_")]
    pub(in super::super) unsafe extern "C" fn init(
        p: *mut Algorithm,
        m: CachePtr,
        ci: &Info,
        a: Body,
        b: Body,
    ) {
        unsafe {
            p.write(Algorithm::new(VIRTUALS, m, ci, a, b, false));
        }
    }
    #[unsafe(export_name = "_ZN32btSphereSphereCollisionAlgorithmC2EP20btPersistentManifoldRK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS7_")]
    unsafe extern "C" fn base(p: *mut Algorithm, m: CachePtr, ci: &Info, a: Body, b: Body) {
        unsafe { init(p, m, ci, a, b) }
    }
    #[unsafe(export_name = "_ZN32btSphereSphereCollisionAlgorithmD0Ev")]
    unsafe extern "C" fn dispose(p: *mut Algorithm) {
        unsafe {
            destroy(p);
            delete::<32>(p.cast())
        }
    }
    #[unsafe(export_name = "_ZN32btSphereSphereCollisionAlgorithmD1Ev")]
    unsafe extern "C" fn destroy(p: *mut Algorithm) {
        unsafe { (*p).clear() }
    }
    #[unsafe(export_name = "_ZN32btSphereSphereCollisionAlgorithmD2Ev")]
    unsafe extern "C" fn destroy_base(p: *mut Algorithm) {
        unsafe { destroy(p) }
    }
}
mod sphere_tri {
    use super::*;
    bt_class!("34btSphereTriangleCollisionAlgorithm","30btActivatingCollisionAlgorithm";5,[];0=>destroy,1=>dispose,2=>process,3=>impact,4=>list);
    #[unsafe(export_name = "_ZN34btSphereTriangleCollisionAlgorithm16processCollisionEPK24btCollisionObjectWrapperS2_RK16btDispatcherInfoP16btManifoldResult")]
    unsafe extern "C" fn process(
        p: *const Algorithm,
        a: Body,
        b: Body,
        info: Object,
        out: ResultPtr,
    ) {
        unsafe { discrete::<true>(&*p, a, b, *p.byte_add(32).cast::<bool>(), info, out) }
    }
    #[unsafe(export_name = "_ZN34btSphereTriangleCollisionAlgorithm21calculateTimeOfImpactEP17btCollisionObjectS1_RK16btDispatcherInfoP16btManifoldResult")]
    extern "C" fn impact(p: Raw, a: Raw, b: Raw, info: Object, r: ResultPtr) -> f32 {
        toi(p, a, b, info, r)
    }
    #[unsafe(export_name = "_ZN34btSphereTriangleCollisionAlgorithmC1EP20btPersistentManifoldRK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS7_b")]
    pub(in super::super) unsafe extern "C" fn init(
        p: *mut Algorithm,
        m: CachePtr,
        ci: &Info,
        a: Body,
        b: Body,
        swap: bool,
    ) {
        unsafe {
            p.write(Algorithm::new(VIRTUALS, m, ci, a, b, false));
            p.byte_add(32).cast::<bool>().write(swap);
        }
    }
    #[unsafe(export_name = "_ZN34btSphereTriangleCollisionAlgorithmC2EP20btPersistentManifoldRK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS7_b")]
    unsafe extern "C" fn base(
        p: *mut Algorithm,
        m: CachePtr,
        ci: &Info,
        a: Body,
        b: Body,
        swap: bool,
    ) {
        unsafe { init(p, m, ci, a, b, swap) }
    }
    #[unsafe(export_name = "_ZN34btSphereTriangleCollisionAlgorithmD0Ev")]
    unsafe extern "C" fn dispose(p: *mut Algorithm) {
        unsafe {
            destroy(p);
            delete::<40>(p.cast())
        }
    }
    #[unsafe(export_name = "_ZN34btSphereTriangleCollisionAlgorithmD1Ev")]
    unsafe extern "C" fn destroy(p: *mut Algorithm) {
        unsafe { (*p).clear() }
    }
    #[unsafe(export_name = "_ZN34btSphereTriangleCollisionAlgorithmD2Ev")]
    unsafe extern "C" fn destroy_base(p: *mut Algorithm) {
        unsafe { destroy(p) }
    }
}
mod boxes_algo {
    use super::*;
    bt_class!("26btBoxBoxCollisionAlgorithm","30btActivatingCollisionAlgorithm";5,[];0=>destroy,1=>dispose,2=>process,3=>impact,4=>list);
    #[unsafe(export_name = "_ZN26btBoxBoxCollisionAlgorithm16processCollisionEPK24btCollisionObjectWrapperS2_RK16btDispatcherInfoP16btManifoldResult")]
    unsafe extern "C" fn process(
        p: *const Algorithm,
        a: Body,
        b: Body,
        info: Object,
        out: ResultPtr,
    ) {
        unsafe { discrete::<false>(&*p, a, b, false, info, out) }
    }
    #[unsafe(export_name = "_ZN26btBoxBoxCollisionAlgorithm21calculateTimeOfImpactEP17btCollisionObjectS1_RK16btDispatcherInfoP16btManifoldResult")]
    extern "C" fn impact(p: Raw, a: Raw, b: Raw, info: Object, r: ResultPtr) -> f32 {
        toi(p, a, b, info, r)
    }
    #[unsafe(export_name = "_ZN26btBoxBoxCollisionAlgorithmC1EP20btPersistentManifoldRK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS7_")]
    pub(in super::super) unsafe extern "C" fn init(
        p: *mut Algorithm,
        m: CachePtr,
        ci: &Info,
        a: Body,
        b: Body,
    ) {
        unsafe {
            p.write(Algorithm::new(VIRTUALS, m, ci, a, b, true));
        }
    }
    #[unsafe(export_name = "_ZN26btBoxBoxCollisionAlgorithmC2EP20btPersistentManifoldRK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS7_")]
    unsafe extern "C" fn base(p: *mut Algorithm, m: CachePtr, ci: &Info, a: Body, b: Body) {
        unsafe { init(p, m, ci, a, b) }
    }
    #[unsafe(export_name = "_ZN26btBoxBoxCollisionAlgorithmD0Ev")]
    unsafe extern "C" fn dispose(p: *mut Algorithm) {
        unsafe {
            destroy(p);
            delete::<32>(p.cast())
        }
    }
    #[unsafe(export_name = "_ZN26btBoxBoxCollisionAlgorithmD1Ev")]
    unsafe extern "C" fn destroy(p: *mut Algorithm) {
        unsafe { (*p).clear() }
    }
    #[unsafe(export_name = "_ZN26btBoxBoxCollisionAlgorithmD2Ev")]
    unsafe extern "C" fn destroy_base(p: *mut Algorithm) {
        unsafe { destroy(p) }
    }
}
mod planes {
    use super::*;
    bt_class!("31btConvexPlaneCollisionAlgorithm","20btCollisionAlgorithm";5,[];0=>destroy,1=>dispose,2=>process,3=>impact,4=>list);
    #[unsafe(export_name = "_ZN31btConvexPlaneCollisionAlgorithm16processCollisionEPK24btCollisionObjectWrapperS2_RK16btDispatcherInfoP16btManifoldResult")]
    unsafe extern "C" fn process(p: *const Algorithm, a: Body, b: Body, _: Object, out: ResultPtr) {
        unsafe {
            let m = (*p).manifold;
            if !m.is_null() {
                plane_contact(p, ptr::null(), a, b, out)
            }
        }
    }
    #[unsafe(export_name = "_ZN31btConvexPlaneCollisionAlgorithm20collideSingleContactERK12btQuaternionPK24btCollisionObjectWrapperS5_RK16btDispatcherInfoP16btManifoldResult")]
    unsafe extern "C" fn single(
        p: *const Algorithm,
        q: *const plane::Quaternion,
        a: Body,
        b: Body,
        _: Object,
        out: ResultPtr,
    ) {
        unsafe { plane_contact(p, q, a, b, out) }
    }
    #[unsafe(export_name = "_ZN31btConvexPlaneCollisionAlgorithm21calculateTimeOfImpactEP17btCollisionObjectS1_RK16btDispatcherInfoP16btManifoldResult")]
    extern "C" fn impact(p: Raw, a: Raw, b: Raw, info: Object, r: ResultPtr) -> f32 {
        toi(p, a, b, info, r)
    }
    #[unsafe(export_name = "_ZN31btConvexPlaneCollisionAlgorithmC1EP20btPersistentManifoldRK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS7_bii")]
    pub(in super::super) unsafe extern "C" fn init(
        p: *mut Algorithm,
        m: CachePtr,
        ci: &Info,
        a: Body,
        b: Body,
        swap: bool,
        count: i32,
        minimum: i32,
    ) {
        unsafe {
            let [a, b] = if swap { [b, a] } else { [a, b] };
            p.write(Algorithm::new(VIRTUALS, m, ci, a, b, true));
            p.byte_add(32).cast::<bool>().write(swap);
            p.byte_add(36).cast::<[i32; 2]>().write([count, minimum]);
        }
    }
    #[unsafe(export_name = "_ZN31btConvexPlaneCollisionAlgorithmC2EP20btPersistentManifoldRK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS7_bii")]
    unsafe extern "C" fn base(
        p: *mut Algorithm,
        m: CachePtr,
        ci: &Info,
        a: Body,
        b: Body,
        swap: bool,
        count: i32,
        minimum: i32,
    ) {
        unsafe { init(p, m, ci, a, b, swap, count, minimum) }
    }
    #[unsafe(export_name = "_ZN31btConvexPlaneCollisionAlgorithmD0Ev")]
    unsafe extern "C" fn dispose(p: *mut Algorithm) {
        unsafe {
            destroy(p);
            delete::<48>(p.cast())
        }
    }
    #[unsafe(export_name = "_ZN31btConvexPlaneCollisionAlgorithmD1Ev")]
    unsafe extern "C" fn destroy(p: *mut Algorithm) {
        unsafe { (*p).clear() }
    }
    #[unsafe(export_name = "_ZN31btConvexPlaneCollisionAlgorithmD2Ev")]
    unsafe extern "C" fn destroy_base(p: *mut Algorithm) {
        unsafe { destroy(p) }
    }
}
mod flat {
    use super::{plane::Pair, *};
    extern "C" fn support(p: &Pair, v: &V, q: *mut V) {
        unsafe {
            q.write(method::<extern "C" fn(Object, &V) -> V>(p.shape, 16)(
                p.shape, v,
            ))
        }
    }
    extern "C" fn threshold(p: &Pair, single: bool) -> f32 {
        unsafe {
            let d = (*p.manifold.cast::<Manifold>()).breaking;
            if single {
                d
            } else {
                d + (*p.result.cast::<Output>()).threshold
            }
        }
    }
    extern "C" fn add(p: &Pair, h: &Hit, accepted: bool) {
        bind(p.result, p.manifold);
        if accepted {
            unsafe { submit(p.result, h) }
        }
    }
    extern "C" fn polyhedral(p: &Pair) -> bool {
        unsafe { read::<i32>(p.shape, 8) < 7 }
    }
    extern "C" fn count(p: &Pair) -> i32 {
        unsafe { (*p.manifold.cast::<Manifold>()).count }
    }
    extern "C" fn perturbation(p: &Pair) -> f32 {
        unsafe { api::BREAKING.get() / method::<extern "C" fn(Object) -> f32>(p.shape, 4)(p.shape) }
    }
    extern "C" fn update(p: &Pair) {
        refresh(p.result)
    }
    pub(super) static API: plane::Api = plane::Api {
        support,
        threshold,
        submit: add,
        polyhedral,
        count,
        perturbation,
        refresh: update,
    };
}
unsafe fn plane_contact(
    p: *const Algorithm,
    q: *const plane::Quaternion,
    a: Body,
    b: Body,
    out: ResultPtr,
) {
    unsafe {
        let [a, b] = if read::<bool>(p.cast(), 32) {
            [b, a]
        } else {
            [a, b]
        };
        let face = (*b).shape;
        let pair = plane::Pair {
            convex: (*a).world,
            plane: (*b).world,
            normal: face.byte_add(64).cast(),
            shape: (*a).shape,
            manifold: (*p).manifold.cast(),
            result: out.cast(),
            constant: read(face, 80),
        };
        let [n, min] = read::<[i32; 2]>(p.cast(), 36);
        plane::lich_manifold_plane(&pair, &flat::API, q, n, min, (*p).own)
    }
}

pub(in super::super) unsafe fn create<const ID: i32>(
    p: Raw,
    f: Object,
    ci: &Info,
    a: Body,
    b: Body,
) {
    unsafe {
        match ID {
            1 => spheres_algo::init(p.cast(), ptr::null_mut(), ci, a, b),
            2 => sphere_tri::init(p.cast(), ci.manifold, ci, a, b, read(f, 8)),
            4 => boxes_algo::init(p.cast(), ptr::null_mut(), ci, a, b),
            5 => planes::init(
                p.cast(),
                ptr::null_mut(),
                ci,
                a,
                b,
                read(f, 8),
                read(f, 12),
                read(f, 16),
            ),
            _ => unreachable!(),
        }
    }
}

// Optional specialized detector. This build normally routes sphere-box
// contacts through GJK, but explicit caller registration must still work.
mod sphere_box_pair {
    use super::*;
    bt_class!("29btSphereBoxCollisionAlgorithm","30btActivatingCollisionAlgorithm";5,[];0=>destroy,1=>dispose,2=>process,3=>impact,4=>list);
    #[unsafe(export_name = "_ZN29btSphereBoxCollisionAlgorithm16processCollisionEPK24btCollisionObjectWrapperS2_RK16btDispatcherInfoP16btManifoldResult")]
    unsafe extern "C" fn process(p: *const Algorithm, a: Body, b: Body, _: Object, out: ResultPtr) {
        unsafe {
            let m = (*p).manifold;
            if m.is_null() {
                return;
            }
            let [a, b] = if read::<bool>(p.cast(), 32) {
                [b, a]
            } else {
                [a, b]
            };
            let s = (*b).shape;
            (*out).manifold = m;
            if let Ok(hit) = sphere_box(
                &*(*b).world,
                read(s, 44),
                method::<extern "C" fn(Object) -> f32>(s, 12)(s),
                (*(*a).world).origin,
                radius((*a).shape),
                (*m).breaking,
            ) {
                submit(out.cast(), &hit)
            }
            if (*p).own && (*m).count > 0 {
                (*out).refresh()
            }
        }
    }
    #[unsafe(export_name = "_ZN29btSphereBoxCollisionAlgorithm17getSphereDistanceEPK24btCollisionObjectWrapperR9btVector3S4_RfRKS3_ff")]
    unsafe extern "C" fn distance(
        _: Raw,
        b: Body,
        p: *mut V,
        n: *mut V,
        d: *mut f32,
        c: &V,
        r: f32,
        t: f32,
    ) -> bool {
        unsafe {
            let s = (*b).shape;
            lich_manifold_box(
                &*(*b).world,
                &*s.byte_add(44).cast(),
                method::<extern "C" fn(Object) -> f32>(s, 12)(s),
                c,
                r,
                t,
                p,
                n,
                d,
            )
        }
    }
    #[unsafe(export_name = "_ZN29btSphereBoxCollisionAlgorithm20getSpherePenetrationERK9btVector3S2_RS0_S3_")]
    unsafe extern "C" fn penetration(_: Raw, h: &V, r: &V, p: *mut V, n: *mut V) -> f32 {
        unsafe { lich_manifold_interior(h, r, p, n) }
    }
    #[unsafe(export_name = "_ZN29btSphereBoxCollisionAlgorithm21calculateTimeOfImpactEP17btCollisionObjectS1_RK16btDispatcherInfoP16btManifoldResult")]
    extern "C" fn impact(p: Raw, a: Raw, b: Raw, i: Object, r: ResultPtr) -> f32 {
        toi(p, a, b, i, r)
    }
    #[unsafe(export_name = "_ZN29btSphereBoxCollisionAlgorithmC1EP20btPersistentManifoldRK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS7_b")]
    unsafe extern "C" fn init(
        p: *mut Algorithm,
        m: CachePtr,
        ci: &Info,
        a: Body,
        b: Body,
        swap: bool,
    ) {
        unsafe {
            let [a, b] = if swap { [b, a] } else { [a, b] };
            p.write(Algorithm::new(VIRTUALS, m, ci, a, b, true));
            p.byte_add(32).cast::<bool>().write(swap)
        }
    }
    #[unsafe(export_name = "_ZN29btSphereBoxCollisionAlgorithmC2EP20btPersistentManifoldRK36btCollisionAlgorithmConstructionInfoPK24btCollisionObjectWrapperS7_b")]
    unsafe extern "C" fn base(
        p: *mut Algorithm,
        m: CachePtr,
        ci: &Info,
        a: Body,
        b: Body,
        s: bool,
    ) {
        unsafe { init(p, m, ci, a, b, s) }
    }
    #[unsafe(export_name = "_ZN29btSphereBoxCollisionAlgorithmD0Ev")]
    unsafe extern "C" fn dispose(p: *mut Algorithm) {
        unsafe {
            destroy(&*p);
            delete::<40>(p.cast())
        }
    }
    #[unsafe(export_name = "_ZN29btSphereBoxCollisionAlgorithmD1Ev")]
    unsafe extern "C" fn destroy(p: &Algorithm) {
        p.clear()
    }
    #[unsafe(export_name = "_ZN29btSphereBoxCollisionAlgorithmD2Ev")]
    unsafe extern "C" fn destroy_base(p: &Algorithm) {
        p.clear()
    }
}

#[cfg(feature = "game")]
pub(in super::super) unsafe fn contact_slot(
    p: Raw,
) -> Option<(*mut bool, *mut *mut Manifold, bool)> {
    unsafe {
        let table = p.cast::<*const ()>().read();
        let swapped = if table == planes::VIRTUALS {
            p.byte_add(32).cast::<bool>().read()
        } else if table == boxes_algo::VIRTUALS {
            false
        } else {
            return None;
        };
        let alg = p.cast::<Algorithm>();
        Some((&raw mut (*alg).own, &raw mut (*alg).manifold, swapped))
    }
}
