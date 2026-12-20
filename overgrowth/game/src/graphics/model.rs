//! Graphics/model from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: model.cpp
//      Developer: Wolfire Games LLC
//         Author: David Rosen
//    Description: This class loads and displays models
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/model.rs"]
mod ffi;
pub(crate) mod life;
#[path = "obj.rs"]
mod obj;
#[path = "obj_reader.rs"]
mod obj_reader;
mod order;
mod vertices;
use crate::{NULL, OnceValue, Ptr, Storage, c_text, view, zero_bytes};

const MODEL_VERTICES: usize = 8;
const MODEL_NORMALS: usize = 32;
const MODEL_TEX_COORDS: usize = 128;
const MODEL_TEX_COORDS2: usize = 152;
const MODEL_TANGENTS: usize = 56;
const MODEL_BITANGENTS: usize = 80;
const MODEL_AUX: usize = 176;
const MODEL_BONE_WEIGHTS: usize = 224;
const MODEL_BONE_IDS: usize = 248;
const MODEL_VBO_LOADED: usize = 404;
const MODEL_VBO_ENABLED: usize = 405;
const MODEL_TEXEL_DENSITY: usize = 652;
const MODEL_AVERAGE_TRIANGLE_EDGE_LENGTH: usize = 656;
const MODEL_FACE_NORMALS: usize = 104;
const MODEL_FACES: usize = 200;
const MODEL_CHECKSUM: usize = 406;
const MODEL_MIN_COORDS: usize = 368;
const MODEL_MAX_COORDS: usize = 380;
const MODEL_CENTER_COORDS: usize = 392;
const MODEL_OLD_CENTER: usize = 624;
const MODEL_BOUNDING_SPHERE_ORIGIN: usize = 636;
const MODEL_BOUNDING_SPHERE_RADIUS: usize = 648;
const MODEL_PRECOLLAPSE_VERT_REORDER: usize = 592;
const MODEL_OPTIMIZE_VERT_REORDER: usize = 568;
const MODEL_PATH: usize = 664;
const MODEL_PRECOLLAPSE_NUM_VERTICES: usize = 616;
const MODEL_TEX_TRANSFORM_VEC: usize = 272;
const MODEL_MORPH_TRANSFORM_VEC: usize = 296;
const MODEL_IMAGE_SAMPLERS: usize = 320;
const MODEL_VBO_VERTICES: usize = 408;
const MODEL_VBO_TEX_COORDS: usize = 488;
const MODEL_VBO_NORMALS: usize = 428;
const MODEL_VBO_FACES: usize = 548;
const MODEL_VBO_TANGENTS: usize = 448;
const MODEL_VBO_BITANGENTS: usize = 468;
const MODEL_VBO_TEX_COORDS2: usize = 508;
const MODEL_VBO_AUX: usize = 528;
const BORROWED_MESH_POSITIONS: usize = 0;
const BORROWED_MESH_COUNT: usize = 8;
const BORROWED_MESH_FACES: usize = 16;
const BORROWED_MESH_TRIANGLES: usize = 24;
const BORROWED_MESH_TEX: usize = 32;
const BORROWED_MESH_UV_COUNT: usize = 40;
const VEC3_ENTRIES: usize = 0;
const OBJ_FILE_STATS_NUM_NORMAL: usize = 0;
const OBJ_FILE_STATS_NUM_TEX: usize = 4;
const OBJ_FILE_STATS_NUM_VERT: usize = 8;
const OBJ_FILE_STATS_NUM_FACE: usize = 12;
const OBJ_FILE_STATS_OBJECTS: usize = 16;
const TEMP_MODEL_VERTICES: usize = 0;
const TEMP_MODEL_NORMALS: usize = 72;
const TEMP_MODEL_TANGENTS: usize = 24;
const TEMP_MODEL_BITANGENTS: usize = 48;
const TEMP_MODEL_TEX_COORDS: usize = 96;
const TEMP_MODEL_TEX_COORDS2: usize = 120;
const TEMP_MODEL_VERT_INDICES: usize = 144;
const TEMP_MODEL_TEX_INDICES: usize = 168;
const TEMP_MODEL_NORM_INDICES: usize = 216;
const TEMP_MODEL_FC: usize = 252;
const TEMP_MODEL_NC: usize = 244;
const TEMP_MODEL_TC: usize = 248;
const TEMP_MODEL_VC: usize = 240;
const TEMP_MODEL_TEX_INDICES2: usize = 192;
const MODEL_MODSOURCE: usize = 696;
const MODEL_USE_TANGENT: usize = 620;
const AUX_VERT_DATA_VERTS: usize = 0;
const AUX_VERT_DATA_TOTAL_AUX: usize = 24;
const PAIR_SECOND: usize = 16;
const INFO: u32 = 4u32;
const K_ANY_PATH: u32 = 31u32;
const ERROR: u32 = 16u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const MDL_CENTER: u32 = 1u32;
const MDL_SIMPLE: u32 = 2u32;
const MDL_USE_TANGENT: u32 = 8u32;
const OK: u32 = 2u32;
const MDL_FLIP_FACES: u32 = 4u32;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_STATIC: u32 = 4u32;
const K_VBO_ELEMENT: u32 = 1u32;
const FATAL: u32 = 32u32;

// These nine disjoint vector fields are owned by the same model. The
// source permutation lives either on a separate model or in one of this
// model's two index maps. Release all views before resizing an owner.
unsafe fn rearrange(model: Ptr, indices: &[i32]) -> bool {
    unsafe {
        let field = |offset| view::elements::<4>(model.add(offset)).write_slice::<f32>();
        let bones = |offset| {
            view::elements::<16>(model.add(offset))
                .write_slice::<[f32; 4]>()
                .as_flattened_mut()
        };
        let streams = [
            (field(MODEL_VERTICES), 3),
            (field(MODEL_NORMALS), 3),
            (field(MODEL_TEX_COORDS), 2),
            (field(MODEL_TEX_COORDS2), 2),
            (field(MODEL_TANGENTS), 3),
            (field(MODEL_BITANGENTS), 3),
            (field(MODEL_AUX), 3),
            (bones(MODEL_BONE_WEIGHTS), 4),
            (bones(MODEL_BONE_IDS), 4),
        ];
        if !vertices::reorder(streams, indices) {
            eprintln!("Skipping invalid vertex permutation");
            return false;
        }
        ffi::model_resize_vertices(model, indices.len() as i32);
        true
    }
}

// Model::Model

// Initialize model
pub(crate) unsafe extern "C" fn initialize_model_model(this: Ptr) {
    unsafe {
        life::setup(this, false);
        *this.add(MODEL_VBO_LOADED).cast::<bool>() = false;
        *this.add(MODEL_VBO_ENABLED).cast::<bool>() = false;
        *this.add(MODEL_TEXEL_DENSITY).cast::<f32>() = 1.0f32;
        *this.add(MODEL_AVERAGE_TRIANGLE_EDGE_LENGTH).cast::<f32>() = 1.0f32;
    }
}

// Model::Model
pub(crate) unsafe extern "C" fn initialize_model_model_2(this: Ptr, copy: Ptr) {
    unsafe {
        life::setup(this, true);
        ffi::model_assign(this, copy);
    }
}

// Model::operator=
pub(crate) unsafe extern "C" fn model_assign(this: Ptr, copy: Ptr) -> Ptr {
    unsafe {
        *this.add(MODEL_VBO_LOADED).cast::<bool>() = false;
        *this.add(MODEL_VBO_ENABLED).cast::<bool>() = false;
        ffi::vector_assign(this.add(MODEL_VERTICES), copy.add(MODEL_VERTICES));
        ffi::vector_assign(this.add(MODEL_NORMALS), copy.add(MODEL_NORMALS));
        ffi::vector_assign(this.add(MODEL_TANGENTS), copy.add(MODEL_TANGENTS));
        ffi::vector_assign(this.add(MODEL_BITANGENTS), copy.add(MODEL_BITANGENTS));
        ffi::vector_assign_2(this.add(MODEL_FACE_NORMALS), copy.add(MODEL_FACE_NORMALS));
        ffi::vector_assign(this.add(MODEL_TEX_COORDS), copy.add(MODEL_TEX_COORDS));
        ffi::vector_assign(this.add(MODEL_TEX_COORDS2), copy.add(MODEL_TEX_COORDS2));
        ffi::vector_assign(this.add(MODEL_AUX), copy.add(MODEL_AUX));
        ffi::vector_assign_3(this.add(MODEL_FACES), copy.add(MODEL_FACES));
        ffi::vector_assign_4(this.add(MODEL_BONE_WEIGHTS), copy.add(MODEL_BONE_WEIGHTS));
        ffi::vector_assign_4(this.add(MODEL_BONE_IDS), copy.add(MODEL_BONE_IDS));
        *this.add(MODEL_CHECKSUM).cast::<u16>() = *copy.add(MODEL_CHECKSUM).cast::<u16>();
        view::Components::<3>::load(copy.add(MODEL_MIN_COORDS)).store(this.add(MODEL_MIN_COORDS));
        view::Components::<3>::load(copy.add(MODEL_MAX_COORDS)).store(this.add(MODEL_MAX_COORDS));
        view::Components::<3>::load(copy.add(MODEL_CENTER_COORDS))
            .store(this.add(MODEL_CENTER_COORDS));
        view::Components::<3>::load(copy.add(MODEL_OLD_CENTER)).store(this.add(MODEL_OLD_CENTER));
        view::Components::<3>::load(copy.add(MODEL_BOUNDING_SPHERE_ORIGIN))
            .store(this.add(MODEL_BOUNDING_SPHERE_ORIGIN));
        *this.add(MODEL_BOUNDING_SPHERE_RADIUS).cast::<f32>() =
            *copy.add(MODEL_BOUNDING_SPHERE_RADIUS).cast::<f32>();
        *this.add(MODEL_TEXEL_DENSITY).cast::<f32>() = *copy.add(MODEL_TEXEL_DENSITY).cast::<f32>();
        ffi::vector_assign_5(
            this.add(MODEL_PRECOLLAPSE_VERT_REORDER),
            copy.add(MODEL_PRECOLLAPSE_VERT_REORDER),
        );
        ffi::vector_assign_5(
            this.add(MODEL_OPTIMIZE_VERT_REORDER),
            copy.add(MODEL_OPTIMIZE_VERT_REORDER),
        );
        ffi::basic_string_assign(this.add(MODEL_PATH), copy.add(MODEL_PATH));
        this
    }
}

// Model::WriteToFile
pub(crate) unsafe extern "C" fn model_write_to_file(this: Ptr, file: Ptr) {
    unsafe {
        let mut count: i32 = 0i32;
        count =
            (view::elements::<4>(this.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64) as i32;
        ffi::fwrite((&raw mut count).cast::<u8>(), 4u64, 1i32 as u64, file);
        ffi::fwrite(
            view::elements::<4>(this.add(MODEL_VERTICES)).first,
            4u64,
            count.wrapping_mul(3i32) as u64,
            file,
        );
        ffi::fwrite(
            view::elements::<4>(this.add(MODEL_NORMALS)).first,
            4u64,
            count.wrapping_mul(3i32) as u64,
            file,
        );
        ffi::fwrite(
            view::elements::<4>(this.add(MODEL_TANGENTS)).first,
            4u64,
            count.wrapping_mul(3i32) as u64,
            file,
        );
        ffi::fwrite(
            view::elements::<4>(this.add(MODEL_BITANGENTS)).first,
            4u64,
            count.wrapping_mul(3i32) as u64,
            file,
        );
        ffi::fwrite(
            view::elements::<4>(this.add(MODEL_TEX_COORDS)).first,
            4u64,
            count.wrapping_mul(2i32) as u64,
            file,
        );
        count = (view::elements::<4>(this.add(MODEL_FACES)).len()).wrapping_div(3i32 as u64) as i32;
        ffi::fwrite((&raw mut count).cast::<u8>(), 4u64, 1i32 as u64, file);
        ffi::fwrite(
            view::elements::<4>(this.add(MODEL_FACES)).first,
            4u64,
            count.wrapping_mul(3i32) as u64,
            file,
        );
        ffi::fwrite(
            view::elements::<12>(this.add(MODEL_FACE_NORMALS)).first,
            12u64,
            count as u64,
            file,
        );
        ffi::fwrite(
            this.add(MODEL_PRECOLLAPSE_NUM_VERTICES),
            4u64,
            1i32 as u64,
            file,
        );
        count = view::elements::<4>(this.add(MODEL_PRECOLLAPSE_VERT_REORDER)).len() as i32;
        ffi::fwrite((&raw mut count).cast::<u8>(), 4u64, 1i32 as u64, file);
        ffi::fwrite(
            view::elements::<4>(this.add(MODEL_PRECOLLAPSE_VERT_REORDER)).first,
            4u64,
            count as u64,
            file,
        );
        count = view::elements::<4>(this.add(MODEL_OPTIMIZE_VERT_REORDER)).len() as i32;
        ffi::fwrite((&raw mut count).cast::<u8>(), 4u64, 1i32 as u64, file);
        ffi::fwrite(
            view::elements::<4>(this.add(MODEL_OPTIMIZE_VERT_REORDER)).first,
            4u64,
            count as u64,
            file,
        );
        count = (view::elements::<4>(this.add(MODEL_TEX_COORDS2)).len()).wrapping_div(2i32 as u64)
            as i32;
        ffi::fwrite((&raw mut count).cast::<u8>(), 4u64, 1i32 as u64, file);
        if count > 0i32 {
            ffi::fwrite(
                view::elements::<4>(this.add(MODEL_TEX_COORDS2)).first,
                4u64,
                count.wrapping_mul(2i32) as u64,
                file,
            );
        }
        ffi::fwrite(this.add(MODEL_MIN_COORDS), 12u64, 1i32 as u64, file);
        ffi::fwrite(this.add(MODEL_MAX_COORDS), 12u64, 1i32 as u64, file);
        ffi::fwrite(this.add(MODEL_CENTER_COORDS), 12u64, 1i32 as u64, file);
        ffi::fwrite(this.add(MODEL_OLD_CENTER), 12u64, 1i32 as u64, file);
        ffi::fwrite(
            this.add(MODEL_BOUNDING_SPHERE_ORIGIN),
            12u64,
            1i32 as u64,
            file,
        );
        ffi::fwrite(
            this.add(MODEL_BOUNDING_SPHERE_RADIUS),
            4u64,
            1i32 as u64,
            file,
        );
        ffi::fwrite(this.add(MODEL_TEXEL_DENSITY), 4u64, 1i32 as u64, file);
        ffi::fwrite(
            this.add(MODEL_AVERAGE_TRIANGLE_EDGE_LENGTH),
            4u64,
            1i32 as u64,
            file,
        );
    }
}

// Model::ReadFromFile
pub(crate) unsafe extern "C" fn model_read_from_file(this: Ptr, file: Ptr) {
    unsafe {
        let mut count: i32 = 0i32;
        ffi::fread((&raw mut count).cast::<u8>(), 4u64, 1i32 as u64, file);
        ffi::model_resize_vertices(this, count);
        ffi::fread(
            view::elements::<4>(this.add(MODEL_VERTICES)).first,
            4u64,
            count.wrapping_mul(3i32) as u64,
            file,
        );
        ffi::fread(
            view::elements::<4>(this.add(MODEL_NORMALS)).first,
            4u64,
            count.wrapping_mul(3i32) as u64,
            file,
        );
        ffi::fread(
            view::elements::<4>(this.add(MODEL_TANGENTS)).first,
            4u64,
            count.wrapping_mul(3i32) as u64,
            file,
        );
        ffi::fread(
            view::elements::<4>(this.add(MODEL_BITANGENTS)).first,
            4u64,
            count.wrapping_mul(3i32) as u64,
            file,
        );
        ffi::fread(
            view::elements::<4>(this.add(MODEL_TEX_COORDS)).first,
            4u64,
            count.wrapping_mul(2i32) as u64,
            file,
        );
        ffi::fread((&raw mut count).cast::<u8>(), 4u64, 1i32 as u64, file);
        ffi::model_resize_faces(this, count);
        ffi::fread(
            view::elements::<4>(this.add(MODEL_FACES)).first,
            4u64,
            count.wrapping_mul(3i32) as u64,
            file,
        );
        ffi::fread(
            view::elements::<12>(this.add(MODEL_FACE_NORMALS)).first,
            12u64,
            count as u64,
            file,
        );
        ffi::fread(
            this.add(MODEL_PRECOLLAPSE_NUM_VERTICES),
            4u64,
            1i32 as u64,
            file,
        );
        ffi::fread((&raw mut count).cast::<u8>(), 4u64, 1i32 as u64, file);
        ffi::vector_resize(this.add(MODEL_PRECOLLAPSE_VERT_REORDER), count as u64);
        ffi::fread(
            view::elements::<4>(this.add(MODEL_PRECOLLAPSE_VERT_REORDER)).first,
            4u64,
            count as u64,
            file,
        );
        ffi::fread((&raw mut count).cast::<u8>(), 4u64, 1i32 as u64, file);
        ffi::vector_resize(this.add(MODEL_OPTIMIZE_VERT_REORDER), count as u64);
        ffi::fread(
            view::elements::<4>(this.add(MODEL_OPTIMIZE_VERT_REORDER)).first,
            4u64,
            count as u64,
            file,
        );
        ffi::fread((&raw mut count).cast::<u8>(), 4u64, 1i32 as u64, file);
        if count > 0i32 {
            ffi::vector_resize_2(this.add(MODEL_TEX_COORDS2), count.wrapping_mul(2i32) as u64);
            ffi::fread(
                view::elements::<4>(this.add(MODEL_TEX_COORDS2)).first,
                4u64,
                count.wrapping_mul(2i32) as u64,
                file,
            );
        }
        ffi::fread(this.add(MODEL_MIN_COORDS), 12u64, 1i32 as u64, file);
        ffi::fread(this.add(MODEL_MAX_COORDS), 12u64, 1i32 as u64, file);
        ffi::fread(this.add(MODEL_CENTER_COORDS), 12u64, 1i32 as u64, file);
        ffi::fread(this.add(MODEL_OLD_CENTER), 12u64, 1i32 as u64, file);
        ffi::fread(
            this.add(MODEL_BOUNDING_SPHERE_ORIGIN),
            12u64,
            1i32 as u64,
            file,
        );
        ffi::fread(
            this.add(MODEL_BOUNDING_SPHERE_RADIUS),
            4u64,
            1i32 as u64,
            file,
        );
        ffi::fread(this.add(MODEL_TEXEL_DENSITY), 4u64, 1i32 as u64, file);
        ffi::fread(
            this.add(MODEL_AVERAGE_TRIANGLE_EDGE_LENGTH),
            4u64,
            1i32 as u64,
            file,
        );
    }
}

// Model::Dispose
pub(crate) unsafe extern "C" fn model_dispose(this: Ptr) {
    unsafe {
        ffi::vector_clear(this.add(MODEL_VERTICES));
        ffi::vector_clear(this.add(MODEL_NORMALS));
        ffi::vector_clear(this.add(MODEL_TANGENTS));
        ffi::vector_clear(this.add(MODEL_BITANGENTS));
        ffi::vector_clear_2(this.add(MODEL_FACE_NORMALS));
        ffi::vector_clear(this.add(MODEL_TEX_COORDS));
        ffi::vector_clear(this.add(MODEL_TEX_COORDS2));
        ffi::vector_clear(this.add(MODEL_AUX));
        ffi::vector_clear_3(this.add(MODEL_FACES));
        ffi::vector_clear_4(this.add(MODEL_BONE_WEIGHTS));
        ffi::vector_clear_4(this.add(MODEL_BONE_IDS));
        ffi::vector_clear_5(this.add(MODEL_TEX_TRANSFORM_VEC));
        ffi::vector_clear_2(this.add(MODEL_MORPH_TRANSFORM_VEC));
        ffi::set_clear(this.add(MODEL_IMAGE_SAMPLERS));
        ffi::vector_clear_6(this.add(MODEL_OPTIMIZE_VERT_REORDER));
        ffi::vector_clear_6(this.add(MODEL_PRECOLLAPSE_VERT_REORDER));
        if *this.add(MODEL_VBO_ENABLED).cast::<bool>() && *this.add(MODEL_VBO_LOADED).cast::<bool>()
        {
            ffi::vbo_container_dispose(this.add(MODEL_VBO_VERTICES));
            ffi::vbo_container_dispose(this.add(MODEL_VBO_TEX_COORDS));
            ffi::vbo_container_dispose(this.add(MODEL_VBO_NORMALS));
            ffi::vbo_container_dispose(this.add(MODEL_VBO_FACES));
            ffi::vbo_container_dispose(this.add(MODEL_VBO_TANGENTS));
            ffi::vbo_container_dispose(this.add(MODEL_VBO_BITANGENTS));
            ffi::vbo_container_dispose(this.add(MODEL_VBO_TEX_COORDS2));
            ffi::vbo_container_dispose(this.add(MODEL_VBO_AUX));
        }
        *this.add(MODEL_VBO_LOADED).cast::<bool>() = false;
    }
}

// Model::~Model

// Dispose of model
pub(crate) unsafe extern "C" fn destroy_model_model(this: Ptr) {
    unsafe {
        ffi::model_dispose(this);
        life::finish(this);
    }
}

// (anonymous namespace)::borrow_model
pub(crate) unsafe extern "C" fn anonymous_namespace_borrow_model(output: Ptr, m: Ptr) -> Ptr {
    unsafe {
        {
            zero_bytes(output, 48);
            *output.add(BORROWED_MESH_POSITIONS).cast::<Ptr>() =
                view::elements::<4>(m.add(MODEL_VERTICES)).first;
            *output.add(BORROWED_MESH_COUNT).cast::<u64>() =
                (view::elements::<4>(m.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64);
            *output.add(BORROWED_MESH_FACES).cast::<Ptr>() =
                view::elements::<4>(m.add(MODEL_FACES)).first;
            *output.add(BORROWED_MESH_TRIANGLES).cast::<u64>() =
                (view::elements::<4>(m.add(MODEL_FACES)).len()).wrapping_div(3i32 as u64);
            *output.add(BORROWED_MESH_TEX).cast::<Ptr>() =
                view::elements::<4>(m.add(MODEL_TEX_COORDS)).first;
            *output.add(BORROWED_MESH_UV_COUNT).cast::<u64>() =
                (view::elements::<4>(m.add(MODEL_TEX_COORDS)).len()).wrapping_div(2i32 as u64);
        };
        output
    }
}

// StaticCalcTexelDensity
pub(crate) unsafe extern "C" fn static_calc_texel_density(
    vertices: Ptr,
    uv: Ptr,
    faces: Ptr,
) -> f32 {
    unsafe {
        let m_storage = std::pin::pin!(Storage::<48>::new(None));
        let m = m_storage.create(|dst| {
            {
                zero_bytes(dst, 48);
                *dst.add(BORROWED_MESH_POSITIONS).cast::<Ptr>() =
                    view::elements::<4>(vertices).first;
                *dst.add(BORROWED_MESH_COUNT).cast::<u64>() =
                    (view::elements::<4>(vertices).len()).wrapping_div(3i32 as u64);
                *dst.add(BORROWED_MESH_FACES).cast::<Ptr>() = view::elements::<4>(faces).first;
                *dst.add(BORROWED_MESH_TRIANGLES).cast::<u64>() =
                    (view::elements::<4>(faces).len()).wrapping_div(3i32 as u64);
                *dst.add(BORROWED_MESH_TEX).cast::<Ptr>() = view::elements::<4>(uv).first;
                *dst.add(BORROWED_MESH_UV_COUNT).cast::<u64>() =
                    (view::elements::<4>(uv).len()).wrapping_div(2i32 as u64);
            };
        });
        ffi::lich_mesh_measure(m, true)
    }
}

// StaticCalcAverageTriangleEdge
pub(crate) unsafe extern "C" fn static_calc_average_triangle_edge(
    faces: Ptr,
    vertices: Ptr,
) -> f32 {
    unsafe {
        let m_storage = std::pin::pin!(Storage::<48>::new(None));
        let m = m_storage.create(|dst| {
            {
                zero_bytes(dst, 48);
                *dst.add(BORROWED_MESH_POSITIONS).cast::<Ptr>() =
                    view::elements::<4>(vertices).first;
                *dst.add(BORROWED_MESH_COUNT).cast::<u64>() =
                    (view::elements::<4>(vertices).len()).wrapping_div(3i32 as u64);
                *dst.add(BORROWED_MESH_FACES).cast::<Ptr>() = view::elements::<4>(faces).first;
                *dst.add(BORROWED_MESH_TRIANGLES).cast::<u64>() =
                    (view::elements::<4>(faces).len()).wrapping_div(3i32 as u64);
                *dst.add(BORROWED_MESH_TEX).cast::<Ptr>() = NULL;
                *dst.add(BORROWED_MESH_UV_COUNT).cast::<u64>() = 0i32 as u64;
            };
        });
        ffi::lich_mesh_measure(m, false)
    }
}

// Model::calcBoundingBox
pub(crate) unsafe extern "C" fn model_calc_bounding_box(this: Ptr) {
    unsafe {
        ffi::lich_mesh_bounds(
            view::elements::<4>(this.add(MODEL_VERTICES)).first,
            (view::elements::<4>(this.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64),
            false,
            this.add(MODEL_MIN_COORDS).add(VEC3_ENTRIES),
            this.add(MODEL_MAX_COORDS).add(VEC3_ENTRIES),
            this.add(MODEL_CENTER_COORDS).add(VEC3_ENTRIES),
        );
    }
}

// Model::CenterModel
pub(crate) unsafe extern "C" fn model_center_model(this: Ptr) {
    unsafe {
        ffi::lich_mesh_bounds(
            view::elements::<4>(this.add(MODEL_VERTICES)).first,
            (view::elements::<4>(this.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64),
            true,
            this.add(MODEL_MIN_COORDS).add(VEC3_ENTRIES),
            this.add(MODEL_MAX_COORDS).add(VEC3_ENTRIES),
            this.add(MODEL_CENTER_COORDS).add(VEC3_ENTRIES),
        );
    }
}

// Model::calcBoundingSphere
pub(crate) unsafe extern "C" fn model_calc_bounding_sphere(this: Ptr) {
    unsafe {
        view::Components::<3>::load(this.add(MODEL_CENTER_COORDS))
            .store(this.add(MODEL_BOUNDING_SPHERE_ORIGIN));
        *this.add(MODEL_BOUNDING_SPHERE_RADIUS).cast::<f32>() = ffi::lich_mesh_radius(
            view::elements::<4>(this.add(MODEL_VERTICES)).first,
            (view::elements::<4>(this.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64),
            this.add(MODEL_CENTER_COORDS).add(VEC3_ENTRIES),
        );
    }
}

// Model::calcFaceNormals
pub(crate) unsafe extern "C" fn model_calc_face_normals(this: Ptr) {
    unsafe {
        ffi::vector_resize_3(
            this.add(MODEL_FACE_NORMALS),
            (view::elements::<4>(this.add(MODEL_FACES)).len()).wrapping_div(3i32 as u64),
        );
        let m_storage = std::pin::pin!(Storage::<48>::new(None));
        let m = m_storage.create(|dst| {
            ffi::anonymous_namespace_borrow_model(dst, this);
        });
        ffi::lich_mesh_normals(
            m,
            view::elements::<12>(this.add(MODEL_FACE_NORMALS)).first,
            NULL,
            false,
        );
    }
}

// Model::calcNormals
pub(crate) unsafe extern "C" fn model_calc_normals(this: Ptr) {
    unsafe {
        ffi::vector_resize_3(
            this.add(MODEL_FACE_NORMALS),
            (view::elements::<4>(this.add(MODEL_FACES)).len()).wrapping_div(3i32 as u64),
        );
        ffi::vector_resize_2(
            this.add(MODEL_NORMALS),
            view::elements::<4>(this.add(MODEL_VERTICES)).len(),
        );
        let m_storage = std::pin::pin!(Storage::<48>::new(None));
        let m = m_storage.create(|dst| {
            ffi::anonymous_namespace_borrow_model(dst, this);
        });
        ffi::lich_mesh_normals(
            m,
            view::elements::<12>(this.add(MODEL_FACE_NORMALS)).first,
            view::elements::<4>(this.add(MODEL_NORMALS)).first,
            true,
        );
    }
}

// Model::calcTangents
pub(crate) unsafe extern "C" fn model_calc_tangents(this: Ptr) {
    unsafe {
        ffi::vector_resize_2(
            this.add(MODEL_TANGENTS),
            view::elements::<4>(this.add(MODEL_VERTICES)).len(),
        );
        ffi::vector_resize_2(
            this.add(MODEL_BITANGENTS),
            view::elements::<4>(this.add(MODEL_VERTICES)).len(),
        );
        let m_storage = std::pin::pin!(Storage::<48>::new(None));
        let m = m_storage.create(|dst| {
            ffi::anonymous_namespace_borrow_model(dst, this);
        });
        ffi::lich_mesh_tangents(
            m,
            view::elements::<4>(this.add(MODEL_NORMALS)).first,
            (view::elements::<4>(this.add(MODEL_NORMALS)).len()).wrapping_div(3i32 as u64),
            view::elements::<4>(this.add(MODEL_TANGENTS)).first,
            view::elements::<4>(this.add(MODEL_BITANGENTS)).first,
        );
    }
}

// Model::lineCheck
pub(crate) unsafe extern "C" fn model_line_check(
    this: Ptr,
    a: Ptr,
    b: Ptr,
    p: Ptr,
    n: Ptr,
    _n_2: bool,
) -> i32 {
    unsafe {
        let m_storage = std::pin::pin!(Storage::<48>::new(None));
        let m = m_storage.create(|dst| {
            ffi::anonymous_namespace_borrow_model(dst, this);
        });
        let hit_storage = std::pin::pin!(Storage::<12>::new(None));
        let hit = hit_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let surface_storage = std::pin::pin!(Storage::<12>::new(None));
        let surface = surface_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let index: i32 = ffi::lich_mesh_hit(
            m,
            view::elements::<12>(this.add(MODEL_FACE_NORMALS)).first,
            view::elements::<12>(this.add(MODEL_FACE_NORMALS)).len(),
            this.add(MODEL_BOUNDING_SPHERE_ORIGIN).add(VEC3_ENTRIES),
            *this.add(MODEL_BOUNDING_SPHERE_RADIUS).cast::<f32>(),
            a.add(VEC3_ENTRIES),
            b.add(VEC3_ENTRIES),
            hit.add(VEC3_ENTRIES),
            surface.add(VEC3_ENTRIES),
        );
        if index >= 0i32 {
            if !p.is_null() {
                view::Components::<3>::load(hit).store(p);
            }
            if !n.is_null() {
                view::Components::<3>::load(surface).store(n);
            }
        }
        index
    }
}

// Model::RemoveDegenerateTriangles
pub(crate) unsafe extern "C" fn model_remove_degenerate_triangles(this: Ptr) {
    unsafe {
        let total: u64 =
            (view::elements::<4>(this.add(MODEL_FACES)).len()).wrapping_div(3i32 as u64);
        let kept: u64 =
            ffi::lich_mesh_compact(view::elements::<4>(this.add(MODEL_FACES)).first, total);
        ffi::vector_resize_4(this.add(MODEL_FACES), (3i32 as u64).wrapping_mul(kept));
        {
            crate::logging::Line::new(INFO, b"__", b"mesh.cpp", 362)
                .bytes(b"Removed ")
                .number((total.wrapping_sub(kept)) as u64)
                .bytes(b" degenerate triangles.")
                .newline();
        }
    }
}

// Model::CalcTexelDensity
pub(crate) unsafe extern "C" fn model_calc_texel_density(this: Ptr) {
    unsafe {
        *this.add(MODEL_TEXEL_DENSITY).cast::<f32>() = ffi::static_calc_texel_density(
            this.add(MODEL_VERTICES),
            this.add(MODEL_TEX_COORDS),
            this.add(MODEL_FACES),
        );
    }
}

// GetObjFileStats
pub(crate) unsafe extern "C" fn get_obj_file_stats(
    rel_path: Ptr,
    stats: Ptr,
    file_necessary: bool,
) -> bool {
    unsafe { obj_reader::scan(rel_path, stats, file_necessary) }
}

// LoadTempModel
pub(crate) unsafe extern "C" fn load_temp_model(rel_path: Ptr, temp_2: Ptr, obj_stats: Ptr) {
    unsafe { obj_reader::load(rel_path, temp_2, obj_stats, false) }
}

// Model::SaveObj
pub(crate) unsafe extern "C" fn model_save_obj(this: Ptr, name: Ptr) {
    unsafe {
        let file_storage = std::pin::pin!(Storage::<512>::new(Some(ffi::drop_basic_ofstream)));
        let file = file_storage.create(|dst| {
            ffi::init_basic_ofstream(dst);
        });
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::format_string(
                abs_path,
                2048i32,
                c_text(c"%s%s"),
                view::characters(tmp.create(|dst| {
                    ffi::get_write_path(dst, this.add(MODEL_MODSOURCE));
                }))
                .first,
                view::characters(name).first,
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::my_ofstream_open(
                file,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, abs_path);
                }),
            );
        }
        let mut index: u32 = 0i32 as u32;
        {
            let mut i: i32 = 0i32;
            let len: i32 = (view::elements::<4>(this.add(MODEL_VERTICES)).len())
                .wrapping_div(3i32 as u64) as i32;
            while i < len {
                {
                    ffi::std_append(file, c_text(c"v "));
                    ffi::std_append(
                        ffi::basic_ostream_append(
                            file,
                            *(view::elements::<4>(this.add(MODEL_VERTICES)).get(
                                ({
                                    let previous = index;
                                    index = index.wrapping_add(1u32);
                                    previous
                                } as u64),
                            ))
                            .cast::<f32>(),
                        ),
                        c_text(c" "),
                    );
                    ffi::std_append(
                        ffi::basic_ostream_append(
                            file,
                            *(view::elements::<4>(this.add(MODEL_VERTICES)).get(
                                ({
                                    let previous = index;
                                    index = index.wrapping_add(1u32);
                                    previous
                                } as u64),
                            ))
                            .cast::<f32>(),
                        ),
                        c_text(c" "),
                    );
                    ffi::std_append(
                        ffi::basic_ostream_append(
                            file,
                            *(view::elements::<4>(this.add(MODEL_VERTICES)).get(
                                ({
                                    let previous = index;
                                    index = index.wrapping_add(1u32);
                                    previous
                                } as u64),
                            ))
                            .cast::<f32>(),
                        ),
                        c_text(c"\x0a"),
                    );
                }
                i = i.wrapping_add(1i32);
            }
        }
        if !(view::elements::<4>(this.add(MODEL_TEX_COORDS)).is_empty()) {
            index = 0i32 as u32;
            {
                let mut i_2: i32 = 0i32;
                let len_2: i32 = (view::elements::<4>(this.add(MODEL_VERTICES)).len())
                    .wrapping_div(3i32 as u64) as i32;
                while i_2 < len_2 {
                    {
                        ffi::std_append(file, c_text(c"vt "));
                        ffi::std_append(
                            ffi::basic_ostream_append(
                                file,
                                *(view::elements::<4>(this.add(MODEL_TEX_COORDS)).get(
                                    ({
                                        let previous = index;
                                        index = index.wrapping_add(1u32);
                                        previous
                                    } as u64),
                                ))
                                .cast::<f32>(),
                            ),
                            c_text(c" "),
                        );
                        ffi::std_append(
                            ffi::basic_ostream_append(
                                file,
                                *(view::elements::<4>(this.add(MODEL_TEX_COORDS)).get(
                                    ({
                                        let previous = index;
                                        index = index.wrapping_add(1u32);
                                        previous
                                    } as u64),
                                ))
                                .cast::<f32>(),
                            ),
                            c_text(c"\x0a"),
                        );
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
        }
        if !(view::elements::<4>(this.add(MODEL_NORMALS)).is_empty()) {
            index = 0i32 as u32;
            {
                let mut i_3: i32 = 0i32;
                let len_3: i32 = (view::elements::<4>(this.add(MODEL_VERTICES)).len())
                    .wrapping_div(3i32 as u64) as i32;
                while i_3 < len_3 {
                    {
                        ffi::std_append(file, c_text(c"vn "));
                        ffi::std_append(
                            ffi::basic_ostream_append(
                                file,
                                *(view::elements::<4>(this.add(MODEL_NORMALS)).get(
                                    ({
                                        let previous = index;
                                        index = index.wrapping_add(1u32);
                                        previous
                                    } as u64),
                                ))
                                .cast::<f32>(),
                            ),
                            c_text(c" "),
                        );
                        ffi::std_append(
                            ffi::basic_ostream_append(
                                file,
                                *(view::elements::<4>(this.add(MODEL_NORMALS)).get(
                                    ({
                                        let previous = index;
                                        index = index.wrapping_add(1u32);
                                        previous
                                    } as u64),
                                ))
                                .cast::<f32>(),
                            ),
                            c_text(c" "),
                        );
                        ffi::std_append(
                            ffi::basic_ostream_append(
                                file,
                                *(view::elements::<4>(this.add(MODEL_NORMALS)).get(
                                    ({
                                        let previous = index;
                                        index = index.wrapping_add(1u32);
                                        previous
                                    } as u64),
                                ))
                                .cast::<f32>(),
                            ),
                            c_text(c"\x0a"),
                        );
                    }
                    i_3 = i_3.wrapping_add(1i32);
                }
            }
        }
        index = 0i32 as u32;
        if view::elements::<4>(this.add(MODEL_TEX_COORDS)).is_empty()
            && view::elements::<4>(this.add(MODEL_NORMALS)).is_empty()
        {
            {
                let mut i_4: i32 = 0i32;
                let len_4: i32 = (view::elements::<4>(this.add(MODEL_FACES)).len())
                    .wrapping_div(3i32 as u64) as i32;
                while i_4 < len_4 {
                    {
                        ffi::std_append(file, c_text(c"f "));
                        ffi::std_append(
                            ffi::basic_ostream_append_2(
                                file,
                                (*(view::elements::<4>(this.add(MODEL_FACES)).get(
                                    ({
                                        let previous = index;
                                        index = index.wrapping_add(1u32);
                                        previous
                                    } as u64),
                                ))
                                .cast::<u32>())
                                .wrapping_add(1i32 as u32),
                            ),
                            c_text(c" "),
                        );
                        ffi::std_append(
                            ffi::basic_ostream_append_2(
                                file,
                                (*(view::elements::<4>(this.add(MODEL_FACES)).get(
                                    ({
                                        let previous = index;
                                        index = index.wrapping_add(1u32);
                                        previous
                                    } as u64),
                                ))
                                .cast::<u32>())
                                .wrapping_add(1i32 as u32),
                            ),
                            c_text(c" "),
                        );
                        ffi::std_append(
                            ffi::basic_ostream_append_2(
                                file,
                                (*(view::elements::<4>(this.add(MODEL_FACES)).get(
                                    ({
                                        let previous = index;
                                        index = index.wrapping_add(1u32);
                                        previous
                                    } as u64),
                                ))
                                .cast::<u32>())
                                .wrapping_add(1i32 as u32),
                            ),
                            c_text(c"\x0a"),
                        );
                    }
                    i_4 = i_4.wrapping_add(1i32);
                }
            }
        } else {
            if view::elements::<4>(this.add(MODEL_TEX_COORDS)).is_empty()
                || view::elements::<4>(this.add(MODEL_NORMALS)).is_empty()
            {
                {
                    let mut i_5: i32 = 0i32;
                    let len_5: i32 = (view::elements::<4>(this.add(MODEL_FACES)).len())
                        .wrapping_div(3i32 as u64) as i32;
                    while i_5 < len_5 {
                        {
                            ffi::std_append(file, c_text(c"f "));
                            ffi::std_append(
                                ffi::basic_ostream_append_2(
                                    ffi::std_append(
                                        ffi::basic_ostream_append_2(
                                            file,
                                            (*(view::elements::<4>(this.add(MODEL_FACES))
                                                .get(index as u64))
                                            .cast::<u32>())
                                            .wrapping_add(1i32 as u32),
                                        ),
                                        c_text(c"/"),
                                    ),
                                    (*(view::elements::<4>(this.add(MODEL_FACES))
                                        .get(index as u64))
                                    .cast::<u32>())
                                    .wrapping_add(1i32 as u32),
                                ),
                                c_text(c" "),
                            );
                            index = index.wrapping_add(1u32);
                            ffi::std_append(
                                ffi::basic_ostream_append_2(
                                    ffi::std_append(
                                        ffi::basic_ostream_append_2(
                                            file,
                                            (*(view::elements::<4>(this.add(MODEL_FACES))
                                                .get(index as u64))
                                            .cast::<u32>())
                                            .wrapping_add(1i32 as u32),
                                        ),
                                        c_text(c"/"),
                                    ),
                                    (*(view::elements::<4>(this.add(MODEL_FACES))
                                        .get(index as u64))
                                    .cast::<u32>())
                                    .wrapping_add(1i32 as u32),
                                ),
                                c_text(c" "),
                            );
                            index = index.wrapping_add(1u32);
                            ffi::std_append(
                                ffi::basic_ostream_append_2(
                                    ffi::std_append(
                                        ffi::basic_ostream_append_2(
                                            file,
                                            (*(view::elements::<4>(this.add(MODEL_FACES))
                                                .get(index as u64))
                                            .cast::<u32>())
                                            .wrapping_add(1i32 as u32),
                                        ),
                                        c_text(c"/"),
                                    ),
                                    (*(view::elements::<4>(this.add(MODEL_FACES))
                                        .get(index as u64))
                                    .cast::<u32>())
                                    .wrapping_add(1i32 as u32),
                                ),
                                c_text(c"\x0a"),
                            );
                            index = index.wrapping_add(1u32);
                        }
                        i_5 = i_5.wrapping_add(1i32);
                    }
                }
            } else {
                {
                    let mut i_6: i32 = 0i32;
                    let len_6: i32 = (view::elements::<4>(this.add(MODEL_FACES)).len())
                        .wrapping_div(3i32 as u64) as i32;
                    while i_6 < len_6 {
                        {
                            ffi::std_append(file, c_text(c"f "));
                            ffi::std_append(
                                ffi::basic_ostream_append_2(
                                    ffi::std_append(
                                        ffi::basic_ostream_append_2(
                                            ffi::std_append(
                                                ffi::basic_ostream_append_2(
                                                    file,
                                                    (*(view::elements::<4>(this.add(MODEL_FACES))
                                                        .get(index as u64))
                                                    .cast::<u32>())
                                                    .wrapping_add(1i32 as u32),
                                                ),
                                                c_text(c"/"),
                                            ),
                                            (*(view::elements::<4>(this.add(MODEL_FACES))
                                                .get(index as u64))
                                            .cast::<u32>())
                                            .wrapping_add(1i32 as u32),
                                        ),
                                        c_text(c"/"),
                                    ),
                                    (*(view::elements::<4>(this.add(MODEL_FACES))
                                        .get(index as u64))
                                    .cast::<u32>())
                                    .wrapping_add(1i32 as u32),
                                ),
                                c_text(c" "),
                            );
                            index = index.wrapping_add(1u32);
                            ffi::std_append(
                                ffi::basic_ostream_append_2(
                                    ffi::std_append(
                                        ffi::basic_ostream_append_2(
                                            ffi::std_append(
                                                ffi::basic_ostream_append_2(
                                                    file,
                                                    (*(view::elements::<4>(this.add(MODEL_FACES))
                                                        .get(index as u64))
                                                    .cast::<u32>())
                                                    .wrapping_add(1i32 as u32),
                                                ),
                                                c_text(c"/"),
                                            ),
                                            (*(view::elements::<4>(this.add(MODEL_FACES))
                                                .get(index as u64))
                                            .cast::<u32>())
                                            .wrapping_add(1i32 as u32),
                                        ),
                                        c_text(c"/"),
                                    ),
                                    (*(view::elements::<4>(this.add(MODEL_FACES))
                                        .get(index as u64))
                                    .cast::<u32>())
                                    .wrapping_add(1i32 as u32),
                                ),
                                c_text(c" "),
                            );
                            index = index.wrapping_add(1u32);
                            ffi::std_append(
                                ffi::basic_ostream_append_2(
                                    ffi::std_append(
                                        ffi::basic_ostream_append_2(
                                            ffi::std_append(
                                                ffi::basic_ostream_append_2(
                                                    file,
                                                    (*(view::elements::<4>(this.add(MODEL_FACES))
                                                        .get(index as u64))
                                                    .cast::<u32>())
                                                    .wrapping_add(1i32 as u32),
                                                ),
                                                c_text(c"/"),
                                            ),
                                            (*(view::elements::<4>(this.add(MODEL_FACES))
                                                .get(index as u64))
                                            .cast::<u32>())
                                            .wrapping_add(1i32 as u32),
                                        ),
                                        c_text(c"/"),
                                    ),
                                    (*(view::elements::<4>(this.add(MODEL_FACES))
                                        .get(index as u64))
                                    .cast::<u32>())
                                    .wrapping_add(1i32 as u32),
                                ),
                                c_text(c"\x0a"),
                            );
                            index = index.wrapping_add(1u32);
                        }
                        i_6 = i_6.wrapping_add(1i32);
                    }
                }
            }
        }
        ffi::basic_ofstream_close(file);
    }
}

// Model::SimpleLoadTriangleCutObj
pub(crate) unsafe extern "C" fn model_simple_load_triangle_cut_obj(
    this: Ptr,
    name_to_load: Ptr,
) -> i32 {
    unsafe {
        let obj_stats_storage = std::pin::pin!(Storage::<20>::new(None));
        let obj_stats = obj_stats_storage.create(|dst| {
            zero_bytes(dst, 20);
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::get_obj_file_stats(
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, name_to_load);
                }),
                obj_stats,
                true,
            );
        }
        let temp_2_storage = std::pin::pin!(Storage::<256>::new(Some(ffi::drop_temp_model)));
        let temp_2 = temp_2_storage.create(|dst| {
            ffi::init_temp_model(dst);
        });
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::load_temp_model(
                tmp_2.create(|dst| {
                    ffi::init_basic_string_2(dst, name_to_load);
                }),
                temp_2,
                obj_stats,
            );
        }
        // Check if the obj file has more than one model object packed into it.
        if *obj_stats.add(OBJ_FILE_STATS_OBJECTS).cast::<i32>() == 1i32 {
            let num_faces: i32 = *temp_2.add(TEMP_MODEL_FC).cast::<u32>() as i32;
            let num_vertices: i32 = num_faces.wrapping_mul(3i32);
            ffi::vector_resize_2(
                this.add(MODEL_VERTICES),
                num_vertices.wrapping_mul(3i32) as u64,
            );
            if *obj_stats.add(OBJ_FILE_STATS_NUM_NORMAL).cast::<i32>() != 0i32 {
                ffi::vector_resize_2(
                    this.add(MODEL_NORMALS),
                    num_vertices.wrapping_mul(3i32) as u64,
                );
            } else {
                ffi::vector_clear(this.add(MODEL_NORMALS));
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                ffi::vector_resize_5(
                    this.add(MODEL_TANGENTS),
                    num_vertices.wrapping_mul(3i32) as u64,
                    tmp_3.put(0.0f32),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                ffi::vector_resize_5(
                    this.add(MODEL_BITANGENTS),
                    num_vertices.wrapping_mul(3i32) as u64,
                    tmp_4.put(0.0f32),
                );
            }
            ffi::vector_resize_2(
                this.add(MODEL_TEX_COORDS),
                num_vertices.wrapping_mul(2i32) as u64,
            );
            ffi::vector_resize_4(this.add(MODEL_FACES), num_faces.wrapping_mul(3i32) as u64);
            ffi::vector_resize_3(this.add(MODEL_FACE_NORMALS), num_faces as u64);
            {
                let mut i: i32 = 0i32;
                let len: i32 = view::elements::<4>(this.add(MODEL_FACES)).len() as i32;
                while i < len {
                    {
                        *(view::elements::<4>(this.add(MODEL_FACES)).get(i as u64)).cast::<u32>() =
                            i as u32;
                        *(view::elements::<4>(this.add(MODEL_VERTICES))
                            .get(i.wrapping_mul(3i32).wrapping_add(0i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(temp_2.add(TEMP_MODEL_VERTICES))
                            .get(
                                ((*(view::elements::<4>(temp_2.add(TEMP_MODEL_VERT_INDICES))
                                    .get(i as u64))
                                .cast::<u32>())
                                .wrapping_mul(3i32 as u32))
                                .wrapping_add(0i32 as u32) as u64,
                            ))
                        .cast::<f32>();
                        *(view::elements::<4>(this.add(MODEL_VERTICES))
                            .get(i.wrapping_mul(3i32).wrapping_add(1i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(temp_2.add(TEMP_MODEL_VERTICES))
                            .get(
                                ((*(view::elements::<4>(temp_2.add(TEMP_MODEL_VERT_INDICES))
                                    .get(i as u64))
                                .cast::<u32>())
                                .wrapping_mul(3i32 as u32))
                                .wrapping_add(1i32 as u32) as u64,
                            ))
                        .cast::<f32>();
                        *(view::elements::<4>(this.add(MODEL_VERTICES))
                            .get(i.wrapping_mul(3i32).wrapping_add(2i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(temp_2.add(TEMP_MODEL_VERTICES))
                            .get(
                                ((*(view::elements::<4>(temp_2.add(TEMP_MODEL_VERT_INDICES))
                                    .get(i as u64))
                                .cast::<u32>())
                                .wrapping_mul(3i32 as u32))
                                .wrapping_add(2i32 as u32) as u64,
                            ))
                        .cast::<f32>();
                        if *obj_stats.add(OBJ_FILE_STATS_NUM_NORMAL).cast::<i32>() != 0i32 {
                            *(view::elements::<4>(this.add(MODEL_NORMALS))
                                .get(i.wrapping_mul(3i32).wrapping_add(0i32) as u64))
                            .cast::<f32>() = *(view::elements::<4>(temp_2.add(TEMP_MODEL_NORMALS))
                                .get(
                                    ((*(view::elements::<4>(temp_2.add(TEMP_MODEL_NORM_INDICES))
                                        .get(i as u64))
                                    .cast::<u32>())
                                    .wrapping_mul(3i32 as u32))
                                    .wrapping_add(0i32 as u32)
                                        as u64,
                                ))
                            .cast::<f32>();
                            *(view::elements::<4>(this.add(MODEL_NORMALS))
                                .get(i.wrapping_mul(3i32).wrapping_add(1i32) as u64))
                            .cast::<f32>() = *(view::elements::<4>(temp_2.add(TEMP_MODEL_NORMALS))
                                .get(
                                    ((*(view::elements::<4>(temp_2.add(TEMP_MODEL_NORM_INDICES))
                                        .get(i as u64))
                                    .cast::<u32>())
                                    .wrapping_mul(3i32 as u32))
                                    .wrapping_add(1i32 as u32)
                                        as u64,
                                ))
                            .cast::<f32>();
                            *(view::elements::<4>(this.add(MODEL_NORMALS))
                                .get(i.wrapping_mul(3i32).wrapping_add(2i32) as u64))
                            .cast::<f32>() = *(view::elements::<4>(temp_2.add(TEMP_MODEL_NORMALS))
                                .get(
                                    ((*(view::elements::<4>(temp_2.add(TEMP_MODEL_NORM_INDICES))
                                        .get(i as u64))
                                    .cast::<u32>())
                                    .wrapping_mul(3i32 as u32))
                                    .wrapping_add(2i32 as u32)
                                        as u64,
                                ))
                            .cast::<f32>();
                        }
                        if *obj_stats.add(OBJ_FILE_STATS_NUM_TEX).cast::<i32>() != 0i32 {
                            *(view::elements::<4>(this.add(MODEL_TANGENTS))
                                .get(i.wrapping_mul(3i32).wrapping_add(0i32) as u64))
                            .cast::<f32>() =
                                *(view::elements::<4>(temp_2.add(TEMP_MODEL_TANGENTS)).get(
                                    ((*(view::elements::<4>(temp_2.add(TEMP_MODEL_TEX_INDICES))
                                        .get(i as u64))
                                    .cast::<u32>())
                                    .wrapping_mul(3i32 as u32))
                                    .wrapping_add(0i32 as u32)
                                        as u64,
                                ))
                                .cast::<f32>();
                            *(view::elements::<4>(this.add(MODEL_TANGENTS))
                                .get(i.wrapping_mul(3i32).wrapping_add(1i32) as u64))
                            .cast::<f32>() =
                                *(view::elements::<4>(temp_2.add(TEMP_MODEL_TANGENTS)).get(
                                    ((*(view::elements::<4>(temp_2.add(TEMP_MODEL_TEX_INDICES))
                                        .get(i as u64))
                                    .cast::<u32>())
                                    .wrapping_mul(3i32 as u32))
                                    .wrapping_add(1i32 as u32)
                                        as u64,
                                ))
                                .cast::<f32>();
                            *(view::elements::<4>(this.add(MODEL_TANGENTS))
                                .get(i.wrapping_mul(3i32).wrapping_add(2i32) as u64))
                            .cast::<f32>() =
                                *(view::elements::<4>(temp_2.add(TEMP_MODEL_TANGENTS)).get(
                                    ((*(view::elements::<4>(temp_2.add(TEMP_MODEL_TEX_INDICES))
                                        .get(i as u64))
                                    .cast::<u32>())
                                    .wrapping_mul(3i32 as u32))
                                    .wrapping_add(2i32 as u32)
                                        as u64,
                                ))
                                .cast::<f32>();
                            *(view::elements::<4>(this.add(MODEL_BITANGENTS))
                                .get(i.wrapping_mul(3i32).wrapping_add(0i32) as u64))
                            .cast::<f32>() =
                                *(view::elements::<4>(temp_2.add(TEMP_MODEL_BITANGENTS)).get(
                                    ((*(view::elements::<4>(temp_2.add(TEMP_MODEL_TEX_INDICES))
                                        .get(i as u64))
                                    .cast::<u32>())
                                    .wrapping_mul(3i32 as u32))
                                    .wrapping_add(0i32 as u32)
                                        as u64,
                                ))
                                .cast::<f32>();
                            *(view::elements::<4>(this.add(MODEL_BITANGENTS))
                                .get(i.wrapping_mul(3i32).wrapping_add(1i32) as u64))
                            .cast::<f32>() =
                                *(view::elements::<4>(temp_2.add(TEMP_MODEL_BITANGENTS)).get(
                                    ((*(view::elements::<4>(temp_2.add(TEMP_MODEL_TEX_INDICES))
                                        .get(i as u64))
                                    .cast::<u32>())
                                    .wrapping_mul(3i32 as u32))
                                    .wrapping_add(1i32 as u32)
                                        as u64,
                                ))
                                .cast::<f32>();
                            *(view::elements::<4>(this.add(MODEL_BITANGENTS))
                                .get(i.wrapping_mul(3i32).wrapping_add(2i32) as u64))
                            .cast::<f32>() =
                                *(view::elements::<4>(temp_2.add(TEMP_MODEL_BITANGENTS)).get(
                                    ((*(view::elements::<4>(temp_2.add(TEMP_MODEL_TEX_INDICES))
                                        .get(i as u64))
                                    .cast::<u32>())
                                    .wrapping_mul(3i32 as u32))
                                    .wrapping_add(2i32 as u32)
                                        as u64,
                                ))
                                .cast::<f32>();
                            *(view::elements::<4>(this.add(MODEL_TEX_COORDS))
                                .get(i.wrapping_mul(2i32).wrapping_add(0i32) as u64))
                            .cast::<f32>() =
                                *(view::elements::<4>(temp_2.add(TEMP_MODEL_TEX_COORDS)).get(
                                    ((*(view::elements::<4>(temp_2.add(TEMP_MODEL_TEX_INDICES))
                                        .get(i as u64))
                                    .cast::<u32>())
                                    .wrapping_mul(2i32 as u32))
                                    .wrapping_add(0i32 as u32)
                                        as u64,
                                ))
                                .cast::<f32>();
                            *(view::elements::<4>(this.add(MODEL_TEX_COORDS))
                                .get(i.wrapping_mul(2i32).wrapping_add(1i32) as u64))
                            .cast::<f32>() =
                                *(view::elements::<4>(temp_2.add(TEMP_MODEL_TEX_COORDS)).get(
                                    ((*(view::elements::<4>(temp_2.add(TEMP_MODEL_TEX_INDICES))
                                        .get(i as u64))
                                    .cast::<u32>())
                                    .wrapping_mul(2i32 as u32))
                                    .wrapping_add(1i32 as u32)
                                        as u64,
                                ))
                                .cast::<f32>();
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            ffi::vector_resize_2(
                this.add(MODEL_TEX_COORDS2),
                num_vertices.wrapping_mul(2i32) as u64,
            );
            {
                let mut i_2: i32 = 0i32;
                while i_2 < num_vertices {
                    {
                        *(view::elements::<4>(this.add(MODEL_TEX_COORDS2))
                            .get(i_2.wrapping_mul(2i32).wrapping_add(0i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(this.add(MODEL_TEX_COORDS))
                            .get(i_2.wrapping_mul(2i32).wrapping_add(0i32) as u64))
                        .cast::<f32>();
                        *(view::elements::<4>(this.add(MODEL_TEX_COORDS2))
                            .get(i_2.wrapping_mul(2i32).wrapping_add(1i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(this.add(MODEL_TEX_COORDS))
                            .get(i_2.wrapping_mul(2i32).wrapping_add(1i32) as u64))
                        .cast::<f32>();
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
        } else {
            return 1i32;
        }
        0i32
    }
}

// Model::GetLoadErrorString
pub(crate) unsafe extern "C" fn model_get_load_error_string(_this: Ptr, err: i32) -> Ptr {
    {
        {
            match err {
                0i32 => c_text(c"No error"),
                1i32 => c_text(c"More than one object in .obj file, incompatible with loader."),
                _ => c_text(c"Unknown error"),
            }
        }
    }
}

// CopyTexCoords2
pub(crate) unsafe extern "C" fn copy_tex_coords2(a: Ptr, b: Ptr) {
    unsafe {
        ffi::vector_resize_2(
            a.add(MODEL_TEX_COORDS2),
            ((view::elements::<4>(a.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64))
                .wrapping_mul(2i32 as u64),
        );
        let dup_map_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let dup_map = dup_map_storage.create(|dst| {
            ffi::init_map(dst);
        });
        let mut vert_index: u32 = 0i32 as u32;
        let mut normal_index: u32 = 0i32 as u32;
        let n_i_storage = std::pin::pin!(Storage::<12>::new(None));
        let n_i = n_i_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            let mut i: i32 = 0i32;
            let len: i32 =
                (view::elements::<4>(a.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64) as i32;
            while i < len {
                {
                    *(view::elements::<4>(a.add(MODEL_TEX_COORDS2))
                        .get(i.wrapping_mul(2i32).wrapping_add(0i32) as u64))
                    .cast::<f32>() = 0.0f32;
                    *(view::elements::<4>(a.add(MODEL_TEX_COORDS2))
                        .get(i.wrapping_mul(2i32).wrapping_add(1i32) as u64))
                    .cast::<f32>() = 0.0f32;
                    if !(view::elements::<4>(a.add(MODEL_NORMALS)).is_empty())
                        && !(view::elements::<4>(b.add(MODEL_NORMALS)).is_empty())
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp.create(|dst| {
                                (view::Components::<3>([
                                    *(view::elements::<4>(a.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(0i32 as u32) as u64))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(a.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(1i32 as u32) as u64))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(a.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(2i32 as u32) as u64))
                                    .cast::<f32>(),
                                ]))
                                .store(dst);
                            }))
                            .store(n_i);
                        }
                    }
                    let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_5 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
                    let indices: Ptr = ffi::map_at_6(
                        ffi::map_at_5(
                            ffi::map_at_4(
                                ffi::map_at_3(
                                    ffi::map_at_2(
                                        ffi::map_at(
                                            dup_map,
                                            tmp_2.put(f32::floor(
                                                *(view::elements::<4>(a.add(MODEL_VERTICES)).get(
                                                    vert_index.wrapping_add(0i32 as u32) as u64,
                                                ))
                                                .cast::<f32>()
                                                    * 100.0f32,
                                            )),
                                        ),
                                        tmp_3.put(f32::floor(
                                            *(view::elements::<4>(a.add(MODEL_VERTICES))
                                                .get(vert_index.wrapping_add(1i32 as u32) as u64))
                                            .cast::<f32>()
                                                * 100.0f32,
                                        )),
                                    ),
                                    tmp_4.put(f32::floor(
                                        *(view::elements::<4>(a.add(MODEL_VERTICES))
                                            .get(vert_index.wrapping_add(2i32 as u32) as u64))
                                        .cast::<f32>()
                                            * 100.0f32,
                                    )),
                                ),
                                tmp_5.put(f32::floor(
                                    *(n_i.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                        * 100.0f32,
                                )),
                            ),
                            tmp_6.put(f32::floor(
                                *(n_i.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                    * 100.0f32,
                            )),
                        ),
                        tmp_7.put(f32::floor(
                            *(n_i.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                                * 100.0f32,
                        )),
                    );
                    normal_index = normal_index.wrapping_add(3i32 as u32);
                    vert_index = vert_index.wrapping_add(3i32 as u32);
                    ffi::vector_push_back(indices, (&raw mut i).cast::<u8>());
                }
                i = i.wrapping_add(1i32);
            }
        }
        vert_index = 0i32 as u32;
        normal_index = 0i32 as u32;
        {
            let mut i_2: i32 = 0i32;
            let len_2: i32 =
                (view::elements::<4>(b.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64) as i32;
            while i_2 < len_2 {
                {
                    if !(view::elements::<4>(a.add(MODEL_NORMALS)).is_empty())
                        && !(view::elements::<4>(b.add(MODEL_NORMALS)).is_empty())
                    {
                        {
                            let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_8.create(|dst| {
                                (view::Components::<3>([
                                    *(view::elements::<4>(b.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(0i32 as u32) as u64))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(b.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(1i32 as u32) as u64))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(b.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(2i32 as u32) as u64))
                                    .cast::<f32>(),
                                ]))
                                .store(dst);
                            }))
                            .store(n_i);
                        }
                    }
                    let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_10 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_11 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_12 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_13 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_14 = std::pin::pin!(Storage::<4>::new(None));
                    let indices_2: Ptr = ffi::map_at_6(
                        ffi::map_at_5(
                            ffi::map_at_4(
                                ffi::map_at_3(
                                    ffi::map_at_2(
                                        ffi::map_at(
                                            dup_map,
                                            tmp_9.put(f32::floor(
                                                *(view::elements::<4>(b.add(MODEL_VERTICES)).get(
                                                    vert_index.wrapping_add(0i32 as u32) as u64,
                                                ))
                                                .cast::<f32>()
                                                    * 100.0f32,
                                            )),
                                        ),
                                        tmp_10.put(f32::floor(
                                            *(view::elements::<4>(b.add(MODEL_VERTICES))
                                                .get(vert_index.wrapping_add(1i32 as u32) as u64))
                                            .cast::<f32>()
                                                * 100.0f32,
                                        )),
                                    ),
                                    tmp_11.put(f32::floor(
                                        *(view::elements::<4>(b.add(MODEL_VERTICES))
                                            .get(vert_index.wrapping_add(2i32 as u32) as u64))
                                        .cast::<f32>()
                                            * 100.0f32,
                                    )),
                                ),
                                tmp_12.put(f32::floor(
                                    *(n_i.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                        * 100.0f32,
                                )),
                            ),
                            tmp_13.put(f32::floor(
                                *(n_i.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                    * 100.0f32,
                            )),
                        ),
                        tmp_14.put(f32::floor(
                            *(n_i.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                                * 100.0f32,
                        )),
                    );
                    normal_index = normal_index.wrapping_add(3i32 as u32);
                    vert_index = vert_index.wrapping_add(3i32 as u32);
                    {
                        let range2: Ptr = indices_2;
                        let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin2 = begin2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(range2).first);
                        });
                        let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end2 = end2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(range2).last);
                        });
                        while view::cursor(begin2) != view::cursor(end2) {
                            {
                                let index: i32 = *view::cursor(begin2).cast::<i32>();
                                {
                                    *(view::elements::<4>(a.add(MODEL_TEX_COORDS2))
                                        .get(index.wrapping_mul(2i32).wrapping_add(0i32) as u64))
                                    .cast::<f32>() =
                                        *(view::elements::<4>(b.add(MODEL_TEX_COORDS))
                                            .get(i_2.wrapping_mul(2i32).wrapping_add(0i32) as u64))
                                        .cast::<f32>();
                                    *(view::elements::<4>(a.add(MODEL_TEX_COORDS2))
                                        .get(index.wrapping_mul(2i32).wrapping_add(1i32) as u64))
                                    .cast::<f32>() =
                                        *(view::elements::<4>(b.add(MODEL_TEX_COORDS))
                                            .get(i_2.wrapping_mul(2i32).wrapping_add(1i32) as u64))
                                        .cast::<f32>();
                                }
                            }
                            view::advance_cursor(begin2, 4);
                        }
                    }
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        ffi::map_clear(dup_map);
        vert_index = 0i32 as u32;
        normal_index = 0i32 as u32;
        {
            let mut i_3: i32 = 0i32;
            let len_3: i32 =
                (view::elements::<4>(a.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64) as i32;
            while i_3 < len_3 {
                {
                    if !(view::elements::<4>(a.add(MODEL_NORMALS)).is_empty())
                        && !(view::elements::<4>(b.add(MODEL_NORMALS)).is_empty())
                    {
                        {
                            let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_15.create(|dst| {
                                (view::Components::<3>([
                                    *(view::elements::<4>(a.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(0i32 as u32) as u64))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(a.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(1i32 as u32) as u64))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(a.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(2i32 as u32) as u64))
                                    .cast::<f32>(),
                                ]))
                                .store(dst);
                            }))
                            .store(n_i);
                        }
                    }
                    let tmp_16 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_17 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_18 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_19 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_20 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_21 = std::pin::pin!(Storage::<4>::new(None));
                    let indices_3: Ptr = ffi::map_at_6(
                        ffi::map_at_5(
                            ffi::map_at_4(
                                ffi::map_at_3(
                                    ffi::map_at_2(
                                        ffi::map_at(
                                            dup_map,
                                            tmp_16.put(f32::floor(
                                                (*(view::elements::<4>(a.add(MODEL_VERTICES))
                                                    .get(
                                                        vert_index.wrapping_add(0i32 as u32) as u64
                                                    ))
                                                .cast::<f32>()
                                                    * 10.0f32)
                                                    + 0.5f32,
                                            )),
                                        ),
                                        tmp_17.put(f32::floor(
                                            (*(view::elements::<4>(a.add(MODEL_VERTICES))
                                                .get(vert_index.wrapping_add(1i32 as u32) as u64))
                                            .cast::<f32>()
                                                * 10.0f32)
                                                + 0.5f32,
                                        )),
                                    ),
                                    tmp_18.put(f32::floor(
                                        (*(view::elements::<4>(a.add(MODEL_VERTICES))
                                            .get(vert_index.wrapping_add(2i32 as u32) as u64))
                                        .cast::<f32>()
                                            * 10.0f32)
                                            + 0.5f32,
                                    )),
                                ),
                                tmp_19.put(f32::floor(
                                    (*(n_i.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                        * 10.0f32)
                                        + 0.5f32,
                                )),
                            ),
                            tmp_20.put(f32::floor(
                                (*(n_i.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                    * 10.0f32)
                                    + 0.5f32,
                            )),
                        ),
                        tmp_21.put(f32::floor(
                            (*(n_i.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                                * 10.0f32)
                                + 0.5f32,
                        )),
                    );
                    normal_index = normal_index.wrapping_add(3i32 as u32);
                    vert_index = vert_index.wrapping_add(3i32 as u32);
                    ffi::vector_push_back(indices_3, (&raw mut i_3).cast::<u8>());
                }
                i_3 = i_3.wrapping_add(1i32);
            }
        }
        vert_index = 0i32 as u32;
        normal_index = 0i32 as u32;
        {
            let mut i_4: i32 = 0i32;
            let len_4: i32 =
                (view::elements::<4>(b.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64) as i32;
            while i_4 < len_4 {
                {
                    if !(view::elements::<4>(a.add(MODEL_NORMALS)).is_empty())
                        && !(view::elements::<4>(b.add(MODEL_NORMALS)).is_empty())
                    {
                        {
                            let tmp_22 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_22.create(|dst| {
                                (view::Components::<3>([
                                    *(view::elements::<4>(b.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(0i32 as u32) as u64))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(b.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(1i32 as u32) as u64))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(b.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(2i32 as u32) as u64))
                                    .cast::<f32>(),
                                ]))
                                .store(dst);
                            }))
                            .store(n_i);
                        }
                    }
                    let tmp_23 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_24 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_25 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_26 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_27 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_28 = std::pin::pin!(Storage::<4>::new(None));
                    let indices_4: Ptr = ffi::map_at_6(
                        ffi::map_at_5(
                            ffi::map_at_4(
                                ffi::map_at_3(
                                    ffi::map_at_2(
                                        ffi::map_at(
                                            dup_map,
                                            tmp_23.put(f32::floor(
                                                (*(view::elements::<4>(b.add(MODEL_VERTICES))
                                                    .get(
                                                        vert_index.wrapping_add(0i32 as u32) as u64
                                                    ))
                                                .cast::<f32>()
                                                    * 10.0f32)
                                                    + 0.5f32,
                                            )),
                                        ),
                                        tmp_24.put(f32::floor(
                                            (*(view::elements::<4>(b.add(MODEL_VERTICES))
                                                .get(vert_index.wrapping_add(1i32 as u32) as u64))
                                            .cast::<f32>()
                                                * 10.0f32)
                                                + 0.5f32,
                                        )),
                                    ),
                                    tmp_25.put(f32::floor(
                                        (*(view::elements::<4>(b.add(MODEL_VERTICES))
                                            .get(vert_index.wrapping_add(2i32 as u32) as u64))
                                        .cast::<f32>()
                                            * 10.0f32)
                                            + 0.5f32,
                                    )),
                                ),
                                tmp_26.put(f32::floor(
                                    (*(n_i.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                        * 10.0f32)
                                        + 0.5f32,
                                )),
                            ),
                            tmp_27.put(f32::floor(
                                (*(n_i.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                    * 10.0f32)
                                    + 0.5f32,
                            )),
                        ),
                        tmp_28.put(f32::floor(
                            (*(n_i.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                                * 10.0f32)
                                + 0.5f32,
                        )),
                    );
                    normal_index = normal_index.wrapping_add(3i32 as u32);
                    vert_index = vert_index.wrapping_add(3i32 as u32);
                    {
                        let range2_2: Ptr = indices_4;
                        let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin2_2 = begin2_2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(range2_2).first);
                        });
                        let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end2_2 = end2_2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(range2_2).last);
                        });
                        while view::cursor(begin2_2) != view::cursor(end2_2) {
                            {
                                let index_2: i32 = *view::cursor(begin2_2).cast::<i32>();
                                {
                                    if (*(view::elements::<4>(a.add(MODEL_TEX_COORDS2))
                                        .get(index_2.wrapping_mul(2i32).wrapping_add(0i32) as u64))
                                    .cast::<f32>()
                                        == 0.0f32)
                                        && (*(view::elements::<4>(a.add(MODEL_TEX_COORDS2))
                                            .get(index_2.wrapping_mul(2i32).wrapping_add(1i32)
                                                as u64))
                                        .cast::<f32>()
                                            == 0.0f32)
                                    {
                                        *(view::elements::<4>(a.add(MODEL_TEX_COORDS2))
                                            .get(index_2.wrapping_mul(2i32).wrapping_add(0i32)
                                                as u64))
                                        .cast::<f32>() =
                                            *(view::elements::<4>(b.add(MODEL_TEX_COORDS))
                                                .get(i_4.wrapping_mul(2i32).wrapping_add(0i32)
                                                    as u64))
                                            .cast::<f32>();
                                        *(view::elements::<4>(a.add(MODEL_TEX_COORDS2))
                                            .get(index_2.wrapping_mul(2i32).wrapping_add(1i32)
                                                as u64))
                                        .cast::<f32>() =
                                            *(view::elements::<4>(b.add(MODEL_TEX_COORDS))
                                                .get(i_4.wrapping_mul(2i32).wrapping_add(1i32)
                                                    as u64))
                                            .cast::<f32>();
                                    }
                                }
                            }
                            view::advance_cursor(begin2_2, 4);
                        }
                    }
                }
                i_4 = i_4.wrapping_add(1i32);
            }
        }
        ffi::map_clear(dup_map);
        vert_index = 0i32 as u32;
        normal_index = 0i32 as u32;
        {
            let mut i_5: i32 = 0i32;
            let len_5: i32 =
                (view::elements::<4>(a.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64) as i32;
            while i_5 < len_5 {
                {
                    if !(view::elements::<4>(a.add(MODEL_NORMALS)).is_empty())
                        && !(view::elements::<4>(b.add(MODEL_NORMALS)).is_empty())
                    {
                        {
                            let tmp_29 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_29.create(|dst| {
                                (view::Components::<3>([
                                    *(view::elements::<4>(a.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(0i32 as u32) as u64))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(a.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(1i32 as u32) as u64))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(a.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(2i32 as u32) as u64))
                                    .cast::<f32>(),
                                ]))
                                .store(dst);
                            }))
                            .store(n_i);
                        }
                    }
                    let tmp_30 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_31 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_32 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_33 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_34 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_35 = std::pin::pin!(Storage::<4>::new(None));
                    let indices_5: Ptr = ffi::map_at_6(
                        ffi::map_at_5(
                            ffi::map_at_4(
                                ffi::map_at_3(
                                    ffi::map_at_2(
                                        ffi::map_at(
                                            dup_map,
                                            tmp_30.put(f32::floor(
                                                (*(view::elements::<4>(a.add(MODEL_VERTICES))
                                                    .get(
                                                        vert_index.wrapping_add(0i32 as u32) as u64
                                                    ))
                                                .cast::<f32>()
                                                    * 1.0f32)
                                                    + 0.5f32,
                                            )),
                                        ),
                                        tmp_31.put(f32::floor(
                                            (*(view::elements::<4>(a.add(MODEL_VERTICES))
                                                .get(vert_index.wrapping_add(1i32 as u32) as u64))
                                            .cast::<f32>()
                                                * 1.0f32)
                                                + 0.5f32,
                                        )),
                                    ),
                                    tmp_32.put(f32::floor(
                                        (*(view::elements::<4>(a.add(MODEL_VERTICES))
                                            .get(vert_index.wrapping_add(2i32 as u32) as u64))
                                        .cast::<f32>()
                                            * 1.0f32)
                                            + 0.5f32,
                                    )),
                                ),
                                tmp_33.put(f32::floor(
                                    (*(n_i.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                        * 1.0f32)
                                        + 0.5f32,
                                )),
                            ),
                            tmp_34.put(f32::floor(
                                (*(n_i.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                    * 1.0f32)
                                    + 0.5f32,
                            )),
                        ),
                        tmp_35.put(f32::floor(
                            (*(n_i.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                                * 1.0f32)
                                + 0.5f32,
                        )),
                    );
                    normal_index = normal_index.wrapping_add(3i32 as u32);
                    vert_index = vert_index.wrapping_add(3i32 as u32);
                    ffi::vector_push_back(indices_5, (&raw mut i_5).cast::<u8>());
                }
                i_5 = i_5.wrapping_add(1i32);
            }
        }
        vert_index = 0i32 as u32;
        normal_index = 0i32 as u32;
        {
            let mut i_6: i32 = 0i32;
            let len_6: i32 =
                (view::elements::<4>(b.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64) as i32;
            while i_6 < len_6 {
                {
                    if !(view::elements::<4>(a.add(MODEL_NORMALS)).is_empty())
                        && !(view::elements::<4>(b.add(MODEL_NORMALS)).is_empty())
                    {
                        {
                            let tmp_36 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_36.create(|dst| {
                                (view::Components::<3>([
                                    *(view::elements::<4>(b.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(0i32 as u32) as u64))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(b.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(1i32 as u32) as u64))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(b.add(MODEL_NORMALS))
                                        .get(normal_index.wrapping_add(2i32 as u32) as u64))
                                    .cast::<f32>(),
                                ]))
                                .store(dst);
                            }))
                            .store(n_i);
                        }
                    }
                    let tmp_37 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_38 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_39 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_40 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_41 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_42 = std::pin::pin!(Storage::<4>::new(None));
                    let indices_6: Ptr = ffi::map_at_6(
                        ffi::map_at_5(
                            ffi::map_at_4(
                                ffi::map_at_3(
                                    ffi::map_at_2(
                                        ffi::map_at(
                                            dup_map,
                                            tmp_37.put(f32::floor(
                                                (*(view::elements::<4>(b.add(MODEL_VERTICES))
                                                    .get(
                                                        vert_index.wrapping_add(0i32 as u32) as u64
                                                    ))
                                                .cast::<f32>()
                                                    * 1.0f32)
                                                    + 0.5f32,
                                            )),
                                        ),
                                        tmp_38.put(f32::floor(
                                            (*(view::elements::<4>(b.add(MODEL_VERTICES))
                                                .get(vert_index.wrapping_add(1i32 as u32) as u64))
                                            .cast::<f32>()
                                                * 1.0f32)
                                                + 0.5f32,
                                        )),
                                    ),
                                    tmp_39.put(f32::floor(
                                        (*(view::elements::<4>(b.add(MODEL_VERTICES))
                                            .get(vert_index.wrapping_add(2i32 as u32) as u64))
                                        .cast::<f32>()
                                            * 1.0f32)
                                            + 0.5f32,
                                    )),
                                ),
                                tmp_40.put(f32::floor(
                                    (*(n_i.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                        * 1.0f32)
                                        + 0.5f32,
                                )),
                            ),
                            tmp_41.put(f32::floor(
                                (*(n_i.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                    * 1.0f32)
                                    + 0.5f32,
                            )),
                        ),
                        tmp_42.put(f32::floor(
                            (*(n_i.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                                * 1.0f32)
                                + 0.5f32,
                        )),
                    );
                    normal_index = normal_index.wrapping_add(3i32 as u32);
                    vert_index = vert_index.wrapping_add(3i32 as u32);
                    {
                        let range2_3: Ptr = indices_6;
                        let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin2_3 = begin2_3_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(range2_3).first);
                        });
                        let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end2_3 = end2_3_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(range2_3).last);
                        });
                        while view::cursor(begin2_3) != view::cursor(end2_3) {
                            {
                                let index_3: i32 = *view::cursor(begin2_3).cast::<i32>();
                                {
                                    if (*(view::elements::<4>(a.add(MODEL_TEX_COORDS2))
                                        .get(index_3.wrapping_mul(2i32).wrapping_add(0i32) as u64))
                                    .cast::<f32>()
                                        == 0.0f32)
                                        && (*(view::elements::<4>(a.add(MODEL_TEX_COORDS2))
                                            .get(index_3.wrapping_mul(2i32).wrapping_add(1i32)
                                                as u64))
                                        .cast::<f32>()
                                            == 0.0f32)
                                    {
                                        *(view::elements::<4>(a.add(MODEL_TEX_COORDS2))
                                            .get(index_3.wrapping_mul(2i32).wrapping_add(0i32)
                                                as u64))
                                        .cast::<f32>() =
                                            *(view::elements::<4>(b.add(MODEL_TEX_COORDS))
                                                .get(i_6.wrapping_mul(2i32).wrapping_add(0i32)
                                                    as u64))
                                            .cast::<f32>();
                                        *(view::elements::<4>(a.add(MODEL_TEX_COORDS2))
                                            .get(index_3.wrapping_mul(2i32).wrapping_add(1i32)
                                                as u64))
                                        .cast::<f32>() =
                                            *(view::elements::<4>(b.add(MODEL_TEX_COORDS))
                                                .get(i_6.wrapping_mul(2i32).wrapping_add(1i32)
                                                    as u64))
                                            .cast::<f32>();
                                    }
                                }
                            }
                            view::advance_cursor(begin2_3, 4);
                        }
                    }
                }
                i_6 = i_6.wrapping_add(1i32);
            }
        }
    }
}

// Model::LoadObj
pub(crate) unsafe extern "C" fn model_load_obj(
    this: Ptr,
    rel_path: Ptr,
    flags: i8,
    alt_name: Ptr,
    search_paths: u32,
) {
    unsafe {
        let fail_whale: Ptr = c_text(c"./Data/Models/Default/default_model_2.obj");
        let center: bool = ((flags as i32) & (MDL_CENTER as i32)) != 0i32;
        let simple: bool = ((flags as i32) & (MDL_SIMPLE as i32)) != 0i32;
        *this.add(MODEL_USE_TANGENT).cast::<bool>() =
            ((flags as i32) & (MDL_USE_TANGENT as i32)) != 0i32;
        let mut load_model: bool = true;
        ffi::model_dispose(this);
        ffi::basic_string_assign(this.add(MODEL_PATH), rel_path);
        let name_to_load_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let name_to_load = name_to_load_storage.create(|dst| {
            ffi::init_basic_string_2(dst, rel_path);
        });
        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let cache_name_to_load: Ptr = tmp.create(|dst| {
            ffi::sanitize_path(
                dst,
                if view::characters(alt_name).is_empty() {
                    rel_path
                } else {
                    alt_name
                },
            );
        });
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        let abs_cache_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_cache_path = abs_cache_path_storage.zeroed();
        let modsource_storage = std::pin::pin!(Storage::<4>::new(None));
        let modsource = modsource_storage.create(|dst| {
            ffi::init_mod_id(dst);
        });
        let cache_modsource_storage = std::pin::pin!(Storage::<4>::new(None));
        let cache_modsource = cache_modsource_storage.create(|dst| {
            ffi::init_mod_id(dst);
        });
        let found_model: bool = ffi::find_file_path_3(
            view::characters(name_to_load).first,
            abs_path,
            2048i32,
            search_paths as i32,
            false,
            NULL,
            modsource,
        ) != 1i32.wrapping_neg();
        let found_cache: bool = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::find_file_path_3(
                view::characters(tmp_2.create(|dst| {
                    ffi::std_add(dst, cache_name_to_load, c_text(c".cache"));
                }))
                .first,
                abs_cache_path,
                2048i32,
                search_paths as i32,
                false,
                NULL,
                cache_modsource,
            ) != 1i32.wrapping_neg()
        };
        if !found_model && !found_cache {
            let error_msg_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let error_msg = {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                error_msg_storage.create(|dst| {
                    ffi::std_add_3(
                        dst,
                        tmp_4.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                c_text(c"Whale fail :(\x0aModel file \x22"),
                                tmp_3.create(|dst| {
                                    ffi::init_basic_string_2(dst, rel_path);
                                }),
                            );
                        }),
                        c_text(c"\x22 not found. Loading the fail whale instead."),
                    );
                })
            };
            ffi::display_error(
                c_text(c"Error"),
                view::characters(error_msg).first,
                OK,
                false,
            );
            ffi::basic_string_assign_2(name_to_load, fail_whale);
        }
        if found_model {
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(MODEL_CHECKSUM).cast::<u16>() = ffi::checksum(tmp_5.create(|dst| {
                    ffi::init_basic_string(dst, abs_path);
                }));
            }
        }
        if found_cache {
            let cache_file: Ptr = ffi::my_fopen(abs_cache_path, c_text(c"rb"));
            if !cache_file.is_null() {
                let mut file_checksum: u16 = 0i32 as u16;
                ffi::fread(
                    (&raw mut file_checksum).cast::<u8>(),
                    2u64,
                    1i32 as u64,
                    cache_file,
                );
                let mut version: u16 = 0u16;
                ffi::fread(
                    (&raw mut version).cast::<u8>(),
                    2u64,
                    1i32 as u64,
                    cache_file,
                );
                if ((*this.add(MODEL_CHECKSUM).cast::<u16>() as i32) == (file_checksum as i32))
                    && ((version as i32) == (41u16 as i32))
                {
                    ffi::model_read_from_file(this, cache_file);
                    load_model = false;
                    ffi::mod_id_assign(this.add(MODEL_MODSOURCE), cache_modsource);
                }
                ffi::fclose(cache_file);
            }
        }
        if load_model {
            let model_load_error: i32 = ffi::model_simple_load_triangle_cut_obj(this, name_to_load);
            if 0i32 == model_load_error {
                *this.add(MODEL_PRECOLLAPSE_NUM_VERTICES).cast::<i32>() =
                    (view::elements::<4>(this.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64)
                        as i32;
                let obj_stats2_storage = std::pin::pin!(Storage::<20>::new(None));
                let obj_stats2 = obj_stats2_storage.create(|dst| {
                    zero_bytes(dst, 20);
                });
                let uv2_file: bool = {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::get_obj_file_stats(
                        tmp_6.create(|dst| {
                            ffi::std_add(dst, name_to_load, c_text(c"_UV2"));
                        }),
                        obj_stats2,
                        false,
                    )
                };
                if uv2_file {
                    let temp2_storage = std::pin::pin!(Storage::<704>::new(Some(ffi::drop_model)));
                    let temp2 = temp2_storage.create(|dst| {
                        ffi::init_model(dst);
                    });
                    let uv2_err: i32 = {
                        let tmp_7 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::model_simple_load_triangle_cut_obj(
                            temp2,
                            tmp_7.create(|dst| {
                                ffi::std_add(dst, name_to_load, c_text(c"_UV2"));
                            }),
                        )
                    };
                    if uv2_err == 0i32 {
                        if view::elements::<4>(temp2.add(MODEL_VERTICES)).len()
                            != view::elements::<4>(this.add(MODEL_VERTICES)).len()
                        {
                            {
                                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::display_error_2(
                                    c_text(c"Error"),
                                    view::characters(tmp_10.create(|dst| {
                                        ffi::std_add_3(
                                            dst,
                                            tmp_9.create(|dst| {
                                                ffi::std_add_2(
                                                    dst,
                                                    c_text(c"Mismatched number of vertices in: "),
                                                    tmp_8.create(|dst| {
                                                        ffi::std_add(
                                                            dst,
                                                            name_to_load,
                                                            c_text(c"_UV2"),
                                                        );
                                                    }),
                                                );
                                            }),
                                            c_text(c". Will not use data."),
                                        );
                                    }))
                                    .first,
                                );
                            }
                        } else {
                            {
                                let mut i: i32 = 0i32;
                                let len: i32 = ((view::elements::<4>(this.add(MODEL_VERTICES))
                                    .len())
                                .wrapping_div(3i32 as u64))
                                .wrapping_mul(2i32 as u64)
                                    as i32;
                                while i < len {
                                    {
                                        *(view::elements::<4>(this.add(MODEL_TEX_COORDS2))
                                            .get(i as u64))
                                        .cast::<f32>() =
                                            *(view::elements::<4>(temp2.add(MODEL_TEX_COORDS))
                                                .get(i as u64))
                                            .cast::<f32>();
                                    }
                                    i = i.wrapping_add(1i32);
                                }
                            }
                        }
                    } else {
                        {
                            let tmp_11 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_12 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_13 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_14 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_15 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::display_error_2(
                                c_text(c"Error"),
                                view::characters(tmp_15.create(|dst| {
                                    ffi::std_add_2(
                                        dst,
                                        c_text(c"Malformed data in: "),
                                        tmp_14.create(|dst| {
                                            ffi::std_add_3(
                                                dst,
                                                tmp_13.create(|dst| {
                                                    ffi::std_add_3(
                                                        dst,
                                                        tmp_12.create(|dst| {
                                                            ffi::std_add_3(
                                                                dst,
                                                                tmp_11.create(|dst| {
                                                                    ffi::std_add(
                                                                        dst,
                                                                        name_to_load,
                                                                        c_text(c"_UV2"),
                                                                    );
                                                                }),
                                                                c_text(c", reason: "),
                                                            );
                                                        }),
                                                        ffi::model_get_load_error_string(
                                                            this, uv2_err,
                                                        ),
                                                    );
                                                }),
                                                c_text(c" Will not use data."),
                                            );
                                        }),
                                    );
                                }))
                                .first,
                            );
                        }
                    }
                }
                if ((flags as i32) & (MDL_FLIP_FACES as i32)) != 0i32 {
                    {
                        let mut i_2: u32 = 0i32 as u32;
                        while (i_2 as u64) < view::elements::<4>(this.add(MODEL_FACES)).len() {
                            {
                                ffi::std_swap(
                                    view::elements::<4>(this.add(MODEL_FACES))
                                        .get(i_2.wrapping_add(0i32 as u32) as u64),
                                    view::elements::<4>(this.add(MODEL_FACES))
                                        .get(i_2.wrapping_add(2i32 as u32) as u64),
                                );
                            }
                            i_2 = i_2.wrapping_add(3i32 as u32);
                        }
                    }
                }
                if !simple {
                    if view::elements::<4>(this.add(MODEL_NORMALS)).is_empty() {
                        ffi::model_calc_normals(this);
                    } else {
                        ffi::model_calc_face_normals(this);
                        {
                            let mut i_3: i32 = 0i32;
                            let len_2: i32 =
                                view::elements::<4>(this.add(MODEL_NORMALS)).len() as i32;
                            while i_3 < len_2 {
                                {
                                    let length: f32 = f32::sqrt(
                                        (crate::math::scalar::square(
                                            *(view::elements::<4>(this.add(MODEL_NORMALS))
                                                .get(i_3 as u64))
                                            .cast::<f32>(),
                                        ) + crate::math::scalar::square(
                                            *(view::elements::<4>(this.add(MODEL_NORMALS))
                                                .get(i_3.wrapping_add(1i32) as u64))
                                            .cast::<f32>(),
                                        )) + crate::math::scalar::square(
                                            *(view::elements::<4>(this.add(MODEL_NORMALS))
                                                .get(i_3.wrapping_add(2i32) as u64))
                                            .cast::<f32>(),
                                        ),
                                    );
                                    if length != 0.0f32 {
                                        {
                                            let place =
                                                view::elements::<4>(this.add(MODEL_NORMALS))
                                                    .get(i_3.wrapping_add(0i32) as u64);
                                            *place.cast::<f32>() = *place.cast::<f32>() / length;
                                        };
                                        {
                                            let place =
                                                view::elements::<4>(this.add(MODEL_NORMALS))
                                                    .get(i_3.wrapping_add(1i32) as u64);
                                            *place.cast::<f32>() = *place.cast::<f32>() / length;
                                        };
                                        {
                                            let place =
                                                view::elements::<4>(this.add(MODEL_NORMALS))
                                                    .get(i_3.wrapping_add(2i32) as u64);
                                            *place.cast::<f32>() = *place.cast::<f32>() / length;
                                        };
                                    }
                                }
                                i_3 = i_3.wrapping_add(3i32);
                            }
                        }
                    }
                    ffi::model_calc_tangents(this);
                } else {
                    ffi::vector_clear(this.add(MODEL_TEX_COORDS));
                    {
                        let tmp_16 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::vector_resize_5(
                            this.add(MODEL_TEX_COORDS),
                            ((view::elements::<4>(this.add(MODEL_VERTICES)).len())
                                .wrapping_div(3i32 as u64))
                            .wrapping_mul(2i32 as u64),
                            tmp_16.put(0.0f32),
                        );
                    }
                    {
                        let tmp_17 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::vector_resize_5(
                            this.add(MODEL_NORMALS),
                            view::elements::<4>(this.add(MODEL_VERTICES)).len(),
                            tmp_17.put(0.0f32),
                        );
                    }
                }
                ffi::model_calc_bounding_box(this);
                view::Components::<3>::load(this.add(MODEL_CENTER_COORDS))
                    .store(this.add(MODEL_OLD_CENTER));
                if center {
                    ffi::model_center_model(this);
                }
                ffi::model_calc_bounding_sphere(this);
                ffi::model_calc_texel_density(this);
                ffi::model_calc_average_triangle_edge(this);
                ffi::model_remove_duplicated_verts(this);
                ffi::model_remove_degenerate_triangles(this);
                ffi::model_optimize_triangle_order(this);
                ffi::model_optimize_vertex_order(this);
                let cache_file_2: Ptr = {
                    let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::my_fopen(
                        view::characters(tmp_20.create(|dst| {
                            ffi::std_add_3(
                                dst,
                                tmp_19.create(|dst| {
                                    ffi::std_add_4(
                                        dst,
                                        tmp_18.create(|dst| {
                                            ffi::get_write_path(dst, modsource);
                                        }),
                                        cache_name_to_load,
                                    );
                                }),
                                c_text(c".cache"),
                            );
                        }))
                        .first,
                        c_text(c"wb"),
                    )
                };
                if !cache_file_2.is_null() {
                    ffi::fwrite(this.add(MODEL_CHECKSUM), 2u64, 1i32 as u64, cache_file_2);
                    ffi::fwrite(
                        {
                            static CONSTANT: u16 = 41u16;
                            (&raw const CONSTANT).cast_mut().cast::<u8>()
                        },
                        2u64,
                        1i32 as u64,
                        cache_file_2,
                    );
                    ffi::model_write_to_file(this, cache_file_2);
                    ffi::fclose(cache_file_2);
                }
                ffi::mod_id_assign(this.add(MODEL_MODSOURCE), modsource);
            } else {
                if ffi::std_equal(fail_whale, rel_path) {
                    ffi::fatal_error_2(
                        c_text(c"Error"),
                        c_text(c"Unable to load fail whale, this is bad."),
                    );
                } else {
                    let error_msg_2_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let error_msg_2 = {
                        let tmp_21 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_22 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_23 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_24 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        error_msg_2_storage.create(|dst| {
                            ffi::std_add_3(
                                dst,
                                tmp_24.create(|dst| {
                                    ffi::std_add_3(
                                        dst,
                                        tmp_23.create(|dst| {
                                            ffi::std_add_3(
                                                dst,
                                                tmp_22.create(|dst| {
                                                    ffi::std_add_2(
                                                        dst,
                                                        c_text(c"Whale fail :(\x0aModel file \x22"),
                                                        tmp_21.create(|dst| {
                                                            ffi::init_basic_string_2(dst, rel_path);
                                                        }),
                                                    );
                                                }),
                                                c_text(c"\x22 is corrupt because: "),
                                            );
                                        }),
                                        ffi::model_get_load_error_string(this, model_load_error),
                                    );
                                }),
                                c_text(c". Loading the fail whale instead."),
                            );
                        })
                    };
                    ffi::display_error(
                        c_text(c"Error"),
                        view::characters(error_msg_2).first,
                        OK,
                        false,
                    );
                    {
                        let tmp_25 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_26 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::model_load_obj(
                            this,
                            tmp_25.create(|dst| {
                                ffi::init_basic_string(dst, fail_whale);
                            }),
                            flags,
                            tmp_26.create(|dst| {
                                ffi::init_basic_string(dst, fail_whale);
                            }),
                        );
                    }
                    return;
                }
            }
        }
        *this.add(MODEL_VBO_ENABLED).cast::<bool>() = true;
    }
}

// DrawModelVerts
pub(crate) unsafe extern "C" fn draw_model_verts(
    model: Ptr,
    vert_attrib_str: Ptr,
    _shaders: Ptr,
    graphics: Ptr,
    shader: i32,
) {
    unsafe {
        if !(*model.add(MODEL_VBO_LOADED).cast::<bool>()) {
            ffi::model_create_vbo(model);
        }
        // Overgrowth Online (GL 4.6 stage 2.4): positions only, a layout per input name
        static ONCE_LAYOUTS: OnceValue<48> = OnceValue::new(Some(ffi::drop_map_2));
        let layouts = ONCE_LAYOUTS.get(|dst| {
            ffi::init_map_2(dst);
        });
        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let layout: Ptr = ffi::map_at_7(
            layouts,
            tmp.create(|dst| {
                ffi::init_basic_string(dst, vert_attrib_str);
            }),
        );
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(layout, vert_attrib_str, 0i32 as u32, 3i32);
        }
        let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
        let vbos = vbos_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() = model.add(MODEL_VBO_VERTICES);
            };
        });
        ffi::graphics_begin_vertex_layout(
            graphics,
            layout,
            shader,
            vbos,
            ffi::vbo_container_id(model.add(MODEL_VBO_FACES)),
        );
        ffi::graphics_draw_elements(
            graphics,
            4i32 as u32,
            view::elements::<4>(model.add(MODEL_FACES)).len() as u32,
            5125i32 as u32,
            NULL,
        );
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
        ffi::graphics_bind_array_vbo(graphics, 0i32);
        ffi::graphics_bind_element_vbo(graphics, 0i32);
    }
}

// Model::LoadAuxFromImage
pub(crate) unsafe extern "C" fn model_load_aux_from_image(this: Ptr, image_path: Ptr) -> bool {
    unsafe {
        let mut ret: bool = true;
        if view::elements::<4>(this.add(MODEL_AUX)).is_empty() {
            let image_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            let image = image_storage.create(|dst| {
                ffi::asset_manager_load_sync(
                    dst,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    image_path,
                );
            });
            if ffi::asset_ref_valid(image) {
                {
                    let tmp = std::pin::pin!(Storage::<16>::new(None));
                    tmp.create(|dst| {
                        ffi::set_insert(dst, this.add(MODEL_IMAGE_SAMPLERS), image);
                    });
                }
                ffi::vector_resize_2(
                    this.add(MODEL_AUX),
                    view::elements::<4>(this.add(MODEL_VERTICES)).len(),
                );
                {
                    let mut i: i32 = 0i32;
                    let len: i32 = (view::elements::<4>(this.add(MODEL_VERTICES)).len())
                        .wrapping_div(3i32 as u64) as i32;
                    while i < len {
                        {
                            let color_storage = std::pin::pin!(Storage::<16>::new(None));
                            let color = color_storage.create(|dst| {
                                ffi::image_sampler_get_interpolated_color_uv(
                                    ffi::asset_ref_get(image),
                                    *(view::elements::<4>(this.add(MODEL_TEX_COORDS))
                                        .get(i.wrapping_mul(2i32).wrapping_add(0i32) as u64))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(this.add(MODEL_TEX_COORDS))
                                        .get(i.wrapping_mul(2i32).wrapping_add(1i32) as u64))
                                    .cast::<f32>(),
                                )
                                .store(dst);
                            });
                            *(view::elements::<4>(this.add(MODEL_AUX))
                                .get(i.wrapping_mul(3i32).wrapping_add(0i32) as u64))
                            .cast::<f32>() = *color.wrapping_add(0).cast::<f32>();
                            *(view::elements::<4>(this.add(MODEL_AUX))
                                .get(i.wrapping_mul(3i32).wrapping_add(1i32) as u64))
                            .cast::<f32>() = *color.wrapping_add(4).cast::<f32>();
                            *(view::elements::<4>(this.add(MODEL_AUX))
                                .get(i.wrapping_mul(3i32).wrapping_add(2i32) as u64))
                            .cast::<f32>() = *color.wrapping_add(8).cast::<f32>();
                        }
                        i = i.wrapping_add(1i32);
                    }
                }
                // Duplicate map keeps a list of all vertices that share the same position
                let dup_map_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_3)));
                let dup_map = dup_map_storage.create(|dst| {
                    ffi::init_map_3(dst);
                });
                let mut vert_index: u32 = 0i32 as u32;
                {
                    let mut i_2: i32 = 0i32;
                    let len_2: i32 = (view::elements::<4>(this.add(MODEL_VERTICES)).len())
                        .wrapping_div(3i32 as u64) as i32;
                    while i_2 < len_2 {
                        {
                            let index_storage = std::pin::pin!(Storage::<12>::new(None));
                            let index = index_storage.create(|dst| {
                                (view::Components::<3>([
                                    *(view::elements::<4>(this.add(MODEL_VERTICES))
                                        .get(vert_index.wrapping_add(0i32 as u32) as u64))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(this.add(MODEL_VERTICES))
                                        .get(vert_index.wrapping_add(1i32 as u32) as u64))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(this.add(MODEL_VERTICES))
                                        .get(vert_index.wrapping_add(2i32 as u32) as u64))
                                    .cast::<f32>(),
                                ]))
                                .store(dst);
                            });
                            let avd: Ptr = ffi::map_at_8(dup_map, index);
                            ffi::vector_push_back(
                                avd.add(AUX_VERT_DATA_VERTS),
                                (&raw mut i_2).cast::<u8>(),
                            );
                            {
                                let place = avd
                                    .add(AUX_VERT_DATA_TOTAL_AUX)
                                    .wrapping_offset((0i32 as isize).wrapping_mul(4));
                                *place.cast::<f32>() = *place.cast::<f32>()
                                    + *(view::elements::<4>(this.add(MODEL_AUX))
                                        .get(vert_index.wrapping_add(0i32 as u32) as u64))
                                    .cast::<f32>();
                            };
                            {
                                let place = avd
                                    .add(AUX_VERT_DATA_TOTAL_AUX)
                                    .wrapping_offset((1i32 as isize).wrapping_mul(4));
                                *place.cast::<f32>() = *place.cast::<f32>()
                                    + *(view::elements::<4>(this.add(MODEL_AUX))
                                        .get(vert_index.wrapping_add(1i32 as u32) as u64))
                                    .cast::<f32>();
                            };
                            {
                                let place = avd
                                    .add(AUX_VERT_DATA_TOTAL_AUX)
                                    .wrapping_offset((2i32 as isize).wrapping_mul(4));
                                *place.cast::<f32>() = *place.cast::<f32>()
                                    + *(view::elements::<4>(this.add(MODEL_AUX))
                                        .get(vert_index.wrapping_add(2i32 as u32) as u64))
                                    .cast::<f32>();
                            };
                            vert_index = vert_index.wrapping_add(3i32 as u32);
                        }
                        i_2 = i_2.wrapping_add(1i32);
                    }
                }
                let iter_storage = std::pin::pin!(Storage::<8>::new(None));
                let iter = iter_storage.create(|dst| {
                    ffi::init_rb_tree_iterator(dst);
                });
                {
                    {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_iterator_assign(
                            iter,
                            tmp_2.create(|dst| {
                                ffi::map_begin(dst, dup_map);
                            }),
                        );
                    }
                    while {
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different(
                            iter,
                            tmp_3.create(|dst| {
                                ffi::map_end(dst, dup_map);
                            }),
                        )
                    } {
                        {
                            let avd_2: Ptr = ffi::rb_tree_iterator_get(iter).add(PAIR_SECOND);
                            if view::elements::<4>(avd_2.add(AUX_VERT_DATA_VERTS)).len()
                                > (1i32 as u64)
                            {
                                {
                                    let target = avd_2.add(AUX_VERT_DATA_TOTAL_AUX);
                                    view::Components::<3>::load(target)
                                        .div(view::Components::<3>::splat(
                                            view::elements::<4>(avd_2.add(AUX_VERT_DATA_VERTS))
                                                .len()
                                                as f32,
                                        ))
                                        .store(target)
                                };
                                {
                                    let mut i_3: u32 = 0i32 as u32;
                                    while (i_3 as u64)
                                        < view::elements::<4>(avd_2.add(AUX_VERT_DATA_VERTS)).len()
                                    {
                                        {
                                            let index_2: i32 = (*(view::elements::<4>(
                                                avd_2.add(AUX_VERT_DATA_VERTS),
                                            )
                                            .get(i_3 as u64))
                                            .cast::<i32>())
                                            .wrapping_mul(3i32);
                                            *(view::elements::<4>(this.add(MODEL_AUX))
                                                .get(index_2.wrapping_add(0i32) as u64))
                                            .cast::<f32>() = *(avd_2
                                                .add(AUX_VERT_DATA_TOTAL_AUX)
                                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>();
                                            *(view::elements::<4>(this.add(MODEL_AUX))
                                                .get(index_2.wrapping_add(1i32) as u64))
                                            .cast::<f32>() = *(avd_2
                                                .add(AUX_VERT_DATA_TOTAL_AUX)
                                                .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>();
                                            *(view::elements::<4>(this.add(MODEL_AUX))
                                                .get(index_2.wrapping_add(2i32) as u64))
                                            .cast::<f32>() = *(avd_2
                                                .add(AUX_VERT_DATA_TOTAL_AUX)
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>();
                                        }
                                        i_3 = i_3.wrapping_add(1u32);
                                    }
                                }
                            }
                        }
                        ffi::rb_tree_iterator_next(iter);
                    }
                }
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"mesh.cpp", 1195)
                        .bytes(b"Failed to load wind map from image: ")
                        .text(image_path)
                        .newline();
                }
                ret = false;
            }
        }
        ret
    }
}

// Model::ResizeVertices
pub(crate) unsafe extern "C" fn model_resize_vertices(this: Ptr, size: i32) {
    unsafe {
        ffi::vector_resize_2(this.add(MODEL_VERTICES), size.wrapping_mul(3i32) as u64);
        ffi::vector_resize_2(this.add(MODEL_NORMALS), size.wrapping_mul(3i32) as u64);
        ffi::vector_resize_2(this.add(MODEL_TANGENTS), size.wrapping_mul(3i32) as u64);
        ffi::vector_resize_2(this.add(MODEL_BITANGENTS), size.wrapping_mul(3i32) as u64);
        ffi::vector_resize_2(this.add(MODEL_TEX_COORDS), size.wrapping_mul(2i32) as u64);
        if !(view::elements::<16>(this.add(MODEL_BONE_WEIGHTS)).is_empty()) {
            ffi::vector_resize_6(this.add(MODEL_BONE_WEIGHTS), size as u64);
        }
        if !(view::elements::<16>(this.add(MODEL_BONE_IDS)).is_empty()) {
            ffi::vector_resize_6(this.add(MODEL_BONE_IDS), size as u64);
        }
    }
}

// Model::ResizeFaces
pub(crate) unsafe extern "C" fn model_resize_faces(this: Ptr, size: i32) {
    unsafe {
        let mut success: bool = false;
        while !success {
            if view::records::WORD.try_resize(this.add(MODEL_FACES), size.wrapping_mul(3i32) as u64)
                && view::records::POSITION.try_resize(this.add(MODEL_FACE_NORMALS), size as u64)
            {
                success = true;
            } else {
                success = false;
                ffi::sdl_delay(100i32 as u32);
                {
                    crate::logging::Line::new(ERROR, b"__", b"mesh.cpp", 1228)
                        .bytes(b"Vector alloc failed, trying again...")
                        .newline();
                }
            }
        }
    }
}

// Model::createVBO
pub(crate) unsafe extern "C" fn model_create_vbo(this: Ptr) {
    unsafe {
        ffi::vbo_container_fill(
            this.add(MODEL_VBO_VERTICES),
            ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
            (view::elements::<4>(this.add(MODEL_VERTICES)).len()).wrapping_mul(4u64) as u32,
            view::elements::<4>(this.add(MODEL_VERTICES)).get(0i32 as u64),
        );
        if !(view::elements::<4>(this.add(MODEL_NORMALS)).is_empty()) {
            ffi::vbo_container_fill(
                this.add(MODEL_VBO_NORMALS),
                ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                (view::elements::<4>(this.add(MODEL_VERTICES)).len()).wrapping_mul(4u64) as u32,
                view::elements::<4>(this.add(MODEL_NORMALS)).get(0i32 as u64),
            );
        }
        if !(view::elements::<4>(this.add(MODEL_TANGENTS)).is_empty()) {
            ffi::vbo_container_fill(
                this.add(MODEL_VBO_TANGENTS),
                ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                (view::elements::<4>(this.add(MODEL_VERTICES)).len()).wrapping_mul(4u64) as u32,
                view::elements::<4>(this.add(MODEL_TANGENTS)).get(0i32 as u64),
            );
        }
        if !(view::elements::<4>(this.add(MODEL_BITANGENTS)).is_empty()) {
            ffi::vbo_container_fill(
                this.add(MODEL_VBO_BITANGENTS),
                ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                (view::elements::<4>(this.add(MODEL_VERTICES)).len()).wrapping_mul(4u64) as u32,
                view::elements::<4>(this.add(MODEL_BITANGENTS)).get(0i32 as u64),
            );
        }
        ffi::vbo_container_fill(
            this.add(MODEL_VBO_TEX_COORDS),
            ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
            (((view::elements::<4>(this.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64))
                .wrapping_mul(2i32 as u64))
            .wrapping_mul(4u64) as u32,
            view::elements::<4>(this.add(MODEL_TEX_COORDS)).get(0i32 as u64),
        );
        if !(view::elements::<4>(this.add(MODEL_TEX_COORDS2)).is_empty()) {
            ffi::vbo_container_fill(
                this.add(MODEL_VBO_TEX_COORDS2),
                ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                (((view::elements::<4>(this.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64))
                    .wrapping_mul(2i32 as u64))
                .wrapping_mul(4u64) as u32,
                view::elements::<4>(this.add(MODEL_TEX_COORDS2)).get(0i32 as u64),
            );
        }
        if !(view::elements::<4>(this.add(MODEL_AUX)).is_empty()) {
            ffi::vbo_container_fill(
                this.add(MODEL_VBO_AUX),
                ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                (view::elements::<4>(this.add(MODEL_VERTICES)).len()).wrapping_mul(4u64) as u32,
                view::elements::<4>(this.add(MODEL_AUX)).get(0i32 as u64),
            );
        }
        ffi::vbo_container_fill(
            this.add(MODEL_VBO_FACES),
            ((K_VBO_ELEMENT as i32) | (K_VBO_STATIC as i32)) as i8,
            (view::elements::<4>(this.add(MODEL_FACES)).len()).wrapping_mul(4u64) as u32,
            view::elements::<4>(this.add(MODEL_FACES)).get(0i32 as u64),
        );
        let graphics: Ptr = ffi::graphics_instance();
        ffi::graphics_bind_array_vbo(graphics, 0i32);
        ffi::graphics_bind_element_vbo(graphics, 0i32);
        *this.add(MODEL_VBO_LOADED).cast::<bool>() = true;
    }
}

// ChildHitCompare::operator()

// Model::lineCheckNoBackface

// Check a line against the model for collision
pub(crate) unsafe extern "C" fn model_line_check_no_backface(
    this: Ptr,
    p1: Ptr,
    p2: Ptr,
    p: Ptr,
    normal: Ptr,
) -> i32 {
    unsafe { ffi::model_line_check(this, p1, p2, p, normal, false) }
}

// Model::CalcAverageTriangleEdge
pub(crate) unsafe extern "C" fn model_calc_average_triangle_edge(this: Ptr) {
    unsafe {
        *this.add(MODEL_AVERAGE_TRIANGLE_EDGE_LENGTH).cast::<f32>() =
            ffi::static_calc_average_triangle_edge(this.add(MODEL_FACES), this.add(MODEL_VERTICES));
    }
}

// Model::CopyFacesFromModel
pub(crate) unsafe extern "C" fn model_copy_faces_from_model(
    this: Ptr,
    source_model: Ptr,
    copy_faces: Ptr,
) {
    unsafe {
        *this.add(MODEL_VBO_LOADED).cast::<bool>() = false;
        *this.add(MODEL_VBO_ENABLED).cast::<bool>() = false;
        let num_faces: i32 = view::elements::<4>(copy_faces).len() as i32;
        ffi::vector_resize_4(this.add(MODEL_FACES), num_faces.wrapping_mul(3i32) as u64);
        ffi::vector_resize_3(this.add(MODEL_FACE_NORMALS), num_faces as u64);
        {
            let mut i: i32 = 0i32;
            while i < num_faces {
                {
                    let index: i32 = i.wrapping_mul(3i32);
                    let copy_index: i32 = (*(view::elements::<4>(copy_faces).get(i as u64))
                        .cast::<i32>())
                    .wrapping_mul(3i32);
                    *(view::elements::<4>(this.add(MODEL_FACES))
                        .get(index.wrapping_add(0i32) as u64))
                    .cast::<u32>() = *(view::elements::<4>(source_model.add(MODEL_FACES))
                        .get(copy_index.wrapping_add(0i32) as u64))
                    .cast::<u32>();
                    *(view::elements::<4>(this.add(MODEL_FACES))
                        .get(index.wrapping_add(1i32) as u64))
                    .cast::<u32>() = *(view::elements::<4>(source_model.add(MODEL_FACES))
                        .get(copy_index.wrapping_add(1i32) as u64))
                    .cast::<u32>();
                    *(view::elements::<4>(this.add(MODEL_FACES))
                        .get(index.wrapping_add(2i32) as u64))
                    .cast::<u32>() = *(view::elements::<4>(source_model.add(MODEL_FACES))
                        .get(copy_index.wrapping_add(2i32) as u64))
                    .cast::<u32>();
                    view::Components::<3>::load(
                        view::elements::<12>(source_model.add(MODEL_FACE_NORMALS)).get(
                            *(view::elements::<4>(copy_faces).get(i as u64)).cast::<i32>() as u64,
                        ),
                    )
                    .store(view::elements::<12>(this.add(MODEL_FACE_NORMALS)).get(i as u64));
                }
                i = i.wrapping_add(1i32);
            }
        }
        let vertex_included_storage = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_vector_3)));
        let vertex_included = {
            let tmp = std::pin::pin!(Storage::<1>::new(None));
            vertex_included_storage.create(|dst| {
                ffi::init_vector_3(
                    dst,
                    (view::elements::<4>(source_model.add(MODEL_VERTICES)).len())
                        .wrapping_div(3i32 as u64),
                    tmp.put(false),
                );
            })
        };
        {
            let mut i_2: i32 = 0i32;
            while i_2 < num_faces {
                {
                    let index_2: i32 = i_2.wrapping_mul(3i32);
                    {
                        let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::bit_reference_assign(
                            tmp_2.create(|dst| {
                                ffi::vector_at(
                                    dst,
                                    vertex_included,
                                    *(view::elements::<4>(this.add(MODEL_FACES))
                                        .get(index_2.wrapping_add(0i32) as u64))
                                    .cast::<u32>() as u64,
                                );
                            }),
                            true,
                        );
                    }
                    {
                        let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::bit_reference_assign(
                            tmp_3.create(|dst| {
                                ffi::vector_at(
                                    dst,
                                    vertex_included,
                                    *(view::elements::<4>(this.add(MODEL_FACES))
                                        .get(index_2.wrapping_add(1i32) as u64))
                                    .cast::<u32>() as u64,
                                );
                            }),
                            true,
                        );
                    }
                    {
                        let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::bit_reference_assign(
                            tmp_4.create(|dst| {
                                ffi::vector_at(
                                    dst,
                                    vertex_included,
                                    *(view::elements::<4>(this.add(MODEL_FACES))
                                        .get(index_2.wrapping_add(2i32) as u64))
                                    .cast::<u32>() as u64,
                                );
                            }),
                            true,
                        );
                    }
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        let vertex_index_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let vertex_index = vertex_index_storage.create(|dst| {
            ffi::init_vector_4(
                dst,
                (view::elements::<4>(source_model.add(MODEL_VERTICES)).len())
                    .wrapping_div(3i32 as u64),
            );
        });
        let reverse_vertex_index_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let reverse_vertex_index = reverse_vertex_index_storage.create(|dst| {
            ffi::init_vector_5(dst);
        });
        {
            let mut counter: i32 = 0i32;
            {
                let mut i_3: u32 = 0i32 as u32;
                while (i_3 as u64) < view::elements::<4>(vertex_index).len() {
                    {
                        if {
                            let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::bit_reference_as_bool(tmp_5.create(|dst| {
                                ffi::vector_at(dst, vertex_included, i_3 as u64);
                            }))
                        } {
                            {
                                let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::vector_push_back_2(
                                    reverse_vertex_index,
                                    tmp_6.put(i_3 as i32),
                                );
                            }
                            *(view::elements::<4>(vertex_index).get(i_3 as u64)).cast::<i32>() = {
                                let previous = counter;
                                counter = counter.wrapping_add(1i32);
                                previous
                            };
                        }
                    }
                    i_3 = i_3.wrapping_add(1u32);
                }
            }
        }
        {
            let mut i_4: i32 = 0i32;
            while i_4 < num_faces {
                {
                    let index_3: i32 = i_4.wrapping_mul(3i32);
                    *(view::elements::<4>(this.add(MODEL_FACES))
                        .get(index_3.wrapping_add(0i32) as u64))
                    .cast::<u32>() = *(view::elements::<4>(vertex_index).get(
                        *(view::elements::<4>(this.add(MODEL_FACES))
                            .get(index_3.wrapping_add(0i32) as u64))
                        .cast::<u32>() as u64,
                    ))
                    .cast::<i32>() as u32;
                    *(view::elements::<4>(this.add(MODEL_FACES))
                        .get(index_3.wrapping_add(1i32) as u64))
                    .cast::<u32>() = *(view::elements::<4>(vertex_index).get(
                        *(view::elements::<4>(this.add(MODEL_FACES))
                            .get(index_3.wrapping_add(1i32) as u64))
                        .cast::<u32>() as u64,
                    ))
                    .cast::<i32>() as u32;
                    *(view::elements::<4>(this.add(MODEL_FACES))
                        .get(index_3.wrapping_add(2i32) as u64))
                    .cast::<u32>() = *(view::elements::<4>(vertex_index).get(
                        *(view::elements::<4>(this.add(MODEL_FACES))
                            .get(index_3.wrapping_add(2i32) as u64))
                        .cast::<u32>() as u64,
                    ))
                    .cast::<i32>() as u32;
                }
                i_4 = i_4.wrapping_add(1i32);
            }
        }
        let num_vertices: i32 = view::elements::<4>(reverse_vertex_index).len() as i32;
        ffi::vector_resize_2(
            this.add(MODEL_VERTICES),
            num_vertices.wrapping_mul(3i32) as u64,
        );
        ffi::vector_resize_2(
            this.add(MODEL_NORMALS),
            num_vertices.wrapping_mul(3i32) as u64,
        );
        if !(view::elements::<4>(source_model.add(MODEL_TANGENTS)).is_empty()) {
            ffi::vector_resize_2(
                this.add(MODEL_TANGENTS),
                num_vertices.wrapping_mul(3i32) as u64,
            );
            ffi::vector_resize_2(
                this.add(MODEL_BITANGENTS),
                num_vertices.wrapping_mul(3i32) as u64,
            );
        }
        ffi::vector_resize_2(
            this.add(MODEL_TEX_COORDS),
            num_vertices.wrapping_mul(2i32) as u64,
        );
        if !(view::elements::<4>(source_model.add(MODEL_TEX_COORDS2)).is_empty()) {
            ffi::vector_resize_2(
                this.add(MODEL_TEX_COORDS2),
                num_vertices.wrapping_mul(2i32) as u64,
            );
        }
        {
            let mut i_5: i32 = 0i32;
            while i_5 < num_vertices {
                {
                    let index_4: i32 = i_5.wrapping_mul(3i32);
                    let copy_index_2: i32 = (*(view::elements::<4>(reverse_vertex_index)
                        .get(i_5 as u64))
                    .cast::<i32>())
                    .wrapping_mul(3i32);
                    *(view::elements::<4>(this.add(MODEL_VERTICES))
                        .get(index_4.wrapping_add(0i32) as u64))
                    .cast::<f32>() = *(view::elements::<4>(source_model.add(MODEL_VERTICES))
                        .get(copy_index_2.wrapping_add(0i32) as u64))
                    .cast::<f32>();
                    *(view::elements::<4>(this.add(MODEL_VERTICES))
                        .get(index_4.wrapping_add(1i32) as u64))
                    .cast::<f32>() = *(view::elements::<4>(source_model.add(MODEL_VERTICES))
                        .get(copy_index_2.wrapping_add(1i32) as u64))
                    .cast::<f32>();
                    *(view::elements::<4>(this.add(MODEL_VERTICES))
                        .get(index_4.wrapping_add(2i32) as u64))
                    .cast::<f32>() = *(view::elements::<4>(source_model.add(MODEL_VERTICES))
                        .get(copy_index_2.wrapping_add(2i32) as u64))
                    .cast::<f32>();
                    *(view::elements::<4>(this.add(MODEL_NORMALS))
                        .get(index_4.wrapping_add(0i32) as u64))
                    .cast::<f32>() = *(view::elements::<4>(source_model.add(MODEL_NORMALS))
                        .get(copy_index_2.wrapping_add(0i32) as u64))
                    .cast::<f32>();
                    *(view::elements::<4>(this.add(MODEL_NORMALS))
                        .get(index_4.wrapping_add(1i32) as u64))
                    .cast::<f32>() = *(view::elements::<4>(source_model.add(MODEL_NORMALS))
                        .get(copy_index_2.wrapping_add(1i32) as u64))
                    .cast::<f32>();
                    *(view::elements::<4>(this.add(MODEL_NORMALS))
                        .get(index_4.wrapping_add(2i32) as u64))
                    .cast::<f32>() = *(view::elements::<4>(source_model.add(MODEL_NORMALS))
                        .get(copy_index_2.wrapping_add(2i32) as u64))
                    .cast::<f32>();
                    if !(view::elements::<4>(source_model.add(MODEL_TANGENTS)).is_empty()) {
                        *(view::elements::<4>(this.add(MODEL_TANGENTS))
                            .get(index_4.wrapping_add(0i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(source_model.add(MODEL_TANGENTS))
                            .get(copy_index_2.wrapping_add(0i32) as u64))
                        .cast::<f32>();
                        *(view::elements::<4>(this.add(MODEL_TANGENTS))
                            .get(index_4.wrapping_add(1i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(source_model.add(MODEL_TANGENTS))
                            .get(copy_index_2.wrapping_add(1i32) as u64))
                        .cast::<f32>();
                        *(view::elements::<4>(this.add(MODEL_TANGENTS))
                            .get(index_4.wrapping_add(2i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(source_model.add(MODEL_TANGENTS))
                            .get(copy_index_2.wrapping_add(2i32) as u64))
                        .cast::<f32>();
                        *(view::elements::<4>(this.add(MODEL_BITANGENTS))
                            .get(index_4.wrapping_add(0i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(source_model.add(MODEL_BITANGENTS))
                            .get(copy_index_2.wrapping_add(0i32) as u64))
                        .cast::<f32>();
                        *(view::elements::<4>(this.add(MODEL_BITANGENTS))
                            .get(index_4.wrapping_add(1i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(source_model.add(MODEL_BITANGENTS))
                            .get(copy_index_2.wrapping_add(1i32) as u64))
                        .cast::<f32>();
                        *(view::elements::<4>(this.add(MODEL_BITANGENTS))
                            .get(index_4.wrapping_add(2i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(source_model.add(MODEL_BITANGENTS))
                            .get(copy_index_2.wrapping_add(2i32) as u64))
                        .cast::<f32>();
                    }
                    let tex_index: i32 = i_5.wrapping_mul(2i32);
                    let copy_tex_index: i32 = (*(view::elements::<4>(reverse_vertex_index)
                        .get(i_5 as u64))
                    .cast::<i32>())
                    .wrapping_mul(2i32);
                    *(view::elements::<4>(this.add(MODEL_TEX_COORDS))
                        .get(tex_index.wrapping_add(0i32) as u64))
                    .cast::<f32>() = *(view::elements::<4>(source_model.add(MODEL_TEX_COORDS))
                        .get(copy_tex_index.wrapping_add(0i32) as u64))
                    .cast::<f32>();
                    *(view::elements::<4>(this.add(MODEL_TEX_COORDS))
                        .get(tex_index.wrapping_add(1i32) as u64))
                    .cast::<f32>() = *(view::elements::<4>(source_model.add(MODEL_TEX_COORDS))
                        .get(copy_tex_index.wrapping_add(1i32) as u64))
                    .cast::<f32>();
                    if !(view::elements::<4>(source_model.add(MODEL_TEX_COORDS2)).is_empty()) {
                        *(view::elements::<4>(this.add(MODEL_TEX_COORDS2))
                            .get(tex_index.wrapping_add(0i32) as u64))
                        .cast::<f32>() =
                            *(view::elements::<4>(source_model.add(MODEL_TEX_COORDS2))
                                .get(copy_tex_index.wrapping_add(0i32) as u64))
                            .cast::<f32>();
                        *(view::elements::<4>(this.add(MODEL_TEX_COORDS2))
                            .get(tex_index.wrapping_add(1i32) as u64))
                        .cast::<f32>() =
                            *(view::elements::<4>(source_model.add(MODEL_TEX_COORDS2))
                                .get(copy_tex_index.wrapping_add(1i32) as u64))
                            .cast::<f32>();
                    }
                }
                i_5 = i_5.wrapping_add(1i32);
            }
        }
        *this.add(MODEL_TEXEL_DENSITY).cast::<f32>() =
            *source_model.add(MODEL_TEXEL_DENSITY).cast::<f32>();
        *this.add(MODEL_VBO_ENABLED).cast::<bool>() = true;
    }
}

// Model::LoadObjMorph
pub(crate) unsafe extern "C" fn model_load_obj_morph(this: Ptr, rel_path: Ptr, rel_base_path: Ptr) {
    unsafe {
        ffi::model_dispose(this);
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        let modsource_storage = std::pin::pin!(Storage::<4>::new(None));
        let modsource = modsource_storage.create(|dst| {
            ffi::init_mod_id(dst);
        });
        if ffi::find_file_path_3(
            view::characters(rel_path).first,
            abs_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            true,
            NULL,
            modsource,
        ) == 1i32.wrapping_neg()
        {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"Could not find morph file: \x22%s\x22"),
                view::characters(rel_path).first,
            );
        }
        let mut load_model: bool = true;
        let mut read_count: u64 = 0i32 as u64;
        let mut checksum: u16 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::checksum(tmp.create(|dst| {
                ffi::init_basic_string(dst, abs_path);
            }))
        };
        let cache_file: Ptr = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::my_fopen(
                view::characters(tmp_4.create(|dst| {
                    ffi::std_add_3(
                        dst,
                        tmp_3.create(|dst| {
                            ffi::std_add_4(
                                dst,
                                tmp_2.create(|dst| {
                                    ffi::get_write_path(dst, modsource);
                                }),
                                rel_path,
                            );
                        }),
                        c_text(c".mcache"),
                    );
                }))
                .first,
                c_text(c"rb"),
            )
        };
        if !cache_file.is_null() {
            let mut file_checksum: u16 = 0i32 as u16;
            read_count = ffi::fread(
                (&raw mut file_checksum).cast::<u8>(),
                2u64,
                1i32 as u64,
                cache_file,
            );
            if !(read_count == (1i32 as u64)) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"mesh.cpp", 1408)
                        .bytes(b"Failed assert \x22read_count == 1\x22")
                        .newline();
                }
            }
            let mut version: u16 = 0u16;
            read_count = ffi::fread(
                (&raw mut version).cast::<u8>(),
                2u64,
                1i32 as u64,
                cache_file,
            );
            if !(read_count == (1i32 as u64)) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"mesh.cpp", 1411)
                        .bytes(b"Failed assert \x22read_count == 1\x22")
                        .newline();
                }
            }
            if ((checksum as i32) == (file_checksum as i32)) && ((version as i32) == (3u16 as i32))
            {
                let mut count: u64 = 0i32 as u64;
                read_count =
                    ffi::fread((&raw mut count).cast::<u8>(), 4u64, 1i32 as u64, cache_file);
                if !(read_count == (1i32 as u64)) {
                    {
                        crate::logging::Line::new(FATAL, b"__", b"mesh.cpp", 1415)
                            .bytes(b"Failed assert \x22read_count == 1\x22")
                            .newline();
                    }
                }
                ffi::model_resize_vertices(this, count as i32);
                read_count = ffi::fread(
                    view::elements::<4>(this.add(MODEL_VERTICES)).get(0i32 as u64),
                    4u64,
                    count.wrapping_mul(3i32 as u64),
                    cache_file,
                );
                if !(read_count == count.wrapping_mul(3i32 as u64)) {
                    {
                        crate::logging::Line::new(FATAL, b"__", b"mesh.cpp", 1418)
                            .bytes(b"Failed assert: \x22read_count(value: ")
                            .number((read_count) as u64)
                            .bytes(b")")
                            .bytes(b" == ")
                            .bytes(b"count * 3")
                            .bytes(b"(value:")
                            .number((count.wrapping_mul(3i32 as u64)) as u64)
                            .bytes(b")\x22")
                            .newline();
                    }
                }
                read_count = ffi::fread(
                    view::elements::<4>(this.add(MODEL_TEX_COORDS)).get(0i32 as u64),
                    4u64,
                    count.wrapping_mul(2i32 as u64),
                    cache_file,
                );
                if !(read_count == count.wrapping_mul(2i32 as u64)) {
                    {
                        crate::logging::Line::new(FATAL, b"__", b"mesh.cpp", 1420)
                            .bytes(b"Failed assert: \x22read_count(value: ")
                            .number((read_count) as u64)
                            .bytes(b")")
                            .bytes(b" == ")
                            .bytes(b"count * 2")
                            .bytes(b"(value:")
                            .number((count.wrapping_mul(2i32 as u64)) as u64)
                            .bytes(b")\x22")
                            .newline();
                    }
                }
                load_model = false;
            }
            ffi::fclose(cache_file);
        }
        if load_model {
            // Load base model to get bounding box
            let obj_stats_storage = std::pin::pin!(Storage::<20>::new(None));
            let obj_stats = obj_stats_storage.create(|dst| {
                zero_bytes(dst, 20);
            });
            {
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::get_obj_file_stats(
                    tmp_12.create(|dst| {
                        ffi::init_basic_string_2(dst, rel_base_path);
                    }),
                    obj_stats,
                    true,
                );
            }
            let base_model_storage =
                std::pin::pin!(Storage::<256>::new(Some(ffi::drop_temp_model)));
            let base_model = base_model_storage.create(|dst| {
                ffi::init_temp_model(dst);
            });
            {
                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::load_temp_model(
                    tmp_13.create(|dst| {
                        ffi::init_basic_string_2(dst, rel_base_path);
                    }),
                    base_model,
                    obj_stats,
                );
            }
            {
                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::get_obj_file_stats(
                    tmp_14.create(|dst| {
                        ffi::init_basic_string_2(dst, rel_path);
                    }),
                    obj_stats,
                    true,
                );
            }
            let morph_model_storage =
                std::pin::pin!(Storage::<256>::new(Some(ffi::drop_temp_model)));
            let morph_model = morph_model_storage.create(|dst| {
                ffi::init_temp_model(dst);
            });
            {
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::load_temp_model(
                    tmp_15.create(|dst| {
                        ffi::init_basic_string_2(dst, rel_path);
                    }),
                    morph_model,
                    obj_stats,
                );
            }
            {
                let mut i: u32 = 0i32 as u32;
                while i < (*base_model.add(TEMP_MODEL_FC).cast::<u32>()).wrapping_mul(3i32 as u32) {
                    {
                        ffi::vector_push_back_3(
                            this.add(MODEL_VERTICES),
                            view::elements::<4>(base_model.add(TEMP_MODEL_VERTICES)).get(
                                ((*(view::elements::<4>(base_model.add(TEMP_MODEL_VERT_INDICES))
                                    .get(i as u64))
                                .cast::<u32>())
                                .wrapping_mul(3i32 as u32))
                                .wrapping_add(0i32 as u32) as u64,
                            ),
                        );
                        ffi::vector_push_back_3(
                            this.add(MODEL_VERTICES),
                            view::elements::<4>(base_model.add(TEMP_MODEL_VERTICES)).get(
                                ((*(view::elements::<4>(base_model.add(TEMP_MODEL_VERT_INDICES))
                                    .get(i as u64))
                                .cast::<u32>())
                                .wrapping_mul(3i32 as u32))
                                .wrapping_add(1i32 as u32) as u64,
                            ),
                        );
                        ffi::vector_push_back_3(
                            this.add(MODEL_VERTICES),
                            view::elements::<4>(base_model.add(TEMP_MODEL_VERTICES)).get(
                                ((*(view::elements::<4>(base_model.add(TEMP_MODEL_VERT_INDICES))
                                    .get(i as u64))
                                .cast::<u32>())
                                .wrapping_mul(3i32 as u32))
                                .wrapping_add(2i32 as u32) as u64,
                            ),
                        );
                    }
                    i = i.wrapping_add(1u32);
                }
            }
            let old_tex_coords_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let old_tex_coords = old_tex_coords_storage.create(|dst| {
                ffi::init_vector_6(dst);
            });
            {
                let mut i_2: u32 = 0i32 as u32;
                while i_2 < (*base_model.add(TEMP_MODEL_FC).cast::<u32>()).wrapping_mul(3i32 as u32)
                {
                    {
                        ffi::vector_push_back_3(
                            old_tex_coords,
                            view::elements::<4>(base_model.add(TEMP_MODEL_TEX_COORDS)).get(
                                ((*(view::elements::<4>(base_model.add(TEMP_MODEL_TEX_INDICES))
                                    .get(i_2 as u64))
                                .cast::<u32>())
                                .wrapping_mul(2i32 as u32))
                                .wrapping_add(0i32 as u32) as u64,
                            ),
                        );
                        ffi::vector_push_back_3(
                            old_tex_coords,
                            view::elements::<4>(base_model.add(TEMP_MODEL_TEX_COORDS)).get(
                                ((*(view::elements::<4>(base_model.add(TEMP_MODEL_TEX_INDICES))
                                    .get(i_2 as u64))
                                .cast::<u32>())
                                .wrapping_mul(2i32 as u32))
                                .wrapping_add(1i32 as u32) as u64,
                            ),
                        );
                    }
                    i_2 = i_2.wrapping_add(1u32);
                }
            }
            let old_vertices_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let old_vertices = old_vertices_storage.create(|dst| {
                ffi::init_vector(dst, this.add(MODEL_VERTICES));
            });
            // Load morph vertices and tex coords
            ffi::vector_clear(this.add(MODEL_VERTICES));
            ffi::vector_clear(this.add(MODEL_TEX_COORDS));
            {
                let mut i_3: u32 = 0i32 as u32;
                while i_3 < (*base_model.add(TEMP_MODEL_FC).cast::<u32>()).wrapping_mul(3i32 as u32)
                {
                    {
                        ffi::vector_push_back_3(
                            this.add(MODEL_VERTICES),
                            view::elements::<4>(morph_model.add(TEMP_MODEL_VERTICES)).get(
                                ((*(view::elements::<4>(morph_model.add(TEMP_MODEL_VERT_INDICES))
                                    .get(i_3 as u64))
                                .cast::<u32>())
                                .wrapping_mul(3i32 as u32))
                                .wrapping_add(0i32 as u32) as u64,
                            ),
                        );
                        ffi::vector_push_back_3(
                            this.add(MODEL_VERTICES),
                            view::elements::<4>(morph_model.add(TEMP_MODEL_VERTICES)).get(
                                ((*(view::elements::<4>(morph_model.add(TEMP_MODEL_VERT_INDICES))
                                    .get(i_3 as u64))
                                .cast::<u32>())
                                .wrapping_mul(3i32 as u32))
                                .wrapping_add(1i32 as u32) as u64,
                            ),
                        );
                        ffi::vector_push_back_3(
                            this.add(MODEL_VERTICES),
                            view::elements::<4>(morph_model.add(TEMP_MODEL_VERTICES)).get(
                                ((*(view::elements::<4>(morph_model.add(TEMP_MODEL_VERT_INDICES))
                                    .get(i_3 as u64))
                                .cast::<u32>())
                                .wrapping_mul(3i32 as u32))
                                .wrapping_add(2i32 as u32) as u64,
                            ),
                        );
                    }
                    i_3 = i_3.wrapping_add(1u32);
                }
            }
            {
                let mut i_4: u32 = 0i32 as u32;
                while i_4 < (*base_model.add(TEMP_MODEL_FC).cast::<u32>()).wrapping_mul(3i32 as u32)
                {
                    {
                        ffi::vector_push_back_3(
                            this.add(MODEL_TEX_COORDS),
                            view::elements::<4>(morph_model.add(TEMP_MODEL_TEX_COORDS)).get(
                                ((*(view::elements::<4>(morph_model.add(TEMP_MODEL_TEX_INDICES))
                                    .get(i_4 as u64))
                                .cast::<u32>())
                                .wrapping_mul(2i32 as u32))
                                .wrapping_add(0i32 as u32) as u64,
                            ),
                        );
                        ffi::vector_push_back_3(
                            this.add(MODEL_TEX_COORDS),
                            view::elements::<4>(morph_model.add(TEMP_MODEL_TEX_COORDS)).get(
                                ((*(view::elements::<4>(morph_model.add(TEMP_MODEL_TEX_INDICES))
                                    .get(i_4 as u64))
                                .cast::<u32>())
                                .wrapping_mul(2i32 as u32))
                                .wrapping_add(1i32 as u32) as u64,
                            ),
                        );
                    }
                    i_4 = i_4.wrapping_add(1u32);
                }
            }
            {
                let mut i_5: u32 = 0i32 as u32;
                let len: u32 = view::elements::<4>(this.add(MODEL_VERTICES)).len() as u32;
                while i_5 < len {
                    {
                        {
                            let place =
                                view::elements::<4>(this.add(MODEL_VERTICES)).get(i_5 as u64);
                            *place.cast::<f32>() = *place.cast::<f32>()
                                - *(view::elements::<4>(old_vertices).get(i_5 as u64))
                                    .cast::<f32>();
                        };
                    }
                    i_5 = i_5.wrapping_add(1u32);
                }
            }
            {
                let mut i_6: u32 = 0i32 as u32;
                let len_2: u32 = view::elements::<4>(this.add(MODEL_TEX_COORDS)).len() as u32;
                while i_6 < len_2 {
                    {
                        {
                            let place =
                                view::elements::<4>(this.add(MODEL_TEX_COORDS)).get(i_6 as u64);
                            *place.cast::<f32>() = *place.cast::<f32>()
                                - *(view::elements::<4>(old_tex_coords).get(i_6 as u64))
                                    .cast::<f32>();
                        };
                    }
                    i_6 = i_6.wrapping_add(1u32);
                }
            }
            let cache_file_2: Ptr = {
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::my_fopen(
                    view::characters(tmp_18.create(|dst| {
                        ffi::std_add_3(
                            dst,
                            tmp_17.create(|dst| {
                                ffi::std_add_4(
                                    dst,
                                    tmp_16.create(|dst| {
                                        ffi::get_write_path(dst, modsource);
                                    }),
                                    rel_path,
                                );
                            }),
                            c_text(c".mcache"),
                        );
                    }))
                    .first,
                    c_text(c"wb"),
                )
            };
            if !cache_file_2.is_null() {
                ffi::fwrite(
                    (&raw mut checksum).cast::<u8>(),
                    2u64,
                    1i32 as u64,
                    cache_file_2,
                );
                ffi::fwrite(
                    {
                        static CONSTANT: u16 = 3u16;
                        (&raw const CONSTANT).cast_mut().cast::<u8>()
                    },
                    2u64,
                    1i32 as u64,
                    cache_file_2,
                );
                let mut count_2: u64 =
                    (view::elements::<4>(this.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64);
                ffi::fwrite(
                    (&raw mut count_2).cast::<u8>(),
                    4u64,
                    1i32 as u64,
                    cache_file_2,
                );
                ffi::fwrite(
                    view::elements::<4>(this.add(MODEL_VERTICES)).get(0i32 as u64),
                    4u64,
                    count_2.wrapping_mul(3i32 as u64),
                    cache_file_2,
                );
                ffi::fwrite(
                    view::elements::<4>(this.add(MODEL_TEX_COORDS)).get(0i32 as u64),
                    4u64,
                    count_2.wrapping_mul(2i32 as u64),
                    cache_file_2,
                );
                ffi::fclose(cache_file_2);
            }
        }
    }
}

pub(crate) unsafe fn model_remove_duplicated_verts(this: Ptr) {
    unsafe {
        let field = |offset| view::elements::<4>(this.add(offset)).read_slice::<f32>();
        let normals = if this.add(MODEL_USE_TANGENT).cast::<bool>().read() {
            field(MODEL_NORMALS)
        } else {
            &[]
        };
        let faces = view::elements::<4>(this.add(MODEL_FACES)).write_slice::<u32>();
        if let Some(order) = vertices::collapse(
            field(MODEL_VERTICES),
            normals,
            field(MODEL_TEX_COORDS),
            faces,
        ) {
            view::vector::assign_copy::<4, i32>(this.add(MODEL_PRECOLLAPSE_VERT_REORDER), &order);
            rearrange(this, &order);
        }
    }
}

pub(crate) unsafe fn model_copy_vert_collapse(this: Ptr, source: Ptr) {
    unsafe {
        for offset in [MODEL_PRECOLLAPSE_VERT_REORDER, MODEL_OPTIMIZE_VERT_REORDER] {
            let order = view::elements::<4>(source.add(offset)).read_slice::<i32>();
            if !rearrange(this, order) {
                break;
            }
        }
    }
}

// Keep raw layout knowledge at the model boundary. Both passes operate on
// checked Rust slices and never call back into the engine while borrowed.
pub(crate) unsafe fn model_optimize_triangle_order(this: Ptr) {
    unsafe {
        let vertices = view::elements::<4>(this.add(MODEL_VERTICES)).len() as usize / 3;
        let indices = view::elements::<4>(this.add(MODEL_FACES)).write_slice::<u32>();
        if !order::triangles(indices, vertices) {
            eprintln!("Skipping triangle optimization for invalid model indices");
        }
    }
}

pub(crate) unsafe fn model_optimize_vertex_order(this: Ptr) {
    unsafe {
        let count = view::elements::<4>(this.add(MODEL_VERTICES)).len() as usize / 3;
        let indices = view::elements::<4>(this.add(MODEL_FACES)).write_slice::<u32>();
        if let Some(order) = order::vertices(indices, count) {
            let destination = this.add(MODEL_OPTIMIZE_VERT_REORDER);
            view::vector::assign_copy::<4, i32>(destination, &order);
            rearrange(this, &order);
        }
    }
}

static ERROR_MORE_THAN_ONE_OBJECT: i32 = 1;
