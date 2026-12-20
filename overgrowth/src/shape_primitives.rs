// Altered Rust port of Bullet 2.89 primitive shapes. See ../BULLET-LICENSE.txt.
use super::*;

mod sphere {
    use super::*;
    bt_class!("13btSphereShape","21btConvexInternalShape";23,internal::SLOTS;
        0=>destroy,1=>dispose,2=>bounds,8=>inertia,9=>name,12=>margin,
        16=>surface,17=>point,19=>points);
    label!(c"SPHERE");
    unsafe extern "C" fn margin(p: Object) -> f32 {
        unsafe { sphere_radius(p) }
    }
    #[unsafe(export_name = "_ZNK13btSphereShape21calculateLocalInertiaEfR9btVector3")]
    unsafe extern "C" fn inertia(p: Object, mass: f32, out: *mut Vector) {
        unsafe { inertia_primitive(p, mass, out) }
    }
    #[unsafe(export_name = "_ZNK13btSphereShape24localGetSupportingVertexERK9btVector3")]
    unsafe extern "C" fn surface(p: Object, d: &Vector) -> Vector {
        unsafe {
            let base = method::<SupportFn>(p, 17)(p, d);
            vector(add(
                base.0,
                scale(margin_direction(d.0), effective_margin(p)),
            ))
        }
    }
    #[unsafe(export_name = "_ZNK13btSphereShape37localGetSupportingVertexWithoutMarginERK9btVector3")]
    extern "C" fn point(_p: Object, _d: *const Vector) -> Vector {
        vector(ZERO)
    }
    #[unsafe(export_name = "_ZNK13btSphereShape49batchedUnitVectorGetSupportingVertexWithoutMarginEPK9btVector3PS0_i")]
    unsafe extern "C" fn points(_p: Object, _d: *const Vector, out: *mut Vector, n: i32) {
        if n > 0 {
            unsafe { out.write_bytes(0, n as usize) }
        }
    }
    #[unsafe(export_name = "_ZNK13btSphereShape7getAabbERK11btTransformR9btVector3S4_")]
    unsafe extern "C" fn bounds(p: Object, t: &Transform, lo: *mut Vector, hi: *mut Vector) {
        unsafe { bounds_primitive(p, t, lo, hi) }
    }
}
pub(in crate::physics) mod obb {
    use super::*;
    bt_class!("10btBoxShape","23btPolyhedralConvexShape";33,poly::SLOTS;
        0=>poly::destroy,1=>poly::dispose,2=>bounds,6=>preserve_scale,8=>inertia,9=>name,11=>preserve_margin,
        16=>surface,17=>core,19=>batch,21=>fixed::<6>,22=>preferred,25=>fixed::<8>,26=>fixed::<12>,
        27=>edge,28=>vertex,29=>fixed::<6>,30=>plane,31=>inside,32=>equation);
    label!(c"Box");
    #[unsafe(export_name = "_ZN10btBoxShapeC1ERK9btVector3")]
    pub(in crate::physics) unsafe extern "C" fn init(p: Raw, d: &Vector) {
        unsafe {
            poly::construct(p, VIRTUALS, 0);
            safe_half(p, d)
        }
    }
    #[unsafe(export_name = "_ZN10btBoxShapeC2ERK9btVector3")]
    unsafe extern "C" fn init_base(p: Raw, d: &Vector) {
        unsafe { init(p, d) }
    }
    #[unsafe(export_name = "_ZNK10btBoxShape21calculateLocalInertiaEfR9btVector3")]
    unsafe extern "C" fn inertia(p: Object, mass: f32, out: *mut Vector) {
        unsafe { inertia_primitive(p, mass, out) }
    }
    #[unsafe(export_name = "_ZNK10btBoxShape7getAabbERK11btTransformR9btVector3S4_")]
    unsafe extern "C" fn bounds(p: Object, t: &Transform, lo: *mut Vector, hi: *mut Vector) {
        unsafe { bounds_primitive(p, t, lo, hi) }
    }
    fn face_normal(i: i32) -> V {
        axis(i as usize / 2, if i % 2 == 0 { 1. } else { -1. })
    }
    unsafe extern "C" fn preferred(_p: Object, i: i32, out: *mut Vector) {
        unsafe { out.write(vector(face_normal(i))) }
    }
    unsafe extern "C" fn surface(p: Object, d: &Vector) -> Vector {
        let h = unsafe { half(p) };
        vector(from_fn(|i| if d.0[i] >= 0. { h[i] } else { -h[i] }))
    }
    unsafe extern "C" fn vertex(p: Object, i: i32, out: *mut Vector) {
        let h = unsafe { half(p) };
        unsafe {
            out.write(vector(from_fn(|k| {
                let s = ((i >> k) & 1) as f32;
                h[k] * (1. - s) - h[k] * s
            })))
        }
    }
    unsafe extern "C" fn edge(p: Object, i: i32, a: *mut Vector, b: *mut Vector) {
        const EDGES: [[i32; 2]; 12] = [
            [0, 1],
            [0, 2],
            [1, 3],
            [2, 3],
            [0, 4],
            [1, 5],
            [2, 6],
            [3, 7],
            [4, 5],
            [4, 6],
            [5, 7],
            [6, 7],
        ];
        let [u, v] = EDGES.get(i as usize).copied().unwrap_or([0, 0]);
        unsafe {
            let fetch = method::<extern "C" fn(Object, i32, *mut Vector)>(p, 28);
            fetch(p, u, a);
            fetch(p, v, b)
        }
    }
    unsafe extern "C" fn equation(p: Object, out: *mut Vector, i: i32) {
        unsafe {
            out.write(Vector(
                face_normal(i),
                MaybeUninit::new(-implicit(p)[i as usize / 2]),
            ))
        }
    }
    unsafe extern "C" fn plane(p: Object, n: *mut Vector, s: *mut Vector, i: i32) {
        unsafe {
            let mut eq = vector(ZERO);
            method::<extern "C" fn(Object, *mut Vector, i32)>(p, 32)(p, &mut eq, i);
            n.write(vector(eq.0));
            s.write(method::<SupportFn>(p, 16)(p, &vector(eq.0.map(|v| -v))))
        }
    }
    unsafe extern "C" fn inside(p: Object, x: &Vector, tol: f32) -> bool {
        let h = unsafe { implicit(p) };
        crate::physics::abi_bool::canonical(
            (0..3).all(|i| x.0[i] <= h[i] + tol && x.0[i] >= -h[i] - tol),
        )
    }
}

mod cylinder {
    use super::*;
    bt_class!("15btCylinderShape","21btConvexInternalShape";24,internal::SLOTS;
        0=>destroy,1=>dispose,2=>bounds,6=>preserve_scale,8=>inertia,9=>name,10=>main_axis,11=>preserve_margin,
        13=>bytes::<64>,14=>axial_data,17=>point,19=>points,23=>radius);
    label!(c"CylinderY");
    unsafe fn create(p: Raw, d: &Vector, table: *const (), up: i32) {
        unsafe {
            init_internal(p, table, 13);
            store(p, 68, up);
            safe_half(p, d)
        }
    }
    unsafe extern "C" fn radius(p: Object) -> f32 {
        unsafe { half(p)[0] }
    }
    #[unsafe(export_name = "_ZN15btCylinderShapeC1ERK9btVector3")]
    unsafe extern "C" fn init(p: Raw, d: &Vector) {
        unsafe { create(p, d, VIRTUALS, 1) }
    }
    #[unsafe(export_name = "_ZN15btCylinderShapeC2ERK9btVector3")]
    unsafe extern "C" fn init_base(p: Raw, d: &Vector) {
        unsafe { init(p, d) }
    }
    #[unsafe(export_name = "_ZNK15btCylinderShape21calculateLocalInertiaEfR9btVector3")]
    unsafe extern "C" fn inertia(p: Object, mass: f32, out: *mut Vector) {
        unsafe { inertia_primitive(p, mass, out) }
    }
    #[unsafe(export_name = "_ZNK15btCylinderShape37localGetSupportingVertexWithoutMarginERK9btVector3")]
    unsafe extern "C" fn point(p: Object, d: &Vector) -> Vector {
        unsafe { core(p, d) }
    }
    #[unsafe(export_name = "_ZNK15btCylinderShape49batchedUnitVectorGetSupportingVertexWithoutMarginEPK9btVector3PS0_i")]
    unsafe extern "C" fn points(p: Object, d: *const Vector, out: *mut Vector, n: i32) {
        unsafe { batch(p, d, out, n) }
    }
    #[unsafe(export_name = "_ZNK15btCylinderShape7getAabbERK11btTransformR9btVector3S4_")]
    unsafe extern "C" fn bounds(p: Object, t: &Transform, lo: *mut Vector, hi: *mut Vector) {
        unsafe { bounds_primitive(p, t, lo, hi) }
    }
    mod x {
        use super::*;
        bt_class!("16btCylinderShapeX","15btCylinderShape";24,super::SLOTS;9=>name,17=>point,19=>points,23=>radius);
        label!(c"CylinderX");
        unsafe extern "C" fn radius(p: Object) -> f32 {
            unsafe { half(p)[1] }
        }
        #[unsafe(export_name = "_ZN16btCylinderShapeXC1ERK9btVector3")]
        unsafe extern "C" fn init(p: Raw, d: &Vector) {
            unsafe { create(p, d, VIRTUALS, 0) }
        }
        #[unsafe(export_name = "_ZN16btCylinderShapeXC2ERK9btVector3")]
        unsafe extern "C" fn init_base(p: Raw, d: &Vector) {
            unsafe { init(p, d) }
        }
        #[unsafe(export_name = "_ZNK16btCylinderShapeX37localGetSupportingVertexWithoutMarginERK9btVector3")]
        unsafe extern "C" fn point(p: Object, d: &Vector) -> Vector {
            unsafe { core(p, d) }
        }
        #[unsafe(export_name = "_ZNK16btCylinderShapeX49batchedUnitVectorGetSupportingVertexWithoutMarginEPK9btVector3PS0_i")]
        unsafe extern "C" fn points(p: Object, d: *const Vector, out: *mut Vector, n: i32) {
            unsafe { batch(p, d, out, n) }
        }
    }
    mod z {
        use super::*;
        bt_class!("16btCylinderShapeZ","15btCylinderShape";24,super::SLOTS;9=>name,17=>point,19=>points);
        label!(c"CylinderZ");
        #[unsafe(export_name = "_ZN16btCylinderShapeZC1ERK9btVector3")]
        unsafe extern "C" fn init(p: Raw, d: &Vector) {
            unsafe { create(p, d, VIRTUALS, 2) }
        }
        #[unsafe(export_name = "_ZN16btCylinderShapeZC2ERK9btVector3")]
        unsafe extern "C" fn init_base(p: Raw, d: &Vector) {
            unsafe { init(p, d) }
        }
        #[unsafe(export_name = "_ZNK16btCylinderShapeZ37localGetSupportingVertexWithoutMarginERK9btVector3")]
        unsafe extern "C" fn point(p: Object, d: &Vector) -> Vector {
            unsafe { core(p, d) }
        }
        #[unsafe(export_name = "_ZNK16btCylinderShapeZ49batchedUnitVectorGetSupportingVertexWithoutMarginEPK9btVector3PS0_i")]
        unsafe extern "C" fn points(p: Object, d: *const Vector, out: *mut Vector, n: i32) {
            unsafe { batch(p, d, out, n) }
        }
    }
}
mod capsule {
    use super::*;
    bt_class!("14btCapsuleShape","21btConvexInternalShape";23,internal::SLOTS;
        0=>destroy,1=>dispose,2=>bounds,6=>set_scale,8=>inertia,9=>name,10=>main_axis,11=>ignore,
        13=>bytes::<64>,14=>axial_data,17=>point,19=>points);
    label!(c"CapsuleShape");
    unsafe fn create(p: Raw, r: f32, h: f32, table: *const (), up: i32) {
        unsafe {
            init_internal(p, table, 10);
            store(p, 68, up);
            store(p, 60, r);
            let mut d = [r; 3];
            d[up as usize] = h * 0.5;
            dimensions(p, d)
        }
    }
    #[unsafe(export_name = "_ZN14btCapsuleShapeC1Eff")]
    unsafe extern "C" fn init(p: Raw, r: f32, h: f32) {
        unsafe { create(p, r, h, VIRTUALS, 1) }
    }
    #[unsafe(export_name = "_ZN14btCapsuleShapeC2Eff")]
    unsafe extern "C" fn init_base(p: Raw, r: f32, h: f32) {
        unsafe { init(p, r, h) }
    }
    extern "C" fn ignore(_p: Raw, _m: f32) {}
    unsafe extern "C" fn set_scale(p: Raw, s: &Vector) {
        unsafe {
            let (old, d) = (scaling(p), implicit(p));
            let scaled = from_fn(|i| d[i] / old[i] * s.0[i]);
            internal::set_scale(p, s);
            dimensions(p, scaled);
            store(p, 60, scaled[(read::<i32>(p, 68) as usize + 2) % 3])
        }
    }
    unsafe extern "C" fn bounds(p: Object, t: &Transform, lo: *mut Vector, hi: *mut Vector) {
        unsafe { bounds_primitive(p, t, lo, hi) }
    }
    #[unsafe(export_name = "_ZNK14btCapsuleShape21calculateLocalInertiaEfR9btVector3")]
    unsafe extern "C" fn inertia(p: Object, mass: f32, out: *mut Vector) {
        unsafe { inertia_primitive(p, mass, out) }
    }
    #[unsafe(export_name = "_ZNK14btCapsuleShape37localGetSupportingVertexWithoutMarginERK9btVector3")]
    unsafe extern "C" fn point(p: Object, d: &Vector) -> Vector {
        unsafe { core(p, d) }
    }
    #[unsafe(export_name = "_ZNK14btCapsuleShape49batchedUnitVectorGetSupportingVertexWithoutMarginEPK9btVector3PS0_i")]
    unsafe extern "C" fn points(p: Object, d: *const Vector, out: *mut Vector, n: i32) {
        unsafe { batch(p, d, out, n) }
    }
    mod x {
        use super::*;
        bt_class!("15btCapsuleShapeX","14btCapsuleShape";23,super::SLOTS;9=>name);
        label!(c"CapsuleX");
        #[unsafe(export_name = "_ZN15btCapsuleShapeXC1Eff")]
        unsafe extern "C" fn init(p: Raw, r: f32, h: f32) {
            unsafe { create(p, r, h, VIRTUALS, 0) }
        }
        #[unsafe(export_name = "_ZN15btCapsuleShapeXC2Eff")]
        unsafe extern "C" fn init_base(p: Raw, r: f32, h: f32) {
            unsafe { init(p, r, h) }
        }
    }
    mod z {
        use super::*;
        bt_class!("15btCapsuleShapeZ","14btCapsuleShape";23,super::SLOTS;9=>name);
        label!(c"CapsuleZ");
        #[unsafe(export_name = "_ZN15btCapsuleShapeZC1Eff")]
        unsafe extern "C" fn init(p: Raw, r: f32, h: f32) {
            unsafe { create(p, r, h, VIRTUALS, 2) }
        }
        #[unsafe(export_name = "_ZN15btCapsuleShapeZC2Eff")]
        unsafe extern "C" fn init_base(p: Raw, r: f32, h: f32) {
            unsafe { init(p, r, h) }
        }
    }
}

mod cone_class {
    use super::*;
    bt_class!("11btConeShape","21btConvexInternalShape";23,internal::SLOTS;
        0=>destroy,1=>dispose,6=>set_scale,8=>inertia,9=>name,10=>direction::<1>,
        13=>bytes::<64>,14=>serialize,16=>surface,17=>point,19=>points);
    label!(c"Cone");
    extern "C" fn direction<const INDEX: usize>(_p: Object) -> Vector {
        vector(axis(INDEX, 1.))
    }
    unsafe fn update(p: Raw, r: f32, h: f32) {
        unsafe { store(p, 68, [r / (r * r + h * h).sqrt(), r, h]) }
    }
    unsafe fn create(p: Raw, r: f32, h: f32, table: *const (), up: i32) {
        unsafe {
            init_internal(p, table, 11);
            update(p, r, h);
            set_index(p, up)
        }
    }
    #[unsafe(export_name = "_ZN11btConeShape14setConeUpIndexEi")]
    unsafe extern "C" fn set_index(p: Raw, index: i32) {
        unsafe {
            let order = axes(index as usize);
            store(p, 80, order.map(|x| x as i32));
            let mut v = [read::<f32>(p, 72); 3];
            v[order[1]] = read(p, 76);
            dimensions(p, v)
        }
    }
    #[unsafe(export_name = "_ZN11btConeShape15setLocalScalingERK9btVector3")]
    unsafe extern "C" fn set_scale(p: Raw, s: &Vector) {
        unsafe {
            let [_, r, h] = read::<V>(p, 68);
            let [a, b, c] = read::<[i32; 3]>(p, 80).map(|i| i as usize);
            let old = scaling(p);
            update(
                p,
                r * ((s.0[a] / old[a] + s.0[c] / old[c]) / 2.),
                h * (s.0[b] / old[b]),
            );
            internal::set_scale(p, s)
        }
    }
    #[unsafe(export_name = "_ZN11btConeShapeC1Eff")]
    unsafe extern "C" fn init(p: Raw, r: f32, h: f32) {
        unsafe { create(p, r, h, VIRTUALS, 1) }
    }
    #[unsafe(export_name = "_ZN11btConeShapeC2Eff")]
    unsafe extern "C" fn init_base(p: Raw, r: f32, h: f32) {
        unsafe { init(p, r, h) }
    }
    mod x {
        use super::*;
        bt_class!("12btConeShapeX","11btConeShape";23,super::SLOTS;9=>name,10=>direction::<0>);
        label!(c"ConeX");
        #[unsafe(export_name = "_ZN12btConeShapeXC1Eff")]
        unsafe extern "C" fn init(p: Raw, r: f32, h: f32) {
            unsafe { create(p, r, h, VIRTUALS, 0) }
        }
        #[unsafe(export_name = "_ZN12btConeShapeXC2Eff")]
        unsafe extern "C" fn init_base(p: Raw, r: f32, h: f32) {
            unsafe { init(p, r, h) }
        }
    }
    mod z {
        use super::*;
        bt_class!("12btConeShapeZ","11btConeShape";23,super::SLOTS;9=>name,10=>direction::<2>);
        label!(c"ConeZ");
        #[unsafe(export_name = "_ZN12btConeShapeZC1Eff")]
        unsafe extern "C" fn init(p: Raw, r: f32, h: f32) {
            unsafe { create(p, r, h, VIRTUALS, 2) }
        }
        #[unsafe(export_name = "_ZN12btConeShapeZC2Eff")]
        unsafe extern "C" fn init_base(p: Raw, r: f32, h: f32) {
            unsafe { init(p, r, h) }
        }
    }
    unsafe fn shape(p: Object) -> Shape {
        unsafe {
            let [s, r, h] = read::<V>(p, 68);
            Shape {
                kind: CONE,
                points: null(),
                count: 0,
                radii: null(),
                up: read(p, 84),
                margin: 0.,
                params: [r, h, s],
            }
        }
    }
    #[unsafe(export_name = "_ZNK11btConeShape16coneLocalSupportERK9btVector3")]
    unsafe extern "C" fn local(p: Object, d: &Vector) -> Vector {
        unsafe { vector(shape(p).support(d.0, VIRTUAL).point) }
    }
    #[unsafe(export_name = "_ZNK11btConeShape24localGetSupportingVertexERK9btVector3")]
    unsafe extern "C" fn surface(p: Object, d: &Vector) -> Vector {
        unsafe {
            let v = local(p, d);
            let m = effective_margin(p);
            if m == 0. {
                v
            } else {
                vector(add(v.0, scale(margin_direction(d.0), m)))
            }
        }
    }
    #[unsafe(export_name = "_ZNK11btConeShape37localGetSupportingVertexWithoutMarginERK9btVector3")]
    unsafe extern "C" fn point(p: Object, d: &Vector) -> Vector {
        unsafe { local(p, d) }
    }
    #[unsafe(export_name = "_ZNK11btConeShape49batchedUnitVectorGetSupportingVertexWithoutMarginEPK9btVector3PS0_i")]
    unsafe extern "C" fn points(p: Object, d: *const Vector, out: *mut Vector, n: i32) {
        unsafe { lich_shape_support(&shape(p), BATCH, d, out, n) }
    }
    unsafe extern "C" fn inertia(p: Object, mass: f32, out: *mut Vector) {
        unsafe {
            let mut v = vector(ZERO);
            lich_shape_bounds_inertia(&aabb(p, &IDENTITY), POLY, effective_margin(p), mass, &mut v);
            out.write(v)
        }
    }
    unsafe extern "C" fn serialize(p: Object, out: Raw, s: Raw) -> Name {
        unsafe {
            internal::serialize(p, out, s);
            store(out, 56, read::<i32>(p, 84));
            store(out, 60, 0i32)
        }
        c"btConeShapeData".as_ptr()
    }
}

pub(super) unsafe fn init_sphere(p: Raw, r: f32) {
    unsafe {
        init_internal(p, sphere::VIRTUALS, 8);
        store(p, 44, vector([r, 0., 0.]));
        store(p, 60, r);
        store(p, 64, 0_i32);
    }
}
