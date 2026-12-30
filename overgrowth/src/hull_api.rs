// Altered Rust implementation of Bullet 2.89 btConvexHull, btGeometryUtil.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::bullet_array::Array;
use super::*;
use std::ptr;

#[repr(C)]
struct Desc {
    flags: u32,
    count: u32,
    vertices: *const u8,
    stride: u32,
    epsilon: f32,
    limit: u32,
    max_faces: u32,
}
#[repr(C)]
struct Result {
    polygons: bool,
    count: u32,
    vertices: Array<Vector>,
    faces: u32,
    index_count: u32,
    indices: Array<u32>,
}
#[repr(C)]
struct Partial {
    count: u32,
    index_count: u32,
    faces: u32,
    vertices: *mut Vector,
    indices: Array<u32>,
}
#[repr(C)]
struct Library {
    triangles: Array<*mut c_void>,
    mapping: Array<i32>,
}
struct Destination<'a>(&'a mut Library, &'a mut Result);
extern "C" fn publish(
    context: *mut c_void,
    map: *const i32,
    n: usize,
    v: *const V,
    nv: usize,
    indices: *const u32,
    ni: usize,
    faces: u32,
    polygons: i32,
) {
    unsafe {
        let Destination(library, result) = &mut *context.cast::<Destination>();
        library.mapping.replace(map, n as i32);
        if v.is_null() {
            return;
        }
        result.polygons = polygons != 0;
        result.count = nv as u32;
        result.faces = faces;
        result.index_count = ni as u32;
        let output = result.vertices.resize_raw(nv as i32);
        for i in 0..nv {
            output.add(i).write(Vector::new(*v.add(i)))
        }
        result.indices.replace(indices, ni as i32);
    }
}
#[unsafe(export_name = "_ZN11HullLibrary16CreateConvexHullERK8HullDescR10HullResult")]
unsafe extern "C" fn construct(lib: &mut Library, d: &Desc, result: &mut Result) -> i32 {
    let mut out = Destination(lib, result);
    let ok = unsafe {
        lich_geometry_hull(
            d.vertices,
            d.count,
            d.stride,
            d.epsilon,
            d.limit,
            d.flags,
            (&raw mut out).cast(),
            publish,
        )
    };
    (ok == 0).into()
}
#[unsafe(export_name = "_ZN11HullLibrary13ReleaseResultER10HullResult")]
unsafe extern "C" fn release(_library: *mut Library, result: &mut Result) -> i32 {
    if result.vertices.len > 0 {
        result.count = 0;
        unsafe { result.vertices.clear() }
    }
    if result.indices.len > 0 {
        result.index_count = 0;
        unsafe { result.indices.clear() }
    }
    0
}
#[unsafe(export_name = "_Z11ReleaseHullR11PHullResult")]
unsafe extern "C" fn release_partial(result: &mut Partial) {
    if result.indices.len > 0 {
        unsafe { result.indices.clear() }
    }
    result.count = 0;
    result.index_count = 0;
    result.vertices = ptr::null_mut()
}
#[repr(C)]
struct Face {
    normal: Vector,
    dist: f32,
}
#[repr(C)]
struct Mesh {
    vertices: Array<Vector>,
    edges: Array<u32>,
    faces: Array<Face>,
}
#[unsafe(export_name = "_ZN7ConvexHC1Eiii")]
unsafe extern "C" fn create(out: *mut Mesh, n: i32, e: i32, f: i32) {
    let mut mesh = Mesh {
        vertices: Array::default(),
        edges: Array::default(),
        faces: Array::default(),
    };
    unsafe {
        mesh.vertices.resize_raw(n);
        mesh.edges.resize_raw(e);
        let items = mesh.faces.resize_raw(f);
        for i in 0..f {
            (*items.add(i as usize)).dist = 0.
        }
        out.write(mesh);
    }
}
#[unsafe(export_name = "_ZN7ConvexHC2Eiii")]
unsafe extern "C" fn create_base(out: *mut Mesh, n: i32, e: i32, f: i32) {
    unsafe { create(out, n, e, f) }
}

#[unsafe(export_name = "planetestepsilon")]
static EPSILON: crate::physics::tuning::Float = crate::physics::tuning::Float::new(0.001);
#[unsafe(export_name = "_Z9PlaneTestRK7btPlaneRK9btVector3")]
extern "C" fn test(p: &Face, v: &V) -> i32 {
    let epsilon = EPSILON.get();
    let a = dot(*v, p.normal.xyz) + p.dist;
    if a > epsilon {
        2
    } else if a < -epsilon {
        1
    } else {
        0
    }
}
#[unsafe(export_name = "_Z9SplitTestR7ConvexHRK7btPlane")]
unsafe extern "C" fn split(mesh: &Mesh, p: &Face) -> i32 {
    unsafe { array(mesh.vertices.data, mesh.vertices.len) }
        .iter()
        .fold(0, |mask, v| mask | test(p, &v.xyz))
}
#[repr(C)]
struct Point([f32; 4]);

fn point([x, y, z]: V) -> Point {
    Point([x, y, z, 0.])
}
fn cut(p: &Face, a: V, b: V) -> V {
    let d = sub(b, a);
    let n = p.normal.xyz;
    add(a, scale(d, -(p.dist + dot(n, a)) / dot(n, d)))
}
#[unsafe(export_name = "_Z12PlaneProjectRK7btPlaneRK9btVector3")]
extern "C" fn project(p: &Face, x: &V) -> Point {
    let n = p.normal.xyz;
    point(sub(*x, scale(n, dot(*x, n) + p.dist)))
}
#[unsafe(export_name = "_Z21PlaneLineIntersectionRK7btPlaneRK9btVector3S4_")]
extern "C" fn line(p: &Face, a: &V, b: &V) -> Point {
    point(cut(p, *a, *b))
}
#[unsafe(export_name = "_Z22ThreePlaneIntersectionRK7btPlaneS1_S1_")]
extern "C" fn planes(a: &Face, b: &Face, c: &Face) -> Point {
    let (u, v, w) = (a.normal.xyz, b.normal.xyz, c.normal.xyz);
    let vxw = cross(v, w);
    let ab = add(scale(vxw, a.dist), scale(cross(w, u), b.dist));
    point(scale(
        add(ab, scale(cross(u, v), c.dist)),
        -1. / dot(u, vxw),
    ))
}
#[unsafe(export_name = "_Z20DistanceBetweenLinesRK9btVector3S1_S1_S1_PS_S2_")]
unsafe extern "C" fn distance(a: &V, u: &V, b: &V, v: &V, pa: *mut Vector, pb: *mut Vector) -> f32 {
    let cp = unit(cross(*u, *v));
    for (start, direction, target, other, output) in [(*a, *u, *b, *v, pa), (*b, *v, *a, *u, pb)] {
        if !output.is_null() {
            let normal = unit(cross(other, cp));
            let plane = Face {
                normal: Vector::new(normal),
                dist: -dot(normal, target),
            };
            unsafe { output.write(Vector::new(cut(&plane, start, add(start, direction)))) };
        }
    }
    (-dot(cp, *a) - -dot(cp, *b)).abs()
}
fn normal(a: V, b: V, c: V) -> V {
    let n = cross(sub(b, a), sub(c, b));
    if length(n) == 0. {
        [1., 0., 0.]
    } else {
        unit(n)
    }
}
#[unsafe(export_name = "_Z9TriNormalRK9btVector3S1_S1_")]
extern "C" fn triangle(a: &V, b: &V, c: &V) -> Point {
    point(normal(*a, *b, *c))
}
#[unsafe(export_name = "_Z4orthRK9btVector3")]
extern "C" fn orth(v: &V) -> Point {
    let a = cross(*v, [0., 0., 1.]);
    let b = cross(*v, [0., 1., 0.]);
    point(unit(if length(a) > length(b) { a } else { b }))
}
type FaceId = [i32; 3];
#[unsafe(export_name = "_Z5aboveP9btVector3RK4int3RKS_f")]
unsafe extern "C" fn above(vertices: *const Vector, face: &FaceId, p: &V, eps: f32) -> i32 {
    let [a, b, c] = face.map(|i| unsafe { (*vertices.add(i as usize)).xyz });
    (dot(normal(a, b, c), sub(*p, a)) > eps).into()
}
#[unsafe(export_name = "_Z7GetDistfffPKf")]
extern "C" fn gap(x: f32, y: f32, z: f32, p: &V) -> f32 {
    let d = sub([x, y, z], *p);
    dot(d, d)
}
#[unsafe(export_name = "_Z7hasedgeRK4int3ii")]
extern "C" fn edge(t: &FaceId, a: i32, b: i32) -> i32 {
    (0..3).any(|i| t[i] == a && t[(i + 1) % 3] == b).into()
}
#[unsafe(export_name = "_Z7hasvertRK4int3i")]
extern "C" fn vertex(t: &FaceId, a: i32) -> i32 {
    t.contains(&a).into()
}
#[unsafe(export_name = "_Z9shareedgeRK4int3S1_")]
extern "C" fn common(a: &FaceId, b: &FaceId) -> i32 {
    (0..3).any(|i| edge(a, b[(i + 1) % 3], b[i]) != 0).into()
}
#[unsafe(export_name = "_ZeqRK4int3S1_")]
extern "C" fn equal(a: &FaceId, b: &FaceId) -> i32 {
    (a == b).into()
}

#[unsafe(export_name = "btBulletMathProbe")]
extern "C" fn probe() {}
#[unsafe(export_name = "_Z8notExistRK9btVector3RK20btAlignedObjectArrayIS_E")]
unsafe extern "C" fn unique(p: &V, list: &Array<Vector>) -> bool {
    unsafe { lich_geometry_distinct(p, list.data, list.len) != 0 }
}
#[unsafe(export_name = "_ZN14btGeometryUtil19isPointInsidePlanesERK20btAlignedObjectArrayI9btVector3ERKS1_f")]
unsafe extern "C" fn contains(planes: &Array<Plane>, p: &V, margin: f32) -> bool {
    unsafe { lich_geometry_inside(planes.data, planes.len, p, margin) != 0 }
}
#[unsafe(export_name = "_ZN14btGeometryUtil22areVerticesBehindPlaneERK9btVector3RK20btAlignedObjectArrayIS0_Ef")]
unsafe extern "C" fn all_behind(p: &Plane, list: &Array<Vector>, margin: f32) -> bool {
    unsafe { lich_geometry_behind(p, list.data, list.len, margin) != 0 }
}
extern "C" fn append(out: *mut c_void, data: *const Plane, n: usize) {
    for i in 0..n {
        unsafe { (*out.cast::<Array<Plane>>()).push(*data.add(i)) }
    }
}
#[unsafe(export_name = "_ZN14btGeometryUtil29getPlaneEquationsFromVerticesER20btAlignedObjectArrayI9btVector3ES3_")]
unsafe extern "C" fn equations(points: *const Array<Vector>, out: *mut Array<Plane>) {
    unsafe {
        lich_geometry_planes(
            (*points).data,
            (*points).len,
            (*out).data.cast(),
            (*out).len,
            out.cast(),
            append,
        )
    }
}
#[unsafe(export_name = "_ZN14btGeometryUtil29getVerticesFromPlaneEquationsERK20btAlignedObjectArrayI9btVector3ERS2_")]
unsafe extern "C" fn vertices(planes: *const Array<Plane>, out: *mut Array<Plane>) {
    unsafe { lich_geometry_vertices((*planes).data, (*planes).len, out.cast(), append) }
}
