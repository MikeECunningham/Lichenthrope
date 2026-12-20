//! Adapted from Physics/bulletcollision.cpp, Wolfire Games LLC,
//! Apache-2.0. No mesh pointer may survive the lock on its index buffer.
use super::*;
use solve::{ContactFace, Plane, SweepFace};

type Vec3 = [f32; 3];

pub(super) unsafe fn xyz(ptr: Ptr) -> Vec3 {
    unsafe { ptr.cast::<Vec3>().read() }
}

pub(super) unsafe fn rotation(world: Ptr) -> [f32; 4] {
    unsafe {
        let temp = std::pin::pin!(Storage::<16>::new(None));
        temp.create(|dst| body::get_rotation(dst, world))
            .cast::<[f32; 4]>()
            .read()
    }
}

pub(super) unsafe fn slot(info: Ptr) -> Ptr {
    unsafe {
        let contacts = info.add(SLIDE_COLLISION_INFO_CONTACTS);
        ffi::vector_emplace_back(contacts);
        view::elements::<44>(contacts).back()
    }
}

pub(super) unsafe fn commit(slot: Ptr, plane: Plane) {
    unsafe {
        slot.add(SLIDE_COLLISION_CONTACT_POINT)
            .cast::<Vec3>()
            .write(plane.point);
        slot.add(SLIDE_COLLISION_CONTACT_NORMAL)
            .cast::<Vec3>()
            .write(plane.normal);
    }
}

pub(super) unsafe fn owner(hit: Ptr, triangle: i32, slot: Ptr) {
    unsafe {
        if hit.is_null() {
            return;
        }
        let item = body::user(hit);
        if item.is_null() {
            return;
        }
        let obj = item.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>().read();
        if obj.is_null() {
            return;
        }
        slot.add(SLIDE_COLLISION_CONTACT_OBJ_ID)
            .cast::<i32>()
            .write(ffi::object_get_id(obj));
        if ffi::object_get_type(obj) as u32 != ENV_OBJECT {
            return;
        }
        slot.add(SLIDE_COLLISION_CONTACT_TRI)
            .cast::<i32>()
            .write(triangle);
        let normals = view::elements::<16>(obj.add(ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM));
        if (triangle as u64) < normals.len() {
            slot.add(SLIDE_COLLISION_CONTACT_CUSTOM_NORMAL)
                .cast::<Vec3>()
                .write(xyz(normals.get(triangle as u64)));
        }
    }
}

pub(super) unsafe fn contact_face(hit: Ptr) -> Option<ContactFace> {
    unsafe {
        let triangle = body::wrapped_shape(hit);
        if body::kind(triangle) != TRIANGLE_SHAPE_PROXYTYPE as i32 {
            return None;
        }
        Some(ContactFace {
            vertices: [0, 1, 2].map(|i| xyz(body::triangle_vertex(triangle, i))),
            rotation: rotation(body::wrapped_world(hit)),
        })
    }
}

struct LockedMesh {
    source: Ptr,
    vertices: Ptr,
    indices: Ptr,
    vertices_len: i32,
    faces_len: i32,
    vertex_stride: i32,
    face_stride: i32,
    vertex_type: u32,
    index_type: u32,
}

impl LockedMesh {
    unsafe fn open(mesh: Ptr) -> Option<Self> {
        unsafe {
            let src = body::mesh_source(mesh);
            if src.is_null() || body::part_count(src) <= 0 {
                return None;
            }
            let mut m = Self {
                source: src,
                vertices: NULL,
                indices: NULL,
                vertices_len: 0,
                faces_len: 0,
                vertex_stride: 0,
                face_stride: 0,
                vertex_type: PHY_FIXEDPOINT88,
                index_type: PHY_FIXEDPOINT88,
            };
            body::lock_vertices(
                src,
                (&raw mut m.vertices).cast(),
                (&raw mut m.vertices_len).cast(),
                (&raw mut m.vertex_type).cast(),
                (&raw mut m.vertex_stride).cast(),
                (&raw mut m.indices).cast(),
                (&raw mut m.face_stride).cast(),
                (&raw mut m.faces_len).cast(),
                (&raw mut m.index_type).cast(),
                0,
            );
            Some(m)
        }
    }

    fn triangle(&self, index: i32) -> Option<[Vec3; 3]> {
        if self.vertices.is_null()
            || self.indices.is_null()
            || !(0..self.faces_len).contains(&index)
            || self.vertex_type != PHY_FLOAT
            || self.index_type != PHY_INTEGER
            || self.vertex_stride < 12
            || self.face_stride < 12
        {
            return None;
        }
        // Bullet reports strides in bytes. Some modded mesh buffers are
        // packed and do not meet the natural alignment of an int or float.
        unsafe {
            let ids = self
                .indices
                .add(index as usize * self.face_stride as usize)
                .cast::<[i32; 3]>()
                .read_unaligned();
            if !ids.iter().all(|i| (0..self.vertices_len).contains(i)) {
                return None;
            }
            Some(ids.map(|id| {
                self.vertices
                    .add(id as usize * self.vertex_stride as usize)
                    .cast::<Vec3>()
                    .read_unaligned()
            }))
        }
    }
}

impl Drop for LockedMesh {
    fn drop(&mut self) {
        unsafe { body::unlock_vertices(self.source, 0) }
    }
}

pub(super) unsafe fn sweep_face(
    mesh: Ptr,
    index: i32,
    scale: Ptr,
    world: Ptr,
) -> Option<SweepFace> {
    unsafe {
        let vertices = LockedMesh::open(mesh)?.triangle(index)?;
        let basis = body::basis(world);
        Some(SweepFace {
            vertices,
            scale: xyz(scale),
            rows: [0, 1, 2].map(|i| xyz(body::row(basis, i))),
            origin: xyz(body::origin(world)),
        })
    }
}
