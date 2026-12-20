// Altered Rust translation of Bullet 2.89 btPolyhedralContactClipping.cpp.
// Copyright AMD and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_array::{Array, method},
    polyhedron::api::Hull as Solid,
};
use super::*;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};
#[unsafe(export_name = "gActualNbTests")]
static ACTUAL: AtomicI32 = AtomicI32::new(0);
#[unsafe(export_name = "gExpectedNbTests")]
static EXPECTED: AtomicI32 = AtomicI32::new(0);
#[unsafe(export_name = "gUseInternalObject")]
static INTERNAL: AtomicBool = AtomicBool::new(true);

unsafe extern "C" fn read_face(p: *const c_void, i: i32, out: &mut FaceData) {
    unsafe {
        let face = &*(*p.cast::<Solid>()).faces.data.add(i as usize);
        *out = FaceData {
            plane: &face.plane,
            indices: face.indices.data,
            count: face.indices.len,
        };
    }
}
fn view(h: &Solid, t: &Transform) -> RawHull {
    RawHull {
        obj: ptr::from_ref(h).cast(),
        transform: t,
        vertices: h.vertices.data.cast(),
        edges: h.edges.data.cast(),
        center: h.center.as_ptr().cast(),
        extent: h.extents.as_ptr().cast(),
        radius: h.radius.as_ptr(),
        read_face,
        n_vertices: h.vertices.len,
        n_edges: h.edges.len,
        n_faces: h.faces.len,
    }
}
unsafe extern "C" fn data(p: Buffer, len: &mut i32) -> *const Vector {
    let v = unsafe { &*p.cast::<Array<Vector>>() };
    *len = v.len;
    v.data
}
unsafe extern "C" fn clear(p: Buffer, n: i32) {
    unsafe {
        let v = &mut *p.cast::<Array<Vector>>();
        v.len = 0;
        v.reserve(n)
    }
}
unsafe extern "C" fn push(p: Buffer, v: &Vector) {
    unsafe { (*p.cast::<Array<Vector>>()).push(*v) }
}
unsafe extern "C" fn report(p: Buffer, n: &Vector, point: &Vector, d: f32) {
    unsafe { method::<Contact>(p, 4)(p, n, point, d) }
}
#[unsafe(export_name = "_Z19TestInternalObjectsRK11btTransformS1_RK9btVector3S4_RK18btConvexPolyhedronS7_f")]
unsafe extern "C" fn test(
    a: &Transform,
    b: &Transform,
    delta: &Vector,
    n: &Vector,
    h: &Solid,
    j: &Solid,
    min: f32,
) -> bool {
    unsafe { lich_clip_internal(&view(h, a), &view(j, b), delta, n, min) != 0 }
}
#[unsafe(export_name = "_Z24InverseTransformPoint3x3R9btVector3RKS_RK11btTransform")]
unsafe extern "C" fn inv(out: *mut Vector, v: *const Vector, t: &Transform) {
    let mut result = vector(ZERO);
    unsafe {
        lich_clip_inverse(t, &*v, &mut result);
        out.write(result)
    }
}
#[unsafe(export_name = "_ZN27btPolyhedralContactClipping18findSeparatingAxisERK18btConvexPolyhedronS2_RK11btTransformS5_R9btVector3RN36btDiscreteCollisionDetectorInterface6ResultE")]
pub(in super::super) unsafe extern "C" fn find(
    h: &Solid,
    j: &Solid,
    a: &Transform,
    b: &Transform,
    n: *mut Vector,
    out: Buffer,
) -> bool {
    let mut r = AxisResult {
        expected: 0,
        actual: 0,
        changed: 0,
        contact: 0,
        axis: vector(ZERO),
        normal: vector(ZERO),
        point: vector(ZERO),
        depth: 0.,
    };
    let found = unsafe {
        lich_clip_axis(
            &view(h, a),
            &view(j, b),
            INTERNAL.load(Relaxed) as i32,
            &mut r,
        )
    };
    EXPECTED.fetch_add(r.expected, Relaxed);
    ACTUAL.fetch_add(r.actual, Relaxed);
    if r.changed != 0 {
        unsafe { n.write(r.axis) }
    }
    if r.contact != 0 {
        unsafe { report(out, &r.normal, &r.point, r.depth) }
    }
    found != 0
}
unsafe fn clip(
    n: *const Vector,
    h: &RawHull,
    j: *const RawHull,
    first: Buffer,
    second: Buffer,
    limits: [f32; 2],
    result: Buffer,
) {
    if first == second {
        return;
    }
    let scratch = Polygons {
        first,
        second,
        result,
        data,
        clear,
        push,
        report,
    };
    unsafe {
        let axis = *n;
        lich_clip_hulls(&axis, h, j, &scratch, limits[0], limits[1])
    }
}
#[unsafe(export_name = "_ZN27btPolyhedralContactClipping19clipFaceAgainstHullERK9btVector3RK18btConvexPolyhedronRK11btTransformR20btAlignedObjectArrayIS0_ESB_ffRN36btDiscreteCollisionDetectorInterface6ResultE")]
pub(in super::super) unsafe extern "C" fn face(
    n: *const Vector,
    h: &Solid,
    t: &Transform,
    first: Buffer,
    second: Buffer,
    lo: f32,
    hi: f32,
    result: Buffer,
) {
    unsafe { clip(n, &view(h, t), ptr::null(), first, second, [lo, hi], result) }
}
#[unsafe(export_name = "_ZN27btPolyhedralContactClipping19clipHullAgainstHullERK9btVector3RK18btConvexPolyhedronS5_RK11btTransformS8_ffR20btAlignedObjectArrayIS0_ESB_RN36btDiscreteCollisionDetectorInterface6ResultE")]
pub(in super::super) unsafe extern "C" fn hulls(
    n: *const Vector,
    h: &Solid,
    j: &Solid,
    a: &Transform,
    b: &Transform,
    lo: f32,
    hi: f32,
    first: Buffer,
    second: Buffer,
    result: Buffer,
) {
    unsafe { clip(n, &view(h, a), &view(j, b), first, second, [lo, hi], result) }
}
#[unsafe(export_name = "_ZN27btPolyhedralContactClipping8clipFaceERK20btAlignedObjectArrayI9btVector3ERS2_RKS1_f")]
unsafe extern "C" fn polygon(input: Buffer, out: Buffer, n: *const Vector, d: f32) {
    let mut count = 0;
    let p = unsafe { data(input, &mut count) };
    if count < 2 {
        return;
    }
    unsafe {
        let axis = *n;
        if input == out {
            let tmp = array(p, count).to_vec();
            lich_clip_plane(tmp.as_ptr(), count, out, push, &axis, d);
        } else {
            lich_clip_plane(p, count, out, push, &axis, d)
        }
    }
}
