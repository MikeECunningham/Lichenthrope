// Altered Rust version of btShapeHull.cpp and btTetrahedronShape.cpp.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::super::{
    geometry::triangle_surface, hulls::lich_shape_sample_hull, simple_pairs::*,
};
use super::*;

#[path = "shape_samples.rs"]
mod samples;

#[repr(C)]
struct Mesh {
    vertices: Array<Vector>,
    indices: Array<u32>,
    count: u32,
    shape: Object,
}
const _: () = assert!(size_of::<Mesh>() == 80);
#[cfg(not(feature = "game"))]
const fn expanded<const N: usize, const M: usize>(data: [Vector; N]) -> [Vector; M] {
    let mut out = [vector(ZERO); M];
    let mut i = 0;
    while i < N {
        out[i] = data[i];
        i += 1
    }
    out
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN11btShapeHull19getUnitSpherePointsEi")]
extern "C" fn directions(high: i32) -> *mut Vector {
    // The SDK exposes writable arrays. Physics workers must not share them.
    use std::cell::Cell;
    thread_local! {
        static HIGH: Cell<[Vector; 276]> = const { Cell::new(expanded(samples::DENSE)) };
        static LOW: Cell<[Vector; 62]> = const { Cell::new(expanded(samples::COARSE)) };
    }
    if high != 0 {
        HIGH.with(|points| points.as_ptr().cast())
    } else {
        LOW.with(|points| points.as_ptr().cast())
    }
}
unsafe extern "C" fn triangulate(ctx: Raw, points: *const Vector, len: u32) -> i32 {
    let input: Vec<_> = unsafe { slice::from_raw_parts(points, len as usize) }
        .iter()
        .map(|v| v.0)
        .collect();
    let Some((vertices, indices)) = triangle_surface(&input) else {
        return 0;
    };
    let mesh = unsafe { &mut *ctx.cast::<Mesh>() };
    unsafe {
        let dst = mesh.vertices.resize_raw(vertices.len() as i32);
        for (i, p) in vertices.into_iter().enumerate() {
            dst.add(i).write(vector(p))
        }
        mesh.indices.replace(indices.as_ptr(), indices.len() as i32);
    }
    mesh.count = indices.len() as u32;
    1
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN11btShapeHull9buildHullEfi"))]
unsafe extern "C" fn build(mesh: *mut Mesh, _margin: f32, high: i32) -> bool {
    unsafe {
        let s = (*mesh).shape;
        let dirs = if high != 0 {
            samples::DENSE.as_ptr()
        } else {
            samples::COARSE.as_ptr()
        };
        lich_shape_sample_hull(
            s,
            get_support,
            method(s, 21),
            method(s, 22),
            dirs,
            high,
            mesh.cast(),
            triangulate,
        ) != 0
    }
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN11btShapeHullC1EPK13btConvexShape"))]
unsafe extern "C" fn init(p: *mut Mesh, shape: Object) {
    unsafe {
        p.write(Mesh {
            shape,
            count: 0,
            vertices: Array::default(),
            indices: Array::default(),
        })
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN11btShapeHullC2EPK13btConvexShape")]
unsafe extern "C" fn base_init(p: *mut Mesh, s: Object) {
    unsafe { init(p, s) }
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN11btShapeHullD1Ev"))]
unsafe extern "C" fn drop_self(m: &mut Mesh) {
    unsafe {
        m.indices.clear();
        m.vertices.clear()
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN11btShapeHullD2Ev")]
unsafe extern "C" fn drop_base(m: &mut Mesh) {
    unsafe { drop_self(m) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZNK11btShapeHull10numIndicesEv")]
extern "C" fn indices(m: &Mesh) -> i32 {
    m.count as i32
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZNK11btShapeHull11numVerticesEv"))]
extern "C" fn vertices(m: &Mesh) -> i32 {
    m.vertices.len
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZNK11btShapeHull12numTrianglesEv"))]
extern "C" fn triangles(m: &Mesh) -> i32 {
    (m.count / 3) as i32
}
pub(in super::super::super) mod tetra {
    use super::*;
    bt_class!("16btBU_Simplex1to4", super::super::poly_cache::INFO;33,poly_cache::SLOTS;
        0=>poly::destroy,1=>poly::dispose,2=>bounds,9=>name,25=>vertices,26=>edges,
        27=>edge,28=>vertex,29=>planes,30=>plane,31=>inside,32=>index);
    label!(c"btBU_Simplex1to4");
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN16btBU_Simplex1to49addVertexERK9btVector3")]
    unsafe extern "C" fn push(p: Raw, v: &Vector) {
        unsafe {
            let i = lich_tetra_append(&mut *field(p, 116));
            if i >= 0 {
                store(p, 120 + i as usize * 16, *v);
                recalc(p, 80)
            }
        }
    }
    pub(in super::super::super::super) unsafe extern "C" fn init(p: Raw) {
        unsafe {
            poly::construct(p, VIRTUALS, 2);
            init_cache(p, 80);
            store(p, 116, 0i32)
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN16btBU_Simplex1to4C2Ev")]
    unsafe extern "C" fn base_init(p: Raw) {
        unsafe { init(p) }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN16btBU_Simplex1to4C1ERK9btVector3")]
    unsafe extern "C" fn init1(p: Raw, v0: &Vector) {
        unsafe {
            init(p);
            push(p, v0);
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN16btBU_Simplex1to4C2ERK9btVector3")]
    unsafe extern "C" fn base1(p: Raw, v0: &Vector) {
        unsafe { init1(p, v0) }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN16btBU_Simplex1to4C1ERK9btVector3S2_")]
    unsafe extern "C" fn init2(p: Raw, v0: &Vector, v1: &Vector) {
        unsafe {
            init(p);
            push(p, v0);
            push(p, v1);
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN16btBU_Simplex1to4C2ERK9btVector3S2_")]
    unsafe extern "C" fn base2(p: Raw, v0: &Vector, v1: &Vector) {
        unsafe { init2(p, v0, v1) }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN16btBU_Simplex1to4C1ERK9btVector3S2_S2_")]
    unsafe extern "C" fn init3(p: Raw, v0: &Vector, v1: &Vector, v2: &Vector) {
        unsafe {
            init(p);
            push(p, v0);
            push(p, v1);
            push(p, v2);
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN16btBU_Simplex1to4C2ERK9btVector3S2_S2_")]
    unsafe extern "C" fn base3(p: Raw, v0: &Vector, v1: &Vector, v2: &Vector) {
        unsafe { init3(p, v0, v1, v2) }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN16btBU_Simplex1to4C1ERK9btVector3S2_S2_S2_")]
    unsafe extern "C" fn init4(p: Raw, v0: &Vector, v1: &Vector, v2: &Vector, v3: &Vector) {
        unsafe {
            init(p);
            push(p, v0);
            push(p, v1);
            push(p, v2);
            push(p, v3);
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN16btBU_Simplex1to4C2ERK9btVector3S2_S2_S2_")]
    unsafe extern "C" fn base4(p: Raw, v0: &Vector, v1: &Vector, v2: &Vector, v3: &Vector) {
        unsafe { init4(p, v0, v1, v2, v3) }
    }
    unsafe extern "C" fn edges(p: Object) -> i32 {
        lich_tetra_edges(unsafe { vertices(p) })
    }
    unsafe extern "C" fn planes(p: Object) -> i32 {
        lich_tetra_planes(unsafe { vertices(p) })
    }
    unsafe extern "C" fn vertices(p: Object) -> i32 {
        unsafe { read(p, 116) }
    }
    unsafe extern "C" fn bounds(p: Object, t: &Transform, lo: *mut Vector, hi: *mut Vector) {
        unsafe { cached(p, 80, effective_margin(p), t, lo, hi) }
    }
    unsafe extern "C" fn edge(p: Object, i: i32, a: *mut Vector, b: *mut Vector) {
        let mut ids = [0; 2];
        unsafe {
            if lich_tetra_edge(vertices(p), i, &mut ids) {
                vertex(p, ids[0], a);
                vertex(p, ids[1], b)
            }
        }
    }
    extern "C" fn index(_p: Object, _i: i32) -> i32 {
        0
    }
    extern "C" fn plane(_p: Object, _n: *mut Vector, _s: *mut Vector, _i: i32) {}
    extern "C" fn inside(_p: Object, _v: *const Vector, _t: f32) -> bool {
        false
    }
    unsafe extern "C" fn vertex(p: Object, i: i32, out: *mut Vector) {
        unsafe {
            if lich_tetra_vertex(vertices(p), i) {
                out.write(read(p, 120 + 16 * i as usize))
            }
        }
    }
}

#[cfg(feature = "game")]
pub mod game {
    use super::*;
    use crate::physics::game::aligned;
    type Ptr = *mut u8;

    /// # Safety
    /// Pass a live, initialized hull sampler.
    pub unsafe fn hull_vertex_count(mesh: Ptr) -> i32 {
        unsafe { vertices(&*mesh.cast()) }
    }

    /// # Safety
    /// Pass a live, initialized hull sampler.
    pub unsafe fn hull_triangle_count(mesh: Ptr) -> i32 {
        unsafe { triangles(&*mesh.cast()) }
    }

    /// # Safety
    /// Supply a convex shape and keep it alive through the last hull build.
    pub unsafe fn hull_sampler(shape: Ptr) -> Ptr {
        let p = aligned::<Mesh>();
        unsafe { init(p, shape.cast()) }
        p.cast()
    }

    /// # Safety
    /// Supply an exclusive live sampler and its live source shape.
    pub unsafe fn sample_hull(p: Ptr, margin: f32) -> bool {
        unsafe { build(p.cast(), margin, 0) }
    }

    /// # Safety
    /// Supply a built hull. The result is borrowed until rebuild or release.
    pub unsafe fn hull_vertices(p: Ptr) -> Ptr {
        unsafe { (*p.cast::<Mesh>()).vertices.data.cast() }
    }

    /// # Safety
    /// Supply a built hull. The result is borrowed until rebuild or release.
    pub unsafe fn hull_indices(p: Ptr) -> Ptr {
        unsafe { (*p.cast::<Mesh>()).indices.data.cast() }
    }

    /// # Safety
    /// Pass null or the unique owner returned by `hull_sampler`, once.
    pub unsafe fn free_sampler(p: Ptr) {
        if !p.is_null() {
            unsafe {
                drop_self(&mut *p.cast());
                release(p);
            }
        }
    }
}
