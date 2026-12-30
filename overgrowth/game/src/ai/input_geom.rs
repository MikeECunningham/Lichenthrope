//! AI/input_geom from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/input_geom.rs"]
mod ffi;
use crate::{NULL, Ptr, array_element, c_text, zero_bytes};

const INPUT_GEOM_M_CHUNKY_MESH: usize = 0;
const INPUT_GEOM_M_MESH: usize = 8;
const INPUT_GEOM_M_BUILD_SETTINGS: usize = 40;
const INPUT_GEOM_M_HAS_BUILD_SETTINGS: usize = 124;
const INPUT_GEOM_M_OFF_MESH_CON_COUNT: usize = 18560;
const INPUT_GEOM_M_VOLUME_COUNT: usize = 59524;
const INPUT_GEOM_M_MESH_B_MIN: usize = 16;
const INPUT_GEOM_M_MESH_B_MAX: usize = 28;
const INPUT_GEOM_M_OFF_MESH_CON_VERTS: usize = 128;
const INPUT_GEOM_M_OFF_MESH_CON_RADS: usize = 12416;
const INPUT_GEOM_M_OFF_MESH_CON_DIRS: usize = 14464;
const INPUT_GEOM_M_OFF_MESH_CON_AREAS: usize = 14976;
const INPUT_GEOM_M_OFF_MESH_CON_FLAGS: usize = 15488;
const INPUT_GEOM_M_OFF_MESH_CON_ID: usize = 16512;
const VEC3_ENTRIES: usize = 0;
const RC_LOG_ERROR: u32 = 3u32;
const WARNING: u32 = 8u32;

// InputGeom::InputGeom
pub(crate) unsafe extern "C" fn initialize_input_geom_input_geom(this: Ptr) {
    unsafe {
        *this.add(INPUT_GEOM_M_CHUNKY_MESH).cast::<Ptr>() = NULL;
        *this.add(INPUT_GEOM_M_MESH).cast::<Ptr>() = NULL;
        zero_bytes(this.add(INPUT_GEOM_M_BUILD_SETTINGS), 84);
        *this.add(INPUT_GEOM_M_HAS_BUILD_SETTINGS).cast::<bool>() = false;
        *this.add(INPUT_GEOM_M_OFF_MESH_CON_COUNT).cast::<i32>() = 0i32;
        *this.add(INPUT_GEOM_M_VOLUME_COUNT).cast::<i32>() = 0i32;
    }
}

// InputGeom::~InputGeom
pub(crate) unsafe extern "C" fn destroy_input_geom_input_geom(this: Ptr) {
    unsafe {
        ffi::delete_rc_chunky_tri_mesh(*this.add(INPUT_GEOM_M_CHUNKY_MESH).cast::<Ptr>());
        ffi::delete_rc_mesh_loader_obj(*this.add(INPUT_GEOM_M_MESH).cast::<Ptr>());
    }
}

// The original OBJ writer used six significant digits. Keep its grid
// crossings identical when generating a mesh from scratch or reusing
// the cache. No text or I/O is needed.
fn obj_precision(v: f32) -> f32 {
    if v == 0. || !v.is_finite() {
        return v;
    }
    const POWERS: [f64; 16] = [
        1e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 1e-1, 1., 10., 100., 1000., 1e4, 1e5, 1e6, 1e7,
    ];
    let v = f64::from(v);
    let i = POWERS.partition_point(|&p| p <= v.abs());
    if i == 0 || i >= POWERS.len() {
        return format!("{v:.5e}").parse().unwrap_or(v as f32);
    }
    let factor = 1e5 / POWERS[i - 1];
    ((v * factor).round_ties_even() / factor) as f32
}

fn face_normals(vertices: &[f32], faces: &[u32]) -> Option<Vec<[f32; 3]>> {
    if vertices.is_empty()
        || faces.is_empty()
        || vertices.len() > i32::MAX as usize
        || faces.len() > i32::MAX as usize
        || !vertices.iter().all(|v| v.is_finite())
        || !vertices.len().is_multiple_of(3)
        || !faces.len().is_multiple_of(3)
    {
        return None;
    }
    let points = vertices.as_chunks::<3>().0;
    faces
        .as_chunks::<3>()
        .0
        .iter()
        .map(|&[a, b, c]| {
            let p = points.get(a as usize)?;
            let q = points.get(b as usize)?;
            let r = points.get(c as usize)?;
            let [x, y, z]: [f32; 3] = std::array::from_fn(|i| q[i] - p[i]);
            let [u, v, w]: [f32; 3] = std::array::from_fn(|i| r[i] - p[i]);
            let n = [y * w - z * v, z * u - x * w, x * v - y * u];
            let mag = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            mag.is_finite().then(|| {
                if mag > 0. {
                    n.map(|s| s * mag.recip())
                } else {
                    n
                }
            })
        })
        .collect()
}

pub(super) unsafe fn from_geometry(this: Ptr, ctx: Ptr, vertices: &[f32], faces: &[u32]) -> bool {
    let rounded = vertices
        .iter()
        .copied()
        .map(obj_precision)
        .collect::<Vec<_>>();
    let vertices = &rounded[..];
    let Some(normals) = face_normals(vertices, faces) else {
        return false;
    };
    unsafe {
        load_with(this, ctx, |dest| {
            super::mesh_loader_obj::rc_mesh_loader_obj_load_store(
                dest,
                vertices.as_ptr().cast_mut().cast(),
                (vertices.len() / 3) as i32,
                faces.as_ptr().cast_mut().cast(),
                normals.as_ptr().cast_mut().cast(),
                normals.len() as i32,
            );
            true
        })
    }
}

#[cfg(test)]
mod generation_tests {
    #[test]
    fn vertex_precision_matches_editor_without_a_file() {
        let mut state = 19775u32;
        for _ in 0..10000 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let f = (state as i32) as f32 / 1_000_000.;
            assert_eq!(
                super::obj_precision(f),
                format!("{f:.5e}").parse::<f32>().unwrap()
            );
        }
    }
    #[test]
    fn triangulation_checks_indices_and_preserves_winding() {
        let p = [0., 0., 0., 1., 0., 0., 0., 1., 0.];
        assert_eq!(
            super::face_normals(&p, &[0, 1, 2, 2, 1, 0]).unwrap(),
            [[0., 0., 1.], [0., 0., -1.]]
        );
        assert!(super::face_normals(&p, &[0, 1, 3]).is_none());
        assert!(super::face_normals(&p, &[0, 1]).is_none());
        assert!(super::face_normals(&[f32::NAN; 9], &[0, 1, 2]).is_none());
    }
}

unsafe fn load_with(this: Ptr, ctx: Ptr, load: impl FnOnce(Ptr) -> bool) -> bool {
    unsafe {
        if !(*this.add(INPUT_GEOM_M_MESH).cast::<Ptr>()).is_null() {
            ffi::delete_rc_chunky_tri_mesh(*this.add(INPUT_GEOM_M_CHUNKY_MESH).cast::<Ptr>());
            *this.add(INPUT_GEOM_M_CHUNKY_MESH).cast::<Ptr>() = NULL;
            ffi::delete_rc_mesh_loader_obj(*this.add(INPUT_GEOM_M_MESH).cast::<Ptr>());
            *this.add(INPUT_GEOM_M_MESH).cast::<Ptr>() = NULL;
        }
        *this.add(INPUT_GEOM_M_MESH).cast::<Ptr>() = ffi::new_rc_mesh_loader_obj();
        if (*this.add(INPUT_GEOM_M_MESH).cast::<Ptr>()).is_null() {
            super::bake_io::message(
                ctx,
                RC_LOG_ERROR,
                c_text(c"loadMesh: Out of memory 'm_mesh'."),
            );
            return false;
        }
        if !load(this.add(INPUT_GEOM_M_MESH).cast::<Ptr>().read()) {
            return false;
        }
        super::bake_io::bounds(
            ffi::rc_mesh_loader_obj_get_verts(*this.add(INPUT_GEOM_M_MESH).cast::<Ptr>()),
            ffi::rc_mesh_loader_obj_get_vert_count(*this.add(INPUT_GEOM_M_MESH).cast::<Ptr>()),
            this.add(INPUT_GEOM_M_MESH_B_MIN),
            this.add(INPUT_GEOM_M_MESH_B_MAX),
        );
        *this.add(INPUT_GEOM_M_CHUNKY_MESH).cast::<Ptr>() = ffi::new_rc_chunky_tri_mesh();
        if (*this.add(INPUT_GEOM_M_CHUNKY_MESH).cast::<Ptr>()).is_null() {
            super::bake_io::message(
                ctx,
                RC_LOG_ERROR,
                c_text(c"buildTiledNavigation: Out of memory 'm_chunkyMesh'."),
            );
            return false;
        }
        if !(ffi::rc_create_chunky_tri_mesh(
            ffi::rc_mesh_loader_obj_get_verts(*this.add(INPUT_GEOM_M_MESH).cast::<Ptr>()).cast(),
            ffi::rc_mesh_loader_obj_get_tris(*this.add(INPUT_GEOM_M_MESH).cast::<Ptr>()).cast(),
            ffi::rc_mesh_loader_obj_get_tri_count(*this.add(INPUT_GEOM_M_MESH).cast::<Ptr>()),
            256i32,
            (*this.add(INPUT_GEOM_M_CHUNKY_MESH).cast::<Ptr>()).cast(),
        )) {
            super::bake_io::message(
                ctx,
                RC_LOG_ERROR,
                c_text(c"buildTiledNavigation: Failed to build chunky mesh."),
            );
            return false;
        }
        true
    }
}

// InputGeom::raycastMesh
pub(crate) unsafe extern "C" fn input_geom_raycast_mesh(
    this: Ptr,
    src_value: Ptr,
    dst_value: Ptr,
    tmin: Ptr,
) -> bool {
    unsafe {
        if (*this.add(INPUT_GEOM_M_MESH).cast::<Ptr>()).is_null()
            || (*this.add(INPUT_GEOM_M_CHUNKY_MESH).cast::<Ptr>()).is_null()
        {
            return false;
        }
        ffi::lich_nav_raycast(
            (*this.add(INPUT_GEOM_M_CHUNKY_MESH).cast::<Ptr>()).cast(),
            ffi::rc_mesh_loader_obj_get_verts(*this.add(INPUT_GEOM_M_MESH).cast::<Ptr>()).cast(),
            ffi::rc_mesh_loader_obj_get_vert_count(*this.add(INPUT_GEOM_M_MESH).cast::<Ptr>()),
            this.add(INPUT_GEOM_M_MESH_B_MIN).cast(),
            this.add(INPUT_GEOM_M_MESH_B_MAX).cast(),
            src_value.cast(),
            dst_value.cast(),
            tmin.cast(),
        )
    }
}

// InputGeom::addOffMeshConnection
pub(crate) unsafe extern "C" fn input_geom_add_off_mesh_connection(
    this: Ptr,
    spos: Ptr,
    epos: Ptr,
    rad: f32,
    bidir: u8,
    area: u8,
    flags: u16,
    userid: i32,
) {
    unsafe {
        if *this.add(INPUT_GEOM_M_OFF_MESH_CON_COUNT).cast::<i32>() >= 512i32 {
            {
                crate::logging::Line::new(WARNING, b"__", b"nav_input.cpp", 105)
                    .bytes(b"Reached the limit for off mesh connections ")
                    .newline();
            }
            return;
        }
        let v: Ptr = array_element::<4>(
            this.add(INPUT_GEOM_M_OFF_MESH_CON_VERTS),
            ((*this.add(INPUT_GEOM_M_OFF_MESH_CON_COUNT).cast::<i32>()).wrapping_mul(3i32))
                .wrapping_mul(2i32) as isize,
        );
        *(array_element::<4>(
            this.add(INPUT_GEOM_M_OFF_MESH_CON_RADS),
            *this.add(INPUT_GEOM_M_OFF_MESH_CON_COUNT).cast::<i32>() as isize,
        ))
        .cast::<f32>() = rad;
        *(array_element::<1>(
            this.add(INPUT_GEOM_M_OFF_MESH_CON_DIRS),
            *this.add(INPUT_GEOM_M_OFF_MESH_CON_COUNT).cast::<i32>() as isize,
        ))
        .cast::<u8>() = bidir;
        *(array_element::<1>(
            this.add(INPUT_GEOM_M_OFF_MESH_CON_AREAS),
            *this.add(INPUT_GEOM_M_OFF_MESH_CON_COUNT).cast::<i32>() as isize,
        ))
        .cast::<u8>() = area;
        *(array_element::<2>(
            this.add(INPUT_GEOM_M_OFF_MESH_CON_FLAGS),
            *this.add(INPUT_GEOM_M_OFF_MESH_CON_COUNT).cast::<i32>() as isize,
        ))
        .cast::<u16>() = flags;
        *(array_element::<4>(
            this.add(INPUT_GEOM_M_OFF_MESH_CON_ID),
            *this.add(INPUT_GEOM_M_OFF_MESH_CON_COUNT).cast::<i32>() as isize,
        ))
        .cast::<u32>() = userid as u32;
        ffi::rc_vcopy(v, spos.add(VEC3_ENTRIES));
        ffi::rc_vcopy(v.wrapping_add(12), epos.add(VEC3_ENTRIES));
        {
            let place = this.add(INPUT_GEOM_M_OFF_MESH_CON_COUNT);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
    }
}

// InputGeom::deleteAllOffMeshConnections
pub(crate) unsafe extern "C" fn input_geom_delete_all_off_mesh_connections(this: Ptr) {
    unsafe {
        *this.add(INPUT_GEOM_M_OFF_MESH_CON_COUNT).cast::<i32>() = 0i32;
    }
}

pub(crate) unsafe extern "C" fn build_settings(this: Ptr) -> Ptr {
    unsafe {
        if this
            .add(INPUT_GEOM_M_HAS_BUILD_SETTINGS)
            .cast::<bool>()
            .read()
        {
            this.add(INPUT_GEOM_M_BUILD_SETTINGS)
        } else {
            NULL
        }
    }
}

pub(crate) unsafe extern "C" fn copy_position(this: Ptr, source: Ptr) {
    unsafe {
        for i in 0..3 {
            this.cast::<f32>()
                .add(i)
                .write(source.cast::<f32>().add(i).read());
        }
    }
}
