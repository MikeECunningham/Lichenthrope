// Altered Rust port of btStridingMeshInterface and btTriangleIndexVertexArray.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Pointers, allocate, finish, read, store, unique},
    bullet_array::{Array, method},
    bullet_memory::release,
};
use super::{indexed::*, *};
use std::{
    ffi::c_char,
    ptr::{null, null_mut},
};
type Object = *const c_void;
type Lock = extern "C" fn(
    Object,
    *mut *const u8,
    *mut i32,
    *mut i32,
    *mut i32,
    *mut *const u8,
    *mut i32,
    *mut i32,
    *mut i32,
    i32,
);
type Visit = extern "C" fn(Handle, *mut Vector, i32, i32);
const EMPTY: *const () = null();
bt_class!("23btStridingMeshInterface";15,[];0=>EMPTY,1=>EMPTY,2=>triangles,
    10=>absent,11=>ignore,12=>ignore,13=>size,14=>serialize);
extern "C" fn absent(_p: Object) -> bool {
    false
}
extern "C" fn ignore(_p: Object, _lo: *const Vector, _hi: *const Vector) {}
extern "C" fn size(_p: Object) -> i32 {
    32
}
pub(in super::super) unsafe fn parts(p: Object) -> i32 {
    unsafe { method::<extern "C" fn(Object) -> i32>(p, 7)(p) }
}
pub(in super::super) unsafe fn lock(p: Object, i: i32, scale: &Vector) -> MeshBuffer {
    unsafe {
        let mut b = MeshBuffer {
            vertices: null(),
            faces: null(),
            scale,
            vertex_count: 0,
            face_count: 0,
            vertex_stride: 0,
            index_stride: 0,
            vertex_type: FLOAT,
            index_type: INTEGER,
        };
        method::<Lock>(p, 4)(
            p,
            &mut b.vertices,
            &mut b.vertex_count,
            &mut b.vertex_type,
            &mut b.vertex_stride,
            &mut b.faces,
            &mut b.index_stride,
            &mut b.face_count,
            &mut b.index_type,
            i,
        );
        b
    }
}
pub(in super::super) unsafe fn unlock(p: Object, i: i32) {
    unsafe { method::<extern "C" fn(Object, i32)>(p, 6)(p, i) }
}
pub(in super::super) unsafe fn walk(p: Object, cb: Handle, lo: &Vector, hi: &Vector) {
    unsafe { method::<extern "C" fn(Object, Handle, &Vector, &Vector)>(p, 2)(p, cb, lo, hi) }
}
#[cfg(not(feature = "game"))]
#[repr(C)]
struct Collector {
    table: *const (),
    bounds: [Vector; 2],
}
#[cfg(not(feature = "game"))]
extern "C" fn expand(c: Handle, triangle: *mut Vector, _part: i32, _face: i32) {
    unsafe { lich_mesh_expand(&mut (*c.cast::<Collector>()).bounds, &*triangle.cast()) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN23btStridingMeshInterface23calculateAabbBruteForceER9btVector3S1_")]
unsafe extern "C" fn brute(p: Object, lo: *mut Vector, hi: *mut Vector) {
    static SLOTS: Pointers<3> = Pointers([EMPTY, EMPTY, expand as *const ()]);
    let mut c = Collector {
        table: SLOTS.0.as_ptr().cast(),
        bounds: [Vector::new([1e18; 3]), Vector::new([-1e18; 3])],
    };
    unsafe {
        let [b, a] = c.bounds;
        walk(p, (&raw mut c).cast(), &a, &b);
        lo.write(c.bounds[0]);
        hi.write(c.bounds[1]);
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN23btStridingMeshInterfaceD0Ev")]
unsafe extern "C" fn dispose(p: Handle) {
    unsafe { release(p.cast()) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN23btStridingMeshInterfaceD1Ev")]
extern "C" fn destroy(_p: Handle) {}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN23btStridingMeshInterfaceD2Ev")]
extern "C" fn destroy_base(_p: Handle) {}

unsafe extern "C" fn triangles(p: Object, cb: Handle, _lo: &Vector, _hi: &Vector) {
    unsafe {
        let n = parts(p);
        let scale = read::<Vector>(p, 8);
        for part in 0..n {
            let view = lock(p, part, &scale);
            lich_mesh_visit_part(&view, part, cb, method::<Visit>(cb, 2));
            unlock(p, part);
        }
    }
}

// A strided mesh can interleave other data with the positions. Copy only
// its three coordinates or three indices and explicitly zero record padding.
unsafe fn records(s: Handle, out: Handle, view: &MeshBuffer, vertices: bool) {
    let (source, stride, count, kind) = if vertices {
        (
            view.vertices,
            view.vertex_stride,
            view.vertex_count,
            view.vertex_type,
        )
    } else {
        (
            view.faces,
            view.index_stride,
            view.face_count,
            view.index_type,
        )
    };
    let (field, size, bytes, repeat, name) = match (vertices, kind) {
        (true, FLOAT) => (0, 16, 12, 1, c"btVector3FloatData"),
        (true, DOUBLE) => (8, 32, 24, 1, c"btVector3DoubleData"),
        (false, INTEGER) => (16, 4, 12, 3, c"btIntIndexData"),
        (false, SHORT) => (24, 8, 6, 1, c"btShortIntIndexTripletData"),
        (false, UCHAR) => (32, 4, 3, 1, c"btCharIndexTripletData"),
        _ => return,
    };
    let Some(n) = count.checked_mul(repeat) else {
        return;
    };
    if n <= 0 || source.is_null() || stride < bytes as i32 {
        return;
    }
    unsafe {
        let (chunk, data) = allocate(s, size, n);
        store(out, field, unique(s, data));
        for i in 0..count as usize {
            let width = size * repeat as usize;
            let dst = data.cast::<u8>().add(i * width);
            std::ptr::copy_nonoverlapping(source.add(i * stride as usize), dst, bytes);
            dst.add(bytes).write_bytes(0, width - bytes)
        }
        finish(s, chunk, name.as_ptr(), b"ARAY", data)
    }
}

unsafe extern "C" fn serialize(p: Object, out: Handle, s: Handle) -> *const c_char {
    unsafe {
        let n = parts(p);
        let scale = read::<Vector>(p, 8);
        store(out, 0, null_mut::<c_void>());
        store(out, 24, n);
        store(out, 28, 0i32);
        if n > 0 {
            let (chunk, data) = allocate(s, 56, n);
            store(out, 0, unique(s, data));
            for part in 0..n {
                let view = lock(p, part, &scale);
                let row = data.cast::<u8>().add(part as usize * 56).cast::<c_void>();
                row.write_bytes(0, 56);
                store(row, 48, view.face_count);
                store(row, 52, view.vertex_count);
                records(s, row, &view, false);
                records(s, row, &view, true);
                unlock(p, part)
            }
            finish(s, chunk, c"btMeshPartData".as_ptr(), b"ARAY", data)
        }
        store(out, 8, scale)
    }
    c"btStridingMeshInterfaceData".as_ptr()
}
#[repr(C)]
struct Mesh {
    table: *const (),
    scale: Vector,
    meshes: Array<Indexed>,
    padding: [MaybeUninit<i32>; 2],
    cached: i32,
    min: MaybeUninit<Vector>,
    max: MaybeUninit<Vector>,
}
const _: () = assert!(size_of::<Mesh>() == 104 && offset_of!(Mesh, cached) == 64);
mod buffers {
    use super::*;
    bt_class!("26btTriangleIndexVertexArray", super::INFO;15,super::SLOTS;
        0=>drop_mesh,1=>free,3=>get_mut,4=>get,5=>noop,6=>noop,7=>count,8=>noop,9=>noop,
        10=>has,11=>cache,12=>restore);
    extern "C" fn noop(_p: Object, _i: i32) {}
    extern "C" fn count(p: &Mesh) -> i32 {
        p.meshes.len
    }
    #[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN26btTriangleIndexVertexArray24getLockedVertexIndexBaseEPPhRiR14PHY_ScalarTypeS2_S1_S2_S2_S4_i"))]
    unsafe extern "C" fn get_mut(
        m: &Mesh,
        v: *mut *const u8,
        n: *mut i32,
        t: *mut i32,
        stride: *mut i32,
        indices: *mut *const u8,
        width: *mut i32,
        count: *mut i32,
        kind: *mut i32,
        part: i32,
    ) {
        unsafe { get(m, v, n, t, stride, indices, width, count, kind, part) }
    }
    #[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN26btTriangleIndexVertexArrayC1EiPiiiPfi"))]
    pub(super) unsafe extern "C" fn init(
        m: *mut Mesh,
        faces: i32,
        indices: *const u8,
        stride: i32,
        n: i32,
        v: *const u8,
        width: i32,
    ) {
        let mut item = MaybeUninit::uninit();
        lich_mesh_init(&mut item, faces, indices, stride, n, v, width);
        let mut meshes = Array::default();
        unsafe {
            meshes.push(item.assume_init());
            m.write(Mesh {
                table: VIRTUALS,
                scale: Vector::new([1.; 3]),
                meshes,
                padding: [MaybeUninit::uninit(); 2],
                cached: 0,
                min: MaybeUninit::uninit(),
                max: MaybeUninit::uninit(),
            })
        }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN26btTriangleIndexVertexArrayC2EiPiiiPfi")]
    unsafe extern "C" fn init_base(
        m: *mut Mesh,
        faces: i32,
        idx: *const u8,
        stride: i32,
        n: i32,
        v: *const u8,
        width: i32,
    ) {
        unsafe { init(m, faces, idx, stride, n, v, width) }
    }
    unsafe extern "C" fn free(m: *mut Mesh) {
        unsafe {
            drop_mesh(&mut *m);
            release(m.cast())
        }
    }
    #[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN26btTriangleIndexVertexArrayD1Ev"))]
    unsafe extern "C" fn drop_mesh(m: &mut Mesh) {
        unsafe { m.meshes.clear() }
    }
    #[cfg(not(feature = "game"))]
    #[unsafe(export_name = "_ZN26btTriangleIndexVertexArrayD2Ev")]
    unsafe extern "C" fn drop_base(m: &mut Mesh) {
        unsafe { drop_mesh(m) }
    }
    #[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZNK26btTriangleIndexVertexArray14getPremadeAabbEP9btVector3S1_"))]
    unsafe extern "C" fn restore(m: &Mesh, a: *mut Vector, b: *mut Vector) {
        unsafe { lich_mesh_restore(m.cached, m.min.as_ptr(), m.max.as_ptr(), a, b) }
    }
    #[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZNK26btTriangleIndexVertexArray14hasPremadeAabbEv"))]
    extern "C" fn has(m: &Mesh) -> bool {
        m.cached != 0
    }
    #[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZNK26btTriangleIndexVertexArray14setPremadeAabbERK9btVector3S2_"))]
    unsafe extern "C" fn cache(m: &mut Mesh, a: *const Vector, b: *const Vector) {
        unsafe { lich_mesh_cache(&mut m.cached, m.min.as_mut_ptr(), m.max.as_mut_ptr(), a, b) }
    }
    #[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZNK26btTriangleIndexVertexArray32getLockedReadOnlyVertexIndexBaseEPPKhRiR14PHY_ScalarTypeS3_S2_S3_S3_S5_i"))]
    unsafe extern "C" fn get(
        m: &Mesh,
        v: *mut *const u8,
        n: *mut i32,
        t: *mut i32,
        stride: *mut i32,
        indices: *mut *const u8,
        width: *mut i32,
        count: *mut i32,
        kind: *mut i32,
        part: i32,
    ) {
        unsafe {
            lich_mesh_lock(
                m.meshes.data,
                m.meshes.len,
                part,
                v,
                n,
                t,
                stride,
                indices,
                width,
                count,
                kind,
            )
        }
    }
}

#[path = "triangle_mesh.rs"]
mod owned;

/// # Safety
/// Supply valid strided arrays of triangle indices and vertex triples.
/// The arrays remain caller-owned and must outlive the interface.
#[cfg(feature = "game")]
pub unsafe fn indexed_mesh(
    faces: i32,
    indices: *mut u8,
    stride: i32,
    count: i32,
    data: *mut u8,
    width: i32,
) -> *mut u8 {
    let p = crate::physics::game::aligned::<Mesh>();
    unsafe { buffers::init(p, faces, indices, stride, count, data, width) }
    p.cast()
}
