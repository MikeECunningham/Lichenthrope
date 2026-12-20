//! Graphics/terrain from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: terrain.cpp
//      Developer: Wolfire Games LLC
//    Description:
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
#[path = "bindings/terrain.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const TERRAIN_HEIGHTMAP: usize = 0;
const TERRAIN_SHADER: usize = 72;
const TERRAIN_MODEL_ID: usize = 84;
const TERRAIN_TERRAIN_PATCHES: usize = 88;
const TERRAIN_EDGE_TERRAIN_PATCHES: usize = 112;
const TERRAIN_DETAIL_OBJECT_SURFACES: usize = 136;
const TERRAIN_AVERAGE_COLORS: usize = 160;
const TERRAIN_NORMAL_MAP_REF: usize = 208;
const TERRAIN_COLOR_TEXTURE_REF: usize = 224;
const TERRAIN_WEIGHT_PERTURB_REF: usize = 240;
const TERRAIN_BAKED_TEXTURE_REF: usize = 256;
const TERRAIN_BAKED_TEXTURE_ASSET: usize = 264;
const TERRAIN_DETAIL_TEXTURE_REF: usize = 280;
const TERRAIN_DETAIL_NORMAL_TEXTURE_REF: usize = 284;
const TERRAIN_DETAIL_TEXTURE_COLOR: usize = 288;
const TERRAIN_DETAIL_TEXTURE_COLOR_SRGB: usize = 312;
const TERRAIN_DETAIL_TEXTURE_WEIGHTS: usize = 336;
const TERRAIN_DETAIL_TEXTURE_TINT: usize = 352;
const TERRAIN_WEIGHT_BITMAP: usize = 368;
const TERRAIN_COLOR_BITMAP: usize = 384;
const TERRAIN_COLOR_PATH: usize = 400;
const TERRAIN_DETAIL_MAPS_INFO: usize = 432;
const TERRAIN_DETAIL_OBJECT_LAYERS: usize = 456;
const TERRAIN_LEVEL_NAME: usize = 480;
const TERRAIN_WEIGHT_MAP_PATH: usize = 512;
const TERRAIN_MINIMAL: usize = 80;
const TERRAIN_TERRAIN_TEXTURE_SIZE: usize = 544;
const HEIGHTMAP_IMAGE_MODSOURCE: usize = 0;
const TERRAIN_BINS_EDGE: usize = 864;
const TERRAIN_BINS_REGULAR: usize = 0;
const MODEL_VERTICES: usize = 8;
const MODEL_FACES: usize = 200;
const MODEL_TEX_COORDS: usize = 128;
const MODEL_TEX_COORDS2: usize = 152;
const MODEL_FACE_NORMALS: usize = 104;
const MODEL_VBO_ENABLED: usize = 405;
const MODEL_TEXEL_DENSITY: usize = 652;
const MODEL_AVERAGE_TRIANGLE_EDGE_LENGTH: usize = 656;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_DEPTH_WRITE: usize = 3;
const SCENE_LIGHT_POS: usize = 0;
const SCENE_LIGHT_COLOR: usize = 12;
const SCENE_LIGHT_INTENSITY: usize = 24;
const MODEL_VBO_LOADED: usize = 404;
const MODEL_VBO_TEX_COORDS: usize = 488;
const MODEL_VBO_FACES: usize = 548;
const GRAPHICS_CONFIG: usize = 100;
const DETAIL_MAP_INFO_COLORPATH: usize = 0;
const DETAIL_MAP_INFO_NORMALPATH: usize = 32;
const BYTE_COLOR_COLOR: usize = 0;
const VEC3_ENTRIES: usize = 0;
const MODEL_MIN_COORDS: usize = 368;
const MODEL_MAX_COORDS: usize = 380;
const VEC2_ENTRIES: usize = 0;
const DETAIL_MAP_INFO_MATERIALPATH: usize = 64;
const DETAIL_OBJECT_LAYER_OBJ_PATH: usize = 0;
const DETAIL_OBJECT_LAYER_WEIGHT_PATH: usize = 32;
const DETAIL_OBJECT_LAYER_DENSITY: usize = 64;
const DETAIL_OBJECT_LAYER_TINT_WEIGHT: usize = 100;
const DETAIL_OBJECT_SURFACE_TINT_WEIGHT: usize = 1420;
const DETAIL_OBJECT_LAYER_NORMAL_CONFORM: usize = 68;
const DETAIL_OBJECT_LAYER_MIN_EMBED: usize = 72;
const DETAIL_OBJECT_LAYER_MAX_EMBED: usize = 76;
const DETAIL_OBJECT_LAYER_MIN_SCALE: usize = 80;
const DETAIL_OBJECT_LAYER_MAX_SCALE: usize = 84;
const DETAIL_OBJECT_LAYER_VIEW_DIST: usize = 88;
const DETAIL_OBJECT_LAYER_JITTER_DEGREES: usize = 92;
const DETAIL_OBJECT_LAYER_OVERBRIGHT: usize = 96;
const DETAIL_OBJECT_LAYER_COLLISION_TYPE: usize = 104;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const INFO: u32 = 4u32;
const PX_SRGB: u32 = 1u32;
const DOWNSAMPLED: u32 = 1u32;
const K_ANY_PATH: u32 = 31u32;
const K_WRITE_DIR: u32 = 2u32;
const K_ABS_PATH: u32 = 8u32;
const ORIGINAL_RES: u32 = 0u32;
const K_MOD_WRITE_DIRS: u32 = 16u32;

// Terrain::Terrain
pub(crate) unsafe extern "C" fn initialize_terrain_terrain(this: Ptr) {
    unsafe {
        ffi::init_heightmap_image(this.add(TERRAIN_HEIGHTMAP));
        *this.add(TERRAIN_SHADER).cast::<Ptr>() = c_text(c"secondterrain");
        *this.add(TERRAIN_MODEL_ID).cast::<i32>() = 1i32.wrapping_neg();
        ffi::init_list(this.add(TERRAIN_TERRAIN_PATCHES));
        ffi::init_list(this.add(TERRAIN_EDGE_TERRAIN_PATCHES));
        ffi::init_list_2(this.add(TERRAIN_DETAIL_OBJECT_SURFACES));
        ffi::init_set(this.add(TERRAIN_AVERAGE_COLORS));
        ffi::init_asset_ref(this.add(TERRAIN_NORMAL_MAP_REF));
        ffi::init_asset_ref(this.add(TERRAIN_COLOR_TEXTURE_REF));
        ffi::init_asset_ref(this.add(TERRAIN_WEIGHT_PERTURB_REF));
        ffi::init_texture_ref(this.add(TERRAIN_BAKED_TEXTURE_REF));
        ffi::init_asset_ref(this.add(TERRAIN_BAKED_TEXTURE_ASSET));
        ffi::init_texture_ref(this.add(TERRAIN_DETAIL_TEXTURE_REF));
        ffi::init_texture_ref(this.add(TERRAIN_DETAIL_NORMAL_TEXTURE_REF));
        ffi::init_vector(this.add(TERRAIN_DETAIL_TEXTURE_COLOR));
        ffi::init_vector(this.add(TERRAIN_DETAIL_TEXTURE_COLOR_SRGB));
        ffi::init_asset_ref(this.add(TERRAIN_DETAIL_TEXTURE_WEIGHTS));
        ffi::init_asset_ref(this.add(TERRAIN_DETAIL_TEXTURE_TINT));
        ffi::init_asset_ref_2(this.add(TERRAIN_WEIGHT_BITMAP));
        ffi::init_asset_ref_2(this.add(TERRAIN_COLOR_BITMAP));
        ffi::init_basic_string(this.add(TERRAIN_COLOR_PATH));
        ffi::init_vector_2(this.add(TERRAIN_DETAIL_MAPS_INFO));
        ffi::init_vector_3(this.add(TERRAIN_DETAIL_OBJECT_LAYERS));
        ffi::init_basic_string(this.add(TERRAIN_LEVEL_NAME));
        ffi::init_basic_string(this.add(TERRAIN_WEIGHT_MAP_PATH));
    }
}

// Terrain::~Terrain

// Dispose of terrain
pub(crate) unsafe extern "C" fn destroy_terrain_terrain(this: Ptr) {
    use crate::{
        asset::assetref::{self, AverageColor},
        game::terraininfo::storage::{MAPS, OBJECTS},
        graphics::textureref::destroy_texture_ref_texture_ref as texture,
        text,
        view::nodes::{Array, Field, Ordered},
    };
    // Dispose can already have run on a level change. It detaches the live
    // surfaces, but its containers and the other shader inputs still own
    // their storage until the complete destructor runs.
    unsafe {
        ffi::terrain_dispose(this);
        text::destroy(this.add(TERRAIN_WEIGHT_MAP_PATH));
        text::destroy(this.add(TERRAIN_LEVEL_NAME));
        OBJECTS.free(this.add(TERRAIN_DETAIL_OBJECT_LAYERS));
        MAPS.free(this.add(TERRAIN_DETAIL_MAPS_INFO));
        text::destroy(this.add(TERRAIN_COLOR_PATH));
        for offset in [
            TERRAIN_COLOR_BITMAP,
            TERRAIN_WEIGHT_BITMAP,
            TERRAIN_DETAIL_TEXTURE_TINT,
            TERRAIN_DETAIL_TEXTURE_WEIGHTS,
        ] {
            assetref::release(this.add(offset));
        }
        Array::<16>::release(this.add(TERRAIN_DETAIL_TEXTURE_COLOR_SRGB));
        Array::<16>::release(this.add(TERRAIN_DETAIL_TEXTURE_COLOR));
        texture(this.add(TERRAIN_DETAIL_NORMAL_TEXTURE_REF));
        texture(this.add(TERRAIN_DETAIL_TEXTURE_REF));
        assetref::release(this.add(TERRAIN_BAKED_TEXTURE_ASSET));
        texture(this.add(TERRAIN_BAKED_TEXTURE_REF));
        for offset in [
            TERRAIN_WEIGHT_PERTURB_REF,
            TERRAIN_COLOR_TEXTURE_REF,
            TERRAIN_NORMAL_MAP_REF,
        ] {
            assetref::release(this.add(offset));
        }
        Ordered::<AverageColor>::release(this.add(TERRAIN_AVERAGE_COLORS));
        ffi::list_clear_2(this.add(TERRAIN_DETAIL_OBJECT_SURFACES));
        ffi::list_clear(this.add(TERRAIN_EDGE_TERRAIN_PATCHES));
        ffi::list_clear(this.add(TERRAIN_TERRAIN_PATCHES));
        crate::graphics::heightmap::release_image(this.add(TERRAIN_HEIGHTMAP));
    }
}

// ShippedTerrainFile

// Overgrowth Online: a file shipped with the game for a terrain (its normal
// map...), found in the data paths (the game's Data is not under our working
// dir); the relative path when there is none
unsafe fn shipped_terrain_file(output: Ptr, rel: Ptr) -> Ptr {
    unsafe {
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        if ffi::find_file_path(
            view::characters(rel).first,
            abs_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            false,
        ) != 1i32.wrapping_neg()
        {
            ffi::init_basic_string_2(output, abs_path);
            return output;
        }
        ffi::init_basic_string_3(output, rel);
        output
    }
}

// Terrain::Dispose
pub(crate) unsafe extern "C" fn terrain_dispose(this: Ptr) {
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"terrain.cpp", 94)
                .bytes(b"Disposing of terrain")
                .newline();
        }
        ffi::list_clear(this.add(TERRAIN_TERRAIN_PATCHES));
        {
            crate::logging::Line::new(INFO, b"__", b"terrain.cpp", 96)
                .bytes(b"Clearing color path")
                .newline();
        }
        ffi::basic_string_clear(this.add(TERRAIN_COLOR_PATH));
        {
            crate::logging::Line::new(INFO, b"__", b"terrain.cpp", 98)
                .bytes(b"Clearing detail texture ref")
                .newline();
        }
        ffi::texture_ref_clear(this.add(TERRAIN_DETAIL_TEXTURE_REF));
        {
            crate::logging::Line::new(INFO, b"__", b"terrain.cpp", 100)
                .bytes(b"Clearing detail normal texture ref")
                .newline();
        }
        ffi::texture_ref_clear(this.add(TERRAIN_DETAIL_NORMAL_TEXTURE_REF));
        {
            crate::logging::Line::new(INFO, b"__", b"terrain.cpp", 102)
                .bytes(b"Clearing detail texture color")
                .newline();
        }
        ffi::vector_clear(this.add(TERRAIN_DETAIL_TEXTURE_COLOR));
        {
            crate::logging::Line::new(INFO, b"__", b"terrain.cpp", 104)
                .bytes(b"Clearing texture color srgb")
                .newline();
        }
        ffi::vector_clear(this.add(TERRAIN_DETAIL_TEXTURE_COLOR_SRGB));
        {
            crate::logging::Line::new(INFO, b"__", b"terrain.cpp", 106)
                .bytes(b"Clearing detail maps")
                .newline();
        }
        ffi::vector_clear_2(this.add(TERRAIN_DETAIL_MAPS_INFO));
        {
            crate::logging::Line::new(INFO, b"__", b"terrain.cpp", 108)
                .bytes(b"Clearing detail object surfaces")
                .newline();
        }
        {
            let range1: Ptr = this.add(TERRAIN_DETAIL_OBJECT_SURFACES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::list_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::list_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let detail_object_surface: Ptr = ffi::list_iterator_star(begin1);
                    {
                        ffi::delete_detail_object_surface(*detail_object_surface.cast::<Ptr>());
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        ffi::list_clear_2(this.add(TERRAIN_DETAIL_OBJECT_SURFACES));
        ffi::vector_clear_2(this.add(TERRAIN_DETAIL_MAPS_INFO));
        {
            crate::logging::Line::new(INFO, b"__", b"terrain.cpp", 114)
                .bytes(b"Done with Dispose()")
                .newline();
        }
    }
}

// Terrain::GLInit
pub(crate) unsafe extern "C" fn terrain_gl_init(this: Ptr, sky: Ptr) {
    unsafe {
        if *this.add(TERRAIN_MINIMAL).cast::<bool>() {
            return;
        }
        if !(ffi::asset_ref_valid(this.add(TERRAIN_NORMAL_MAP_REF))) {
            // Create lighting textures
            let textures: Ptr = ffi::textures_instance();
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(TERRAIN_BAKED_TEXTURE_REF),
                    tmp.create(|dst| {
                        ffi::textures_make_texture(
                            dst,
                            textures,
                            *this.add(TERRAIN_TERRAIN_TEXTURE_SIZE).cast::<i32>(),
                            *this.add(TERRAIN_TERRAIN_TEXTURE_SIZE).cast::<i32>(),
                            6408i32,
                            6408i32,
                            true,
                        );
                    }),
                );
            }
            ffi::textures_set_texture_name(
                textures,
                this.add(TERRAIN_BAKED_TEXTURE_REF),
                c_text(c"Terrain Baked Texture"),
            );
            // Create skybox without terrain
            ffi::sky_bake_first_pass(sky);
            {
                // Get normal map write path. Overgrowth Online: the game's own (shipped
                // with the level) is in the game's Data, which isn't under our working
                // dir (--game-data): look it up there, or every level got a generated one
                let normal_map_path_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let normal_map_path = {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    normal_map_path_storage.create(|dst| {
                        shipped_terrain_file(
                            dst,
                            tmp_2.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    ffi::heightmap_image_path(this.add(TERRAIN_HEIGHTMAP)),
                                    c_text(c"_normal.png"),
                                );
                            }),
                        );
                    })
                };
                let w_nmp_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let w_nmp = {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    w_nmp_storage.create(|dst| {
                        ffi::std_add_3(
                            dst,
                            tmp_4.create(|dst| {
                                ffi::std_add_2(
                                    dst,
                                    tmp_3.create(|dst| {
                                        ffi::get_write_path(
                                            dst,
                                            this.add(TERRAIN_HEIGHTMAP)
                                                .add(HEIGHTMAP_IMAGE_MODSOURCE),
                                        );
                                    }),
                                    ffi::heightmap_image_path(this.add(TERRAIN_HEIGHTMAP)),
                                );
                            }),
                            c_text(c"_normal.png"),
                        );
                    })
                };
                if ffi::get_date_modified_int64(view::characters(w_nmp).first)
                    >= ffi::get_date_modified_int64(view::characters(normal_map_path).first)
                {
                    ffi::basic_string_assign(normal_map_path, w_nmp);
                }
                // Bake normal map
                let mut test_file: Ptr =
                    ffi::my_fopen(view::characters(normal_map_path).first, c_text(c"rb"));
                if !test_file.is_null() {
                    ffi::fclose(test_file);
                } else {
                    let res_scale: f32 =
                        512.0f32 / (ffi::heightmap_image_width(this.add(TERRAIN_HEIGHTMAP)) as f32);
                    let size: i32 = ffi::heightmap_image_width(this.add(TERRAIN_HEIGHTMAP));
                    let color_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                    let color = color_storage.create(|dst| {
                        ffi::init_vector_4(dst, size.wrapping_mul(size).wrapping_mul(4i32) as u64);
                    });
                    let points_storage = std::pin::pin!(Storage::<60>::new(None));
                    let points = points_storage.create(|dst| crate::math::values::clear::<15>(dst));
                    let normals_storage = std::pin::pin!(Storage::<48>::new(None));
                    let normals =
                        normals_storage.create(|dst| crate::math::values::clear::<12>(dst));
                    let normal_storage = std::pin::pin!(Storage::<12>::new(None));
                    let normal = normal_storage.create(|dst| {
                        (view::Components::<3>::splat(0.0)).store(dst);
                    });
                    {
                        let mut j: i32 = 0i32;
                        while j < size {
                            {
                                {
                                    let mut i: i32 = 0i32;
                                    while i < size {
                                        {
                                            {
                                                let mut k: i32 = 0i32;
                                                while k < 5i32 {
                                                    {
                                                        *((array_element::<12>(
                                                            points, k as isize,
                                                        ))
                                                        .wrapping_offset(
                                                            (0i32 as isize).wrapping_mul(4),
                                                        ))
                                                        .cast::<f32>() = i as f32;
                                                        *((array_element::<12>(
                                                            points, k as isize,
                                                        ))
                                                        .wrapping_offset(
                                                            (2i32 as isize).wrapping_mul(4),
                                                        ))
                                                        .cast::<f32>() = j as f32;
                                                        {
                                                            match k {
                                                                0i32 => {}
                                                                1i32 => {
                                                                    {
                                                                        let place =
                                                                            (array_element::<12>(
                                                                                points, k as isize,
                                                                            ))
                                                                            .wrapping_offset(
                                                                                (2i32 as isize)
                                                                                    .wrapping_mul(
                                                                                        4,
                                                                                    ),
                                                                            );
                                                                        *place.cast::<f32>() =
                                                                            *place.cast::<f32>()
                                                                                - 1.0f32;
                                                                    };
                                                                }
                                                                2i32 => {
                                                                    {
                                                                        let place =
                                                                            (array_element::<12>(
                                                                                points, k as isize,
                                                                            ))
                                                                            .wrapping_offset(
                                                                                (0i32 as isize)
                                                                                    .wrapping_mul(
                                                                                        4,
                                                                                    ),
                                                                            );
                                                                        *place.cast::<f32>() =
                                                                            *place.cast::<f32>()
                                                                                + 1.0f32;
                                                                    };
                                                                }
                                                                3i32 => {
                                                                    {
                                                                        let place =
                                                                            (array_element::<12>(
                                                                                points, k as isize,
                                                                            ))
                                                                            .wrapping_offset(
                                                                                (2i32 as isize)
                                                                                    .wrapping_mul(
                                                                                        4,
                                                                                    ),
                                                                            );
                                                                        *place.cast::<f32>() =
                                                                            *place.cast::<f32>()
                                                                                + 1.0f32;
                                                                    };
                                                                }
                                                                4i32 => {
                                                                    {
                                                                        let place =
                                                                            (array_element::<12>(
                                                                                points, k as isize,
                                                                            ))
                                                                            .wrapping_offset(
                                                                                (0i32 as isize)
                                                                                    .wrapping_mul(
                                                                                        4,
                                                                                    ),
                                                                            );
                                                                        *place.cast::<f32>() =
                                                                            *place.cast::<f32>()
                                                                                - 1.0f32;
                                                                    };
                                                                }
                                                                _ => {}
                                                            }
                                                        }
                                                        *((array_element::<12>(
                                                            points, k as isize,
                                                        ))
                                                        .wrapping_offset(
                                                            (1i32 as isize).wrapping_mul(4),
                                                        ))
                                                        .cast::<f32>() =
                                                            (ffi::heightmap_image_get_height(
                                                                this.add(TERRAIN_HEIGHTMAP),
                                                                *((array_element::<12>(
                                                                    points, k as isize,
                                                                ))
                                                                .wrapping_offset(
                                                                    (0i32 as isize).wrapping_mul(4),
                                                                ))
                                                                .cast::<f32>()
                                                                    as i32,
                                                                *((array_element::<12>(
                                                                    points, k as isize,
                                                                ))
                                                                .wrapping_offset(
                                                                    (2i32 as isize).wrapping_mul(4),
                                                                ))
                                                                .cast::<f32>()
                                                                    as i32,
                                                            ) * *ffi::global_k_vertical_scale()
                                                                .cast::<f32>())
                                                                / res_scale;
                                                    }
                                                    k = k.wrapping_add(1i32);
                                                }
                                            }
                                            {
                                                let mut k_2: i32 = 0i32;
                                                while k_2 < 4i32 {
                                                    {
                                                        {
                                                            let tmp_5 = std::pin::pin!(
                                                                Storage::<12>::new(None)
                                                            );
                                                            let tmp_6 = std::pin::pin!(
                                                                Storage::<12>::new(None)
                                                            );
                                                            let tmp_7 = std::pin::pin!(
                                                                Storage::<12>::new(None)
                                                            );
                                                            let tmp_8 = std::pin::pin!(
                                                                Storage::<12>::new(None)
                                                            );
                                                            let tmp_9 = std::pin::pin!(
                                                                Storage::<12>::new(None)
                                                            );
                                                            view::Components::<3>::load(
                                                                tmp_9.create(|dst|{
                                                                    view::Components::<3>::load(
                                                                        tmp_6.create(|dst|{
                                                                            ffi::normalize(
                                                                                dst,
                                                                                 tmp_5.create(|dst|{
                                                                                    view::Components::<3>::load(
                                                                                        array_element::<12>(
                                                                                            points,
                                                                                             k_2.wrapping_add(1i32).wrapping_rem(4i32).wrapping_add(1i32) as isize
                                                                                        )
                                                                                    ).sub(view::Components::<3>::load(points)).store(dst);
                                                                                })
                                                                            );
                                                                        })
                                                                    ).cross(view::Components::<3>::load(
                                                                        tmp_8.create(|dst|{
                                                                            ffi::normalize(
                                                                                dst,
                                                                                 tmp_7.create(|dst|{
                                                                                    view::Components::<3>::load(array_element::<12>(points, k_2.wrapping_add(1i32) as isize)).sub(view::Components::<3>::load(points)).store(dst);
                                                                                })
                                                                            );
                                                                        })
                                                                    )).store(dst);
                                                                })
                                                            ).store(array_element::<12>(normals, k_2 as isize));
                                                        }
                                                    }
                                                    k_2 = k_2.wrapping_add(1i32);
                                                }
                                            }
                                            {
                                                let tmp_10 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let tmp_11 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let tmp_12 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let tmp_13 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                view::Components::<3>::load(
                                                    tmp_13.create(|dst|{
                                                        ffi::normalize(
                                                            dst,
                                                             tmp_12.create(|dst|{
                                                                view::Components::<3>::load(
                                                                    tmp_11.create(|dst|{
                                                                        view::Components::<3>::load(
                                                                            tmp_10.create(|dst|{
                                                                                view::Components::<3>::load(normals).add(view::Components::<3>::load(normals.wrapping_add(12))).store(dst);
                                                                            })
                                                                        ).add(view::Components::<3>::load(normals.wrapping_add(24))).store(dst);
                                                                    })
                                                                ).add(view::Components::<3>::load(normals.wrapping_add(36))).store(dst);
                                                            })
                                                        );
                                                    })
                                                ).store(normal);
                                            }
                                            *(view::elements::<1>(color).get(
                                                (j.wrapping_mul(size)
                                                    .wrapping_mul(4i32)
                                                    .wrapping_add(i.wrapping_mul(4i32)))
                                                .wrapping_add(0i32)
                                                    as u64,
                                            ))
                                            .cast::<u8>() = (((*(normal.wrapping_offset(
                                                (2i32 as isize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>()
                                                + 1.0f32)
                                                * 0.5f32)
                                                * 255.0f32)
                                                as u8;
                                            *(view::elements::<1>(color).get(
                                                (j.wrapping_mul(size)
                                                    .wrapping_mul(4i32)
                                                    .wrapping_add(i.wrapping_mul(4i32)))
                                                .wrapping_add(1i32)
                                                    as u64,
                                            ))
                                            .cast::<u8>() = (((*(normal.wrapping_offset(
                                                (1i32 as isize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>()
                                                + 1.0f32)
                                                * 0.5f32)
                                                * 255.0f32)
                                                as u8;
                                            *(view::elements::<1>(color).get(
                                                (j.wrapping_mul(size)
                                                    .wrapping_mul(4i32)
                                                    .wrapping_add(i.wrapping_mul(4i32)))
                                                .wrapping_add(2i32)
                                                    as u64,
                                            ))
                                            .cast::<u8>() = (((*(normal.wrapping_offset(
                                                (0i32 as isize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>()
                                                + 1.0f32)
                                                * 0.5f32)
                                                * 255.0f32)
                                                as u8;
                                            *(view::elements::<1>(color).get(
                                                (j.wrapping_mul(size)
                                                    .wrapping_mul(4i32)
                                                    .wrapping_add(i.wrapping_mul(4i32)))
                                                .wrapping_add(3i32)
                                                    as u64,
                                            ))
                                            .cast::<u8>() = 255i32 as u8;
                                        }
                                        i = i.wrapping_add(1i32);
                                    }
                                }
                            }
                            j = j.wrapping_add(1i32);
                        }
                    }
                    ffi::image_export_save_png(
                        view::characters(normal_map_path).first,
                        view::elements::<1>(color).get(0i32 as u64),
                        size as u64,
                        size as u64,
                    );
                }
                {
                    let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_15 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                    ffi::asset_ref_assign(
                        this.add(TERRAIN_NORMAL_MAP_REF),
                        tmp_15.create(|dst| {
                            ffi::asset_manager_load_sync(
                                dst,
                                ffi::engine_get_asset_manager(ffi::engine_instance()),
                                tmp_14.create(|dst| {
                                    ffi::std_add(
                                        dst,
                                        ffi::heightmap_image_path(this.add(TERRAIN_HEIGHTMAP)),
                                        c_text(c"_normal.png"),
                                    );
                                }),
                            );
                        }),
                    );
                }
                // Get lighting texture write path
                let baked_map_path_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let baked_map_path = {
                    let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    baked_map_path_storage.create(|dst| {
                        shipped_terrain_file(
                            dst,
                            tmp_18.create(|dst| {
                                ffi::std_add_3(
                                    dst,
                                    tmp_17.create(|dst| {
                                        ffi::std_add_2(
                                            dst,
                                            tmp_16.create(|dst| {
                                                ffi::std_add(
                                                    dst,
                                                    ffi::heightmap_image_path(
                                                        this.add(TERRAIN_HEIGHTMAP),
                                                    ),
                                                    c_text(c"_"),
                                                );
                                            }),
                                            this.add(TERRAIN_LEVEL_NAME),
                                        );
                                    }),
                                    c_text(c"_baked.png"),
                                );
                            }),
                        );
                    })
                };
                let w_bmp_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let w_bmp = {
                    let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    w_bmp_storage.create(|dst| {
                        ffi::std_add_3(
                            dst,
                            tmp_22.create(|dst| {
                                ffi::std_add_2(
                                    dst,
                                    tmp_21.create(|dst| {
                                        ffi::std_add_3(
                                            dst,
                                            tmp_20.create(|dst| {
                                                ffi::std_add_2(
                                                    dst,
                                                    tmp_19.create(|dst| {
                                                        ffi::get_write_path(
                                                            dst,
                                                            this.add(TERRAIN_HEIGHTMAP)
                                                                .add(HEIGHTMAP_IMAGE_MODSOURCE),
                                                        );
                                                    }),
                                                    ffi::heightmap_image_path(
                                                        this.add(TERRAIN_HEIGHTMAP),
                                                    ),
                                                );
                                            }),
                                            c_text(c"_"),
                                        );
                                    }),
                                    this.add(TERRAIN_LEVEL_NAME),
                                );
                            }),
                            c_text(c"_baked.png"),
                        );
                    })
                };
                if ffi::get_date_modified_int64(view::characters(w_bmp).first)
                    >= ffi::get_date_modified_int64(view::characters(baked_map_path).first)
                {
                    ffi::basic_string_assign(baked_map_path, w_bmp);
                }
                test_file = ffi::my_fopen(view::characters(baked_map_path).first, c_text(c"rb"));
                if !test_file.is_null() {
                    ffi::fclose(test_file);
                    {
                        let tmp_23 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_24 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_25 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_26 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                        ffi::asset_ref_assign(
                            this.add(TERRAIN_BAKED_TEXTURE_ASSET),
                            tmp_26.create(|dst| {
                                ffi::asset_manager_load_sync_2(
                                    dst,
                                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                                    tmp_25.create(|dst| {
                                        ffi::std_add_3(
                                            dst,
                                            tmp_24.create(|dst| {
                                                ffi::std_add_2(
                                                    dst,
                                                    tmp_23.create(|dst| {
                                                        ffi::std_add(
                                                            dst,
                                                            ffi::heightmap_image_path(
                                                                this.add(TERRAIN_HEIGHTMAP),
                                                            ),
                                                            c_text(c"_"),
                                                        );
                                                    }),
                                                    this.add(TERRAIN_LEVEL_NAME),
                                                );
                                            }),
                                            c_text(c"_baked.png"),
                                        );
                                    }),
                                    PX_SRGB,
                                    0i32 as u32,
                                );
                            }),
                        );
                    }
                    {
                        let tmp_27 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::texture_ref_assign(
                            this.add(TERRAIN_BAKED_TEXTURE_REF),
                            tmp_27.create(|dst| {
                                ffi::texture_asset_get_texture_ref(
                                    dst,
                                    ffi::asset_ref_get(this.add(TERRAIN_BAKED_TEXTURE_ASSET)),
                                );
                            }),
                        );
                    }
                } else {
                    {
                        let tmp_28 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::terrain_bake_terrain_texture(
                            this,
                            tmp_28.create(|dst| {
                                ffi::sky_get_specular_cube_map_texture(dst, sky);
                            }),
                        );
                    }
                }
            }
            ffi::sky_bake_second_pass(sky, this.add(TERRAIN_BAKED_TEXTURE_REF));
            ffi::heightmap_image_load_data(
                this.add(TERRAIN_HEIGHTMAP),
                ffi::heightmap_image_path(this.add(TERRAIN_HEIGHTMAP)),
                DOWNSAMPLED,
            );
            {
                let range2: Ptr = this.add(TERRAIN_DETAIL_OBJECT_SURFACES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::list_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::list_end(dst, range2);
                });
                while ffi::std_different(begin2, end2) {
                    {
                        let detail_object_surface: Ptr = ffi::list_iterator_star(begin2);
                        {
                            ffi::detail_object_surface_set_base_textures(
                                *detail_object_surface.cast::<Ptr>(),
                                this.add(TERRAIN_COLOR_TEXTURE_REF),
                                this.add(TERRAIN_NORMAL_MAP_REF),
                            );
                        }
                    }
                    ffi::list_iterator_next(begin2);
                }
            }
        }
    }
}

// (anonymous namespace)::receive_patch
pub(crate) unsafe extern "C" fn anonymous_namespace_receive_patch(
    ctx: Ptr,
    i: u64,
    edge: bool,
    data: Ptr,
    n: u64,
) {
    unsafe {
        let bins: Ptr = ctx;
        ffi::vector_assign(
            array_element::<24>(
                array_element::<144>(
                    if edge {
                        bins.add(TERRAIN_BINS_EDGE)
                    } else {
                        bins.add(TERRAIN_BINS_REGULAR)
                    },
                    i.wrapping_div(6i32 as u64) as isize,
                ),
                i.wrapping_rem(6i32 as u64) as isize,
            ),
            data,
            data.wrapping_offset((n as isize) * 4),
        );
    }
}

// (anonymous namespace)::terrain_height
pub(crate) unsafe extern "C" fn anonymous_namespace_terrain_height(
    ctx: Ptr,
    x: i32,
    z: i32,
) -> f32 {
    unsafe { ffi::heightmap_image_get_height(ctx, x, z) }
}

// (anonymous namespace)::grid_width
pub(crate) unsafe extern "C" fn anonymous_namespace_grid_width(map: Ptr) -> u64 {
    unsafe {
        let size: i32 = ffi::heightmap_image_width(map);
        if (size <= 0i32) || (size > 2147483647i32.wrapping_div(6i32).wrapping_div(size)) {
            return 0i32 as u64;
        }
        size as u64
    }
}

// Terrain::CalculateHighResVertices
pub(crate) unsafe extern "C" fn terrain_calculate_high_res_vertices(this: Ptr, model: Ptr) {
    unsafe {
        let n: u64 = ffi::anonymous_namespace_grid_width(this.add(TERRAIN_HEIGHTMAP));
        ffi::vector_resize(
            model.add(MODEL_VERTICES),
            ((3i32 as u64).wrapping_mul(n)).wrapping_mul(n),
        );
        ffi::lich_terrain_vertices(
            view::elements::<4>(model.add(MODEL_VERTICES)).first,
            n,
            this.add(TERRAIN_HEIGHTMAP),
            crate::graphics::terrain::anonymous_namespace_terrain_height as *const () as Ptr,
        );
    }
}

// Terrain::CalculateHighResFaces
pub(crate) unsafe extern "C" fn terrain_calculate_high_res_faces(this: Ptr, model: Ptr) {
    unsafe {
        let n: u64 = ffi::anonymous_namespace_grid_width(this.add(TERRAIN_HEIGHTMAP));
        ffi::vector_resize_2(
            model.add(MODEL_FACES),
            if n > (0i32 as u64) {
                ((6i32 as u64).wrapping_mul(n.wrapping_sub(1i32 as u64)))
                    .wrapping_mul(n.wrapping_sub(1i32 as u64))
            } else {
                0i32 as u64
            },
        );
        ffi::lich_terrain_faces(view::elements::<4>(model.add(MODEL_FACES)).first, n);
    }
}

// TextureTerrainModel
pub(crate) unsafe extern "C" fn texture_terrain_model(model: Ptr, size: f32) {
    unsafe {
        ffi::vector_resize(
            model.add(MODEL_TEX_COORDS),
            view::elements::<4>(model.add(MODEL_VERTICES)).len(),
        );
        ffi::vector_resize(
            model.add(MODEL_TEX_COORDS2),
            view::elements::<4>(model.add(MODEL_VERTICES)).len(),
        );
        ffi::lich_terrain_texture(
            view::elements::<4>(model.add(MODEL_VERTICES)).first,
            (view::elements::<4>(model.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64),
            size,
            view::elements::<4>(model.add(MODEL_TEX_COORDS)).first,
            view::elements::<4>(model.add(MODEL_TEX_COORDS2)).first,
        );
    }
}

// RemoveDoubledTriangles
pub(crate) unsafe extern "C" fn remove_doubled_triangles(m: Ptr) {
    unsafe {
        ffi::lich_terrain_doubles(
            view::elements::<4>(m.add(MODEL_FACES)).first,
            (view::elements::<4>(m.add(MODEL_FACES)).len()).wrapping_div(3i32 as u64),
            view::elements::<12>(m.add(MODEL_FACE_NORMALS)).first,
            view::elements::<12>(m.add(MODEL_FACE_NORMALS)).len(),
        );
    }
}

// Terrain::LoadCachedSimplifiedTerrain
pub(crate) unsafe extern "C" fn terrain_load_cached_simplified_terrain(this: Ptr) -> bool {
    unsafe {
        let mut success: bool = false;
        let _rewrite_cache: bool = false;
        let cache_rel_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let cache_rel_path = cache_rel_path_storage.zeroed();
        ffi::format_string(
            cache_rel_path,
            2048i32,
            c_text(c"%s.cache"),
            view::characters(ffi::heightmap_image_path(this.add(TERRAIN_HEIGHTMAP))).first,
        );
        let uv2_rel_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let uv2_rel_path = uv2_rel_path_storage.zeroed();
        ffi::format_string(
            uv2_rel_path,
            2048i32,
            c_text(c"%s.obj_UV2"),
            view::characters(ffi::heightmap_image_path(this.add(TERRAIN_HEIGHTMAP))).first,
        );
        let abs_uv2_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_uv2_path = abs_uv2_path_storage.zeroed();
        let mut uv2_checksum: u16 = 0i32 as u16;
        if ffi::find_file_path_2(
            uv2_rel_path,
            abs_uv2_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            false,
            NULL,
        ) == 0i32
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                uv2_checksum = ffi::checksum(tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, abs_uv2_path);
                }));
            }
        }
        let k_max_paths: i32 = 5i32;
        let abs_cache_paths_storage = std::pin::pin!(Storage::<10240>::new(None));
        let abs_cache_paths = abs_cache_paths_storage.zeroed();
        let num_paths_found: i32 = ffi::find_file_paths(
            cache_rel_path,
            abs_cache_paths,
            2048i32,
            k_max_paths,
            K_ANY_PATH as i32,
            true,
            NULL,
            NULL,
        );
        if num_paths_found > 0i32 {
            {
                let mut path_index: i32 = 0i32;
                'cycle_1: while path_index < num_paths_found {
                    {
                        let curr_path: Ptr = array_element::<1>(
                            abs_cache_paths,
                            2048i32.wrapping_mul(path_index) as isize,
                        );
                        let cache_file: Ptr = ffi::my_fopen(curr_path, c_text(c"rb"));
                        if !cache_file.is_null() {
                            let mut version: u16 = 0u16;
                            ffi::fread(
                                (&raw mut version).cast::<u8>(),
                                2u64,
                                1i32 as u64,
                                cache_file,
                            );
                            if (version as i32) == (27u16 as i32) {
                                let mut checksum: u16 = 0i32 as u16;
                                ffi::fread(
                                    (&raw mut checksum).cast::<u8>(),
                                    2u64,
                                    1i32 as u64,
                                    cache_file,
                                );
                                if (checksum as i32)
                                    == (ffi::heightmap_image_checksum(this.add(TERRAIN_HEIGHTMAP))
                                        as i32)
                                {
                                    let mut uv2_checksum_read: u16 = 0i32 as u16;
                                    ffi::fread(
                                        (&raw mut uv2_checksum_read).cast::<u8>(),
                                        2u64,
                                        1i32 as u64,
                                        cache_file,
                                    );
                                    if (uv2_checksum_read as i32) == (uv2_checksum as i32) {
                                        {
                                            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::add_loading_text(tmp_2.create(|dst| {
                                                ffi::init_basic_string_2(
                                                    dst,
                                                    c_text(c"Loading cached terrain..."),
                                                );
                                            }));
                                        }
                                        if *this.add(TERRAIN_MODEL_ID).cast::<i32>()
                                            == 1i32.wrapping_neg()
                                        {
                                            *this.add(TERRAIN_MODEL_ID).cast::<i32>() =
                                                ffi::models_add_model(ffi::models_instance());
                                        }
                                        let terrain_simplified_model: Ptr = ffi::models_get_model(
                                            ffi::models_instance(),
                                            *this.add(TERRAIN_MODEL_ID).cast::<i32>(),
                                        );
                                        ffi::model_dispose(terrain_simplified_model);
                                        ffi::model_read_from_file(
                                            terrain_simplified_model,
                                            cache_file,
                                        );
                                        ffi::model_calc_bounding_box(terrain_simplified_model);
                                        ffi::model_calc_bounding_sphere(terrain_simplified_model);
                                        *terrain_simplified_model
                                            .add(MODEL_VBO_ENABLED)
                                            .cast::<bool>() = true;
                                        success = true;
                                        {
                                            crate::logging::Line::new(
                                                INFO,
                                                b"__",
                                                b"terrain.cpp",
                                                328,
                                            )
                                            .bytes(b"Loaded cached terrain: \x22")
                                            .c_string(cache_rel_path)
                                            .bytes(b"\x22")
                                            .newline();
                                        }
                                    }
                                }
                            }
                            ffi::fclose(cache_file);
                        }
                        if success {
                            break 'cycle_1;
                        }
                    }
                    path_index = path_index.wrapping_add(1i32);
                }
            }
        }
        success
    }
}

// Terrain::CalculateSimplifiedTerrain
pub(crate) unsafe extern "C" fn terrain_calculate_simplified_terrain(this: Ptr) {
    unsafe {
        if *this.add(TERRAIN_MODEL_ID).cast::<i32>() == 1i32.wrapping_neg() {
            *this.add(TERRAIN_MODEL_ID).cast::<i32>() =
                ffi::models_add_model(ffi::models_instance());
        }
        let terrain_simplified_model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(TERRAIN_MODEL_ID).cast::<i32>(),
        );
        ffi::terrain_calculate_high_res_vertices(this, terrain_simplified_model);
        ffi::terrain_calculate_high_res_faces(this, terrain_simplified_model);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::add_loading_text(
                tmp.create(|dst|{
                    ffi::init_basic_string_2(
                        dst,
                         c_text(
                            c"Simplifying terrain. If it gets stuck, start without debugger (ctrl-F5 in MSVC)."
                        )
                    );
                })
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::simplify_model(
                tmp_2.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"Data/Temp/terrain"));
                }),
                terrain_simplified_model,
                70000i32,
            );
        }
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        if ffi::find_file_path_3(
            c_text(c"Data/Temp/terrainlow.obj"),
            abs_path,
            2048i32,
            K_WRITE_DIR as i32,
        ) == 1i32.wrapping_neg()
        {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"Could not find: Data/Temp/terrainlow.obj"),
            );
        }
        {
            crate::logging::Line::new(INFO, b"__", b"terrain.cpp", 389)
                .bytes(b"Loading terrain hard coded model: ")
                .c_string(abs_path)
                .newline();
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::model_load_obj(
                terrain_simplified_model,
                tmp_4.create(|dst| {
                    ffi::init_basic_string_2(dst, abs_path);
                }),
                0i32 as i8,
                tmp_5.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c""));
                }),
                K_ABS_PATH,
            );
        }
        ffi::remove_doubled_triangles(terrain_simplified_model);
        ffi::texture_terrain_model(
            terrain_simplified_model,
            ffi::heightmap_image_width(this.add(TERRAIN_HEIGHTMAP)) as f32,
        );
        let mut index: i32 = 1i32;
        {
            let mut i: i32 = 0i32;
            let len: i32 = (view::elements::<4>(terrain_simplified_model.add(MODEL_VERTICES)).len())
                .wrapping_div(3i32 as u64) as i32;
            while i < len {
                {
                    {
                        let place =
                            view::elements::<4>(terrain_simplified_model.add(MODEL_VERTICES))
                                .get(index as u64);
                        *place.cast::<f32>() =
                            *place.cast::<f32>() - *ffi::global_k_height_map_height().cast::<f32>();
                    };
                    index = index.wrapping_add(3i32);
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::add_loading_text(tmp_6.create(|dst| {
                ffi::init_basic_string_2(dst, c_text(c"Calculating terrain normals..."));
            }));
        }
        ffi::model_calc_normals(terrain_simplified_model);
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::add_loading_text(tmp_7.create(|dst| {
                ffi::init_basic_string_2(dst, c_text(c"Calculating terrain tangents..."));
            }));
        }
        ffi::model_calc_tangents(terrain_simplified_model);
        ffi::model_calc_bounding_box(terrain_simplified_model);
        ffi::model_calc_bounding_sphere(terrain_simplified_model);
        ffi::model_calc_texel_density(terrain_simplified_model);
        ffi::model_calc_average_triangle_edge(terrain_simplified_model);
        let uv2_rel_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let uv2_rel_path = uv2_rel_path_storage.zeroed();
        ffi::format_string(
            uv2_rel_path,
            2048i32,
            c_text(c"%s.obj_UV2"),
            view::characters(ffi::heightmap_image_path(this.add(TERRAIN_HEIGHTMAP))).first,
        );
        let abs_uv2_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_uv2_path = abs_uv2_path_storage.zeroed();
        let mut uv2_checksum: u16 = 0i32 as u16;
        if ffi::find_file_path_2(
            uv2_rel_path,
            abs_uv2_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            false,
            NULL,
        ) == 0i32
        {
            {
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                uv2_checksum = ffi::checksum(tmp_8.create(|dst| {
                    ffi::init_basic_string_2(dst, abs_uv2_path);
                }));
            }
            let temp_2_storage = std::pin::pin!(Storage::<704>::new(Some(ffi::drop_model)));
            let temp_2 = temp_2_storage.create(|dst| {
                ffi::init_model(dst);
            });
            {
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::model_simple_load_triangle_cut_obj(
                    temp_2,
                    tmp_9.create(|dst| {
                        ffi::init_basic_string_2(dst, abs_uv2_path);
                    }),
                );
            }
            ffi::copy_tex_coords2(terrain_simplified_model, temp_2);
            {
                let range2: Ptr = terrain_simplified_model.add(MODEL_TEX_COORDS2);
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
                        let i_2: Ptr = view::cursor(begin2);
                        {
                            {
                                let place = i_2;
                                *place.cast::<f32>() = *place.cast::<f32>() * 2048.0f32;
                            };
                        }
                    }
                    view::advance_cursor(begin2, 4);
                }
            }
        }
        let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            path_storage.create(|dst| {
                ffi::std_add_3(
                    dst,
                    tmp_11.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_10.create(|dst| {
                                ffi::get_write_path(
                                    dst,
                                    this.add(TERRAIN_HEIGHTMAP).add(HEIGHTMAP_IMAGE_MODSOURCE),
                                );
                            }),
                            ffi::heightmap_image_path(this.add(TERRAIN_HEIGHTMAP)),
                        );
                    }),
                    c_text(c".cache"),
                );
            })
        };
        let cache_file: Ptr = ffi::my_fopen(view::characters(path).first, c_text(c"wb"));
        if !cache_file.is_null() {
            {
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::add_loading_text(tmp_12.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"Writing terrain cache file..."));
                }));
            }
            ffi::fwrite(
                {
                    static CONSTANT: u16 = 27u16;
                    (&raw const CONSTANT).cast_mut().cast::<u8>()
                },
                2u64,
                1i32 as u64,
                cache_file,
            );
            let mut checksum: u16 = ffi::heightmap_image_checksum(this.add(TERRAIN_HEIGHTMAP));
            ffi::fwrite(
                (&raw mut checksum).cast::<u8>(),
                2u64,
                1i32 as u64,
                cache_file,
            );
            ffi::fwrite(
                (&raw mut uv2_checksum).cast::<u8>(),
                2u64,
                1i32 as u64,
                cache_file,
            );
            let terrain_simplified_model_2: Ptr = ffi::models_get_model(
                ffi::models_instance(),
                *this.add(TERRAIN_MODEL_ID).cast::<i32>(),
            );
            ffi::model_write_to_file(terrain_simplified_model_2, cache_file);
            ffi::fclose(cache_file);
        }
        {
            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::model_save_obj(
                terrain_simplified_model,
                tmp_13.create(|dst| {
                    ffi::std_add(
                        dst,
                        ffi::heightmap_image_path(this.add(TERRAIN_HEIGHTMAP)),
                        c_text(c".obj"),
                    );
                }),
            );
        }
        *terrain_simplified_model
            .add(MODEL_VBO_ENABLED)
            .cast::<bool>() = true;
    }
}

// Terrain::CalculateMinimalTerrain
pub(crate) unsafe extern "C" fn terrain_calculate_minimal_terrain(this: Ptr) {
    unsafe {
        if *this.add(TERRAIN_MODEL_ID).cast::<i32>() == 1i32.wrapping_neg() {
            *this.add(TERRAIN_MODEL_ID).cast::<i32>() =
                ffi::models_add_model(ffi::models_instance());
        }
        let terrain_minimal_model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(TERRAIN_MODEL_ID).cast::<i32>(),
        );
        ffi::terrain_calculate_high_res_vertices(this, terrain_minimal_model);
        ffi::terrain_calculate_high_res_faces(this, terrain_minimal_model);
        ffi::texture_terrain_model(
            terrain_minimal_model,
            ffi::heightmap_image_width(this.add(TERRAIN_HEIGHTMAP)) as f32,
        );
        let mut index: i32 = 1i32;
        {
            let mut i: i32 = 0i32;
            let len: i32 = (view::elements::<4>(terrain_minimal_model.add(MODEL_VERTICES)).len())
                .wrapping_div(3i32 as u64) as i32;
            while i < len {
                {
                    {
                        let place = view::elements::<4>(terrain_minimal_model.add(MODEL_VERTICES))
                            .get(index as u64);
                        *place.cast::<f32>() =
                            *place.cast::<f32>() - *ffi::global_k_height_map_height().cast::<f32>();
                    };
                    index = index.wrapping_add(3i32);
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::model_calc_normals(terrain_minimal_model);
        ffi::model_calc_tangents(terrain_minimal_model);
        ffi::model_calc_bounding_box(terrain_minimal_model);
        ffi::model_calc_bounding_sphere(terrain_minimal_model);
        *terrain_minimal_model.add(MODEL_TEXEL_DENSITY).cast::<f32>() = 0.0f32;
        *terrain_minimal_model
            .add(MODEL_AVERAGE_TRIANGLE_EDGE_LENGTH)
            .cast::<f32>() = 0.0f32;
        *terrain_minimal_model.add(MODEL_VBO_ENABLED).cast::<bool>() = true;
    }
}

// Terrain::GetModel
pub(crate) unsafe extern "C" fn terrain_get_model(this: Ptr) -> Ptr {
    unsafe {
        let terrain_simplified_model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(TERRAIN_MODEL_ID).cast::<i32>(),
        );
        terrain_simplified_model
    }
}

// Terrain::BakeTerrainTexture
pub(crate) unsafe extern "C" fn terrain_bake_terrain_texture(this: Ptr, light_cube: Ptr) {
    unsafe {
        if *this.add(TERRAIN_MINIMAL).cast::<bool>() {
            return;
        }
        let shaders: Ptr = ffi::shaders_instance();
        let textures: Ptr = ffi::textures_instance();
        let graphics: Ptr = ffi::graphics_instance();
        let terrain_simplified_model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(TERRAIN_MODEL_ID).cast::<i32>(),
        );
        if !(ffi::textures_is_renderable(textures, this.add(TERRAIN_BAKED_TEXTURE_REF))) {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(TERRAIN_BAKED_TEXTURE_REF),
                    tmp.create(|dst| {
                        ffi::textures_make_texture(
                            dst,
                            textures,
                            *this.add(TERRAIN_TERRAIN_TEXTURE_SIZE).cast::<i32>(),
                            *this.add(TERRAIN_TERRAIN_TEXTURE_SIZE).cast::<i32>(),
                            6408i32,
                            6408i32,
                            true,
                        );
                    }),
                );
            }
            ffi::textures_set_texture_name(
                textures,
                this.add(TERRAIN_BAKED_TEXTURE_REF),
                c_text(c"Terrain Baked Texture"),
            );
        }
        ffi::graphics_push_render_target(graphics);
        {
            let tmp_2 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::graphics_bind_render_target(
                graphics,
                tmp_2.create(|dst| {
                    ffi::init_texture_ref_2(dst, this.add(TERRAIN_BAKED_TEXTURE_REF));
                }),
            );
        }
        ffi::graphics_push_viewport(graphics);
        ffi::graphics_set_viewport(
            graphics,
            0i32,
            0i32,
            *this.add(TERRAIN_TERRAIN_TEXTURE_SIZE).cast::<i32>(),
            *this.add(TERRAIN_TERRAIN_TEXTURE_SIZE).cast::<i32>(),
        );
        let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
        let gl_state = gl_state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        *gl_state.add(GL_STATE_BLEND).cast::<bool>() = false;
        *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
        *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = false;
        *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
        ffi::graphics_set_gl_state(graphics, gl_state);
        {
            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
            ffi::graphics_set_clear_color(
                graphics,
                tmp_3.create(|dst| {
                    (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 0.0f32])).store(dst);
                }),
            );
        }
        ffi::graphics_clear_color_only(graphics);
        let prepare_shader_id: i32 = {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_program(
                shaders,
                tmp_4.create(|dst| {
                    ffi::init_basic_string_2(dst, *this.add(TERRAIN_SHADER).cast::<Ptr>());
                }),
            )
        };
        ffi::shaders_set_program(shaders, prepare_shader_id);
        let light_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let light_pos = light_pos_storage.create(|dst| {
            copy_bytes(
                (*ffi::global_primary_light().cast::<Ptr>()).add(SCENE_LIGHT_POS),
                dst,
                12,
            );
        });
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_5.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"light_pos"));
                }),
                light_pos,
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
            ffi::shaders_set_uniform_vec4(
                shaders,
                tmp_6.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"primary_light_color"));
                }),
                tmp_7.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(
                            (*ffi::global_primary_light().cast::<Ptr>()).add(SCENE_LIGHT_COLOR),
                        )
                        .0;
                        view::Components::<4>([
                            v[0],
                            v[1],
                            v[2],
                            *((*ffi::global_primary_light().cast::<Ptr>())
                                .add(SCENE_LIGHT_INTENSITY))
                            .cast::<f32>(),
                        ])
                    })
                    .store(dst);
                }),
            );
        }
        ffi::textures_bind_texture(textures, this.add(TERRAIN_COLOR_TEXTURE_REF), 0i32);
        ffi::textures_bind_texture_2(textures, light_cube, 3i32);
        ffi::textures_bind_texture(textures, this.add(TERRAIN_NORMAL_MAP_REF), 4i32);
        {
            if !(*terrain_simplified_model
                .add(MODEL_VBO_LOADED)
                .cast::<bool>())
            {
                ffi::model_create_vbo(terrain_simplified_model);
            }
            // Overgrowth Online (GL 4.6 stage 2.4): uv only
            static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
            let layout = ONCE_LAYOUT.get(|dst| {
                ffi::init_vertex_layout(dst);
            });
            if ffi::vertex_layout_count(layout) == 0i32 {
                ffi::vertex_layout_add(layout, c_text(c"uv"), 0i32 as u32, 2i32);
            }
            let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
            let vbos = vbos_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<Ptr>() = terrain_simplified_model.add(MODEL_VBO_TEX_COORDS);
                };
            });
            ffi::graphics_begin_vertex_layout(
                graphics,
                layout,
                prepare_shader_id,
                vbos,
                ffi::vbo_container_id(terrain_simplified_model.add(MODEL_VBO_FACES)),
            );
            ffi::graphics_draw_elements(
                graphics,
                4i32 as u32,
                view::elements::<4>(terrain_simplified_model.add(MODEL_FACES)).len() as u32,
                5125i32 as u32,
                NULL,
            );
            ffi::graphics_end_vertex_layout(graphics);
            ffi::graphics_reset_vertex_attrib_arrays(graphics);
            ffi::graphics_bind_array_vbo(graphics, 0i32);
            ffi::graphics_bind_element_vbo(graphics, 0i32);
        }
        ffi::graphics_pop_viewport(graphics);
        ffi::graphics_pop_render_target(graphics);
        ffi::textures_generate_mipmap(
            ffi::textures_instance(),
            this.add(TERRAIN_BAKED_TEXTURE_REF),
        );
    }
}

// Terrain::Load

// Load terrain
pub(crate) unsafe extern "C" fn terrain_load(this: Ptr, name: Ptr, model_override: Ptr) {
    unsafe {
        *this.add(TERRAIN_MINIMAL).cast::<bool>() = false;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::heightmap_image_load_data(
                this.add(TERRAIN_HEIGHTMAP),
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, name);
                }),
                DOWNSAMPLED,
            );
        }
        {
            crate::logging::Line::new(INFO, b"__", b"terrain.cpp", 551)
                .bytes(b"Loading terrain \x22")
                .c_string(name)
                .bytes(b"\x22")
                .newline();
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::add_loading_text(tmp_3.create(|dst| {
                ffi::init_basic_string_2(dst, c_text(c"Checking for terrain cache file..."));
            }));
        }
        if !ffi::terrain_load_cached_simplified_terrain(this) {
            {
                crate::logging::Line::new(INFO, b"__", b"terrain.cpp", 555)
                    .bytes(b"Failed to load cached terrain, calculating a simplified terrain")
                    .newline();
            }
            ffi::terrain_calculate_simplified_terrain(this);
        }
        if !view::characters(model_override).is_empty() {
            let terrain_simplified_model: Ptr = ffi::models_get_model(
                ffi::models_instance(),
                *this.add(TERRAIN_MODEL_ID).cast::<i32>(),
            );
            ffi::model_load_obj_2(terrain_simplified_model, model_override, 0i32 as i8);
            {
                let range2: Ptr = terrain_simplified_model.add(MODEL_TEX_COORDS2);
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
                        let i: Ptr = view::cursor(begin2);
                        {
                            {
                                let place = i;
                                *place.cast::<f32>() = *place.cast::<f32>() * 2048.0f32;
                            };
                        }
                    }
                    view::advance_cursor(begin2, 4);
                }
            }
        }
        {
            crate::logging::Line::new(INFO, b"__", b"terrain.cpp", 567)
                .bytes(b"*****************")
                .newline();
        }
        ffi::terrain_calculate_patches(this);
        ffi::heightmap_image_load_data(
            this.add(TERRAIN_HEIGHTMAP),
            ffi::heightmap_image_path(this.add(TERRAIN_HEIGHTMAP)),
            ORIGINAL_RES,
        );
        *this.add(TERRAIN_TERRAIN_TEXTURE_SIZE).cast::<i32>() = (ffi::heightmap_image_width(
            this.add(TERRAIN_HEIGHTMAP),
        ))
        .wrapping_div(ffi::graphics_config_texture_reduction_factor(
            ffi::graphics_instance().add(GRAPHICS_CONFIG),
        ));
    }
}

// Terrain::LoadMinimal
pub(crate) unsafe extern "C" fn terrain_load_minimal(this: Ptr, name: Ptr, _model_override: Ptr) {
    unsafe {
        *this.add(TERRAIN_MINIMAL).cast::<bool>() = true;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::heightmap_image_load_data(
                this.add(TERRAIN_HEIGHTMAP),
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, name);
                }),
                DOWNSAMPLED,
            );
        }
        ffi::terrain_calculate_minimal_terrain(this);
        ffi::terrain_calculate_patches(this);
        *this.add(TERRAIN_TERRAIN_TEXTURE_SIZE).cast::<i32>() = (ffi::heightmap_image_width(
            this.add(TERRAIN_HEIGHTMAP),
        ))
        .wrapping_div(ffi::graphics_config_texture_reduction_factor(
            ffi::graphics_instance().add(GRAPHICS_CONFIG),
        ));
    }
}

// Terrain::GetShaderNames
pub(crate) unsafe extern "C" fn terrain_get_shader_names(this: Ptr, preload_shaders: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at(
                preload_shaders,
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, *this.add(TERRAIN_SHADER).cast::<Ptr>());
                }),
            ))
            .cast::<i32>() = 0i32;
        }
    }
}

// Terrain::CalcDetailTextures
pub(crate) unsafe extern "C" fn terrain_calc_detail_textures(this: Ptr) {
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"terrain.cpp", 589)
                .bytes(b"Calculating detail textures.")
                .newline();
        }
        let num_colors: u32 = view::elements::<96>(this.add(TERRAIN_DETAIL_MAPS_INFO)).len() as u32;
        ffi::textures_set_wrap(ffi::textures_instance(), 10497i32 as u32, 10497i32 as u32);
        {
            let tmp_2 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(TERRAIN_DETAIL_TEXTURE_REF),
                tmp_2.create(|dst| {
                    ffi::textures_make_array_texture(
                        dst,
                        ffi::textures_instance(),
                        num_colors,
                        PX_SRGB as u8,
                    );
                }),
            );
        }
        ffi::textures_set_texture_name(
            ffi::textures_instance(),
            this.add(TERRAIN_DETAIL_TEXTURE_REF),
            c_text(c"Terrain Detail Texture Array - Color"),
        );
        ffi::vector_resize_3(this.add(TERRAIN_DETAIL_TEXTURE_COLOR), num_colors as u64);
        ffi::vector_resize_3(
            this.add(TERRAIN_DETAIL_TEXTURE_COLOR_SRGB),
            num_colors as u64,
        );
        {
            let tmp_3 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(TERRAIN_DETAIL_NORMAL_TEXTURE_REF),
                tmp_3.create(|dst| {
                    ffi::textures_make_array_texture_2(dst, ffi::textures_instance(), num_colors);
                }),
            );
        }
        ffi::textures_set_texture_name(
            ffi::textures_instance(),
            this.add(TERRAIN_DETAIL_NORMAL_TEXTURE_REF),
            c_text(c"Terrain Detail Texture Array - Normals"),
        );
        ffi::textures_set_wrap(ffi::textures_instance(), 10497i32 as u32, 10497i32 as u32);
        // Decode the palette once. Keep both shader representations, including
        // the source alpha, even when a weight map was supplied by the map.
        let mut palette = Vec::with_capacity(num_colors as usize);
        for layer in 0..num_colors {
            let i = u64::from(layer);
            let detail = view::elements::<96>(this.add(TERRAIN_DETAIL_MAPS_INFO)).get(i);
            let color_path = detail.add(DETAIL_MAP_INFO_COLORPATH);
            ffi::textures_load_array_slice(
                ffi::textures_instance(),
                this.add(TERRAIN_DETAIL_TEXTURE_REF),
                layer,
                color_path,
            );
            ffi::textures_load_array_slice(
                ffi::textures_instance(),
                this.add(TERRAIN_DETAIL_NORMAL_TEXTURE_REF),
                layer,
                detail.add(DETAIL_MAP_INFO_NORMALPATH),
            );

            let storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
            let asset = storage.create(|dst| {
                ffi::asset_manager_load_sync_3(
                    dst,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    color_path,
                );
            });
            let result = std::pin::pin!(Storage::<16>::new(None));
            result.create(|dst| {
                ffi::set_insert(dst, this.add(TERRAIN_AVERAGE_COLORS), asset);
            });
            let color =
                view::Components::<4>::load(ffi::average_color_color(ffi::asset_ref_get_2(asset)));
            let [r, g, b, _] = color.0;
            palette.push(crate::images::colour::hsv_bytes(
                [r, g, b].map(|v| (v * 255.) as i32 as u8),
            ));
            color.store(view::elements::<16>(this.add(TERRAIN_DETAIL_TEXTURE_COLOR)).get(i));
            color
                .zip(view::Components::splat(2.2), f32::powf)
                .store(view::elements::<16>(this.add(TERRAIN_DETAIL_TEXTURE_COLOR_SRGB)).get(i));
        }
        let abs_weight_map_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_weight_map_path = abs_weight_map_path_storage.zeroed();
        let mut found_weight_path: bool = false;
        if !(view::characters(this.add(TERRAIN_WEIGHT_MAP_PATH)).is_empty()) {
            found_weight_path = ffi::find_file_path(
                view::characters(this.add(TERRAIN_WEIGHT_MAP_PATH)).first,
                abs_weight_map_path,
                2048i32,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
                false,
            ) != 1i32.wrapping_neg();
        }
        if found_weight_path {
            {
                let tmp_5 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_ref_assign(
                    this.add(TERRAIN_DETAIL_TEXTURE_WEIGHTS),
                    tmp_5.create(|dst| {
                        ffi::asset_manager_load_sync(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            this.add(TERRAIN_WEIGHT_MAP_PATH),
                        );
                    }),
                );
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
                ffi::asset_ref_assign_2(
                    this.add(TERRAIN_WEIGHT_BITMAP),
                    tmp_6.create(|dst| {
                        ffi::asset_manager_load_sync_4(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            this.add(TERRAIN_WEIGHT_MAP_PATH),
                        );
                    }),
                );
            }
            return;
        }
        let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            path_storage.create(|dst| {
                ffi::std_add_3(
                    dst,
                    tmp_8.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_7.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    ffi::heightmap_image_path(this.add(TERRAIN_HEIGHTMAP)),
                                    c_text(c"_"),
                                );
                            }),
                            this.add(TERRAIN_LEVEL_NAME),
                        );
                    }),
                    c_text(c"_weights.png"),
                );
            })
        };
        found_weight_path = ffi::find_image_path(
            view::characters(path).first,
            abs_weight_map_path,
            2048i32,
            (((K_DATA_PATHS as i32) | (K_MOD_PATHS as i32)) | (K_WRITE_DIR as i32))
                | (K_MOD_WRITE_DIRS as i32),
            false,
        ) != 1i32.wrapping_neg();
        if found_weight_path {
            {
                let tmp_9 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_ref_assign(
                    this.add(TERRAIN_DETAIL_TEXTURE_WEIGHTS),
                    tmp_9.create(|dst| {
                        ffi::asset_manager_load_sync(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            path,
                        );
                    }),
                );
            }
            {
                let tmp_10 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
                ffi::asset_ref_assign_2(
                    this.add(TERRAIN_WEIGHT_BITMAP),
                    tmp_10.create(|dst| {
                        ffi::asset_manager_load_sync_4(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            path,
                        );
                    }),
                );
            }
        } else {
            {
                crate::logging::Line::new(INFO, b"__", b"terrain.cpp", 642)
                    .bytes(b"Calculating detail texture weights")
                    .newline();
            }
            // Load terrain color map
            let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
            let abs_path = abs_path_storage.zeroed();
            if ffi::find_file_path_3(
                view::characters(this.add(TERRAIN_COLOR_PATH)).first,
                abs_path,
                2048i32,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            ) == 1i32.wrapping_neg()
            {
                // Fall back on finding the .dds if the raw is missing.
                if ffi::find_image_path_2(
                    view::characters(this.add(TERRAIN_COLOR_PATH)).first,
                    abs_path,
                    2048i32,
                    (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
                ) == 1i32.wrapping_neg()
                {
                    ffi::fatal_error_2(
                        c_text(c"Error"),
                        c_text(c"Could not find color path: %s"),
                        view::characters(this.add(TERRAIN_COLOR_PATH)).first,
                    );
                }
            }
            use crate::images::{colour, raster, texture_data::surface::Texture};
            let path_name = raster::filename(abs_path);
            let decoded = Texture::load(path_name).and_then(|t| {
                let size = t.plane(0, 0).ok_or(std::io::ErrorKind::InvalidData)?.size;
                Ok((size, t.bgra()?))
            });
            let (size, mut image_data) = match decoded {
                Ok(image) => image,
                Err(error) => {
                    eprintln!(
                        "Cannot generate terrain weights for {} ({error})",
                        path_name.display()
                    );
                    return;
                }
            };
            crate::job::chunks(image_data.as_chunks_mut::<4>().0, 32 * 1024, |pixels| {
                colour::weights(pixels, &palette);
            });
            {
                crate::logging::Line::new(INFO, b"__", b"terrain.cpp", 697)
                    .bytes(b"Saving detail texture weights ")
                    .text(path)
                    .newline();
            }
            // Save weight and tint maps as textures
            {
                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_2(
                    path,
                    tmp_15.create(|dst| {
                        ffi::std_add_3(
                            dst,
                            tmp_14.create(|dst| {
                                ffi::std_add_2(
                                    dst,
                                    tmp_13.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            ffi::heightmap_image_path(this.add(TERRAIN_HEIGHTMAP)),
                                            c_text(c"_"),
                                        );
                                    }),
                                    this.add(TERRAIN_LEVEL_NAME),
                                );
                            }),
                            c_text(c"_weights.png"),
                        );
                    }),
                );
            }
            let write_path_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let write_path = {
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                write_path_storage.create(|dst| {
                    ffi::std_add_3(
                        dst,
                        tmp_19.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                tmp_18.create(|dst| {
                                    ffi::std_add_3(
                                        dst,
                                        tmp_17.create(|dst| {
                                            ffi::std_add_2(
                                                dst,
                                                tmp_16.create(|dst| {
                                                    ffi::get_write_path(
                                                        dst,
                                                        this.add(TERRAIN_HEIGHTMAP)
                                                            .add(HEIGHTMAP_IMAGE_MODSOURCE),
                                                    );
                                                }),
                                                ffi::heightmap_image_path(
                                                    this.add(TERRAIN_HEIGHTMAP),
                                                ),
                                            );
                                        }),
                                        c_text(c"_"),
                                    );
                                }),
                                this.add(TERRAIN_LEVEL_NAME),
                            );
                        }),
                        c_text(c"_weights.png"),
                    );
                })
            };
            ffi::image_export_save_png(
                view::characters(write_path).first,
                image_data.as_mut_ptr(),
                u64::from(size.width),
                u64::from(size.height),
            );
            // Load weight and tint map textures
            {
                let tmp_20 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_ref_assign(
                    this.add(TERRAIN_DETAIL_TEXTURE_WEIGHTS),
                    tmp_20.create(|dst| {
                        ffi::asset_manager_load_sync(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            path,
                        );
                    }),
                );
            }
            {
                let tmp_21 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
                ffi::asset_ref_assign_2(
                    this.add(TERRAIN_WEIGHT_BITMAP),
                    tmp_21.create(|dst| {
                        ffi::asset_manager_load_sync_4(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            path,
                        );
                    }),
                );
            }
        }
    }
}

// Terrain::CalculatePatches
pub(crate) unsafe extern "C" fn terrain_calculate_patches(this: Ptr) {
    unsafe {
        let terrain_simplified_model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(TERRAIN_MODEL_ID).cast::<i32>(),
        );
        let model: Ptr = terrain_simplified_model;
        let patch_resolution: i32 = 6i32;
        let bins_storage = std::pin::pin!(Storage::<1728>::new(Some(ffi::drop_terrain_bins)));
        let bins = bins_storage.create(|dst| {
            ffi::init_terrain_bins(dst);
        });
        let patch_vertex_ids: Ptr = bins.add(TERRAIN_BINS_REGULAR);
        let edge_patch_vertex_ids: Ptr = bins.add(TERRAIN_BINS_EDGE);
        ffi::lich_terrain_patches(
            view::elements::<4>(model.add(MODEL_VERTICES)).first,
            (view::elements::<4>(model.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64),
            view::elements::<4>(model.add(MODEL_FACES)).first,
            (view::elements::<4>(model.add(MODEL_FACES)).len()).wrapping_div(3i32 as u64),
            model.add(MODEL_MIN_COORDS).add(VEC3_ENTRIES),
            model.add(MODEL_MAX_COORDS).add(VEC3_ENTRIES),
            bins,
            self::anonymous_namespace_receive_patch as *const () as Ptr,
        );
        ffi::list_clear(this.add(TERRAIN_TERRAIN_PATCHES));
        ffi::list_clear(this.add(TERRAIN_EDGE_TERRAIN_PATCHES));
        {
            let mut i: i32 = 0i32;
            while i < patch_resolution {
                {
                    {
                        let mut j: i32 = 0i32;
                        while j < patch_resolution {
                            {
                                ffi::list_resize(
                                    this.add(TERRAIN_TERRAIN_PATCHES),
                                    (ffi::list_size(this.add(TERRAIN_TERRAIN_PATCHES)))
                                        .wrapping_add(1i32 as u64),
                                );
                                let patch_model: Ptr =
                                    ffi::list_back(this.add(TERRAIN_TERRAIN_PATCHES));
                                ffi::model_copy_faces_from_model(
                                    patch_model,
                                    terrain_simplified_model,
                                    array_element::<24>(
                                        array_element::<144>(patch_vertex_ids, i as isize),
                                        j as isize,
                                    ),
                                );
                                ffi::model_calc_bounding_box(patch_model);
                                if view::elements::<4>(patch_model.add(MODEL_VERTICES)).is_empty() {
                                    ffi::list_resize(
                                        this.add(TERRAIN_TERRAIN_PATCHES),
                                        (ffi::list_size(this.add(TERRAIN_TERRAIN_PATCHES)))
                                            .wrapping_sub(1i32 as u64),
                                    );
                                }
                                if !(view::elements::<4>(array_element::<24>(
                                    array_element::<144>(edge_patch_vertex_ids, i as isize),
                                    j as isize,
                                ))
                                .is_empty())
                                {
                                    ffi::list_resize(
                                        this.add(TERRAIN_EDGE_TERRAIN_PATCHES),
                                        (ffi::list_size(this.add(TERRAIN_EDGE_TERRAIN_PATCHES)))
                                            .wrapping_add(1i32 as u64),
                                    );
                                    let edge_patch_model: Ptr =
                                        ffi::list_back(this.add(TERRAIN_EDGE_TERRAIN_PATCHES));
                                    ffi::model_copy_faces_from_model(
                                        edge_patch_model,
                                        terrain_simplified_model,
                                        array_element::<24>(
                                            array_element::<144>(edge_patch_vertex_ids, i as isize),
                                            j as isize,
                                        ),
                                    );
                                    ffi::model_calc_bounding_box(edge_patch_model);
                                    if view::elements::<4>(edge_patch_model.add(MODEL_VERTICES))
                                        .is_empty()
                                    {
                                        ffi::list_resize(
                                            this.add(TERRAIN_EDGE_TERRAIN_PATCHES),
                                            (ffi::list_size(
                                                this.add(TERRAIN_EDGE_TERRAIN_PATCHES),
                                            ))
                                            .wrapping_sub(1i32 as u64),
                                        );
                                    }
                                }
                            }
                            j = j.wrapping_add(1i32);
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// Terrain::GetUVAtPoint
pub(crate) unsafe extern "C" fn terrain_get_uv_at_point(
    this: Ptr,
    point: Ptr,
    tri: Ptr,
) -> crate::view::Components<2> {
    unsafe {
        let mut face: i32 = 1i32.wrapping_neg();
        let intersection_point_storage = std::pin::pin!(Storage::<12>::new(None));
        let intersection_point = intersection_point_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let terrain_simplified_model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(TERRAIN_MODEL_ID).cast::<i32>(),
        );
        let model: Ptr = terrain_simplified_model;
        if tri.is_null() {
            let point_high_storage = std::pin::pin!(Storage::<12>::new(None));
            let point_high = point_high_storage.create(|dst| {
                (view::Components::<3>([
                    *(point.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>(),
                    (*(point.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                        + 1000.0f32),
                    *(point.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>(),
                ]))
                .store(dst);
            });
            let point_low_storage = std::pin::pin!(Storage::<12>::new(None));
            let point_low = point_low_storage.create(|dst| {
                (view::Components::<3>([
                    *(point.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>(),
                    (*(point.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                        - 1000.0f32),
                    *(point.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>(),
                ]))
                .store(dst);
            });
            face = ffi::model_line_check_no_backface_2(
                model,
                point_high,
                point_low,
                intersection_point,
            );
        } else {
            face = *tri.cast::<i32>();
            view::Components::<3>::load(point).store(intersection_point);
        }
        let uv_storage = std::pin::pin!(Storage::<8>::new(None));
        let uv = uv_storage.create(|dst| {
            (view::Components::<2>::splat(0.0f32)).store(dst);
        });
        if (face >= 0i32)
            && ((face as u64)
                < (view::elements::<4>(model.add(MODEL_FACES)).len()).wrapping_div(3i32 as u64))
        {
            ffi::lich_terrain_uv(
                view::elements::<4>(model.add(MODEL_VERTICES)).first,
                (view::elements::<4>(model.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64),
                view::elements::<4>(model.add(MODEL_TEX_COORDS)).first,
                (view::elements::<4>(model.add(MODEL_TEX_COORDS)).len()).wrapping_div(2i32 as u64),
                (view::elements::<4>(model.add(MODEL_FACES)).first)
                    .wrapping_offset(((3i32 as u64).wrapping_mul(face as u64) as isize) * 4),
                intersection_point.add(VEC3_ENTRIES),
                uv.add(VEC2_ENTRIES),
            );
        }
        crate::view::Components::<2>::load(uv)
    }
}

unsafe fn sample_map(
    this: Ptr,
    mut point: view::Components<3>,
    tri: Ptr,
    field: usize,
) -> [f32; 3] {
    unsafe {
        let [u, v] = terrain_get_uv_at_point(this, (&raw mut point).cast(), tri).0;
        let bitmap = ffi::asset_ref_get_3(this.add(field));
        let [r, g, b, _] = ffi::image_sampler_get_interpolated_color_uv(bitmap, u, v).0;
        [r, g, b]
    }
}

// Terrain::SampleWeightMapAtPoint
pub(crate) unsafe extern "C" fn terrain_sample_weight_map_at_point(
    this: Ptr,
    point: view::Components<3>,
    tri: Ptr,
) -> view::Components<4> {
    let [r, g, b] = unsafe { sample_map(this, point, tri, TERRAIN_WEIGHT_BITMAP) };
    view::Components([r, g, b, 1. - (r + g + b)])
}

// Terrain::SampleColorMapAtPoint
pub(crate) unsafe extern "C" fn terrain_sample_color_map_at_point(
    this: Ptr,
    point: view::Components<3>,
    tri: Ptr,
) -> view::Components<3> {
    let color = unsafe { sample_map(this, point, tri, TERRAIN_COLOR_BITMAP) };
    view::Components(color.map(|v| crate::precision::powf(v, 2.2)))
}

// Terrain::GetMaterialAtPoint
pub(crate) unsafe extern "C" fn terrain_get_material_at_point(
    output: Ptr,
    this: Ptr,
    mut point: crate::view::Components<3>,
    tri: Ptr,
) -> Ptr {
    let point = (&raw mut point).cast::<u8>();
    unsafe {
        let weights_storage = std::pin::pin!(Storage::<16>::new(None));
        let weights = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            weights_storage.create(|dst| {
                ffi::terrain_sample_weight_map_at_point(
                    this,
                    crate::view::Components::<3>::load(tmp.create(|dst| {
                        copy_bytes(point, dst, 12);
                    })),
                    tri,
                )
                .store(dst);
            })
        };
        let strongest_weight: i32 =
            ffi::lich_terrain_material(weights.wrapping_offset((0i32 as isize).wrapping_mul(4)));
        let path: Ptr = (view::elements::<96>(this.add(TERRAIN_DETAIL_MAPS_INFO))
            .get(strongest_weight as u64))
        .add(DETAIL_MAP_INFO_MATERIALPATH);
        let material_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_4)));
        let material = material_storage.create(|dst| {
            ffi::asset_manager_load_sync_5(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                path,
            );
        });
        ffi::init_asset_ref_3(output, material);
        output
    }
}

// Terrain::HandleMaterialEvent
pub(crate) unsafe extern "C" fn terrain_handle_material_event(
    this: Ptr,
    the_event: Ptr,
    event_pos: Ptr,
    tri: Ptr,
) {
    unsafe {
        let material_ref_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_4)));
        let material_ref = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            material_ref_storage.create(|dst| {
                ffi::terrain_get_material_at_point(
                    dst,
                    this,
                    tmp.create(|dst| {
                        copy_bytes(event_pos, dst, 12);
                    }),
                    tri,
                );
            })
        };
        let material: Ptr = ffi::asset_ref_star(material_ref);
        ffi::material_handle_event(material, the_event, event_pos);
    }
}

// Terrain::SetDetailObjectLayers
pub(crate) unsafe extern "C" fn terrain_set_detail_object_layers(
    this: Ptr,
    detail_object_layers: Ptr,
) {
    unsafe {
        if view::elements::<112>(this.add(TERRAIN_DETAIL_OBJECT_LAYERS)).same_by(
            view::elements::<112>(detail_object_layers),
            |left, right| crate::game::detailobjectlayer::detail_object_layer_equal(left, right),
        ) || *this.add(TERRAIN_MINIMAL).cast::<bool>()
        {
            return;
        }
        ffi::vector_assign_2(this.add(TERRAIN_DETAIL_OBJECT_LAYERS), detail_object_layers);
        ffi::list_clear_2(this.add(TERRAIN_DETAIL_OBJECT_SURFACES));
        ffi::list_resize_2(
            this.add(TERRAIN_DETAIL_OBJECT_SURFACES),
            view::elements::<112>(this.add(TERRAIN_DETAIL_OBJECT_LAYERS)).len(),
        );
        let mut counter: i32 = 0i32;
        let terrain_simplified_model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(TERRAIN_MODEL_ID).cast::<i32>(),
        );
        {
            let range1: Ptr = this.add(TERRAIN_DETAIL_OBJECT_SURFACES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::list_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::list_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let detail_object_surface: Ptr = ffi::list_iterator_star(begin1);
                    {
                        static ONCE_IDENTITY: OnceValue<64> = OnceValue::new(None);
                        let identity = ONCE_IDENTITY.get(|dst| {
                            ffi::init_mat4(dst);
                        });
                        *detail_object_surface.cast::<Ptr>() = ffi::new_detail_object_surface();
                        let dos: Ptr = *detail_object_surface.cast::<Ptr>();
                        {
                            let tmp = std::pin::pin!(Storage::<64>::new(None));
                            ffi::detail_object_surface_attach_to(
                                dos,
                                terrain_simplified_model,
                                tmp.create(|dst| {
                                    ffi::init_mat4_2(dst, identity);
                                }),
                            );
                        }
                        {
                            let tmp_2 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::detail_object_surface_get_tris_in_patches(
                                dos,
                                tmp_2.create(|dst| {
                                    ffi::init_mat4_2(dst, identity);
                                }),
                            );
                        }
                        ffi::detail_object_surface_load_detail_model(
                            dos,
                            (view::elements::<112>(this.add(TERRAIN_DETAIL_OBJECT_LAYERS))
                                .get(counter as u64))
                            .add(DETAIL_OBJECT_LAYER_OBJ_PATH),
                        );
                        ffi::detail_object_surface_load_weight_map(
                            dos,
                            (view::elements::<112>(this.add(TERRAIN_DETAIL_OBJECT_LAYERS))
                                .get(counter as u64))
                            .add(DETAIL_OBJECT_LAYER_WEIGHT_PATH),
                        );
                        ffi::detail_object_surface_set_density(
                            dos,
                            *((view::elements::<112>(this.add(TERRAIN_DETAIL_OBJECT_LAYERS))
                                .get(counter as u64))
                            .add(DETAIL_OBJECT_LAYER_DENSITY))
                            .cast::<f32>(),
                        );
                        *dos.add(DETAIL_OBJECT_SURFACE_TINT_WEIGHT).cast::<f32>() =
                            *((view::elements::<112>(this.add(TERRAIN_DETAIL_OBJECT_LAYERS))
                                .get(counter as u64))
                            .add(DETAIL_OBJECT_LAYER_TINT_WEIGHT))
                            .cast::<f32>();
                        ffi::detail_object_surface_set_normal_conform(
                            dos,
                            *((view::elements::<112>(this.add(TERRAIN_DETAIL_OBJECT_LAYERS))
                                .get(counter as u64))
                            .add(DETAIL_OBJECT_LAYER_NORMAL_CONFORM))
                            .cast::<f32>(),
                        );
                        ffi::detail_object_surface_set_min_embed(
                            dos,
                            *((view::elements::<112>(this.add(TERRAIN_DETAIL_OBJECT_LAYERS))
                                .get(counter as u64))
                            .add(DETAIL_OBJECT_LAYER_MIN_EMBED))
                            .cast::<f32>(),
                        );
                        ffi::detail_object_surface_set_max_embed(
                            dos,
                            *((view::elements::<112>(this.add(TERRAIN_DETAIL_OBJECT_LAYERS))
                                .get(counter as u64))
                            .add(DETAIL_OBJECT_LAYER_MAX_EMBED))
                            .cast::<f32>(),
                        );
                        ffi::detail_object_surface_set_min_scale(
                            dos,
                            *((view::elements::<112>(this.add(TERRAIN_DETAIL_OBJECT_LAYERS))
                                .get(counter as u64))
                            .add(DETAIL_OBJECT_LAYER_MIN_SCALE))
                            .cast::<f32>(),
                        );
                        ffi::detail_object_surface_set_max_scale(
                            dos,
                            *((view::elements::<112>(this.add(TERRAIN_DETAIL_OBJECT_LAYERS))
                                .get(counter as u64))
                            .add(DETAIL_OBJECT_LAYER_MAX_SCALE))
                            .cast::<f32>(),
                        );
                        ffi::detail_object_surface_set_view_dist(
                            dos,
                            *((view::elements::<112>(this.add(TERRAIN_DETAIL_OBJECT_LAYERS))
                                .get(counter as u64))
                            .add(DETAIL_OBJECT_LAYER_VIEW_DIST))
                            .cast::<f32>(),
                        );
                        ffi::detail_object_surface_set_jitter_degrees(
                            dos,
                            *((view::elements::<112>(this.add(TERRAIN_DETAIL_OBJECT_LAYERS))
                                .get(counter as u64))
                            .add(DETAIL_OBJECT_LAYER_JITTER_DEGREES))
                            .cast::<f32>(),
                        );
                        ffi::detail_object_surface_set_overbright(
                            dos,
                            *((view::elements::<112>(this.add(TERRAIN_DETAIL_OBJECT_LAYERS))
                                .get(counter as u64))
                            .add(DETAIL_OBJECT_LAYER_OVERBRIGHT))
                            .cast::<f32>(),
                        );
                        ffi::detail_object_surface_set_collision_type(
                            dos,
                            *((view::elements::<112>(this.add(TERRAIN_DETAIL_OBJECT_LAYERS))
                                .get(counter as u64))
                            .add(DETAIL_OBJECT_LAYER_COLLISION_TYPE))
                            .cast::<u32>(),
                        );
                        counter = counter.wrapping_add(1i32);
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        if ffi::asset_ref_valid(this.add(TERRAIN_NORMAL_MAP_REF)) {
            {
                let range2: Ptr = this.add(TERRAIN_DETAIL_OBJECT_SURFACES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::list_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::list_end(dst, range2);
                });
                while ffi::std_different(begin2, end2) {
                    {
                        let detail_object_surface_2: Ptr = ffi::list_iterator_star(begin2);
                        {
                            ffi::detail_object_surface_set_base_textures(
                                *detail_object_surface_2.cast::<Ptr>(),
                                this.add(TERRAIN_COLOR_TEXTURE_REF),
                                this.add(TERRAIN_NORMAL_MAP_REF),
                            );
                        }
                    }
                    ffi::list_iterator_next(begin2);
                }
            }
        }
    }
}

// Terrain::SetDetailTextures
pub(crate) unsafe extern "C" fn terrain_set_detail_textures(this: Ptr, detail_maps_info: Ptr) {
    unsafe {
        if ffi::asset_ref_valid(this.add(TERRAIN_NORMAL_MAP_REF))
            && !view::elements::<96>(detail_maps_info).same_by(
                view::elements::<96>(this.add(TERRAIN_DETAIL_MAPS_INFO)),
                |left, right| {
                    [
                        DETAIL_MAP_INFO_COLORPATH,
                        DETAIL_MAP_INFO_NORMALPATH,
                        DETAIL_MAP_INFO_MATERIALPATH,
                    ]
                    .into_iter()
                    .all(|offset| {
                        crate::text::bytes(left.add(offset))
                            == crate::text::bytes(right.add(offset))
                    })
                },
            )
        {
            ffi::vector_assign_3(this.add(TERRAIN_DETAIL_MAPS_INFO), detail_maps_info);
            ffi::terrain_calc_detail_textures(this);
        } else {
            ffi::vector_assign_3(this.add(TERRAIN_DETAIL_MAPS_INFO), detail_maps_info);
        }
    }
}

// Terrain::SetColorTexture
pub(crate) unsafe extern "C" fn terrain_set_color_texture(this: Ptr, path: Ptr) {
    unsafe {
        ffi::basic_string_assign_3(this.add(TERRAIN_COLOR_PATH), path);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
            ffi::asset_ref_assign_2(
                this.add(TERRAIN_COLOR_BITMAP),
                tmp_2.create(|dst| {
                    ffi::asset_manager_load_sync_4(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        tmp.create(|dst| {
                            ffi::init_basic_string_2(dst, path);
                        }),
                    );
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(TERRAIN_COLOR_TEXTURE_REF),
                tmp_4.create(|dst| {
                    ffi::asset_manager_load_sync_2(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        tmp_3.create(|dst| {
                            ffi::init_basic_string_2(dst, path);
                        }),
                        PX_SRGB,
                        0i32 as u32,
                    );
                }),
            );
        }
    }
}

// Terrain::SetWeightTexture
pub(crate) unsafe extern "C" fn terrain_set_weight_texture(this: Ptr, path: Ptr) {
    unsafe {
        ffi::basic_string_assign_3(this.add(TERRAIN_WEIGHT_MAP_PATH), path);
        // TerrainObject assigns the weight path before Load supplies the
        // heightmap and its owning mod. Initialize resolves detail layers
        // once the level name is known. Generating them here as well wrote
        // every map's temporary weights to the same "__weights.png".
        // Live editor changes on an existing terrain still apply at once.
        if !view::characters(ffi::heightmap_image_path(this.add(TERRAIN_HEIGHTMAP))).is_empty() {
            ffi::terrain_calc_detail_textures(this);
        }
    }
}

pub(crate) unsafe fn material_at_point(out: Ptr, terrain: Ptr, position: Ptr, tri: Ptr) {
    // The by-value position must survive material loading and callbacks.
    unsafe {
        terrain_get_material_at_point(out, terrain, view::Components::load(position), tri);
    }
}
