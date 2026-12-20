// Altered Rust port of Bullet 2.89 btTriangleIndexVertexArray.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! A mesh lock returns borrowed pointers, never creates a packed copy, and
//! retains the physical stride even for interleaved graphics buffers.
use super::{FLOAT, INTEGER, Vector};
use std::mem::{MaybeUninit, offset_of, size_of};
#[repr(C)]
#[derive(Copy, Clone)]
pub(super) struct Indexed {
    pub(super) count: i32,
    pub(super) faces: *const u8,
    pub(super) face_stride: i32,
    pub(super) vertex_count: i32,
    pub(super) vertices: *const u8,
    pub(super) vertex_stride: i32,
    pub(super) index_type: i32,
    pub(super) vertex_type: i32,
}
const _: () = {
    assert!(size_of::<Indexed>() == 48);
    assert!(offset_of!(Indexed, faces) == 8);
    assert!(offset_of!(Indexed, vertices) == 24);
    assert!(offset_of!(Indexed, vertex_type) == 40);
};
impl Indexed {
    pub(super) const EMPTY: Self = Self {
        count: 0,
        faces: std::ptr::null(),
        face_stride: 0,
        vertex_count: 0,
        vertices: std::ptr::null(),
        vertex_stride: 0,
        index_type: INTEGER,
        vertex_type: FLOAT,
    };
}
#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_mesh_init(
    out: &mut MaybeUninit<Indexed>,
    count: i32,
    faces: *const u8,
    face_stride: i32,
    vertex_count: i32,
    vertices: *const u8,
    vertex_stride: i32,
) {
    out.write(Indexed {
        count,
        faces,
        face_stride,
        vertex_count,
        vertices,
        vertex_stride,
        ..Indexed::EMPTY
    });
}
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_mesh_lock(
    data: *const Indexed,
    n: i32,
    part: i32,
    vertices: *mut *const u8,
    vertex_count: *mut i32,
    vertex_type: *mut i32,
    vertex_stride: *mut i32,
    faces: *mut *const u8,
    face_stride: *mut i32,
    count: *mut i32,
    index_type: *mut i32,
) {
    // Both overloads take the same output slots. Use raw writes in native
    // order because some callers pass one temporary to several unused fields.
    let mesh = if (0..n).contains(&part) {
        unsafe { data.add(part as usize).read() }
    } else {
        Indexed::EMPTY
    };
    unsafe {
        vertex_count.write(mesh.vertex_count);
        vertices.write(mesh.vertices);
        vertex_type.write(mesh.vertex_type);
        vertex_stride.write(mesh.vertex_stride);
        count.write(mesh.count);
        faces.write(mesh.faces);
        face_stride.write(mesh.face_stride);
        index_type.write(mesh.index_type);
    }
}
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_mesh_cache(
    present: &mut i32,
    min: *mut Vector,
    max: *mut Vector,
    lo: *const Vector,
    hi: *const Vector,
) {
    unsafe {
        min.write(lo.read());
        max.write(hi.read());
    }
    *present = 1;
}
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_mesh_restore(
    present: i32,
    min: *const Vector,
    max: *const Vector,
    lo: *mut Vector,
    hi: *mut Vector,
) {
    // Empty meshes do not have initialized cached bounds.
    if present == 1 {
        unsafe {
            lo.write(min.read());
            hi.write(max.read());
        }
    }
}
