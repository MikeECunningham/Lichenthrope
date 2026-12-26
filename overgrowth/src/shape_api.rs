use super::super::bullet_abi::{allocate, field, finish, read, save_name, store, unique};
// Altered Rust implementation of Bullet 2.89 collision shapes.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Pointers},
    bullet_array::{Array, method},
    bullet_memory::release,
};
use super::*;
use std::{
    ffi::c_char,
    ptr::{null, null_mut},
};
type Object = *const c_void;
type Raw = *mut c_void;
type Name = *const c_char;
type SupportFn = extern "C" fn(Object, &Vector) -> Vector;
type AabbFn = extern "C" fn(Object, &Transform, *mut Vector, *mut Vector);
type ScalarFn = extern "C" fn(Object) -> f32;
type Serialize = extern "C" fn(Object, Raw, Raw) -> Name;
const EMPTY: *const () = null();
pub(in super::super) const IDENTITY: Transform = Transform {
    rows: [vector(X), vector([0., 1., 0.]), vector([0., 0., 1.])],
    origin: vector(ZERO),
};

// GCC reuses the tail padding of polymorphic base classes. This is the
// common prefix through m_collisionMargin. Only read the fields provided
// by the object's actual class, in particular for concave shape callbacks.
#[repr(C)]
struct Internal {
    table: *const (),
    kind: i32,
    user: Raw,
    index: i32,
    scaling: Vector,
    dims: MaybeUninit<Vector>,
    margin: f32,
    padding: MaybeUninit<f32>,
}
const _: () = assert!(size_of::<Internal>() == 72 && std::mem::offset_of!(Internal, margin) == 60);
unsafe fn header(p: Object) -> *const Internal {
    p.cast()
}
unsafe fn init_internal(p: Raw, table: *const (), kind: i32) {
    unsafe {
        p.cast::<Internal>().write(Internal {
            table,
            kind,
            user: null_mut(),
            index: -1,
            scaling: vector([1.; 3]),
            dims: MaybeUninit::uninit(),
            margin: 0.04,
            padding: MaybeUninit::uninit(),
        })
    }
}
pub(in super::super) unsafe fn shape_type(p: Object) -> i32 {
    unsafe { (*header(p)).kind }
}
unsafe fn implicit(p: Object) -> V {
    unsafe { (*header(p)).dims.assume_init().0 }
}
unsafe fn scaling(p: Object) -> V {
    unsafe { (*header(p)).scaling.0 }
}
unsafe fn effective_margin(p: Object) -> f32 {
    unsafe { method::<ScalarFn>(p, 12)(p) }
}
pub(in super::super) unsafe fn aabb(p: Object, t: &Transform) -> Bounds {
    let mut pair = [vector(ZERO); 2];
    unsafe { method::<AabbFn>(p, 2)(p, t, &raw mut pair[0], &raw mut pair[1]) }
    pair
}
unsafe fn bounds_out(out: Bounds, lo: *mut Vector, hi: *mut Vector) {
    unsafe {
        lo.write(out[0]);
        hi.write(out[1])
    }
}
unsafe fn xyz_out(out: Bounds, lo: *mut Vector, hi: *mut Vector) {
    unsafe {
        (*lo).0 = out[0].0;
        (*hi).0 = out[1].0
    }
}

extern "C" fn destroy(_p: Raw) {}
unsafe extern "C" fn dispose(p: Raw) {
    unsafe { release(p.cast()) }
}
extern "C" fn bytes<const N: i32>(_p: Object) -> i32 {
    N
}

pub(in super::super) mod base {
    use super::*;
    bt_class!("16btCollisionShape";16,[];
        0=>EMPTY,1=>EMPTY,3=>sphere,4=>disc,5=>threshold,10=>friction,13=>data_size,14=>serialize,15=>single);
    #[unsafe(export_name = "_ZNK16btCollisionShape38getAnisotropicRollingFrictionDirectionEv")]
    extern "C" fn friction(_p: Object) -> Vector {
        vector([1.; 3])
    }
    #[unsafe(export_name = "_ZNK16btCollisionShape28calculateSerializeBufferSizeEv")]
    extern "C" fn data_size(_p: Object) -> i32 {
        16
    }
    #[unsafe(export_name = "_ZNK16btCollisionShape17getBoundingSphereER9btVector3Rf")]
    unsafe extern "C" fn sphere(p: Object, out: *mut Vector, r: *mut f32) {
        unsafe {
            let pair = aabb(p, &IDENTITY);
            let mut center = vector(ZERO);
            r.write(lich_shape_bounding_sphere(&pair, &mut center));
            out.write(center)
        }
    }
    #[unsafe(export_name = "_ZNK16btCollisionShape20getAngularMotionDiscEv")]
    unsafe extern "C" fn disc(p: Object) -> f32 {
        let mut center = vector(ZERO);
        let mut radius = 0.;
        unsafe {
            method::<extern "C" fn(Object, *mut Vector, *mut f32)>(p, 3)(
                p,
                &mut center,
                &mut radius,
            )
        }
        lich_shape_angular_disc(&center, radius)
    }
    #[unsafe(export_name = "_ZNK16btCollisionShape20serializeSingleShapeEP12btSerializer")]
    pub(in super::super::super) unsafe extern "C" fn single(p: Object, s: Raw) {
        unsafe {
            let size = method::<extern "C" fn(Object) -> i32>(p, 13)(p);
            let (chunk, data) = allocate(s, size as usize, 1);
            let name = method::<Serialize>(p, 14)(p, data, s);
            finish(s, chunk, name, b"SHAP", p)
        }
    }
    #[unsafe(export_name = "_ZNK16btCollisionShape21calculateTemporalAabbERK11btTransformRK9btVector3S5_fRS3_S6_")]
    pub(in super::super::super) unsafe extern "C" fn temporal(
        p: Object,
        t: &Transform,
        v: &Vector,
        w: &Vector,
        dt: f32,
        lo: *mut Vector,
        hi: *mut Vector,
    ) {
        unsafe {
            let mut out = [vector(ZERO); 2];
            let pair = aabb(p, t);
            lich_shape_temporal(&pair, v, w, method::<ScalarFn>(p, 4)(p), dt, &mut out);
            bounds_out(out, lo, hi)
        }
    }
    #[unsafe(export_name = "_ZNK16btCollisionShape27getContactBreakingThresholdEf")]
    unsafe extern "C" fn threshold(p: Object, factor: f32) -> f32 {
        unsafe { method::<ScalarFn>(p, 4)(p) * factor }
    }
    #[unsafe(export_name = "_ZNK16btCollisionShape9serializeEPvP12btSerializer")]
    pub(in super::super::super) unsafe extern "C" fn serialize(
        p: Object,
        out: Raw,
        s: Raw,
    ) -> Name {
        unsafe {
            store(out, 0, save_name(s, p));
            store(out, 8, shape_type(p));
            store(out, 12, 0i32)
        }
        c"btCollisionShapeData".as_ptr()
    }
    #[unsafe(export_name = "btBulletCollisionProbe")]
    extern "C" fn probe() {}
}
unsafe fn sphere_radius(p: Object) -> f32 {
    unsafe { implicit(p)[0] * scaling(p)[0] }
}
unsafe fn primitive(p: Object) -> Shape {
    let mut s = Shape {
        points: null(),
        radii: null(),
        count: 0,
        kind: -1,
        up: 0,
        margin: 0.,
        params: ZERO,
    };
    unsafe {
        let ty = shape_type(p);
        s.kind = match ty {
            8 => {
                s.params = implicit(p);
                s.margin = sphere_radius(p);
                SPHERE
            }
            0 | 10 | 13 => {
                s.params = implicit(p);
                s.margin = (*header(p)).margin;
                if ty == 0 {
                    BOX
                } else {
                    s.up = read(p, 68);
                    if ty == 10 { CAPSULE } else { CYLINDER }
                }
            }
            1 => {
                s.margin = (*header(p)).margin;
                s.count = 3;
                s.points = p.cast::<u8>().add(80).cast();
                TRIANGLE
            }
            4 => {
                let a = &*p.cast::<u8>().add(120).cast::<Array<Vector>>();
                s.points = a.data;
                s.count = a.len;
                s.params = scaling(p);
                HULL
            }
            5 => {
                s.points = read(p, 120);
                s.count = read(p, 128);
                s.params = scaling(p);
                CLOUD
            }
            _ => -1,
        }
    }
    s
}
/// GJK queries the same two immutable shapes in several directions. Decode
/// the Bullet layout once for that search, retaining the virtual fallback
/// for shapes whose support function is supplied by the caller.
pub(in super::super) struct SupportMap {
    pub(in super::super) object: Object,
    geometry: Shape,
}
impl SupportMap {
    pub(in super::super) unsafe fn new(object: Object) -> Self {
        // Multi-spheres have their own virtual bounds and inertia. Only
        // specialize the support query, not the general shape classifier.
        let geometry = unsafe {
            let basic = primitive(object);
            if basic.kind < 0 && shape_type(object) == 9 {
                points::multi::builtin(object).unwrap_or(basic)
            } else {
                basic
            }
        };
        Self { object, geometry }
    }

    /// Only these maps answer from immutable geometry. Custom support
    /// callbacks may be stateful and must see every original probe in order.
    pub(in super::super) fn is_primitive(&self) -> bool {
        self.geometry.kind >= 0
    }

    /// Same normalization and margin application as convex::support.
    /// Query the margin by its original virtual route on custom shapes.
    #[inline]
    pub(in super::super) unsafe fn sample(&self, d: V, with_margin: bool) -> V {
        if !with_margin {
            return unsafe { self.vertex(d) };
        }
        let dir = margin_direction(d);
        let point = unsafe { self.vertex(dir) };
        let margin = match self.geometry.kind {
            SPHERE | MULTI | BOX | TRIANGLE | CYLINDER | CAPSULE => self.geometry.margin,
            _ => unsafe { convex::margin(self.object) },
        };
        add(point, scale(dir, margin))
    }

    /// The shape and its vertex arrays must still be live and unchanged.
    #[inline]
    pub(in super::super) unsafe fn vertex(&self, d: V) -> V {
        let s = &self.geometry;
        match s.kind {
            // Repeated triangle and hull queries need only the witness.
            // Avoid dispatching through the batch/virtual shape interface.
            SPHERE => ZERO,
            TRIANGLE => triangle(unsafe { s.points() }, d),
            HULL | CLOUD => hull(unsafe { s.points() }, s.params, d, false).point,
            MULTI if s.count > 0 => {
                let radii = unsafe { slice::from_raw_parts(s.radii, s.count as usize) };
                multi_sphere(unsafe { s.points() }, radii, s.params, s.margin, d, false).point
            }
            ..0 => unsafe { method::<SupportFn>(self.object, 17)(self.object, &vector(d)).0 },
            _ => unsafe { s.support(d, NONVIRTUAL).point },
        }
    }
}

unsafe extern "C" fn get_support(p: Object, d: &Vector, out: &mut Vector) {
    *out = unsafe { method::<SupportFn>(p, 16)(p, d) }
}
unsafe fn cached(
    p: Object,
    offset: usize,
    margin: f32,
    t: &Transform,
    lo: *mut Vector,
    hi: *mut Vector,
) {
    let mut out = [vector(ZERO); 2];
    unsafe {
        let local = read::<Bounds>(p, offset);
        lich_shape_cached_bounds(&local, margin, t, &mut out);
        bounds_out(out, lo, hi)
    }
}
unsafe fn recalc(p: Raw, offset: usize) {
    unsafe {
        let mut out = [vector(ZERO); 2];
        store(p, offset + 32, true);
        lich_shape_recalc(p, method(p, 19), (*header(p)).margin, &mut out);
        xyz_out(out, field(p, offset), field(p, offset + 16))
    }
}
unsafe fn init_cache(p: Raw, offset: usize) {
    unsafe {
        store(p, offset, [vector([1.; 3]), vector([-1.; 3])]);
        store(p, offset + 32, false)
    }
}
mod convex {
    use super::*;
    bt_class!("13btConvexShape","16btCollisionShape";23,base::SLOTS;18=>project);
    #[unsafe(export_name = "_ZN13btConvexShapeC1Ev")]
    unsafe extern "C" fn init(p: Raw) {
        unsafe {
            store(p, 0, VIRTUALS);
            store(p, 8, 35i32);
            store(p, 16, null_mut::<c_void>());
            store(p, 24, -1i32)
        }
    }
    #[unsafe(export_name = "_ZN13btConvexShapeC2Ev")]
    unsafe extern "C" fn base_init(p: Raw) {
        unsafe { init(p) }
    }
    #[unsafe(export_name = "_ZN13btConvexShapeD0Ev")]
    unsafe extern "C" fn free(p: Raw) {
        unsafe { dispose(p) }
    }
    #[unsafe(export_name = "_ZN13btConvexShapeD1Ev")]
    extern "C" fn drop_self(_p: Raw) {}
    #[unsafe(export_name = "_ZN13btConvexShapeD2Ev")]
    extern "C" fn drop_base(_p: Raw) {}
    #[unsafe(export_name = "_ZNK13btConvexShape17getAabbNonVirtualERK11btTransformR9btVector3S4_")]
    unsafe extern "C" fn bounds(p: Object, t: &Transform, lo: *mut Vector, hi: *mut Vector) {
        unsafe {
            let s = primitive(p);
            match s.kind {
                -1 => method::<AabbFn>(p, 2)(p, t, lo, hi),
                HULL | CLOUD => cached(p, 80, (*header(p)).margin, t, lo, hi),
                _ => {
                    let mut out = [vector(ZERO); 2];
                    lich_shape_bounds(&s, t, &mut out);
                    bounds_out(out, lo, hi)
                }
            }
        }
    }
    #[unsafe(export_name = "_ZNK13btConvexShape19getMarginNonVirtualEv")]
    pub(super) unsafe extern "C" fn margin(p: Object) -> f32 {
        unsafe {
            match shape_type(p) {
                8 => sphere_radius(p),
                0 | 1 | 4 | 5 | 10 | 11 | 13 => (*header(p)).margin,
                _ => effective_margin(p),
            }
        }
    }
    #[unsafe(export_name = "_ZNK13btConvexShape31localGetSupportVertexNonVirtualERK9btVector3")]
    pub(super) unsafe extern "C" fn support(p: Object, d: &Vector) -> Vector {
        let dir = vector(margin_direction(d.0));
        unsafe { vector(add(core(p, &dir).0, scale(dir.0, margin(p)))) }
    }
    #[unsafe(export_name = "_ZNK13btConvexShape44localGetSupportVertexWithoutMarginNonVirtualERK9btVector3")]
    pub(super) unsafe extern "C" fn core(p: Object, d: &Vector) -> Vector {
        unsafe {
            let s = primitive(p);
            if s.kind < 0 {
                method::<SupportFn>(p, 17)(p, d)
            } else {
                vector(s.support(d.0, NONVIRTUAL).point)
            }
        }
    }
    #[unsafe(export_name = "_ZNK13btConvexShape7projectERK11btTransformRK9btVector3RfS6_RS3_S7_")]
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
            lich_shape_project(p, get_support, t, d, &mut out);
            min.write(out.min);
            max.write(out.max);
            lo.write(out.lo);
            hi.write(out.hi)
        }
    }
}
mod internal {
    use super::*;
    bt_class!("21btConvexInternalShape","13btConvexShape";23,convex::SLOTS;
        2=>get,6=>set_scale,7=>get_scale,11=>set_margin,12=>get_margin,
        13=>bytes::<56>,14=>serialize,16=>support,20=>slow,21=>none,22=>nop);
    #[unsafe(export_name = "_ZN21btConvexInternalShape15setLocalScalingERK9btVector3")]
    pub(super) unsafe extern "C" fn set_scale(p: Raw, s: &Vector) {
        unsafe { (*p.cast::<Internal>()).scaling = vector(s.0.map(f32::abs)) }
    }
    #[unsafe(export_name = "_ZN21btConvexInternalShapeC1Ev")]
    unsafe extern "C" fn init(p: Raw) {
        unsafe { init_internal(p, VIRTUALS, 35) }
    }
    #[unsafe(export_name = "_ZN21btConvexInternalShapeC2Ev")]
    unsafe extern "C" fn init_base(p: Raw) {
        unsafe { init(p) }
    }
    #[unsafe(export_name = "_ZNK21btConvexInternalShape11getAabbSlowERK11btTransformR9btVector3S4_")]
    unsafe extern "C" fn slow(p: Object, t: &Transform, lo: *mut Vector, hi: *mut Vector) {
        let mut out = [vector(ZERO); 2];
        unsafe {
            lich_shape_slow_bounds(p, get_support, t, effective_margin(p), &mut out);
            xyz_out(out, lo, hi)
        }
    }
    #[unsafe(export_name = "_ZNK21btConvexInternalShape24localGetSupportingVertexERK9btVector3")]
    pub(super) unsafe extern "C" fn support(p: Object, d: &Vector) -> Vector {
        unsafe {
            let point = method::<SupportFn>(p, 17)(p, d);
            let m = effective_margin(p);
            if m == 0. {
                point
            } else {
                vector(add(point.0, scale(margin_direction(d.0), m)))
            }
        }
    }
    unsafe extern "C" fn get(p: Object, t: &Transform, lo: *mut Vector, hi: *mut Vector) {
        unsafe { method::<AabbFn>(p, 20)(p, t, lo, hi) }
    }
    unsafe extern "C" fn get_scale(p: Object) -> *const Vector {
        unsafe { &raw const (*header(p)).scaling }
    }
    unsafe extern "C" fn get_margin(p: Object) -> f32 {
        unsafe { (*header(p)).margin }
    }
    unsafe extern "C" fn set_margin(p: Raw, m: f32) {
        unsafe { (*p.cast::<Internal>()).margin = m }
    }
    extern "C" fn none(_p: Object) -> i32 {
        0
    }
    extern "C" fn nop(_p: Object, _idx: i32, _out: *mut Vector) {}
    pub(in super::super::super) unsafe extern "C" fn serialize(
        p: Object,
        out: Raw,
        s: Raw,
    ) -> Name {
        unsafe {
            base::serialize(p, out, s);
            store(out, 16, (*header(p)).scaling);
            store(out, 32, (*header(p)).dims);
            store(out, 48, (*header(p)).margin);
            store(out, 52, 0i32)
        }
        c"btConvexInternalShapeData".as_ptr()
    }
}
mod internal_cache {
    use super::*;
    bt_class!("32btConvexInternalAabbCachingShape","21btConvexInternalShape";23,internal::SLOTS;2=>get,6=>set_scale);
    #[unsafe(export_name = "_ZN32btConvexInternalAabbCachingShape15recalcLocalAabbEv")]
    unsafe extern "C" fn refresh(p: Raw) {
        unsafe { recalc(p, 68) }
    }
    #[unsafe(export_name = "_ZN32btConvexInternalAabbCachingShape15setLocalScalingERK9btVector3")]
    unsafe extern "C" fn set_scale(p: Raw, s: &Vector) {
        unsafe {
            internal::set_scale(p, s);
            refresh(p)
        }
    }
    #[unsafe(export_name = "_ZN32btConvexInternalAabbCachingShapeC1Ev")]
    unsafe extern "C" fn init(p: Raw) {
        unsafe {
            init_internal(p, VIRTUALS, 35);
            init_cache(p, 68)
        }
    }
    #[unsafe(export_name = "_ZN32btConvexInternalAabbCachingShapeC2Ev")]
    unsafe extern "C" fn init_base(p: Raw) {
        unsafe { init(p) }
    }
    #[unsafe(export_name = "_ZNK32btConvexInternalAabbCachingShape7getAabbERK11btTransformR9btVector3S4_")]
    unsafe extern "C" fn get(p: Object, t: &Transform, lo: *mut Vector, hi: *mut Vector) {
        unsafe { cached(p, 68, effective_margin(p), t, lo, hi) }
    }
}

mod poly {
    use super::super::super::{hull_computer::lich_hull_features, polyhedron::api as hull};
    use super::*;
    use hull::Hull;
    bt_class!("23btPolyhedralConvexShape","21btConvexInternalShape";32,internal::SLOTS;
        8=>inertia,17=>core,19=>batch,23=>features,24=>set);
    unsafe fn slot(p: Raw) -> *mut *mut Hull {
        unsafe { field(p, 72) }
    }
    unsafe fn count(p: Object) -> i32 {
        unsafe { method::<extern "C" fn(Object) -> i32>(p, 25)(p) }
    }
    pub(super) unsafe fn construct(p: Raw, table: *const (), kind: i32) {
        unsafe {
            init_internal(p, table, kind);
            slot(p).write(null_mut())
        }
    }
    #[unsafe(export_name = "_ZN23btPolyhedralConvexShape21setPolyhedralFeaturesER18btConvexPolyhedron")]
    unsafe extern "C" fn set(p: Raw, src: *const Hull) {
        unsafe {
            let dest = &mut *slot(p);
            if dest.is_null() {
                *dest = Hull::create()
            }
            if !std::ptr::eq(*dest, src) {
                (**dest).copy_from(&*src)
            }
        }
    }
    #[unsafe(export_name = "_ZN23btPolyhedralConvexShape28initializePolyhedralFeaturesEi")]
    unsafe extern "C" fn features(p: Raw, shift: i32) -> bool {
        unsafe {
            destroy(p);
            let result = Hull::create();
            slot(p).write(result);
            let margin = if shift != 0 { effective_margin(p) } else { 0. };
            let ok = lich_hull_features(
                p,
                count(p),
                method(p, 28),
                shift != 0,
                margin,
                result.cast(),
                hull::vertices,
                hull::face,
            );
            if ok {
                hull::init(result)
            } else {
                destroy(p)
            }
            ok
        }
    }
    #[unsafe(export_name = "_ZN23btPolyhedralConvexShapeC1Ev")]
    unsafe extern "C" fn init(p: Raw) {
        unsafe { construct(p, VIRTUALS, 35) }
    }
    #[unsafe(export_name = "_ZN23btPolyhedralConvexShapeC2Ev")]
    unsafe extern "C" fn base_init(p: Raw) {
        unsafe { init(p) }
    }
    #[unsafe(export_name = "_ZN23btPolyhedralConvexShapeD0Ev")]
    pub(super) unsafe extern "C" fn dispose(p: Raw) {
        unsafe {
            destroy(p);
            release(p.cast())
        }
    }
    #[unsafe(export_name = "_ZN23btPolyhedralConvexShapeD1Ev")]
    pub(super) unsafe extern "C" fn destroy(p: Raw) {
        unsafe {
            let old = slot(p).replace(null_mut());
            if !old.is_null() {
                hull::dispose(old)
            }
        }
    }
    #[unsafe(export_name = "_ZN23btPolyhedralConvexShapeD2Ev")]
    unsafe extern "C" fn destroy_base(p: Raw) {
        unsafe { destroy(p) }
    }
    #[unsafe(export_name = "_ZNK23btPolyhedralConvexShape21calculateLocalInertiaEfR9btVector3")]
    unsafe extern "C" fn inertia(p: Object, mass: f32, out: *mut Vector) {
        unsafe {
            let m = effective_margin(p);
            let local = aabb(p, &IDENTITY);
            let mut v = vector(ZERO);
            lich_shape_bounds_inertia(&local, POLY, m, mass, &mut v);
            out.write(v)
        }
    }
    #[unsafe(export_name = "_ZNK23btPolyhedralConvexShape37localGetSupportingVertexWithoutMarginERK9btVector3")]
    unsafe extern "C" fn core(p: Object, d: &Vector) -> Vector {
        let mut out = vector(ZERO);
        unsafe { lich_shape_poly_support(p, method(p, 28), count(p), VIRTUAL, d, &mut out, 1) }
        out
    }
    #[unsafe(export_name = "_ZNK23btPolyhedralConvexShape49batchedUnitVectorGetSupportingVertexWithoutMarginEPK9btVector3PS0_i")]
    unsafe extern "C" fn batch(p: Object, d: *const Vector, out: *mut Vector, n: i32) {
        unsafe { lich_shape_poly_support(p, method(p, 28), count(p), BATCH, d, out, n) }
    }
}
mod poly_cache {
    use super::*;
    bt_class!("34btPolyhedralConvexAabbCachingShape","23btPolyhedralConvexShape";32,poly::SLOTS;2=>get,6=>set_scale);
    #[unsafe(export_name = "_ZN34btPolyhedralConvexAabbCachingShape15recalcLocalAabbEv")]
    unsafe extern "C" fn refresh(p: Raw) {
        unsafe { recalc(p, 80) }
    }
    #[unsafe(export_name = "_ZN34btPolyhedralConvexAabbCachingShape15setLocalScalingERK9btVector3")]
    unsafe extern "C" fn set_scale(p: Raw, s: &Vector) {
        unsafe {
            internal::set_scale(p, s);
            refresh(p)
        }
    }
    #[unsafe(export_name = "_ZN34btPolyhedralConvexAabbCachingShapeC1Ev")]
    unsafe extern "C" fn init(p: Raw) {
        unsafe {
            poly::construct(p, VIRTUALS, 35);
            init_cache(p, 80)
        }
    }
    #[unsafe(export_name = "_ZN34btPolyhedralConvexAabbCachingShapeC2Ev")]
    unsafe extern "C" fn base_init(p: Raw) {
        unsafe { init(p) }
    }
    #[unsafe(export_name = "_ZNK34btPolyhedralConvexAabbCachingShape7getAabbERK11btTransformR9btVector3S4_")]
    unsafe extern "C" fn get(p: Object, t: &Transform, lo: *mut Vector, hi: *mut Vector) {
        unsafe { cached(p, 80, effective_margin(p), t, lo, hi) }
    }
}
macro_rules! label {
    ($n:literal) => {
        extern "C" fn name(_p: Object) -> Name {
            $n.as_ptr()
        }
    };
}
extern "C" fn fixed<const N: i32>(_p: Object) -> i32 {
    N
}
unsafe extern "C" fn batch(p: Object, d: *const Vector, out: *mut Vector, n: i32) {
    unsafe { lich_shape_support(&primitive(p), BATCH, d, out, n) }
}
unsafe extern "C" fn core(p: Object, d: &Vector) -> Vector {
    unsafe { vector(primitive(p).support(d.0, VIRTUAL).point) }
}
unsafe fn bounds_primitive(p: Object, t: &Transform, lo: *mut Vector, hi: *mut Vector) {
    unsafe {
        let mut s = primitive(p);
        s.margin = effective_margin(p);
        if s.kind == SPHERE {
            s.params = ZERO
        }
        let mut out = [vector(ZERO); 2];
        lich_shape_bounds(&s, t, &mut out);
        bounds_out(out, lo, hi)
    }
}
unsafe fn inertia_primitive(p: Object, mass: f32, out: *mut Vector) {
    unsafe {
        let mut s = primitive(p);
        s.margin = effective_margin(p);
        let mut value = vector(ZERO);
        lich_shape_inertia(&s, mass, &mut value);
        if s.kind == CAPSULE {
            (*out).0 = value.0
        } else {
            out.write(value)
        }
    }
}
unsafe fn half(p: Object) -> V {
    unsafe { add(implicit(p), [effective_margin(p); 3]) }
}
unsafe fn dimensions(p: Raw, d: V) {
    unsafe {
        (*p.cast::<Internal>()).dims.write(vector(d));
    }
}
unsafe extern "C" fn preserve_margin(p: Raw, m: f32) {
    unsafe {
        let full = half(p);
        (*p.cast::<Internal>()).margin = m;
        dimensions(p, sub(full, [m; 3]))
    }
}
unsafe extern "C" fn preserve_scale(p: Raw, s: &Vector) {
    unsafe {
        let (full, old, margin) = (half(p), scaling(p), effective_margin(p));
        internal::set_scale(p, s);
        let new = scaling(p);
        dimensions(p, from_fn(|i| full[i] / old[i] * new[i] - margin))
    }
}
unsafe fn safe_half(p: Raw, d: &Vector) {
    unsafe {
        dimensions(p, sub(d.0, [0.04; 3]));
        let safe = d.0.into_iter().fold(f32::MAX, f32::min) * 0.1;
        if safe < 0.04 {
            preserve_margin(p, safe)
        }
    }
}
unsafe extern "C" fn main_axis(p: Object) -> Vector {
    unsafe { vector(axis(read::<i32>(p, 68) as usize, 1.)) }
}
unsafe extern "C" fn axial_data(p: Object, out: Raw, s: Raw) -> Name {
    unsafe {
        internal::serialize(p, out, s);
        store(out, 56, read::<i32>(p, 68));
        store(out, 60, 0i32);
        if shape_type(p) == 10 {
            c"btCapsuleShapeData".as_ptr()
        } else {
            c"btCylinderShapeData".as_ptr()
        }
    }
}
#[path = "shape_primitives.rs"]
pub(in crate::physics) mod primitives;

// Stack triangle used by mesh queries. Its virtual table is also exported
// for native callers constructing the header-only btTriangleShape.
pub(in super::super) unsafe fn triangle_shape(p: Raw, vertices: *const c_void, margin: f32) {
    unsafe {
        poly::construct(p, triangle_class::VIRTUALS, 1);
        store(p, 60, margin);
        std::ptr::copy_nonoverlapping(vertices.cast::<Vector>(), field(p, 80), 3)
    }
}
mod triangle_class {
    use super::*;
    use crate::collision::cross;
    bt_class!("15btTriangleShape","23btPolyhedralConvexShape";33,poly::SLOTS;
        0=>poly::destroy,1=>poly::dispose,8=>zero,9=>name,17=>core,19=>batch,21=>fixed::<2>,22=>preferred,
        25=>fixed::<3>,26=>fixed::<3>,27=>edge,28=>vertex,29=>fixed::<1>,30=>plane,31=>inside,32=>equation);
    label!(c"Triangle");
    unsafe extern "C" fn zero(_p: Object, _m: f32, out: *mut Vector) {
        unsafe { out.write(vector(ZERO)) }
    }
    unsafe extern "C" fn vertex(p: Object, i: i32, out: *mut Vector) {
        unsafe { out.write(read(p, 80 + i as usize * 16)) }
    }
    unsafe extern "C" fn edge(p: Object, i: i32, a: *mut Vector, b: *mut Vector) {
        unsafe {
            let fetch = method::<extern "C" fn(Object, i32, *mut Vector)>(p, 28);
            fetch(p, i, a);
            fetch(p, (i + 1) % 3, b)
        }
    }
    fn unit(v: V) -> V {
        scale(v, 1. / length(v))
    }
    unsafe fn normal(p: Object) -> V {
        let [a, b, c] = unsafe { read::<[Vector; 3]>(p, 80) }.map(|v| v.0);
        unit(cross(sub(b, a), sub(c, a)))
    }
    unsafe extern "C" fn preferred(p: Object, i: i32, out: *mut Vector) {
        unsafe {
            let n = normal(p);
            out.write(vector(if i == 0 { n } else { n.map(|x| -x) }))
        }
    }
    unsafe extern "C" fn equation(p: Object, _i: i32, n: *mut Vector, s: *mut Vector) {
        unsafe {
            n.write(vector(normal(p)));
            s.write(read(p, 80))
        }
    }
    unsafe extern "C" fn plane(p: Object, n: *mut Vector, s: *mut Vector, i: i32) {
        unsafe { method::<extern "C" fn(Object, i32, *mut Vector, *mut Vector)>(p, 32)(p, i, n, s) }
    }
    unsafe extern "C" fn inside(p: Object, x: &Vector, tol: f32) -> bool {
        unsafe {
            let n = normal(p);
            let d = dot(x.0, n) - dot(read::<Vector>(p, 80).0, n);
            if !(d >= -tol && d <= tol) {
                return false;
            }
            let fetch = method::<extern "C" fn(Object, i32, *mut Vector, *mut Vector)>(p, 27);
            for i in 0..3 {
                let mut a = vector(ZERO);
                let mut b = vector(ZERO);
                fetch(p, i, &mut a, &mut b);
                let axis = unit(cross(sub(b.0, a.0), n));
                if dot(x.0, axis) - dot(a.0, axis) < -tol {
                    return false;
                }
            }
        }
        true
    }
}

#[path = "shape_points.rs"]
pub(in crate::physics) mod points;

#[path = "shape_aux.rs"]
pub(in super::super) mod auxiliary;

mod concave {
    use super::*;
    bt_class!("14btConcaveShape","16btCollisionShape";17,base::SLOTS;11=>set_margin,12=>margin);
    pub(super) unsafe fn init(p: Raw, table: *const (), kind: i32) {
        unsafe {
            store(p, 0, table);
            store(p, 8, kind);
            store(p, 16, null_mut::<c_void>());
            store(p, 24, -1i32);
            store(p, 28, 0f32)
        }
    }
    #[unsafe(export_name = "_ZN14btConcaveShapeC1Ev")]
    unsafe extern "C" fn construct(p: Raw) {
        unsafe { init(p, VIRTUALS, 35) }
    }
    #[unsafe(export_name = "_ZN14btConcaveShapeC2Ev")]
    unsafe extern "C" fn construct_base(p: Raw) {
        unsafe { construct(p) }
    }
    #[unsafe(export_name = "_ZN14btConcaveShape9setMarginEf")]
    unsafe extern "C" fn set_margin(p: Raw, m: f32) {
        unsafe { store(p, 28, m) }
    }
    #[unsafe(export_name = "_ZNK14btConcaveShape9getMarginEv")]
    unsafe extern "C" fn margin(p: Object) -> f32 {
        unsafe { read(p, 28) }
    }
    #[unsafe(export_name = "_ZN14btConcaveShapeD0Ev")]
    unsafe extern "C" fn free(p: Raw) {
        unsafe { dispose(p) }
    }
    #[unsafe(export_name = "_ZN14btConcaveShapeD1Ev")]
    extern "C" fn drop_self(_p: Raw) {}
    #[unsafe(export_name = "_ZN14btConcaveShapeD2Ev")]
    extern "C" fn drop_base(_p: Raw) {}
}
#[path = "shape_mesh.rs"]
pub(in super::super) mod mesh;

pub(in super::super) const CONCAVE: [*const (); 17] = concave::SLOTS;
pub(in super::super) unsafe fn init_concave(p: Raw, table: *const (), kind: i32) {
    unsafe { concave::init(p, table, kind) }
}
pub(in super::super) const BASE: [*const (); 16] = base::SLOTS;

pub(in super::super) unsafe fn sphere_shape(p: Raw, r: f32) {
    unsafe { primitives::init_sphere(p, r) }
}

mod mesh_face {
    use super::*;
    bt_class!("17btTriangleShapeEx","15btTriangleShape";33,triangle_class::SLOTS;2=>bounds);
    unsafe extern "C" fn bounds(p: Object, t: &Transform, lo: *mut Vector, hi: *mut Vector) {
        unsafe {
            let face = read::<[Vector; 3]>(p, 80).map(|v| {
                std::array::from_fn(|i| crate::collision::dot(t.rows[i].0, v.0) + t.origin.0[i])
            });
            let [a, b] = super::super::super::gimpact_bvh::api::face_bounds(face, read(p, 60));
            lo.write(vector(a));
            hi.write(vector(b))
        }
    }
}
pub(in super::super) unsafe fn mesh_triangle(p: Raw, v: Object, m: f32) {
    unsafe {
        triangle_shape(p, v, m);
        store(p, 0, mesh_face::VIRTUALS)
    }
}

#[path = "convex2d.rs"]
mod plane_shape;
