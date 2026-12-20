// Altered Rust port of Bullet 2.89 plane and triangle mesh shapes.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::super::{
    hulls::{lich_mesh_principal, lich_mesh_support},
    manifold::lich_plane_triangles,
    mesh_bvh::{self as bvh, striding},
};
use super::*;
type Process = extern "C" fn(Object, Raw, &Vector, &Vector);
type Triangle = extern "C" fn(Raw, *mut Vector, i32, i32);
type Visit = unsafe extern "C" fn(Raw, &[Vector; 3]);
const POS: Vector = vector([LARGE; 3]);
const NEG: Vector = vector([-LARGE; 3]);

pub(in crate::physics) mod plane {
    use super::*;
    bt_class!("18btStaticPlaneShape","14btConcaveShape";17,concave::SLOTS;
        0=>drop_self,1=>free,2=>bounds,6=>set_scale,7=>get_scale,8=>inertia,
        9=>name,13=>bytes::<56>,14=>serialize,16=>triangles);
    label!(c"STATICPLANE");
    #[unsafe(export_name = "_ZN18btStaticPlaneShape15setLocalScalingERK9btVector3")]
    unsafe extern "C" fn set_scale(p: Raw, s: &Vector) {
        unsafe { store(p, 84, *s) }
    }
    #[unsafe(export_name = "_ZN18btStaticPlaneShapeC1ERK9btVector3f")]
    pub(in crate::physics) unsafe extern "C" fn init(p: Raw, n: &Vector, c: f32) {
        unsafe {
            concave::init(p, VIRTUALS, 28);
            store(p, 64, vector(scale(n.0, 1. / length(n.0))));
            store(p, 80, c);
            store(p, 84, vector([1.; 3]))
        }
    }
    #[unsafe(export_name = "_ZN18btStaticPlaneShapeC2ERK9btVector3f")]
    unsafe extern "C" fn init_base(p: Raw, n: &Vector, c: f32) {
        unsafe { init(p, n, c) }
    }
    #[unsafe(export_name = "_ZN18btStaticPlaneShapeD0Ev")]
    unsafe extern "C" fn free(p: Raw) {
        unsafe { dispose(p) }
    }
    #[unsafe(export_name = "_ZN18btStaticPlaneShapeD1Ev")]
    extern "C" fn drop_self(_p: Raw) {}
    #[unsafe(export_name = "_ZN18btStaticPlaneShapeD2Ev")]
    extern "C" fn drop_base(_p: Raw) {}
    #[unsafe(export_name = "_ZNK18btStaticPlaneShape15getLocalScalingEv")]
    unsafe extern "C" fn get_scale(p: Object) -> *const Vector {
        unsafe { field(p.cast_mut(), 84) }
    }
    #[unsafe(export_name = "_ZNK18btStaticPlaneShape19processAllTrianglesEP18btTriangleCallbackRK9btVector3S4_")]
    unsafe extern "C" fn triangles(p: Object, cb: Raw, a: &Vector, b: &Vector) {
        let mut points = [vector(ZERO); 6];
        unsafe {
            lich_plane_triangles(
                &*field(p.cast_mut(), 64),
                read(p, 80),
                &*std::ptr::from_ref(a).cast(),
                &*std::ptr::from_ref(b).cast(),
                points.as_mut_ptr().cast(),
            );
            method::<Triangle>(cb, 2)(cb, points.as_mut_ptr(), 0, 0);
            method::<Triangle>(cb, 2)(cb, points.as_mut_ptr().add(3), 0, 1)
        }
    }
    #[unsafe(export_name = "_ZNK18btStaticPlaneShape21calculateLocalInertiaEfR9btVector3")]
    unsafe extern "C" fn inertia(_p: Object, _mass: f32, out: *mut Vector) {
        unsafe { out.write(vector(ZERO)) }
    }
    #[unsafe(export_name = "_ZNK18btStaticPlaneShape7getAabbERK11btTransformR9btVector3S4_")]
    unsafe extern "C" fn bounds(_p: Object, _t: &Transform, a: *mut Vector, b: *mut Vector) {
        unsafe { bounds_out([NEG, POS], a, b) }
    }
    unsafe extern "C" fn serialize(p: Object, out: Raw, s: Raw) -> Name {
        unsafe {
            base::serialize(p, out, s);
            store(out, 16, read::<Vector>(p, 84));
            store(out, 32, read::<Vector>(p, 64));
            store(out, 48, read::<f32>(p, 80));
            store(out, 52, 0i32)
        }
        c"btStaticPlaneShapeData".as_ptr()
    }
}

// A scoped bridge for both triangle callback interfaces. The callback can
// refer to a stack reduction, since no mesh query retains its visitor.
#[repr(C)]
struct Visitor<T> {
    table: *const (),
    context: T,
}
impl<T> Visitor<T> {
    fn new(table: &'static Pointers<3>, context: T) -> Self {
        Self {
            table: table.0.as_ptr().cast(),
            context,
        }
    }
    fn ptr(&mut self) -> Raw {
        std::ptr::from_mut(self).cast()
    }
}
struct Sink(Raw, Visit);
unsafe extern "C" fn collect(p: &Visitor<Sink>, tri: *const [Vector; 3], _part: i32, _i: i32) {
    unsafe { (p.context.1)(p.context.0, &*tri) }
}
static COLLECT: Pointers<3> = Pointers([EMPTY, EMPTY, collect as *const ()]);
unsafe extern "C" fn visit_shape(p: Object, ctx: Raw, visit: Visit) {
    let mut cb = Visitor::new(&COLLECT, Sink(ctx, visit));
    unsafe { method::<Process>(p, 16)(p, cb.ptr(), &NEG, &POS) }
}
unsafe extern "C" fn visit_data(p: Object, ctx: Raw, visit: Visit) {
    let mut cb = Visitor::new(&COLLECT, Sink(ctx, visit));
    unsafe { striding::walk(p, cb.ptr(), &NEG, &POS) }
}
mod soup {
    use super::*;
    bt_class!("19btTriangleMeshShape","14btConcaveShape";19,concave::SLOTS;
        0=>drop_self,1=>free,2=>bounds,6=>set_scale,7=>get_scale,8=>inertia,9=>name,16=>process,
        17=>point,18=>without);
    label!(c"TRIANGLEMESH");

    extern "C" fn sample(p: Object, d: &Vector, v: *mut Vector) {
        unsafe { v.write(method::<SupportFn>(p, 17)(p, d)) }
    }
    #[unsafe(export_name = "_ZN19btTriangleMeshShape15recalcLocalAabbEv")]
    pub(super) unsafe extern "C" fn recalculate(p: Raw) {
        let mut local = [vector(ZERO); 2];
        unsafe {
            bvh::lich_mesh_extents(p, read(p, 28), &mut local, sample);
            store(p, 32, local)
        }
    }
    #[unsafe(export_name = "_ZN19btTriangleMeshShape15setLocalScalingERK9btVector3")]
    pub(super) unsafe extern "C" fn set_scale(p: Raw, s: &Vector) {
        unsafe {
            store(read(p, 64), 8, *s);
            recalculate(p)
        }
    }
    #[unsafe(export_name = "_ZN19btTriangleMeshShapeC1EP23btStridingMeshInterface")]
    pub(super) unsafe extern "C" fn init(p: Raw, mesh: Raw) {
        unsafe {
            concave::init(p, VIRTUALS, 21);
            store(p, 64, mesh);
            if method::<extern "C" fn(Object) -> bool>(mesh, 10)(mesh) {
                method::<extern "C" fn(Object, *mut Vector, *mut Vector)>(mesh, 12)(
                    mesh,
                    field(p, 32),
                    field(p, 48),
                );
            } else {
                recalculate(p)
            }
        }
    }
    #[unsafe(export_name = "_ZN19btTriangleMeshShapeC2EP23btStridingMeshInterface")]
    unsafe extern "C" fn init_base(p: Raw, mesh: Raw) {
        unsafe { init(p, mesh) }
    }
    #[unsafe(export_name = "_ZN19btTriangleMeshShapeD0Ev")]
    unsafe extern "C" fn free(p: Raw) {
        unsafe { dispose(p) }
    }
    #[unsafe(export_name = "_ZN19btTriangleMeshShapeD1Ev")]
    extern "C" fn drop_self(_p: Raw) {}
    #[unsafe(export_name = "_ZN19btTriangleMeshShapeD2Ev")]
    extern "C" fn drop_base(_p: Raw) {}
    #[unsafe(export_name = "_ZNK19btTriangleMeshShape15getLocalScalingEv")]
    unsafe extern "C" fn get_scale(p: Object) -> *const Vector {
        unsafe { field(read(p, 64), 8) }
    }
    struct Filter {
        out: Raw,
        lo: Vector,
        hi: Vector,
    }
    unsafe extern "C" fn select(cb: &Visitor<Filter>, tri: *mut Vector, part: i32, index: i32) {
        let f = &cb.context;
        unsafe {
            if bvh::lich_mesh_overlaps(&*tri.cast(), &f.lo, &f.hi) {
                method::<Triangle>(f.out, 2)(f.out, tri, part, index)
            }
        }
    }
    #[unsafe(export_name = "_ZNK19btTriangleMeshShape19processAllTrianglesEP18btTriangleCallbackRK9btVector3S4_")]
    pub(super) unsafe extern "C" fn process(p: Object, cb: Raw, lo: &Vector, hi: &Vector) {
        static TABLE: Pointers<3> = Pointers([EMPTY, EMPTY, select as *const ()]);
        let mut filter = Visitor::new(
            &TABLE,
            Filter {
                out: cb,
                lo: *lo,
                hi: *hi,
            },
        );
        unsafe { striding::walk(read(p, 64), filter.ptr(), lo, hi) }
    }
    #[unsafe(export_name = "_ZNK19btTriangleMeshShape21calculateLocalInertiaEfR9btVector3")]
    unsafe extern "C" fn inertia(_p: Object, _mass: f32, out: *mut Vector) {
        unsafe { out.write(vector(ZERO)) }
    }
    #[unsafe(export_name = "_ZNK19btTriangleMeshShape24localGetSupportingVertexERK9btVector3")]
    unsafe extern "C" fn point(p: Object, d: &Vector) -> Vector {
        let mut out = vector(ZERO);
        unsafe { lich_mesh_support(p, visit_shape, d, &mut out, 1, 1) }
        out
    }
    unsafe extern "C" fn without(p: Object, d: &Vector) -> Vector {
        unsafe { method::<SupportFn>(p, 17)(p, d) }
    }
    #[unsafe(export_name = "_ZNK19btTriangleMeshShape7getAabbERK11btTransformR9btVector3S4_")]
    unsafe extern "C" fn bounds(p: Object, t: &Transform, lo: *mut Vector, hi: *mut Vector) {
        unsafe { cached(p, 32, effective_margin(p), t, lo, hi) }
    }
}
pub(in crate::physics) mod convex_mesh {
    use super::*;
    bt_class!("25btConvexTriangleMeshShape","34btPolyhedralConvexAabbCachingShape";32,poly_cache::SLOTS;
        0=>poly::destroy,1=>poly::dispose,6=>set_scale,7=>get_scale,9=>name,16=>support,17=>point,
        19=>batch_points,25=>vertices,26=>edges,27=>edge,28=>vertex,29=>planes,30=>plane,31=>inside);
    label!(c"ConvexTrimesh");
    #[unsafe(export_name = "_ZN25btConvexTriangleMeshShape15setLocalScalingERK9btVector3")]
    unsafe extern "C" fn set_scale(p: Raw, s: &Vector) {
        unsafe {
            store(read(p, 120), 8, *s);
            recalc(p, 80)
        }
    }
    #[unsafe(export_name = "_ZN25btConvexTriangleMeshShapeC1EP23btStridingMeshInterfaceb")]
    pub(in crate::physics) unsafe extern "C" fn init(p: Raw, mesh: Raw, refresh: bool) {
        unsafe {
            poly::construct(p, VIRTUALS, 3);
            init_cache(p, 80);
            store(p, 120, mesh);
            if refresh {
                recalc(p, 80)
            }
        }
    }
    #[unsafe(export_name = "_ZN25btConvexTriangleMeshShapeC2EP23btStridingMeshInterfaceb")]
    unsafe extern "C" fn init_base(p: Raw, mesh: Raw, refresh: bool) {
        unsafe { init(p, mesh, refresh) }
    }
    #[unsafe(export_name = "_ZNK25btConvexTriangleMeshShape11getNumEdgesEv")]
    extern "C" fn edges(_p: Object) -> i32 {
        0
    }
    #[unsafe(export_name = "_ZNK25btConvexTriangleMeshShape12getNumPlanesEv")]
    extern "C" fn planes(_p: Object) -> i32 {
        0
    }
    #[unsafe(export_name = "_ZNK25btConvexTriangleMeshShape14getNumVerticesEv")]
    extern "C" fn vertices(_p: Object) -> i32 {
        0
    }
    #[unsafe(export_name = "_ZNK25btConvexTriangleMeshShape15getLocalScalingEv")]
    unsafe extern "C" fn get_scale(p: Object) -> *const Vector {
        unsafe { field(read(p, 120), 8) }
    }
    #[unsafe(export_name = "_ZNK25btConvexTriangleMeshShape24localGetSupportingVertexERK9btVector3")]
    unsafe extern "C" fn support(p: Object, d: &Vector) -> Vector {
        unsafe { internal::support(p, d) }
    }
    #[unsafe(export_name = "_ZNK25btConvexTriangleMeshShape31calculatePrincipalAxisTransformER11btTransformR9btVector3Rf")]
    unsafe extern "C" fn principal(
        p: Object,
        t: *mut Transform,
        inertia: *mut Vector,
        volume: *mut f32,
    ) {
        let mut pose = IDENTITY;
        let mut diag = vector(ZERO);
        unsafe {
            volume.write(lich_mesh_principal(
                read(p, 120),
                visit_data,
                &mut pose,
                &mut diag,
            ));
            t.write(pose);
            inertia.write(diag)
        }
    }
    #[unsafe(export_name = "_ZNK25btConvexTriangleMeshShape37localGetSupportingVertexWithoutMarginERK9btVector3")]
    unsafe extern "C" fn point(p: Object, d: &Vector) -> Vector {
        let mut out = vector(ZERO);
        unsafe { lich_mesh_support(read(p, 120), visit_data, d, &mut out, 1, 0) }
        out
    }
    #[unsafe(export_name = "_ZNK25btConvexTriangleMeshShape49batchedUnitVectorGetSupportingVertexWithoutMarginEPK9btVector3PS0_i")]
    unsafe extern "C" fn batch_points(p: Object, d: *const Vector, out: *mut Vector, n: i32) {
        unsafe { lich_mesh_support(read(p, 120), visit_data, d, out, n, 1) }
    }
    #[unsafe(export_name = "_ZNK25btConvexTriangleMeshShape7getEdgeEiR9btVector3S1_")]
    extern "C" fn edge(_p: Object, _i: i32, _a: *mut Vector, _b: *mut Vector) {}
    #[unsafe(export_name = "_ZNK25btConvexTriangleMeshShape8getPlaneER9btVector3S1_i")]
    extern "C" fn plane(_p: Object, _a: *mut Vector, _b: *mut Vector, _i: i32) {}
    #[unsafe(export_name = "_ZNK25btConvexTriangleMeshShape8isInsideERK9btVector3f")]
    extern "C" fn inside(_p: Object, _v: *const Vector, _tol: f32) -> bool {
        false
    }
    #[unsafe(export_name = "_ZNK25btConvexTriangleMeshShape9getVertexEiR9btVector3")]
    extern "C" fn vertex(_p: Object, _i: i32, _out: *mut Vector) {}
}

pub(in crate::physics) mod scaled {
    use super::*;
    bt_class!("28btScaledBvhTriangleMeshShape","14btConcaveShape";17,concave::SLOTS;
        0=>drop_self,1=>free,2=>bounds,6=>set_scale,7=>get_scale,8=>inertia,9=>name,
        13=>bytes::<96>,14=>serialize,16=>process);
    label!(c"SCALEDBVHTRIANGLEMESH");
    #[unsafe(export_name = "_ZN28btScaledBvhTriangleMeshShape15setLocalScalingERK9btVector3")]
    unsafe extern "C" fn set_scale(p: Raw, s: &Vector) {
        unsafe { store(p, 32, *s) }
    }
    #[unsafe(export_name = "_ZN28btScaledBvhTriangleMeshShapeC1EP22btBvhTriangleMeshShapeRK9btVector3")]
    pub(in crate::physics) unsafe extern "C" fn init(p: Raw, child: Raw, s: &Vector) {
        unsafe {
            concave::init(p, VIRTUALS, 22);
            store(p, 32, *s);
            store(p, 48, child)
        }
    }
    #[unsafe(export_name = "_ZN28btScaledBvhTriangleMeshShapeC2EP22btBvhTriangleMeshShapeRK9btVector3")]
    unsafe extern "C" fn init_base(p: Raw, child: Raw, s: &Vector) {
        unsafe { init(p, child, s) }
    }
    #[unsafe(export_name = "_ZN28btScaledBvhTriangleMeshShapeD0Ev")]
    unsafe extern "C" fn free(p: Raw) {
        unsafe { dispose(p) }
    }
    #[unsafe(export_name = "_ZN28btScaledBvhTriangleMeshShapeD1Ev")]
    extern "C" fn drop_self(_p: Raw) {}
    #[unsafe(export_name = "_ZN28btScaledBvhTriangleMeshShapeD2Ev")]
    extern "C" fn drop_base(_p: Raw) {}
    #[unsafe(export_name = "_ZNK28btScaledBvhTriangleMeshShape15getLocalScalingEv")]
    unsafe extern "C" fn get_scale(p: Object) -> *const Vector {
        unsafe { field(p.cast_mut(), 32) }
    }
    unsafe extern "C" fn apply(
        ctx: &Visitor<(Raw, Vector)>,
        tri: *const [Vector; 3],
        part: i32,
        index: i32,
    ) {
        let (cb, scale) = ctx.context;
        let mut points = [vector(ZERO); 3];
        unsafe {
            bvh::lich_mesh_scale_triangle(&*tri, &scale, &mut points);
            method::<Triangle>(cb, 2)(cb, points.as_mut_ptr(), part, index)
        }
    }
    #[unsafe(export_name = "_ZNK28btScaledBvhTriangleMeshShape19processAllTrianglesEP18btTriangleCallbackRK9btVector3S4_")]
    unsafe extern "C" fn process(p: Object, cb: Raw, lo: &Vector, hi: &Vector) {
        static TABLE: Pointers<3> = Pointers([EMPTY, EMPTY, apply as *const ()]);
        unsafe {
            let child = read::<Object>(p, 48);
            let scale = read::<Vector>(p, 32);
            let mut query = [vector(ZERO); 2];
            bvh::lich_mesh_scale_query(lo, hi, &scale, query.as_mut_ptr().cast());
            let mut pass = Visitor::new(&TABLE, (cb, scale));
            method::<Process>(child, 16)(child, pass.ptr(), &query[0], &query[1])
        }
    }
    #[unsafe(export_name = "_ZNK28btScaledBvhTriangleMeshShape21calculateLocalInertiaEfR9btVector3")]
    extern "C" fn inertia(_p: Object, _m: f32, _v: *mut Vector) {}
    #[unsafe(export_name = "_ZNK28btScaledBvhTriangleMeshShape7getAabbERK11btTransformR9btVector3S4_")]
    unsafe extern "C" fn bounds(p: Object, t: &Transform, a: *mut Vector, b: *mut Vector) {
        unsafe {
            let child = read::<Object>(p, 48);
            let mut out = [vector(ZERO); 2];
            bvh::lich_mesh_scale_bounds(
                &read(child, 32),
                &read(child, 48),
                &read(p, 32),
                t,
                effective_margin(child),
                out.as_mut_ptr().cast(),
            );
            bounds_out(out, a, b)
        }
    }
    unsafe extern "C" fn serialize(p: Object, out: Raw, s: Raw) -> Name {
        unsafe {
            let child = read::<Object>(p, 48);
            method::<Serialize>(child, 14)(child, out, s);
            store(out, 8, 22i32);
            store(out, 80, read::<Vector>(p, 32));
        }
        c"btScaledTriangleMeshShapeData".as_ptr()
    }
}

pub(in super::super::super) mod accelerated {
    use super::super::super::super::bullet_array::new_array;
    use super::*;
    use bvh::tree::{self, Bvh, optimized};
    bt_class!("22btBvhTriangleMeshShape","19btTriangleMeshShape";21,soup::SLOTS;
        0=>drop_self,1=>free,6=>set_scale,9=>name,13=>bytes::<80>,14=>serialize,
        16=>process,19=>save_bvh,20=>save_map);
    label!(c"BVHTRIANGLEMESH");

    struct Pass {
        mesh: Raw,
        output: Raw,
    }
    unsafe extern "C" fn visit(cb: &Visitor<Pass>, part: i32, index: i32) {
        let Pass { mesh, output } = cb.context;
        let mut tri = [vector(ZERO); 3];
        unsafe {
            let buffer = striding::lock(mesh, part, &*field(mesh, 8));
            if bvh::lich_mesh_triangle(&buffer, index, tri.as_mut_ptr()) {
                method::<Triangle>(output, 2)(output, tri.as_mut_ptr(), part, index)
            }
            striding::unlock(mesh, part)
        }
    }
    unsafe fn pass(p: Object, output: Raw) -> Visitor<Pass> {
        static TABLE: Pointers<3> = Pointers([EMPTY, EMPTY, visit as *const ()]);
        Visitor::new(
            &TABLE,
            Pass {
                mesh: unsafe { read(p, 64) },
                output,
            },
        )
    }
    unsafe fn get(p: Object) -> *mut Bvh {
        unsafe { read(p, 72) }
    }
    unsafe fn changed(p: Object, s: &Vector) -> bool {
        unsafe {
            let old = method::<extern "C" fn(Object) -> *const Vector>(p, 7)(p);
            let d = sub((*old).0, s.0);
            dot(d, d) > f32::EPSILON
        }
    }
    unsafe fn create(p: Raw, mesh: Raw, compressed: bool) {
        unsafe {
            soup::init(p, mesh);
            store(p, 0, VIRTUALS);
            store(p, 72, null_mut::<Bvh>());
            store(p, 80, null_mut::<c_void>());
            store(p, 88, compressed);
            store(p, 89, false)
        }
    }
    unsafe fn replace(p: Raw, a: &Vector, b: &Vector) {
        unsafe {
            drop_self(p);
            let tree = new_array::<Bvh>(1);
            optimized::init(tree);
            store(p, 72, tree);
            optimized::construct(&mut *tree, read(p, 64), read(p, 88), a, b);
            store(p, 89, true)
        }
    }
    #[unsafe(export_name = "_ZN22btBvhTriangleMeshShape14performRaycastEP18btTriangleCallbackRK9btVector3S4_")]
    pub(in super::super::super::super) unsafe extern "C" fn ray(
        p: Object,
        cb: Raw,
        a: &Vector,
        b: &Vector,
    ) {
        unsafe {
            let t = get(p);
            if !t.is_null() {
                tree::ray(&*t, pass(p, cb).ptr(), a, b)
            }
        }
    }
    #[unsafe(export_name = "_ZN22btBvhTriangleMeshShape15setLocalScalingERK9btVector3")]
    unsafe extern "C" fn set_scale(p: Raw, s: &Vector) {
        unsafe {
            if changed(p, s) {
                soup::set_scale(p, s);
                build(p)
            }
        }
    }
    #[unsafe(export_name = "_ZN22btBvhTriangleMeshShape15setOptimizedBvhEP14btOptimizedBvhRK9btVector3")]
    unsafe extern "C" fn attach(p: Raw, tree: *mut Bvh, s: &Vector) {
        unsafe {
            if get(p) != tree {
                drop_self(p)
            }
            store(p, 72, tree);
            store(p, 89, false);
            if changed(p, s) {
                soup::set_scale(p, s)
            }
        }
    }
    #[unsafe(export_name = "_ZN22btBvhTriangleMeshShape16partialRefitTreeERK9btVector3S2_")]
    unsafe extern "C" fn partial(p: Raw, a: &Vector, b: &Vector) {
        unsafe {
            let t = get(p);
            if !t.is_null() {
                optimized::partial(&mut *t, read(p, 64), a, b)
            }
            let [mut lo, mut hi] = read::<Bounds>(p, 32);
            for i in 0..3 {
                if lo.0[i] > a.0[i] {
                    lo.0[i] = a.0[i]
                }
                if hi.0[i] < b.0[i] {
                    hi.0[i] = b.0[i]
                }
            }
            store(p, 32, [lo, hi])
        }
    }
    #[unsafe(export_name = "_ZN22btBvhTriangleMeshShape17buildOptimizedBvhEv")]
    unsafe extern "C" fn build(p: Raw) {
        unsafe { replace(p, &read(p, 32), &read(p, 48)) }
    }
    #[unsafe(export_name = "_ZN22btBvhTriangleMeshShape17performConvexcastEP18btTriangleCallbackRK9btVector3S4_S4_S4_")]
    pub(in super::super::super::super) unsafe extern "C" fn convex(
        p: Object,
        cb: Raw,
        a: &Vector,
        b: &Vector,
        lo: &Vector,
        hi: &Vector,
    ) {
        unsafe {
            let t = get(p);
            if !t.is_null() {
                tree::sweep(&*t, pass(p, cb).ptr(), a, b, lo, hi)
            }
        }
    }
    #[unsafe(export_name = "_ZN22btBvhTriangleMeshShape9refitTreeERK9btVector3S2_")]
    unsafe extern "C" fn refit(p: Raw, a: &Vector, b: &Vector) {
        unsafe {
            let t = get(p);
            if !t.is_null() {
                optimized::refit(&mut *t, read(p, 64), a, b)
            }
            soup::recalculate(p)
        }
    }
    #[unsafe(export_name = "_ZN22btBvhTriangleMeshShapeC1EP23btStridingMeshInterfacebRK9btVector3S4_b")]
    unsafe extern "C" fn init_box(
        p: Raw,
        m: Raw,
        compressed: bool,
        a: &Vector,
        b: &Vector,
        eager: bool,
    ) {
        unsafe {
            create(p, m, compressed);
            if eager {
                replace(p, a, b)
            }
        }
    }
    #[unsafe(export_name = "_ZN22btBvhTriangleMeshShapeC1EP23btStridingMeshInterfacebb")]
    pub(in crate::physics) unsafe extern "C" fn init(
        p: Raw,
        m: Raw,
        compressed: bool,
        eager: bool,
    ) {
        unsafe {
            create(p, m, compressed);
            if eager {
                build(p)
            }
        }
    }
    #[unsafe(export_name = "_ZN22btBvhTriangleMeshShapeC2EP23btStridingMeshInterfacebRK9btVector3S4_b")]
    unsafe extern "C" fn init_box_base(
        p: Raw,
        m: Raw,
        compressed: bool,
        a: &Vector,
        b: &Vector,
        eager: bool,
    ) {
        unsafe { init_box(p, m, compressed, a, b, eager) }
    }
    #[unsafe(export_name = "_ZN22btBvhTriangleMeshShapeC2EP23btStridingMeshInterfacebb")]
    unsafe extern "C" fn init_base(p: Raw, m: Raw, compressed: bool, eager: bool) {
        unsafe { init(p, m, compressed, eager) }
    }
    #[unsafe(export_name = "_ZN22btBvhTriangleMeshShapeD0Ev")]
    unsafe extern "C" fn free(p: Raw) {
        unsafe {
            drop_self(p);
            release(p.cast())
        }
    }
    #[unsafe(export_name = "_ZN22btBvhTriangleMeshShapeD1Ev")]
    unsafe extern "C" fn drop_self(p: Raw) {
        unsafe {
            if read::<bool>(p, 89) {
                optimized::free(get(p));
                store(p, 72, null_mut::<Bvh>());
                store(p, 89, false)
            }
        }
    }
    #[unsafe(export_name = "_ZN22btBvhTriangleMeshShapeD2Ev")]
    unsafe extern "C" fn drop_base(p: Raw) {
        unsafe { drop_self(p) }
    }
    unsafe fn save_child(child: Object, s: Raw, slot: usize, code: &[u8; 4]) {
        if child.is_null() {
            return;
        }
        unsafe {
            let size = method::<extern "C" fn(Object) -> i32>(child, slot)(child);
            let (chunk, data) = allocate(s, size as usize, 1);
            let kind = method::<Serialize>(child, slot + 1)(child, data, s);
            finish(s, chunk, kind, code, child)
        }
    }
    #[unsafe(export_name = "_ZNK22btBvhTriangleMeshShape18serializeSingleBvhEP12btSerializer")]
    unsafe extern "C" fn save_bvh(p: Object, s: Raw) {
        unsafe { save_child(read(p, 72), s, 3, b"QBVH") }
    }
    #[unsafe(export_name = "_ZNK22btBvhTriangleMeshShape19processAllTrianglesEP18btTriangleCallbackRK9btVector3S4_")]
    unsafe extern "C" fn process(p: Object, cb: Raw, lo: &Vector, hi: &Vector) {
        unsafe {
            let t = get(p);
            if !t.is_null() {
                tree::query(&*t, pass(p, cb).ptr(), lo, hi)
            } else {
                soup::process(p, cb, lo, hi)
            }
        }
    }
    #[unsafe(export_name = "_ZNK22btBvhTriangleMeshShape30serializeSingleTriangleInfoMapEP12btSerializer")]
    unsafe extern "C" fn save_map(p: Object, s: Raw) {
        unsafe { save_child(read(p, 80), s, 2, b"TMAP") }
    }
    #[unsafe(export_name = "_ZNK22btBvhTriangleMeshShape9serializeEPvP12btSerializer")]
    unsafe extern "C" fn serialize(p: Object, out: Raw, s: Raw) -> Name {
        unsafe {
            base::serialize(p, out, s);
            let mesh = read::<Object>(p, 64);
            method::<Serialize>(mesh, 14)(mesh, field(out, 16), s);
            store(out, 72, read::<f32>(p, 28));
            store(out, 76, 0i32);
            store(out, 56, null_mut::<c_void>());
            let flags = method::<extern "C" fn(Object) -> i32>(s, 13)(s);
            for (offset, dst, skip, slot, code) in
                [(72, 48, 1, 3, b"QBVH"), (80, 64, 2, 2, b"TMAP")]
            {
                let item = read::<Object>(p, offset);
                let mut id = null_mut();
                if !item.is_null() && flags & skip == 0 {
                    id = method::<extern "C" fn(Raw, Object) -> Raw>(s, 6)(s, item);
                    if id.is_null() {
                        id = unique(s, item);
                        save_child(item, s, slot, code)
                    }
                }
                store(out, dst, id)
            }
        }
        c"btTriangleMeshShapeData".as_ptr()
    }
}
