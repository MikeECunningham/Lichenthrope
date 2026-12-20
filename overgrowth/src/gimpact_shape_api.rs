// Altered port of Bullet 2.89 btGImpactShape.h and btGImpactShape.cpp.
// Copyright Francisco Leon Najera and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Object, Pointers, Raw, field, read, store},
    bullet_array::{Array, method},
    bullet_memory::release,
    compound::compose,
    gimpact_bvh::api as trees,
    mesh_bvh::striding,
    shapes::api as shape,
};
use super::*;
use std::{
    ffi::c_char,
    ptr::{null, null_mut},
};
type Name = *const c_char;
type Bounds = [Vector; 2];
type Call = extern "C" fn(Raw);
type Process = extern "C" fn(Object, Raw, &Vector, &Vector);
const INVALID: Bounds = [vector([f32::MAX; 3]), vector([-f32::MAX; 3])];

pub(in super::super) unsafe fn stream(m: Object) -> MeshBuffer {
    unsafe {
        MeshBuffer {
            vertices: read(m, 48),
            vertex_count: read(m, 56),
            vertex_stride: read(m, 64),
            faces: read(m, 72),
            face_count: read(m, 84),
            index_stride: read(m, 80),
            vertex_type: read(m, 60),
            index_type: read(m, 88),
            scale: field(m.cast_mut(), 24),
        }
    }
}
extern "C" fn bind(m: Raw, acquire: bool) {
    unsafe {
        let interface = read(m, 16);
        let part = read(m, 40);
        if acquire {
            let v = striding::lock(interface, part, &*field(m, 24));
            store(m, 48, v.vertices);
            store(m, 56, v.vertex_count);
            store(m, 60, v.vertex_type);
            store(m, 64, v.vertex_stride);
            store(m, 72, v.faces);
            store(m, 80, v.index_stride);
            store(m, 84, v.face_count);
            store(m, 88, v.index_type)
        } else {
            striding::unlock(interface, part);
            store(m, 48, null::<u8>())
        }
    }
}
extern "C" fn yes(_p: Object) -> bool {
    true
}
extern "C" fn no(_p: Object) -> bool {
    false
}
extern "C" fn ignore(_p: Object) {}
extern "C" fn constant<const N: i32>(_p: Object) -> i32 {
    N
}
unsafe extern "C" fn manager(p: Object) -> Raw {
    unsafe { p.cast_mut().add(184) }
}
unsafe fn face(m: Object, i: i32) -> [V; 3] {
    unsafe { decode(&stream(m), i, true) }.unwrap_or([[0.; 3]; 3])
}
mod manager_base {
    use super::*;
    bt_class!("22btPrimitiveManagerBase";6,[];0=>null::<()>(),1=>null::<()>());
}
mod faces {
    use super::*;
    bt_class!("N22btGImpactMeshShapePart23TrimeshPrimitiveManagerE","22btPrimitiveManagerBase";6,manager_base::SLOTS;
        0=>ignore,1=>dispose,2=>yes,3=>count,4=>bounds,5=>triangle);
    unsafe extern "C" fn dispose(p: Raw) {
        unsafe { bt_abi::delete(p.cast(), 96) }
    }
    unsafe extern "C" fn count(p: Object) -> i32 {
        unsafe { read(p, 84) }
    }
    unsafe extern "C" fn bounds(m: Object, i: i32, out: *mut Bounds) {
        unsafe { out.write(trees::face_bounds(face(m, i), read(m, 8)).map(vector)) }
    }
    unsafe extern "C" fn triangle(m: Object, i: i32, out: Raw) {
        unsafe {
            store(out, 0, face(m, i).map(vector));
            store(out, 64, read::<f32>(m, 8))
        }
    }
}
fn world([lo, hi]: Bounds, t: &Transform) -> Bounds {
    let center = scale(add(hi.0, lo.0), 0.5);
    let half = sub(hi.0, center);
    let at = add(t.rows.map(|row| dot(row.0, center)), t.origin.0);
    let extent = t.rows.map(|row| dot(half, row.0.map(f32::abs)));
    [vector(sub(at, extent)), vector(add(at, extent))]
}
unsafe extern "C" fn bounds(p: Object, t: &Transform, lo: *mut Vector, hi: *mut Vector) {
    unsafe {
        let b = world(read(p, 32), t);
        lo.write(b[0]);
        hi.write(b[1])
    }
}
unsafe extern "C" fn calculate(p: Raw) {
    unsafe {
        method::<Call>(p, 28)(p);
        let b = trees::global(p.add(88));
        method::<Call>(p, 29)(p);
        store(p, 32, b.map(vector))
    }
}
unsafe extern "C" fn dirty(p: Raw) {
    unsafe { store(p, 64, true) }
}
unsafe extern "C" fn local(p: Object) -> *const Vector {
    unsafe { field(p.cast_mut(), 68) }
}
unsafe extern "C" fn scale_local(p: Raw, v: &Vector) {
    unsafe {
        store(p, 68, *v);
        method::<Call>(p, 18)(p)
    }
}
unsafe extern "C" fn set_margin(p: Raw, m: f32) {
    unsafe {
        store(p, 28, m);
        for i in (0..method::<extern "C" fn(Raw) -> i32>(p, 22)(p)).rev() {
            let child = method::<extern "C" fn(Raw, i32) -> Raw>(p, 31)(p, i);
            method::<extern "C" fn(Raw, f32)>(child, 11)(child, m)
        }
        dirty(p)
    }
}
unsafe extern "C" fn child_box(p: Object, i: i32, t: &Transform, lo: *mut Vector, hi: *mut Vector) {
    unsafe {
        let m = method::<extern "C" fn(Object) -> Raw>(p, 21)(p);
        let mut b = INVALID;
        method::<extern "C" fn(Raw, i32, *mut Bounds)>(m, 4)(m, i, &mut b);
        let b = world(b, t);
        lo.write(b[0]);
        hi.write(b[1])
    }
}
extern "C" fn empty(_p: Object, _cb: Raw, _a: &Vector, _b: &Vector) {}
extern "C" fn nothing(_p: Object, _i: i32, _out: Raw) {}
extern "C" fn none(_p: Object, _i: i32) -> Raw {
    null_mut()
}
extern "C" fn identity(_p: Object, _i: i32) -> Transform {
    shape::IDENTITY
}
extern "C" fn ray_stub(_p: Object, _a: &Vector, _b: &Vector, _cb: Raw) {}
mod base {
    use super::*;
    bt_class!("23btGImpactShapeInterface","14btConcaveShape";37,shape::CONCAVE;
        0=>null::<()>(),1=>null::<()>(),2=>bounds,6=>scale_local,7=>local,11=>set_margin,
        16=>empty,17=>calculate,18=>dirty,19=>constant::<25>,28=>ignore,29=>ignore,30=>child_box,
        35=>ray_stub,36=>empty);
}
mod part {
    use super::*;
    bt_class!("22btGImpactMeshShapePart","23btGImpactShapeInterface";37,base::SLOTS;
        0=>destroy,1=>dispose,6=>set,7=>get,8=>inertia,9=>name,11=>set_margin,12=>margin,16=>process,
        20=>constant::<1>,21=>manager,22=>count,23=>no,24=>yes,25=>no,26=>triangle,27=>nothing,28=>lock,
        29=>unlock,31=>none,32=>none,33=>identity,34=>nothing,36=>ray);
    #[unsafe(export_name = "_ZN22btGImpactMeshShapePartC1EP23btStridingMeshInterfacei")]
    pub(super) unsafe extern "C" fn init(p: Raw, mesh: Raw, i: i32) {
        unsafe {
            p.write_bytes(0, 280);
            shape::init_concave(p, VIRTUALS, 25);
            store(p, 32, INVALID);
            dirty(p);
            store(p, 68, vector([1.; 3]));
            let m = manager(p);
            store(m, 0, faces::VIRTUALS);
            store(m, 8, 0.01f32);
            store(m, 16, mesh);
            store(m, 24, vector([1.; 3]));
            store(m, 40, i);
            trees::create(p.add(88), m);
            // Overdone builds Bullet with BT_THREADSAFE. Keep one outer
            // lock for the part lifetime so worker queries remain read-only.
            lich_gim_lock(field(m, 44), true, m, bind);
        }
    }
    #[unsafe(export_name = "_ZN22btGImpactMeshShapePartC2EP23btStridingMeshInterfacei")]
    unsafe extern "C" fn base_init(p: Raw, mesh: Raw, i: i32) {
        unsafe { init(p, mesh, i) }
    }
    #[unsafe(export_name = "_ZN22btGImpactMeshShapePartD0Ev")]
    unsafe extern "C" fn dispose(p: Raw) {
        unsafe {
            destroy(p);
            release(p.cast())
        }
    }
    #[unsafe(export_name = "_ZN22btGImpactMeshShapePartD1Ev")]
    unsafe extern "C" fn destroy(p: Raw) {
        unsafe {
            let m = manager(p);
            lich_gim_lock(field(m, 44), false, m, bind);
            trees::clear(p.add(88))
        }
    }
    #[unsafe(export_name = "_ZN22btGImpactMeshShapePartD2Ev")]
    unsafe extern "C" fn base_drop(p: Raw) {
        unsafe { destroy(p) }
    }
    #[unsafe(export_name = "_ZNK22btGImpactMeshShapePart15lockChildShapesEv")]
    extern "C" fn lock(_p: Object) {}
    #[unsafe(export_name = "_ZNK22btGImpactMeshShapePart17unlockChildShapesEv")]
    extern "C" fn unlock(_p: Object) {}
    unsafe extern "C" fn get(p: Object) -> *const Vector {
        unsafe { field(manager(p), 24) }
    }
    unsafe extern "C" fn set(p: Raw, s: &Vector) {
        unsafe {
            store(manager(p), 24, *s);
            method::<Call>(p, 18)(p)
        }
    }
    unsafe extern "C" fn margin(p: Object) -> f32 {
        unsafe { read(manager(p), 8) }
    }
    unsafe extern "C" fn set_margin(p: Raw, m: f32) {
        unsafe {
            store(manager(p), 8, m);
            method::<Call>(p, 18)(p)
        }
    }
    unsafe extern "C" fn count(p: Object) -> i32 {
        unsafe { read(manager(p), 84) }
    }
    unsafe extern "C" fn triangle(p: Object, i: i32, out: Raw) {
        unsafe {
            store(out, 80, face(manager(p), i).map(vector));
            method::<extern "C" fn(Raw, f32)>(out, 11)(out, margin(p))
        }
    }
    extern "C" fn name(_p: Object) -> Name {
        c"GImpactMeshShapePart".as_ptr()
    }
    #[unsafe(export_name = "_ZNK22btGImpactMeshShapePart19processAllTrianglesEP18btTriangleCallbackRK9btVector3S4_")]
    unsafe extern "C" fn process(p: Object, cb: Raw, a: &Vector, b: &Vector) {
        unsafe { visit(p, cb, a, b, false) }
    }
    #[unsafe(export_name = "_ZNK22btGImpactMeshShapePart21calculateLocalInertiaEfR9btVector3")]
    unsafe extern "C" fn inertia(p: Object, mass: f32, out: *mut Vector) {
        let mut v = vector([0.; 3]);
        unsafe {
            method::<Call>(p, 28)(p.cast_mut());
            lich_gim_point_mass(&stream(manager(p)), mass, &mut v.0);
            out.write(v);
            method::<Call>(p, 29)(p.cast_mut())
        }
    }
    #[unsafe(export_name = "_ZNK22btGImpactMeshShapePart22processAllTrianglesRayEP18btTriangleCallbackRK9btVector3S4_")]
    unsafe extern "C" fn ray(p: Object, cb: Raw, a: &Vector, b: &Vector) {
        unsafe { visit(p, cb, a, b, true) }
    }
    unsafe fn visit(p: Object, cb: Raw, a: &Vector, b: &Vector, ray: bool) {
        let mut hits = Array::default();
        let mut v = *b;
        if ray {
            lich_gim_direction(a, b, &mut v)
        }
        unsafe {
            method::<Call>(p, 28)(p.cast_mut());
            trees::search(p.add(88), a.0, v.0, ray, &mut hits);
            let m = manager(p);
            lich_gim_report(
                &stream(m),
                hits.data,
                hits.len,
                read(m, 40),
                cb,
                method(cb, 2),
            );
            method::<Call>(p, 29)(p.cast_mut());
            hits.clear()
        }
    }
}

unsafe fn children(p: Object, offset: usize) -> *mut Array<Raw> {
    unsafe { field(p.cast_mut(), offset) }
}
unsafe fn child(p: Object, offset: usize, i: i32) -> Raw {
    unsafe { (*children(p, offset)).data.add(i as usize).read() }
}
extern "C" fn read_mass<const L: usize>(
    p: Object,
    i: i32,
    mass: f32,
    out: &mut V,
) -> *const Transform {
    unsafe {
        let c = child(p, L, i);
        let mut v = vector([0.; 3]);
        method::<extern "C" fn(Raw, f32, *mut Vector)>(c, 8)(c, mass, &mut v);
        *out = v.0;
        if L == 192 {
            return null();
        }
        let frames = &*field::<Array<Transform>>(p.cast_mut(), 200);
        if frames.len > 0 {
            frames.data.add(i as usize)
        } else {
            &shape::IDENTITY
        }
    }
}
mod mesh {
    use super::*;
    bt_class!("18btGImpactMeshShape","23btGImpactShapeInterface";37,base::SLOTS;
        0=>destroy,1=>dispose,6=>set,8=>inertia,9=>name,11=>set_margin,13=>constant::<72>,14=>serialize,
        16=>process,17=>refresh,18=>post,20=>constant::<2>,21=>absent,22=>constant::<0>,23=>no,24=>no,
        25=>no,26=>nothing,27=>nothing,30=>skip,31=>none,32=>none,33=>identity,34=>nothing,35=>ray_test,36=>ray);
    unsafe fn each(p: Object, mut f: impl FnMut(Raw)) {
        unsafe {
            for i in (0..(*children(p, 192)).len).rev() {
                f(child(p, 192, i))
            }
        }
    }
    unsafe extern "C" fn destroy(p: Raw) {
        unsafe {
            each(p, |c| method::<Call>(c, 1)(c));
            (*children(p, 192)).clear();
            trees::clear(p.add(88))
        }
    }
    unsafe extern "C" fn dispose(p: Raw) {
        unsafe {
            destroy(p);
            release(p.cast())
        }
    }
    unsafe extern "C" fn set(p: Raw, s: &Vector) {
        unsafe {
            store(p, 68, *s);
            each(p, |c| method::<extern "C" fn(Raw, &Vector)>(c, 6)(c, s));
            dirty(p)
        }
    }
    unsafe extern "C" fn set_margin(p: Raw, m: f32) {
        unsafe {
            store(p, 28, m);
            each(p, |c| method::<extern "C" fn(Raw, f32)>(c, 11)(c, m));
            dirty(p)
        }
    }
    unsafe extern "C" fn post(p: Raw) {
        unsafe {
            each(p, |c| method::<Call>(c, 18)(c));
            dirty(p)
        }
    }
    unsafe extern "C" fn refresh(p: Raw) {
        let mut b = INVALID;
        unsafe {
            each(p, |c| {
                if read::<bool>(c, 64) {
                    method::<Call>(c, 17)(c);
                    store(c, 64, false)
                }
                let v = read::<Bounds>(c, 32);
                for i in 0..3 {
                    if b[0].0[i] > v[0].0[i] {
                        b[0].0[i] = v[0].0[i]
                    }
                    if b[1].0[i] < v[1].0[i] {
                        b[1].0[i] = v[1].0[i]
                    }
                }
            });
            store(p, 32, b)
        }
    }
    extern "C" fn name(_p: Object) -> Name {
        c"GImpactMesh".as_ptr()
    }
    extern "C" fn absent(_p: Object) -> Raw {
        null_mut()
    }
    extern "C" fn skip(_p: Object, _i: i32, _t: &Transform, _lo: *mut Vector, _hi: *mut Vector) {}
    #[unsafe(export_name = "_ZNK18btGImpactMeshShape19processAllTrianglesEP18btTriangleCallbackRK9btVector3S4_")]
    unsafe extern "C" fn process(p: Object, cb: Raw, a: &Vector, b: &Vector) {
        unsafe { each(p, |c| method::<Process>(c, 16)(c, cb, a, b)) }
    }
    #[unsafe(export_name = "_ZNK18btGImpactMeshShape21calculateLocalInertiaEfR9btVector3")]
    unsafe extern "C" fn inertia(p: Object, mass: f32, out: *mut Vector) {
        let mut v = vector([0.; 3]);
        unsafe {
            lich_gim_inertia(p, (*children(p, 192)).len, mass, read_mass::<192>, &mut v.0);
            out.write(v)
        }
    }
    #[unsafe(export_name = "_ZNK18btGImpactMeshShape22processAllTrianglesRayEP18btTriangleCallbackRK9btVector3S4_")]
    unsafe extern "C" fn ray(p: Object, cb: Raw, a: &Vector, b: &Vector) {
        unsafe { each(p, |c| method::<Process>(c, 36)(c, cb, a, b)) }
    }
    #[unsafe(export_name = "_ZNK18btGImpactMeshShape7rayTestERK9btVector3S2_RN16btCollisionWorld17RayResultCallbackE")]
    extern "C" fn ray_test(_p: Object, _a: &Vector, _b: &Vector, _cb: Raw) {}
    #[unsafe(export_name = "_ZNK18btGImpactMeshShape9serializeEPvP12btSerializer")]
    unsafe extern "C" fn serialize(p: Object, out: Raw, s: Raw) -> Name {
        unsafe {
            shape::base::serialize(p, out, s);
            let mesh = read(p, 184);
            method::<extern "C" fn(Object, Raw, Raw) -> Name>(mesh, 14)(mesh, out.add(16), s);
            store(out, 48, read::<Vector>(p, 68));
            store(out, 64, read::<f32>(p, 28));
            store(out, 68, method::<extern "C" fn(Object) -> i32>(p, 20)(p))
        }
        c"btGImpactMeshShapeData".as_ptr()
    }
}
mod compound {
    use super::*;
    bt_class!("22btGImpactCompoundShape","23btGImpactShapeInterface";37,base::SLOTS;
        0=>destroy,1=>dispose,8=>inertia,9=>name,20=>constant::<0>,21=>manager,22=>count,23=>transforms,
        24=>no,25=>no,26=>nothing,27=>nothing,30=>box_query,31=>get,32=>get,33=>pose,34=>set);
    unsafe extern "C" fn destroy(p: Raw) {
        unsafe {
            (*children(p, 232)).clear();
            (*field::<Array<Transform>>(p, 200)).clear();
            trees::clear(p.add(88))
        }
    }
    unsafe extern "C" fn dispose(p: Raw) {
        unsafe {
            destroy(p);
            release(p.cast())
        }
    }
    extern "C" fn name(_p: Object) -> Name {
        c"GImpactCompound".as_ptr()
    }
    unsafe extern "C" fn count(p: Object) -> i32 {
        unsafe { (*children(p, 232)).len }
    }
    unsafe extern "C" fn transforms(p: Object) -> bool {
        unsafe { read::<i32>(p, 204) > 0 }
    }
    unsafe extern "C" fn get(p: Object, i: i32) -> Raw {
        unsafe { child(p, 232, i) }
    }
    unsafe extern "C" fn pose(p: Object, i: i32) -> Transform {
        unsafe {
            (*field::<Array<Transform>>(p.cast_mut(), 200))
                .data
                .add(i as usize)
                .read()
        }
    }
    unsafe extern "C" fn set(p: Raw, i: i32, t: &Transform) {
        unsafe {
            (*field::<Array<Transform>>(p, 200))
                .data
                .add(i as usize)
                .write(*t);
            method::<Call>(p, 18)(p)
        }
    }
    unsafe extern "C" fn box_query(
        p: Object,
        i: i32,
        t: &Transform,
        lo: *mut Vector,
        hi: *mut Vector,
    ) {
        unsafe {
            let matrix = if transforms(p) {
                compose(t, &pose(p, i))
            } else {
                *t
            };
            let b = shape::aabb(get(p, i), &matrix);
            lo.write(b[0]);
            hi.write(b[1])
        }
    }
    #[unsafe(export_name = "_ZNK22btGImpactCompoundShape21calculateLocalInertiaEfR9btVector3")]
    unsafe extern "C" fn inertia(p: Object, mass: f32, out: *mut Vector) {
        let mut v = vector([0.; 3]);
        unsafe {
            method::<Call>(p, 28)(p.cast_mut());
            lich_gim_inertia(
                p,
                method::<extern "C" fn(Object) -> i32>(p, 22)(p),
                mass,
                read_mass::<232>,
                &mut v.0,
            );
            out.write(v);
            method::<Call>(p, 29)(p.cast_mut())
        }
    }
}

#[cfg(feature = "game")]
pub mod game {
    use super::*;
    use crate::physics::{game::aligned, mesh_bvh::striding};
    type Ptr = *mut u8;

    /// # Safety
    /// Supply a mesh interface and keep the source buffers live until
    /// destruction. Each part holds its own read lock while workers run.
    pub unsafe fn dynamic_mesh(source: Ptr) -> Ptr {
        unsafe {
            let p = aligned::<[u8; 224]>().cast();
            shape::init_concave(p, mesh::VIRTUALS, 25);
            store(p, 32, INVALID);
            dirty(p);
            store(p, 68, vector([1.; 3]));
            trees::create(p.add(88), null_mut());
            store(p, 184, source);
            let mut pieces = Array::<Raw>::default();
            for i in 0..striding::parts(source.cast()) {
                let child = aligned::<[u8; 280]>().cast();
                part::init(child, source.cast(), i);
                pieces.push(child);
            }
            store(p, 192, pieces);
            p.cast()
        }
    }

    /// # Safety
    /// Pass a live GImpact object with exclusive access to its tree.
    pub unsafe fn update_mesh(p: Ptr) {
        unsafe {
            if read::<bool>(p.cast(), 64) {
                method::<Call>(p.cast(), 17)(p.cast());
                store(p.cast(), 64, false);
            }
        }
    }
}
