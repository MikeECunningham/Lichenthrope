// Altered Rust port of Bullet 2.89 convex hull, point cloud and multi-sphere shapes.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::*;
unsafe fn set_points_scale(p: Raw, v: &Vector) {
    // These two shapes allow reflected (negative) local axes.
    unsafe {
        store(p, 28, *v);
        recalc(p, 80)
    }
}
unsafe fn get_vertex(p: Object, i: i32, out: *mut Vector) {
    unsafe {
        let s = primitive(p);
        if (0..s.count).contains(&i) {
            out.write(vector(mul((*s.points.add(i as usize)).0, s.params)))
        }
    }
}
pub(in crate::physics) mod hull {
    use super::super::super::super::hull_computer::hull_vertices;
    use super::*;
    bt_class!("17btConvexHullShape","34btPolyhedralConvexAabbCachingShape";32,poly_cache::SLOTS;
        0=>drop_self,1=>free,6=>set_scale,9=>name,13=>bytes::<80>,14=>serialize,16=>surface,17=>point,18=>project,
        19=>points,25=>vertices,26=>edges,27=>edge,28=>vertex,29=>planes,30=>plane,31=>inside);
    label!(c"Convex");
    pub(in crate::physics) unsafe fn array(p: Raw) -> *mut Array<Vector> {
        unsafe { field(p, 120) }
    }
    unsafe extern "C" fn drop_self(p: Raw) {
        unsafe {
            (*array(p)).clear();
            poly::destroy(p)
        }
    }
    unsafe extern "C" fn free(p: Raw) {
        unsafe {
            drop_self(p);
            release(p.cast())
        }
    }
    #[unsafe(export_name = "_ZN17btConvexHullShape15setLocalScalingERK9btVector3")]
    unsafe extern "C" fn set_scale(p: Raw, v: &Vector) {
        unsafe { set_points_scale(p, v) }
    }
    #[unsafe(export_name = "_ZN17btConvexHullShape18optimizeConvexHullEv")]
    unsafe extern "C" fn optimize(p: Raw) {
        unsafe {
            let source = &mut *array(p);
            let points: Vec<_> = (0..source.len)
                .map(|i| (*source.data.add(i as usize)).0)
                .collect();
            let result = hull_vertices(&points);
            source.replace(result.as_ptr().cast(), result.len() as i32)
        }
    }
    #[unsafe(export_name = "_ZN17btConvexHullShape8addPointERK9btVector3b")]
    pub(in crate::physics) unsafe extern "C" fn push(p: Raw, x: &Vector, refresh: bool) {
        unsafe {
            (*array(p)).push(*x);
            if refresh {
                recalc(p, 80)
            }
        }
    }
    #[unsafe(export_name = "_ZN17btConvexHullShapeC1EPKfii")]
    pub(in crate::physics) unsafe extern "C" fn init(
        p: Raw,
        data: *const f32,
        n: i32,
        stride: i32,
    ) {
        unsafe {
            poly::construct(p, VIRTUALS, 4);
            init_cache(p, 80);
            let mut vertices = Array::<Vector>::default();
            let first = vertices.resize_raw(n.max(0));
            for i in 0..n {
                let pos = data
                    .cast::<u8>()
                    .offset(i as isize * stride as isize)
                    .cast::<V>();
                first.add(i as usize).write(vector(pos.read_unaligned()))
            }
            array(p).write(vertices);
            recalc(p, 80)
        }
    }
    #[unsafe(export_name = "_ZN17btConvexHullShapeC2EPKfii")]
    unsafe extern "C" fn base_init(p: Raw, d: *const f32, n: i32, stride: i32) {
        unsafe { init(p, d, n, stride) }
    }
    #[unsafe(export_name = "_ZNK17btConvexHullShape11getNumEdgesEv")]
    unsafe extern "C" fn edges(p: Object) -> i32 {
        unsafe { vertices(p) }
    }
    #[unsafe(export_name = "_ZNK17btConvexHullShape12getNumPlanesEv")]
    extern "C" fn planes(_p: Object) -> i32 {
        0
    }
    #[unsafe(export_name = "_ZNK17btConvexHullShape14getNumVerticesEv")]
    unsafe extern "C" fn vertices(p: Object) -> i32 {
        unsafe { (*array(p.cast_mut())).len }
    }
    #[unsafe(export_name = "_ZNK17btConvexHullShape24localGetSupportingVertexERK9btVector3")]
    unsafe extern "C" fn surface(p: Object, d: &Vector) -> Vector {
        unsafe { internal::support(p, d) }
    }
    #[unsafe(export_name = "_ZNK17btConvexHullShape37localGetSupportingVertexWithoutMarginERK9btVector3")]
    unsafe extern "C" fn point(p: Object, d: &Vector) -> Vector {
        unsafe { core(p, d) }
    }
    #[unsafe(export_name = "_ZNK17btConvexHullShape49batchedUnitVectorGetSupportingVertexWithoutMarginEPK9btVector3PS0_i")]
    unsafe extern "C" fn points(p: Object, d: *const Vector, out: *mut Vector, n: i32) {
        unsafe { batch(p, d, out, n) }
    }
    #[unsafe(export_name = "_ZNK17btConvexHullShape7getEdgeEiR9btVector3S1_")]
    unsafe extern "C" fn edge(p: Object, i: i32, a: *mut Vector, b: *mut Vector) {
        unsafe {
            let n = vertices(p);
            if n > 0 {
                get_vertex(p, i % n, a);
                get_vertex(p, (i + 1) % n, b)
            }
        }
    }
    #[unsafe(export_name = "_ZNK17btConvexHullShape7projectERK11btTransformRK9btVector3RfS6_RS3_S7_")]
    unsafe extern "C" fn project(
        p: Object,
        t: &Transform,
        d: &Vector,
        min: *mut f32,
        max: *mut f32,
        lo: *mut Vector,
        hi: *mut Vector,
    ) {
        let mut out = Projection {
            lo: vector(ZERO),
            hi: vector(ZERO),
            min: 0.,
            max: 0.,
        };
        unsafe {
            let s = primitive(p);
            lich_shape_hull_project(&s, t, d, &mut out);
            min.write(out.min);
            max.write(out.max);
            if s.count > 0 {
                lo.write(out.lo);
                hi.write(out.hi)
            } else {
                std::ptr::swap(lo.cast::<MaybeUninit<Vector>>(), hi.cast())
            }
        }
    }
    #[unsafe(export_name = "_ZNK17btConvexHullShape8getPlaneER9btVector3S1_i")]
    extern "C" fn plane(_p: Object, _n: *mut Vector, _s: *mut Vector, _i: i32) {}
    #[unsafe(export_name = "_ZNK17btConvexHullShape8isInsideERK9btVector3f")]
    extern "C" fn inside(_p: Object, _d: *const Vector, _m: f32) -> bool {
        false
    }
    #[unsafe(export_name = "_ZNK17btConvexHullShape9getVertexEiR9btVector3")]
    unsafe extern "C" fn vertex(p: Object, i: i32, out: *mut Vector) {
        unsafe { get_vertex(p, i, out) }
    }
    #[unsafe(export_name = "_ZNK17btConvexHullShape9serializeEPvP12btSerializer")]
    unsafe extern "C" fn serialize(p: Object, out: Raw, s: Raw) -> Name {
        unsafe {
            internal::serialize(p, out, s);
            let a = &*array(p.cast_mut());
            store(out, 56, null_mut::<c_void>());
            store(out, 64, null_mut::<c_void>());
            store(out, 72, a.len);
            store(out, 76, 0i32);
            if a.len > 0 {
                let src = a.data.cast();
                store(out, 56, unique(s, src));
                let (chunk, data) = allocate(s, 16, a.len);
                std::ptr::copy_nonoverlapping(a.data, data.cast(), a.len as usize);
                finish(s, chunk, c"btVector3FloatData".as_ptr(), b"ARAY", src);
            }
        }
        c"btConvexHullShapeData".as_ptr()
    }
}

mod cloud {
    use super::*;
    bt_class!("23btConvexPointCloudShape","34btPolyhedralConvexAabbCachingShape";32,poly_cache::SLOTS;
        0=>poly::destroy,1=>poly::dispose,6=>set_scale,9=>name,16=>surface,17=>point,
        19=>points,25=>vertices,26=>edges,27=>edge,28=>vertex,29=>planes,30=>plane,31=>inside);
    label!(c"ConvexPointCloud");
    #[unsafe(export_name = "_ZN23btConvexPointCloudShape15setLocalScalingERK9btVector3")]
    unsafe extern "C" fn set_scale(p: Raw, v: &Vector) {
        unsafe { set_points_scale(p, v) }
    }
    #[unsafe(export_name = "_ZNK23btConvexPointCloudShape11getNumEdgesEv")]
    extern "C" fn edges(_p: Object) -> i32 {
        0
    }
    #[unsafe(export_name = "_ZNK23btConvexPointCloudShape12getNumPlanesEv")]
    extern "C" fn planes(_p: Object) -> i32 {
        0
    }
    #[unsafe(export_name = "_ZNK23btConvexPointCloudShape14getNumVerticesEv")]
    unsafe extern "C" fn vertices(p: Object) -> i32 {
        unsafe { read(p, 128) }
    }
    #[unsafe(export_name = "_ZNK23btConvexPointCloudShape24localGetSupportingVertexERK9btVector3")]
    unsafe extern "C" fn surface(p: Object, d: &Vector) -> Vector {
        unsafe { internal::support(p, d) }
    }
    #[unsafe(export_name = "_ZNK23btConvexPointCloudShape37localGetSupportingVertexWithoutMarginERK9btVector3")]
    unsafe extern "C" fn point(p: Object, d: &Vector) -> Vector {
        unsafe { core(p, d) }
    }
    #[unsafe(export_name = "_ZNK23btConvexPointCloudShape49batchedUnitVectorGetSupportingVertexWithoutMarginEPK9btVector3PS0_i")]
    unsafe extern "C" fn points(p: Object, d: *const Vector, out: *mut Vector, n: i32) {
        unsafe { batch(p, d, out, n) }
    }
    #[unsafe(export_name = "_ZNK23btConvexPointCloudShape7getEdgeEiR9btVector3S1_")]
    extern "C" fn edge(_p: Object, _i: i32, _a: *mut Vector, _b: *mut Vector) {}
    #[unsafe(export_name = "_ZNK23btConvexPointCloudShape8getPlaneER9btVector3S1_i")]
    extern "C" fn plane(_p: Object, _n: *mut Vector, _s: *mut Vector, _i: i32) {}
    #[unsafe(export_name = "_ZNK23btConvexPointCloudShape8isInsideERK9btVector3f")]
    extern "C" fn inside(_p: Object, _d: *const Vector, _m: f32) -> bool {
        false
    }
    #[unsafe(export_name = "_ZNK23btConvexPointCloudShape9getVertexEiR9btVector3")]
    unsafe extern "C" fn vertex(p: Object, i: i32, out: *mut Vector) {
        unsafe { get_vertex(p, i, out) }
    }
}

pub(in crate::physics) mod multi {
    use super::*;
    bt_class!("18btMultiSphereShape","32btConvexInternalAabbCachingShape";23,internal_cache::SLOTS;
        0=>drop_self,1=>free,8=>inertia,9=>name,13=>bytes::<72>,14=>serialize,17=>point,19=>points);
    label!(c"MultiSphere");
    /// Limbs and the character collider use this exact class. Another class
    /// may advertise the same Bullet proxy type but override its support
    /// function. Never infer its storage or reorder those callbacks.
    pub(in crate::physics::shapes::api) unsafe fn builtin(p: Object) -> Option<Shape> {
        unsafe { (p.cast::<*const ()>().read() == VIRTUALS).then(|| shape(p)) }
    }
    unsafe extern "C" fn drop_self(p: Raw) {
        unsafe {
            (*field::<Array<f32>>(p, 136)).clear();
            (*field::<Array<Vector>>(p, 104)).clear()
        }
    }
    unsafe extern "C" fn free(p: Raw) {
        unsafe {
            drop_self(p);
            release(p.cast())
        }
    }
    unsafe fn shape(p: Object) -> Shape {
        unsafe {
            let positions = &*field::<Array<Vector>>(p.cast_mut(), 104);
            let radii = &*field::<Array<f32>>(p.cast_mut(), 136);
            Shape {
                kind: MULTI,
                count: positions.len,
                points: positions.data,
                radii: radii.data,
                up: 0,
                params: scaling(p),
                margin: effective_margin(p),
            }
        }
    }
    #[unsafe(export_name = "_ZN18btMultiSphereShapeC1EPK9btVector3PKfi")]
    pub(in crate::physics) unsafe extern "C" fn init(
        p: Raw,
        centers: *const Vector,
        radii: *const f32,
        n: i32,
    ) {
        unsafe {
            init_internal(p, VIRTUALS, 9);
            init_cache(p, 68);
            let mut pos = Array::default();
            let mut r = Array::default();
            pos.replace(centers, n.max(0));
            r.replace(radii, n.max(0));
            store(p, 104, pos);
            store(p, 136, r);
            recalc(p, 68)
        }
    }
    #[unsafe(export_name = "_ZN18btMultiSphereShapeC2EPK9btVector3PKfi")]
    unsafe extern "C" fn base_init(p: Raw, c: *const Vector, r: *const f32, n: i32) {
        unsafe { init(p, c, r, n) }
    }
    #[unsafe(export_name = "_ZNK18btMultiSphereShape21calculateLocalInertiaEfR9btVector3")]
    unsafe extern "C" fn inertia(p: Object, mass: f32, out: *mut Vector) {
        let mut v = vector(ZERO);
        unsafe {
            lich_shape_bounds_inertia(&read(p, 68), MULTI, 0., mass, &mut v);
            out.write(v)
        }
    }
    #[unsafe(export_name = "_ZNK18btMultiSphereShape37localGetSupportingVertexWithoutMarginERK9btVector3")]
    unsafe extern "C" fn point(p: Object, d: &Vector) -> Vector {
        unsafe { vector(shape(p).support(d.0, VIRTUAL).point) }
    }
    #[unsafe(export_name = "_ZNK18btMultiSphereShape49batchedUnitVectorGetSupportingVertexWithoutMarginEPK9btVector3PS0_i")]
    unsafe extern "C" fn points(p: Object, d: *const Vector, out: *mut Vector, n: i32) {
        unsafe { lich_shape_support(&shape(p), BATCH, d, out, n) }
    }
    #[unsafe(export_name = "_ZNK18btMultiSphereShape9serializeEPvP12btSerializer")]
    unsafe extern "C" fn serialize(p: Object, out: Raw, s: Raw) -> Name {
        unsafe {
            internal::serialize(p, out, s);
            let a = shape(p);
            store(out, 56, null_mut::<c_void>());
            store(out, 64, a.count);
            store(out, 68, 0i32);
            if a.count > 0 {
                let src = a.points.cast();
                store(out, 56, unique(s, src));
                let (chunk, buf) = allocate(s, 20, a.count);
                for i in 0..a.count as usize {
                    store(buf, 20 * i, *a.points.add(i));
                    store(buf, 20 * i + 16, *a.radii.add(i));
                }
                finish(s, chunk, c"btPositionAndRadius".as_ptr(), b"ARAY", src)
            }
        }
        c"btMultiSphereShapeData".as_ptr()
    }
}
