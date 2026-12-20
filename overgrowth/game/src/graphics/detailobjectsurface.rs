//! Graphics/detailobjectsurface from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: detailobjectsurface.cpp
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
#[path = "bindings/detailobjectsurface.rs"]
mod ffi;
mod scatter;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, view, zero_bytes};

const DETAIL_GEOMETRY_POSITIONS: usize = 0;
const DETAIL_SPAN_DATA: usize = 0;
const MODEL_VERTICES: usize = 8;
const DETAIL_SPAN_COUNT: usize = 8;
const DETAIL_GEOMETRY_NORMALS: usize = 16;
const MODEL_NORMALS: usize = 32;
const DETAIL_GEOMETRY_UV: usize = 32;
const MODEL_TEX_COORDS: usize = 128;
const DETAIL_GEOMETRY_UV2: usize = 48;
const MODEL_TEX_COORDS2: usize = 152;
const DETAIL_GEOMETRY_FACES: usize = 64;
const DETAIL_SPAN_DATA_2: usize = 0;
const MODEL_FACES: usize = 200;
const DETAIL_SPAN_COUNT_2: usize = 8;
const DETAIL_OBJECT_SURFACE_BASE_MODEL_PTR: usize = 120;
const DETAIL_OBJECT_SURFACE_TRIANGLE_AREA: usize = 136;
const DETAIL_OBJECT_SURFACE_BOUNDING_BOX: usize = 192;
const DETAIL_OBJECT_SURFACE_PATCHES: usize = 160;
const DO_PATCH_TRIS: usize = 8;
const DO_PATCH_VERTS: usize = 32;
const LICH_TRIANGLE_POSITIONS: usize = 0;
const DO_PATCH_NORMALS: usize = 56;
const LICH_TRIANGLE_NORMALS: usize = 36;
const DO_PATCH_TEX_COORDS: usize = 80;
const LICH_TRIANGLE_UV: usize = 72;
const DO_PATCH_TEX_COORDS2: usize = 104;
const LICH_TRIANGLE_UV2: usize = 96;
const DETAIL_OBJECT_SURFACE_OFR: usize = 104;
const OBJECT_FILE_DOUBLE_SIDED: usize = 737;
const DETAIL_OBJECT_SURFACE_DOUBLE_SIDED: usize = 1416;
const GRAPHICS_CONFIG: usize = 100;
const OBJECT_FILE_MODEL_NAME: usize = 56;
const DETAIL_OBJECT_SURFACE_DETAIL_MODEL_ID: usize = 128;
const DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCES: usize = 0;
const DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCE_TRANSFORMS: usize = 24;
const DETAIL_VIEW_CELL: usize = 0;
const DETAIL_OBJECT_SURFACE_VIEW_DIST: usize = 1400;
const MODEL_BOUNDING_SPHERE_RADIUS: usize = 648;
const DETAIL_VIEW_CULL: usize = 44;
const DETAIL_VIEW_BOUNDS: usize = 12;
const PAIR_SECOND: usize = 16;
const DO_PATCH_CALCULATED: usize = 0;
const DO_PATCH_DETAIL_INSTANCES: usize = 128;
const DO_PATCH_SPHERE_CENTER: usize = 248;
const DO_PATCH_SPHERE_RADIUS: usize = 260;
const DO_PATCH_DETAIL_INSTANCE_ORIGINS_X: usize = 176;
const DO_PATCH_DETAIL_INSTANCE_ORIGINS_Y: usize = 200;
const DO_PATCH_DETAIL_INSTANCE_ORIGINS_Z: usize = 224;
const DO_PATCH_DETAIL_INSTANCE_TRANSFORMS: usize = 152;
const TIMER_GAME_TIME: usize = 16;
const DETAIL_OBJECT_SURFACE_CALCULATED_PATCHES: usize = 1344;
const CALCULATED_PATCH_COORDS: usize = 0;
const CALCULATED_PATCH_LAST_USED_TIME: usize = 12;
const DETAIL_OBJECT_SURFACE_BM: usize = 48;
const BATCH_MODEL_CREATED: usize = 0;
const DETAIL_OBJECT_SURFACE_BATCH: usize = 216;
const DRAW_BATCH_GL_STATE: usize = 660;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_WRITE: usize = 3;
const GL_STATE_BLEND: usize = 2;
const BATCH_MODEL_HEIGHT: usize = 4;
const DETAIL_OBJECT_SURFACE_OVERBRIGHT: usize = 1404;
const SCENE_GRAPH_HAZE_MULT: usize = 704;
const DETAIL_OBJECT_SURFACE_TINT_WEIGHT: usize = 1420;
const OBJECT_FILE_SHADER_NAME: usize = 184;
const DRAW_BATCH_SHADER_ID: usize = 916;
const DRAW_BATCH_USE_CAM_POS: usize = 656;
const DRAW_BATCH_USE_LIGHT: usize = 658;
const DRAW_BATCH_USE_TIME: usize = 657;
const OBJECT_FILE_CLAMP_TEXTURE: usize = 741;
const DRAW_BATCH_TEXTURE_REF: usize = 920;
const OBJECT_FILE_COLOR_MAP_TEXTURE: usize = 768;
const OBJECT_FILE_NORMAL_MAP_TEXTURE: usize = 784;
const GRAPHICS_STATIC_SHADOW_DEPTH_REF: usize = 300;
const GRAPHICS_CASCADE_SHADOW_DEPTH_REF: usize = 304;
const OBJECT_FILE_TRANSLUCENCY_MAP: usize = 152;
const OBJECT_FILE_TRANSLUCENCY_MAP_TEXTURE: usize = 800;
const DETAIL_OBJECT_SURFACE_BASE_COLOR_REF: usize = 1296;
const DETAIL_OBJECT_SURFACE_BASE_NORMAL_REF: usize = 1312;
const DRAW_BATCH_TRANSPARENT: usize = 659;
const OBJECT_FILE_AVG_COLOR_SRGB: usize = 712;
const GRAPHICS_SCREEN_DEPTH_TEX: usize = 1412;
const LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER: usize = 136;
const CAMERA_BIAS_MATRIX: usize = 1168;
const GRAPHICS_CASCADE_SHADOW_MAT: usize = 652;
const GRAPHICS_SIMPLE_SHADOW_MAT: usize = 908;
const SHADERS_BOUND_PROGRAM: usize = 48;
const BATCH_MODEL_VBOC: usize = 8;
const BATCH_MODEL_VBOC_EL: usize = 28;
const UNIFORM_RING_BUFFER_GL_ID: usize = 4;
const MAT4_ENTRIES: usize = 0;
const BATCH_MODEL_INSTANCE_NUM_FACES: usize = 48;
const MODEL_BOUNDING_SPHERE_ORIGIN: usize = 636;
const DETAIL_OBJECT_SURFACE_DENSITY: usize = 1376;
const DETAIL_OBJECT_SURFACE_JITTER_DEGREES: usize = 1408;
const DETAIL_OBJECT_SURFACE_NORMAL_CONFORM: usize = 1380;
const DETAIL_OBJECT_SURFACE_MIN_SCALE: usize = 1392;
const DETAIL_OBJECT_SURFACE_MAX_SCALE: usize = 1396;
const DETAIL_OBJECT_SURFACE_MIN_EMBED: usize = 1384;
const DETAIL_OBJECT_SURFACE_MAX_EMBED: usize = 1388;
const DETAIL_OBJECT_SURFACE_WEIGHT_MAP: usize = 1328;
const DETAIL_OBJECT_SURFACE_COLLISION_TYPE: usize = 1412;
const MODEL_TANGENTS: usize = 56;
const MODEL_BITANGENTS: usize = 80;
const K_ANY_PATH: u32 = 31u32;
const TERRAIN: u32 = 0u32;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_STATIC: u32 = 4u32;
const K_VBO_ELEMENT: u32 = 1u32;

// (anonymous namespace)::GeometryOf
pub(crate) unsafe extern "C" fn anonymous_namespace_geometry_of(output: Ptr, m: Ptr) -> Ptr {
    unsafe {
        {
            zero_bytes(output, 80);
            {
                zero_bytes(output.add(DETAIL_GEOMETRY_POSITIONS), 16);
                *output
                    .add(DETAIL_GEOMETRY_POSITIONS)
                    .add(DETAIL_SPAN_DATA)
                    .cast::<Ptr>() = view::elements::<4>(m.add(MODEL_VERTICES)).first;
                *output
                    .add(DETAIL_GEOMETRY_POSITIONS)
                    .add(DETAIL_SPAN_COUNT)
                    .cast::<u64>() =
                    (view::elements::<4>(m.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64);
            };
            {
                zero_bytes(output.add(DETAIL_GEOMETRY_NORMALS), 16);
                *output
                    .add(DETAIL_GEOMETRY_NORMALS)
                    .add(DETAIL_SPAN_DATA)
                    .cast::<Ptr>() = view::elements::<4>(m.add(MODEL_NORMALS)).first;
                *output
                    .add(DETAIL_GEOMETRY_NORMALS)
                    .add(DETAIL_SPAN_COUNT)
                    .cast::<u64>() =
                    (view::elements::<4>(m.add(MODEL_NORMALS)).len()).wrapping_div(3i32 as u64);
            };
            {
                zero_bytes(output.add(DETAIL_GEOMETRY_UV), 16);
                *output
                    .add(DETAIL_GEOMETRY_UV)
                    .add(DETAIL_SPAN_DATA)
                    .cast::<Ptr>() = view::elements::<4>(m.add(MODEL_TEX_COORDS)).first;
                *output
                    .add(DETAIL_GEOMETRY_UV)
                    .add(DETAIL_SPAN_COUNT)
                    .cast::<u64>() =
                    (view::elements::<4>(m.add(MODEL_TEX_COORDS)).len()).wrapping_div(2i32 as u64);
            };
            {
                zero_bytes(output.add(DETAIL_GEOMETRY_UV2), 16);
                *output
                    .add(DETAIL_GEOMETRY_UV2)
                    .add(DETAIL_SPAN_DATA)
                    .cast::<Ptr>() = view::elements::<4>(m.add(MODEL_TEX_COORDS2)).first;
                *output
                    .add(DETAIL_GEOMETRY_UV2)
                    .add(DETAIL_SPAN_COUNT)
                    .cast::<u64>() =
                    (view::elements::<4>(m.add(MODEL_TEX_COORDS2)).len()).wrapping_div(2i32 as u64);
            };
            {
                zero_bytes(output.add(DETAIL_GEOMETRY_FACES), 16);
                *output
                    .add(DETAIL_GEOMETRY_FACES)
                    .add(DETAIL_SPAN_DATA_2)
                    .cast::<Ptr>() = view::elements::<4>(m.add(MODEL_FACES)).first;
                *output
                    .add(DETAIL_GEOMETRY_FACES)
                    .add(DETAIL_SPAN_COUNT_2)
                    .cast::<u64>() =
                    (view::elements::<4>(m.add(MODEL_FACES)).len()).wrapping_div(3i32 as u64);
            };
        };
        output
    }
}

// DetailObjectSurface::AttachTo
pub(crate) unsafe extern "C" fn detail_object_surface_attach_to(
    this: Ptr,
    model: Ptr,
    transform: Ptr,
) {
    unsafe {
        let _p125 = crate::graphics::frame_timers::zone(c"DetailObjectSurface::AttachTo");
        *this.add(DETAIL_OBJECT_SURFACE_BASE_MODEL_PTR).cast::<Ptr>() = model;
        ffi::vector_resize(
            this.add(DETAIL_OBJECT_SURFACE_TRIANGLE_AREA),
            (view::elements::<4>(model.add(MODEL_FACES)).len()).wrapping_div(3i32 as u64),
        );
        {
            let tmp = std::pin::pin!(Storage::<80>::new(None));
            ffi::anonymous_namespace_lich_detail_areas(
                tmp.create(|dst| {
                    ffi::anonymous_namespace_geometry_of(dst, model);
                }),
                transform,
                view::elements::<4>(this.add(DETAIL_OBJECT_SURFACE_TRIANGLE_AREA)).first,
            );
        }
    }
}

// DetailObjectSurface::GetTrisInPatches
pub(crate) unsafe extern "C" fn detail_object_surface_get_tris_in_patches(
    this: Ptr,
    transform: Ptr,
) {
    unsafe {
        let _p133 = crate::graphics::frame_timers::zone(c"DetailObjectSurface::GetTrisInPatches");
        {
            let tmp = std::pin::pin!(Storage::<80>::new(None));
            let _tmp_2 = std::pin::pin!(Storage::<1>::new(None));
            ffi::anonymous_namespace_lich_detail_patches(
                tmp.create(|dst| {
                    ffi::anonymous_namespace_geometry_of(
                        dst,
                        *this.add(DETAIL_OBJECT_SURFACE_BASE_MODEL_PTR).cast::<Ptr>(),
                    );
                }),
                transform,
                this.add(DETAIL_OBJECT_SURFACE_BOUNDING_BOX),
                this,
                detail_object_surface_get_tris_in_patches_callback as *const () as Ptr,
            );
        }
    }
}
pub(crate) unsafe extern "C" fn detail_object_surface_get_tris_in_patches_callback(
    ctx: Ptr,
    tile: Ptr,
    mut i: i32,
    t: Ptr,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let patch: Ptr = ffi::flat_hash_map_at(
                ctx.add(DETAIL_OBJECT_SURFACE_PATCHES),
                tmp.put(tile.cast::<Tile>().read_unaligned()),
            );
            ffi::vector_push_back(patch.add(DO_PATCH_TRIS), (&raw mut i).cast::<u8>());
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                tmp_4.create(|dst| {
                    ffi::vector_insert(
                        dst,
                        patch.add(DO_PATCH_VERTS),
                        tmp_3.create(|dst| {
                            ffi::init_normal_iterator(
                                dst,
                                tmp_2.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<12>(patch.add(DO_PATCH_VERTS)).last,
                                    );
                                }),
                            );
                        }),
                        t.add(LICH_TRIANGLE_POSITIONS),
                        t.add(LICH_TRIANGLE_POSITIONS)
                            .wrapping_offset((3i32 as isize) * 12),
                    );
                });
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                tmp_7.create(|dst| {
                    ffi::vector_insert(
                        dst,
                        patch.add(DO_PATCH_NORMALS),
                        tmp_6.create(|dst| {
                            ffi::init_normal_iterator(
                                dst,
                                tmp_5.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<12>(patch.add(DO_PATCH_NORMALS)).last,
                                    );
                                }),
                            );
                        }),
                        t.add(LICH_TRIANGLE_NORMALS),
                        t.add(LICH_TRIANGLE_NORMALS)
                            .wrapping_offset((3i32 as isize) * 12),
                    );
                });
            }
            {
                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                tmp_10.create(|dst| {
                    ffi::vector_insert_2(
                        dst,
                        patch.add(DO_PATCH_TEX_COORDS),
                        tmp_9.create(|dst| {
                            ffi::init_normal_iterator_2(
                                dst,
                                tmp_8.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<8>(patch.add(DO_PATCH_TEX_COORDS)).last,
                                    );
                                }),
                            );
                        }),
                        t.add(LICH_TRIANGLE_UV),
                        t.add(LICH_TRIANGLE_UV).wrapping_offset((3i32 as isize) * 8),
                    );
                });
            }
            {
                let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                tmp_13.create(|dst| {
                    ffi::vector_insert_2(
                        dst,
                        patch.add(DO_PATCH_TEX_COORDS2),
                        tmp_12.create(|dst| {
                            ffi::init_normal_iterator_2(
                                dst,
                                tmp_11.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<8>(patch.add(DO_PATCH_TEX_COORDS2)).last,
                                    );
                                }),
                            );
                        }),
                        t.add(LICH_TRIANGLE_UV2),
                        t.add(LICH_TRIANGLE_UV2)
                            .wrapping_offset((3i32 as isize) * 8),
                    );
                });
            }
        }
    }
}

// DetailObjectSurface::LoadDetailModel
pub(crate) unsafe extern "C" fn detail_object_surface_load_detail_model(this: Ptr, path: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(DETAIL_OBJECT_SURFACE_OFR),
                tmp.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        path,
                    );
                }),
            );
        }
        *this.add(DETAIL_OBJECT_SURFACE_DOUBLE_SIDED).cast::<bool>() =
            *((ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR)))
                .add(OBJECT_FILE_DOUBLE_SIDED))
            .cast::<bool>();
        if ffi::graphics_config_detail_object_lowres(ffi::graphics_instance().add(GRAPHICS_CONFIG))
        {
            let model_name_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let model_name = {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                model_name_storage.create(|dst| {
                    ffi::std_add_2(
                        dst,
                        tmp_3.create(|dst| {
                            ffi::std_add(
                                dst,
                                tmp_2.create(|dst| {
                                    ffi::basic_string_substr(
                                        dst,
                                        (ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR)))
                                            .add(OBJECT_FILE_MODEL_NAME),
                                        0i32 as u64,
                                        ffi::basic_string_rfind(
                                            (ffi::asset_ref_get(
                                                this.add(DETAIL_OBJECT_SURFACE_OFR),
                                            ))
                                            .add(OBJECT_FILE_MODEL_NAME),
                                            46i8,
                                        ),
                                    );
                                }),
                                c_text(c"_low"),
                            );
                        }),
                        tmp_4.create(|dst| {
                            ffi::basic_string_substr_2(
                                dst,
                                (ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR)))
                                    .add(OBJECT_FILE_MODEL_NAME),
                                ffi::basic_string_rfind(
                                    (ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR)))
                                        .add(OBJECT_FILE_MODEL_NAME),
                                    46i8,
                                ),
                            );
                        }),
                    );
                })
            };
            if {
                let tmp_5 = std::pin::pin!(Storage::<4108>::new(None));
                ffi::path_is_valid(tmp_5.create(|dst| {
                    ffi::find_file_path(dst, model_name, K_ANY_PATH as i32, false);
                }))
            } {
                *this
                    .add(DETAIL_OBJECT_SURFACE_DETAIL_MODEL_ID)
                    .cast::<i32>() = ffi::models_load_model(ffi::models_instance(), model_name);
            } else {
                *this
                    .add(DETAIL_OBJECT_SURFACE_DETAIL_MODEL_ID)
                    .cast::<i32>() = ffi::models_load_model(
                    ffi::models_instance(),
                    (ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR)))
                        .add(OBJECT_FILE_MODEL_NAME),
                );
            }
        } else {
            *this
                .add(DETAIL_OBJECT_SURFACE_DETAIL_MODEL_ID)
                .cast::<i32>() = ffi::models_load_model(
                ffi::models_instance(),
                (ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR)))
                    .add(OBJECT_FILE_MODEL_NAME),
            );
        }
    }
}

// DetailObjectSurface::PreDrawCamera
pub(crate) unsafe extern "C" fn detail_object_surface_pre_draw_camera(this: Ptr, transform: Ptr) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_detail_object_surface_pre_draw().cast::<bool>() {
            return;
        }
        ffi::vector_clear(this.add(DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCES));
        ffi::vector_clear_2(this.add(DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCE_TRANSFORMS));
        let cam: Ptr = ffi::active_cameras_get();
        let cam_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let cam_pos = cam_pos_storage.create(|dst| {
            ffi::camera_get_pos(cam).store(dst);
        });
        let model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this
                .add(DETAIL_OBJECT_SURFACE_DETAIL_MODEL_ID)
                .cast::<i32>(),
        );
        let view_storage = std::pin::pin!(Storage::<48>::new(None));
        let view = view_storage.create(|dst| {
            {
                zero_bytes(dst, 48);
                dst.add(DETAIL_VIEW_CELL).cast::<Tile>().write(Tile([0; 3]));
            };
        });
        ffi::anonymous_namespace_lich_detail_view(
            cam_pos,
            *ffi::camera_get_fov(cam).cast::<f32>(),
            *this.add(DETAIL_OBJECT_SURFACE_VIEW_DIST).cast::<f32>(),
            *model.add(MODEL_BOUNDING_SPHERE_RADIUS).cast::<f32>(),
            this.add(DETAIL_OBJECT_SURFACE_BOUNDING_BOX),
            view,
        );
        if ffi::graphics_config_detail_objects(ffi::graphics_instance().add(GRAPHICS_CONFIG)) {
            let _zone = crate::graphics::frame_timers::zone(c"Calculate visible detail instances");
            scatter::draw(this, transform, model, cam_pos, cam, view);
            *ffi::global_g_detail_objects_reduced_dirty().cast::<bool>() = false;
        }
        let cur_time: f32 = *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>();
        crate::view::flat::mutation::retain_times(
            this.add(DETAIL_OBJECT_SURFACE_CALCULATED_PATCHES),
            |patch| {
                let coords = patch.add(CALCULATED_PATCH_COORDS);
                let last_used = patch.add(CALCULATED_PATCH_LAST_USED_TIME).cast::<f32>();
                if ffi::anonymous_namespace_lich_detail_expire(view, coords, *last_used, cur_time) {
                    ffi::detail_object_surface_clear_patch(
                        this,
                        ffi::flat_hash_map_at_2(this.add(DETAIL_OBJECT_SURFACE_PATCHES), coords),
                    );
                    false
                } else {
                    *last_used = cur_time;
                    true
                }
            },
        );
    }
}

// DetailObjectSurface::Draw
pub(crate) unsafe extern "C" fn detail_object_surface_draw(
    this: Ptr,
    transform: Ptr,
    shader_type: u32,
    mut color_tint: crate::view::Components<3>,
    light_cube: Ptr,
    light_probe_collection: Ptr,
    scenegraph: Ptr,
    depth_only: bool,
) {
    let color_tint = (&raw mut color_tint).cast::<u8>();
    unsafe {
        if *ffi::global_g_debug_runtime_disable_detail_object_surface_draw().cast::<bool>() {
            return;
        }
        let _p247 = crate::graphics::frame_timers::gpu_zone(c"Draw detail object surface");
        let shaders: Ptr = ffi::shaders_instance();
        let graphics: Ptr = ffi::graphics_instance();
        let cam: Ptr = ffi::active_cameras_get();
        if !(*this
            .add(DETAIL_OBJECT_SURFACE_BM)
            .add(BATCH_MODEL_CREATED)
            .cast::<bool>())
        {
            ffi::batch_model_create(
                this.add(DETAIL_OBJECT_SURFACE_BM),
                ffi::models_get_model(
                    ffi::models_instance(),
                    *this
                        .add(DETAIL_OBJECT_SURFACE_DETAIL_MODEL_ID)
                        .cast::<i32>(),
                ),
            );
        }
        ffi::draw_batch_dispose(this.add(DETAIL_OBJECT_SURFACE_BATCH));
        *this
            .add(DETAIL_OBJECT_SURFACE_BATCH)
            .add(DRAW_BATCH_GL_STATE)
            .add(GL_STATE_DEPTH_TEST)
            .cast::<bool>() = true;
        *this
            .add(DETAIL_OBJECT_SURFACE_BATCH)
            .add(DRAW_BATCH_GL_STATE)
            .add(GL_STATE_CULL_FACE)
            .cast::<bool>() = !(*this.add(DETAIL_OBJECT_SURFACE_DOUBLE_SIDED).cast::<bool>());
        *this
            .add(DETAIL_OBJECT_SURFACE_BATCH)
            .add(DRAW_BATCH_GL_STATE)
            .add(GL_STATE_DEPTH_WRITE)
            .cast::<bool>() = true;
        *this
            .add(DETAIL_OBJECT_SURFACE_BATCH)
            .add(DRAW_BATCH_GL_STATE)
            .add(GL_STATE_BLEND)
            .cast::<bool>() = false;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::draw_batch_add_uniform_float(
                this.add(DETAIL_OBJECT_SURFACE_BATCH),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"fade"));
                }),
                0.0f32,
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::draw_batch_add_uniform_float(
                this.add(DETAIL_OBJECT_SURFACE_BATCH),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"height"));
                }),
                *this
                    .add(DETAIL_OBJECT_SURFACE_BM)
                    .add(BATCH_MODEL_HEIGHT)
                    .cast::<f32>(),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::draw_batch_add_uniform_float(
                this.add(DETAIL_OBJECT_SURFACE_BATCH),
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"max_distance"));
                }),
                *this.add(DETAIL_OBJECT_SURFACE_VIEW_DIST).cast::<f32>()
                    * crate::math::scalar::minimum::<f32>(
                        3.0f32,
                        90.0f32 / *ffi::camera_get_fov(cam).cast::<f32>(),
                    ),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::draw_batch_add_uniform_float(
                this.add(DETAIL_OBJECT_SURFACE_BATCH),
                tmp_6.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"overbright"));
                }),
                *this.add(DETAIL_OBJECT_SURFACE_OVERBRIGHT).cast::<f32>(),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::draw_batch_add_uniform_vec3(
                this.add(DETAIL_OBJECT_SURFACE_BATCH),
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"color_tint"));
                }),
                color_tint,
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::draw_batch_add_uniform_float(
                this.add(DETAIL_OBJECT_SURFACE_BATCH),
                tmp_8.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"haze_mult"));
                }),
                *scenegraph.add(SCENE_GRAPH_HAZE_MULT).cast::<f32>(),
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::draw_batch_add_uniform_float(
                this.add(DETAIL_OBJECT_SURFACE_BATCH),
                tmp_9.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"tint_weight"));
                }),
                *this.add(DETAIL_OBJECT_SURFACE_TINT_WEIGHT).cast::<f32>(),
            );
        }
        let k_shader_str_size: i32 = 1024i32;
        let buf_storage = std::pin::pin!(Storage::<2048>::new(None));
        let buf = buf_storage.zeroed();
        let shader_str_storage = std::pin::pin!(Storage::<16>::new(None));
        let shader_str = shader_str_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<Ptr>() = buf;
                *dst.add(8).cast::<Ptr>() = buf.wrapping_add(1024);
            };
        });
        ffi::format_string(
            *shader_str.cast::<Ptr>(),
            k_shader_str_size,
            c_text(c"envobject #DETAIL_OBJECT"),
        );
        if (shader_type as i32) == (TERRAIN as i32) {
            ffi::format_string_2(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s #TERRAIN"),
                *shader_str.cast::<Ptr>(),
            );
            ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        }
        if ffi::std_equal(
            (ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR))).add(OBJECT_FILE_SHADER_NAME),
            c_text(c"plant"),
        ) || ffi::std_equal(
            (ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR))).add(OBJECT_FILE_SHADER_NAME),
            c_text(c"envobject #TANGENT #ALPHA #PLANT"),
        ) {
            ffi::format_string_2(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s #PLANT"),
                *shader_str.cast::<Ptr>(),
            );
            ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        }
        if ffi::std_equal(
            (ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR))).add(OBJECT_FILE_SHADER_NAME),
            c_text(c"plant_less_movement"),
        ) {
            ffi::format_string_2(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s #PLANT #LESS_PLANT_MOVEMENT"),
                *shader_str.cast::<Ptr>(),
            );
            ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        }
        if !(ffi::graphics_config_detail_object_decals(
            ffi::graphics_instance().add(GRAPHICS_CONFIG),
        )) {
            ffi::format_string_3(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s %s"),
                *shader_str.cast::<Ptr>(),
                c_text(c"#NO_DECALS"),
            );
            ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        }
        if !(ffi::graphics_config_detail_object_shadows(
            ffi::graphics_instance().add(GRAPHICS_CONFIG),
        )) {
            ffi::format_string_3(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s %s"),
                *shader_str.cast::<Ptr>(),
                c_text(c"#NO_DETAIL_OBJECT_SHADOWS"),
            );
            ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        }
        ffi::format_string_4(
            *shader_str.wrapping_add(8).cast::<Ptr>(),
            k_shader_str_size,
            c_text(c"%s %s"),
            *shader_str.cast::<Ptr>(),
            *ffi::global_global_shader_suffix().cast::<Ptr>(),
        );
        ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        if depth_only {
            ffi::format_string_2(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s #DEPTH_ONLY"),
                *shader_str.cast::<Ptr>(),
            );
            ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(DETAIL_OBJECT_SURFACE_BATCH)
                .add(DRAW_BATCH_SHADER_ID)
                .cast::<i32>() = ffi::shaders_return_program(
                shaders,
                tmp_10.create(|dst| {
                    ffi::init_basic_string(dst, *shader_str.cast::<Ptr>());
                }),
            );
        }
        *this
            .add(DETAIL_OBJECT_SURFACE_BATCH)
            .add(DRAW_BATCH_USE_CAM_POS)
            .cast::<bool>() = true;
        *this
            .add(DETAIL_OBJECT_SURFACE_BATCH)
            .add(DRAW_BATCH_USE_LIGHT)
            .cast::<bool>() = true;
        let transparent: bool = ffi::shaders_is_program_transparent(
            shaders,
            *this
                .add(DETAIL_OBJECT_SURFACE_BATCH)
                .add(DRAW_BATCH_SHADER_ID)
                .cast::<i32>(),
        );
        if transparent {
            *this
                .add(DETAIL_OBJECT_SURFACE_BATCH)
                .add(DRAW_BATCH_USE_TIME)
                .cast::<bool>() = true;
        }
        if *((ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR)))
            .add(OBJECT_FILE_CLAMP_TEXTURE))
        .cast::<bool>()
        {
            ffi::textures_set_wrap(ffi::textures_instance(), 33071i32 as u32);
        } else {
            ffi::textures_set_wrap(ffi::textures_instance(), 10497i32 as u32);
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(DETAIL_OBJECT_SURFACE_BATCH)
                    .add(DRAW_BATCH_TEXTURE_REF),
                tmp_11.create(|dst| {
                    ffi::texture_asset_get_texture_ref(
                        dst,
                        ffi::asset_ref_get_2(
                            (ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR)))
                                .add(OBJECT_FILE_COLOR_MAP_TEXTURE),
                        ),
                    );
                }),
            );
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(DETAIL_OBJECT_SURFACE_BATCH)
                    .add(DRAW_BATCH_TEXTURE_REF)
                    .wrapping_add(4),
                tmp_12.create(|dst| {
                    ffi::texture_asset_get_texture_ref(
                        dst,
                        ffi::asset_ref_get_2(
                            (ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR)))
                                .add(OBJECT_FILE_NORMAL_MAP_TEXTURE),
                        ),
                    );
                }),
            );
        }
        ffi::texture_ref_assign(
            this.add(DETAIL_OBJECT_SURFACE_BATCH)
                .add(DRAW_BATCH_TEXTURE_REF)
                .wrapping_add(8),
            light_cube,
        );
        if *ffi::global_g_simple_shadows().cast::<bool>()
            || !(*ffi::global_g_level_shadows().cast::<bool>())
        {
            ffi::texture_ref_assign(
                this.add(DETAIL_OBJECT_SURFACE_BATCH)
                    .add(DRAW_BATCH_TEXTURE_REF)
                    .wrapping_add(16),
                graphics.add(GRAPHICS_STATIC_SHADOW_DEPTH_REF),
            );
        } else {
            ffi::texture_ref_assign(
                this.add(DETAIL_OBJECT_SURFACE_BATCH)
                    .add(DRAW_BATCH_TEXTURE_REF)
                    .wrapping_add(16),
                graphics.add(GRAPHICS_CASCADE_SHADOW_DEPTH_REF),
            );
        }
        if !(view::characters(
            (ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR)))
                .add(OBJECT_FILE_TRANSLUCENCY_MAP),
        )
        .is_empty())
        {
            {
                let tmp_13 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(DETAIL_OBJECT_SURFACE_BATCH)
                        .add(DRAW_BATCH_TEXTURE_REF)
                        .wrapping_add(20),
                    tmp_13.create(|dst| {
                        ffi::texture_asset_get_texture_ref(
                            dst,
                            ffi::asset_ref_get_2(
                                (ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR)))
                                    .add(OBJECT_FILE_TRANSLUCENCY_MAP_TEXTURE),
                            ),
                        );
                    }),
                );
            }
        }
        {
            let tmp_14 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(DETAIL_OBJECT_SURFACE_BATCH)
                    .add(DRAW_BATCH_TEXTURE_REF)
                    .wrapping_add(24),
                tmp_14.create(|dst| {
                    ffi::texture_asset_get_texture_ref(
                        dst,
                        ffi::asset_ref_get_2(this.add(DETAIL_OBJECT_SURFACE_BASE_COLOR_REF)),
                    );
                }),
            );
        }
        {
            let tmp_15 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(DETAIL_OBJECT_SURFACE_BATCH)
                    .add(DRAW_BATCH_TEXTURE_REF)
                    .wrapping_add(28),
                tmp_15.create(|dst| {
                    ffi::texture_asset_get_texture_ref(
                        dst,
                        ffi::asset_ref_get_2(this.add(DETAIL_OBJECT_SURFACE_BASE_NORMAL_REF)),
                    );
                }),
            );
        }
        if transparent {
            *this
                .add(DETAIL_OBJECT_SURFACE_BATCH)
                .add(DRAW_BATCH_TRANSPARENT)
                .cast::<bool>() = true;
        }
        {
            let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_17 = std::pin::pin!(Storage::<12>::new(None));
            ffi::draw_batch_add_uniform_vec3(
                this.add(DETAIL_OBJECT_SURFACE_BATCH),
                tmp_16.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"avg_color"));
                }),
                tmp_17.create(|dst| {
                    (view::Components::<3>([
                        ((*(view::elements::<4>(
                            (ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR)))
                                .add(OBJECT_FILE_AVG_COLOR_SRGB),
                        )
                        .get(0i32 as u64))
                        .cast::<i32>() as f32)
                            / 255.0f32),
                        ((*(view::elements::<4>(
                            (ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR)))
                                .add(OBJECT_FILE_AVG_COLOR_SRGB),
                        )
                        .get(1i32 as u64))
                        .cast::<i32>() as f32)
                            / 255.0f32),
                        ((*(view::elements::<4>(
                            (ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR)))
                                .add(OBJECT_FILE_AVG_COLOR_SRGB),
                        )
                        .get(2i32 as u64))
                        .cast::<i32>() as f32)
                            / 255.0f32),
                    ]))
                    .store(dst);
                }),
            );
        }
        if !(ffi::graphics_config_detail_objects(graphics.add(GRAPHICS_CONFIG))) {
            return;
        }
        ffi::draw_batch_set_start_state(this.add(DETAIL_OBJECT_SURFACE_BATCH));
        ffi::textures_bind_texture(
            ffi::textures_instance(),
            graphics.add(GRAPHICS_SCREEN_DEPTH_TEX),
            18i32,
        );
        // Overgrowth Online: the decal atlas is never bound for detail objects; their
        // decal sampler always read unit 0 (their own colour map), which is how grass
        // over path and blood decals has always looked. Samplers get their own unit at
        // link now (an empty one here: grass went dark), so the colour map is bound at
        // the decal unit too. (Pointing the sampler at unit 0 instead did nothing on
        // Vulkan, where a sampler's unit is fixed: rocks under decals were black)
        ffi::textures_bind_texture(
            ffi::textures_instance(),
            this.add(DETAIL_OBJECT_SURFACE_BATCH)
                .add(DRAW_BATCH_TEXTURE_REF),
            10i32,
        );
        if ffi::texture_ref_valid(
            light_probe_collection.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER),
        ) {
            {
                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_19 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int(
                    shaders,
                    tmp_18.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"num_tetrahedra"));
                    }),
                    tmp_19.put(ffi::light_probe_collection_shader_num_tetrahedra(
                        light_probe_collection,
                    )),
                );
            }
            {
                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_21 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int(
                    shaders,
                    tmp_20.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"num_light_probes"));
                    }),
                    tmp_21.put(ffi::light_probe_collection_shader_num_light_probes(
                        light_probe_collection,
                    )),
                );
            }
            {
                let tmp_22 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int_2(
                    shaders,
                    ffi::shaders_get_tex_uniform(shaders, 12i32),
                    tmp_22.put(12i32),
                );
            }
        }
        ffi::scene_graph_bind_lights(
            scenegraph,
            *this
                .add(DETAIL_OBJECT_SURFACE_BATCH)
                .add(DRAW_BATCH_SHADER_ID)
                .cast::<i32>(),
        );
        let shadow_matrix_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let shadow_matrix = shadow_matrix_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        ffi::vector_resize_3(shadow_matrix, 4i32 as u64);
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    {
                        let tmp_23 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::mat4_assign(
                            view::elements::<64>(shadow_matrix).get(i as u64),
                            tmp_23.create(|dst| {
                                ffi::mat4_star(
                                    dst,
                                    cam.add(CAMERA_BIAS_MATRIX),
                                    array_element::<64>(
                                        graphics.add(GRAPHICS_CASCADE_SHADOW_MAT),
                                        i as isize,
                                    ),
                                );
                            }),
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if *ffi::global_g_simple_shadows().cast::<bool>()
            || !(*ffi::global_g_level_shadows().cast::<bool>())
        {
            {
                let tmp_24 = std::pin::pin!(Storage::<64>::new(None));
                ffi::mat4_assign(
                    view::elements::<64>(shadow_matrix).get(3i32 as u64),
                    tmp_24.create(|dst| {
                        ffi::mat4_star(
                            dst,
                            cam.add(CAMERA_BIAS_MATRIX),
                            graphics.add(GRAPHICS_SIMPLE_SHADOW_MAT),
                        );
                    }),
                );
            }
        }
        {
            let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_26 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_27 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_28 = std::pin::pin!(Storage::<64>::new(None));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_25.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"projection_view_mat"));
                }),
                ffi::mat4_as_const_float(tmp_28.create(|dst| {
                    ffi::mat4_star(
                        dst,
                        tmp_26.create(|dst| {
                            ffi::camera_get_proj_matrix(dst, cam);
                        }),
                        tmp_27.create(|dst| {
                            ffi::camera_get_view_matrix(dst, cam);
                        }),
                    );
                })),
            );
        }
        {
            let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4_array(
                shaders,
                tmp_29.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"shadow_matrix"));
                }),
                shadow_matrix,
            );
        }
        static mut k_num_attribs: i32 = 5i32;
        static ONCE_ATTRIB_LABELS: OnceValue<40> = OnceValue::new(None);
        let attrib_labels = ONCE_ATTRIB_LABELS.get(|dst| {
            {
                zero_bytes(dst, 40);
                *dst.add(0).cast::<Ptr>() = c_text(c"vertex_attrib");
                *dst.add(8).cast::<Ptr>() = c_text(c"tex_coord_attrib");
                *dst.add(16).cast::<Ptr>() = c_text(c"tangent_attrib");
                *dst.add(24).cast::<Ptr>() = c_text(c"bitangent_attrib");
                *dst.add(32).cast::<Ptr>() = c_text(c"normal_attrib");
            };
        });
        static ONCE_ATTRIB_OFFSET: OnceValue<20> = OnceValue::new(None);
        let attrib_offset = ONCE_ATTRIB_OFFSET.get(|dst| {
            {
                zero_bytes(dst, 20);
                *dst.add(0).cast::<i32>() = 0i32;
                *dst.add(4).cast::<i32>() = 12i32;
                *dst.add(8).cast::<i32>() = 6i32;
                *dst.add(12).cast::<i32>() = 9i32;
                *dst.add(16).cast::<i32>() = 3i32;
            };
        });
        static ONCE_ATTRIB_SIZE: OnceValue<20> = OnceValue::new(None);
        let attrib_size = ONCE_ATTRIB_SIZE.get(|dst| {
            {
                zero_bytes(dst, 20);
                *dst.add(0).cast::<i32>() = 3i32;
                *dst.add(4).cast::<i32>() = 2i32;
                *dst.add(8).cast::<i32>() = 3i32;
                *dst.add(12).cast::<i32>() = 3i32;
                *dst.add(16).cast::<i32>() = 3i32;
            };
        });
        // Overgrowth Online (GL 4.6 stage 2.4): the batch's interleaved vertices
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            {
                let mut i_2: i32 = 0i32;
                while i_2 < k_num_attribs {
                    {
                        ffi::vertex_layout_add(
                            layout,
                            *(array_element::<8>(attrib_labels, i_2 as isize)).cast::<Ptr>(),
                            0i32 as u32,
                            *(array_element::<4>(attrib_size, i_2 as isize)).cast::<i32>(),
                            5126i32 as u32,
                            0i32 as u8,
                            4u64.wrapping_mul(
                                *(array_element::<4>(attrib_offset, i_2 as isize)).cast::<i32>()
                                    as u64,
                            ) as u32,
                        );
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
        }
        let shader_id: i32 = *shaders.add(SHADERS_BOUND_PROGRAM).cast::<i32>();
        {
            let buffers_storage = std::pin::pin!(Storage::<20>::new(None));
            let buffers = buffers_storage.zeroed();
            let offsets_storage = std::pin::pin!(Storage::<40>::new(None));
            let offsets = offsets_storage.zeroed();
            let strides_storage = std::pin::pin!(Storage::<20>::new(None));
            let strides = strides_storage.zeroed();
            {
                let mut i_3: i32 = 0i32;
                while i_3 < k_num_attribs {
                    {
                        *(array_element::<4>(buffers, i_3 as isize)).cast::<u32>() =
                            ffi::vbo_container_id(
                                this.add(DETAIL_OBJECT_SURFACE_BM).add(BATCH_MODEL_VBOC),
                            );
                        *(array_element::<8>(offsets, i_3 as isize)).cast::<i64>() = 0i32 as i64;
                        *(array_element::<4>(strides, i_3 as isize)).cast::<i32>() = 64u64 as i32;
                    }
                    i_3 = i_3.wrapping_add(1i32);
                }
            }
            ffi::graphics_begin_vertex_layout(
                graphics,
                layout,
                shader_id,
                if ffi::vbo_container_valid(
                    this.add(DETAIL_OBJECT_SURFACE_BM).add(BATCH_MODEL_VBOC),
                ) {
                    1u32.wrapping_shl(k_num_attribs as u32)
                        .wrapping_sub(1i32 as u32)
                } else {
                    0i32 as u32
                },
                buffers,
                offsets,
                strides,
                ffi::vbo_container_id(this.add(DETAIL_OBJECT_SURFACE_BM).add(BATCH_MODEL_VBOC_EL)),
            );
        }
        {
            let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_30.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"model_mat"));
                }),
                ffi::mat4_as_const_float(transform),
            );
        }
        {
            let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_32 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_33 = std::pin::pin!(Storage::<36>::new(Some(ffi::drop_mat3)));
            ffi::shaders_set_uniform_mat3(
                shaders,
                tmp_31.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"normal_matrix"));
                }),
                ffi::mat3_as_const_float(tmp_33.create(|dst| {
                    ffi::init_mat3(
                        dst,
                        tmp_32.create(|dst| {
                            ffi::mat4_get_inverse_transpose(dst, transform);
                        }),
                    );
                })),
            );
        }
        let instance_block_index: i32 = ffi::shaders_get_ubo_bind_index(
            shaders,
            *this
                .add(DETAIL_OBJECT_SURFACE_BATCH)
                .add(DRAW_BATCH_SHADER_ID)
                .cast::<i32>(),
            c_text(c"InstanceInfo"),
        );
        if (instance_block_index as u32) != 4294967295u32 {
            let names_storage = std::pin::pin!(Storage::<32>::new(None));
            let names = names_storage.create(|dst| {
                {
                    zero_bytes(dst, 32);
                    *dst.add(0).cast::<Ptr>() = c_text(c"transforms[0]");
                    *dst.add(8).cast::<Ptr>() = c_text(c"texcoords2[0]");
                    *dst.add(16).cast::<Ptr>() = c_text(c"InstanceInfo.transforms[0]");
                    *dst.add(24).cast::<Ptr>() = c_text(c"InstanceInfo.texcoords2[0]");
                };
            });
            let indices_storage = std::pin::pin!(Storage::<8>::new(None));
            let indices = indices_storage.zeroed();
            {
                let mut i_4: i32 = 0i32;
                while i_4 < 2i32 {
                    {
                        {
                            let tmp_34 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *(array_element::<4>(indices, i_4 as isize)).cast::<u32>() =
                                ffi::shaders_return_shader_variable_index(
                                    shaders,
                                    tmp_34.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            *(array_element::<8>(names, i_4 as isize))
                                                .cast::<Ptr>(),
                                        );
                                    }),
                                    shader_id,
                                ) as u32;
                        }
                        if *(array_element::<4>(indices, i_4 as isize)).cast::<u32>()
                            == 4294967295u32
                        {
                            {
                                let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                *(array_element::<4>(indices, i_4 as isize)).cast::<u32>() =
                                    ffi::shaders_return_shader_variable_index(
                                        shaders,
                                        tmp_35.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                *(array_element::<8>(
                                                    names,
                                                    i_4.wrapping_add(2i32) as isize,
                                                ))
                                                .cast::<Ptr>(),
                                            );
                                        }),
                                        shader_id,
                                    ) as u32;
                            }
                        }
                    }
                    i_4 = i_4.wrapping_add(1i32);
                }
            }
            let offset_storage = std::pin::pin!(Storage::<8>::new(None));
            let offset = offset_storage.zeroed();
            {
                let mut i_5: i32 = 0i32;
                while i_5 < 2i32 {
                    {
                        if *(array_element::<4>(indices, i_5 as isize)).cast::<u32>()
                            != 4294967295u32
                        {
                            *(array_element::<4>(offset, i_5 as isize)).cast::<i32>() =
                                ffi::shaders_return_shader_variable_offset(
                                    shaders,
                                    *(array_element::<4>(indices, i_5 as isize)).cast::<u32>()
                                        as i32,
                                    shader_id,
                                );
                        }
                    }
                    i_5 = i_5.wrapping_add(1i32);
                }
            }
            let block_size: i32 =
                ffi::shaders_return_shader_block_size(shaders, instance_block_index, shader_id);
            static ONCE_BLOCK_BUFFER: OnceValue<131072> = OnceValue::new(None);
            let block_buffer = ONCE_BLOCK_BUFFER.get(|_dst| {});
            static ONCE_DETAIL_OBJECT_INSTANCE_BUFFER: OnceValue<24> = OnceValue::new(None);
            let detail_object_instance_buffer = ONCE_DETAIL_OBJECT_INSTANCE_BUFFER.get(|dst| {
                ffi::init_uniform_ring_buffer(dst);
            });
            if *detail_object_instance_buffer
                .add(UNIFORM_RING_BUFFER_GL_ID)
                .cast::<i32>()
                == 1i32.wrapping_neg()
            {
                ffi::uniform_ring_buffer_create(
                    detail_object_instance_buffer,
                    2i32.wrapping_mul(1024i32).wrapping_mul(1024i32),
                );
            }
            let transforms: Ptr =
                (block_buffer as u64).wrapping_add(*offset.cast::<i32>() as u64) as Ptr;
            let texcoords2: Ptr = (block_buffer as u64)
                .wrapping_add(*offset.wrapping_add(4).cast::<i32>() as u64)
                as Ptr;
            static mut ubo_batch_size_multiplier: i32 = 1i32;
            static ONCE_MAX_UBO_SIZE: OnceValue<4> = OnceValue::new(None);
            let max_ubo_size = ONCE_MAX_UBO_SIZE.get(|dst| {
                *dst.cast::<i32>() = 1i32.wrapping_neg();
            });
            if *max_ubo_size.cast::<i32>() == 1i32.wrapping_neg() {
                *max_ubo_size.cast::<i32>() = ffi::graphics_max_uniform_block_size(graphics);
                if *max_ubo_size.cast::<i32>() >= 131072i32 {
                    ubo_batch_size_multiplier = 8i32;
                } else {
                    if *max_ubo_size.cast::<i32>() >= 65536i32 {
                        ubo_batch_size_multiplier = 4i32;
                    } else {
                        if *max_ubo_size.cast::<i32>() >= 32768i32 {
                            ubo_batch_size_multiplier = 2i32;
                        }
                    }
                }
            }
            let mut vertex_version_major: i32 = 0i32;
            let mut vertex_version_minor: i32 = 0i32;
            let mut fragment_version_major: i32 = 0i32;
            let mut fragment_version_minor: i32 = 0i32;
            ffi::shaders_get_program_overgrowth_version(
                shaders,
                shader_id,
                (&raw mut vertex_version_major).cast::<u8>(),
                (&raw mut vertex_version_minor).cast::<u8>(),
                (&raw mut fragment_version_major).cast::<u8>(),
                (&raw mut fragment_version_minor).cast::<u8>(),
            );
            let shader_is_v1_5_or_greater: bool = (((vertex_version_major >= 1i32)
                && (vertex_version_minor >= 5i32))
                && (fragment_version_major >= 1i32))
                && (fragment_version_minor >= 5i32);
            let k_batch_size: i32 = 200i32.wrapping_mul(
                if shader_is_v1_5_or_greater
                    && !(*ffi::global_g_ubo_batch_multiplier_force_1x().cast::<bool>())
                {
                    ubo_batch_size_multiplier
                } else {
                    1i32
                },
            );
            // (Overgrowth Online RT: the depth prepass draws only the blades in the RT scene,
            // within rt_grass_range: those the rays start from. Every blade on screen cost as
            // much again as the colour pass's grass; past the range the colour pass reads the
            // ground's light behind them, as before)
            let mut draw_instances: Ptr = this.add(DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCES);
            let mut draw_transforms: Ptr =
                this.add(DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCE_TRANSFORMS);
            static ONCE_NEAR_INSTANCES: OnceValue<24> = OnceValue::new(Some(ffi::drop_vector_3));
            let near_instances = ONCE_NEAR_INSTANCES.get(|dst| {
                ffi::init_vector_3(dst);
            });
            static ONCE_NEAR_TRANSFORMS: OnceValue<24> = OnceValue::new(Some(ffi::drop_vector_2));
            let near_transforms = ONCE_NEAR_TRANSFORMS.get(|dst| {
                ffi::init_vector_2(dst);
            });
            if depth_only
                && (view::elements::<16>(this.add(DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCES))
                    .len()
                    == view::elements::<64>(
                        this.add(DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCE_TRANSFORMS),
                    )
                    .len())
            {
                let range: f32 = ffi::raytrace_grass_range();
                let cam_pos_storage = std::pin::pin!(Storage::<12>::new(None));
                let cam_pos = cam_pos_storage.create(|dst| {
                    ffi::camera_get_pos(cam).store(dst);
                });
                ffi::vector_clear(near_instances);
                ffi::vector_clear_2(near_transforms);
                {
                    let mut i_6: u64 = 0i32 as u64;
                    while i_6
                        < view::elements::<64>(
                            this.add(DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCE_TRANSFORMS),
                        )
                        .len()
                    {
                        {
                            let t: Ptr = view::elements::<64>(
                                this.add(DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCE_TRANSFORMS),
                            )
                            .get(i_6);
                            if {
                                let tmp_36 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_36.create(|dst| {
                                    (view::Components::<3>([
                                        *t.add(MAT4_ENTRIES).wrapping_add(48).cast::<f32>(),
                                        *t.add(MAT4_ENTRIES).wrapping_add(52).cast::<f32>(),
                                        *t.add(MAT4_ENTRIES).wrapping_add(56).cast::<f32>(),
                                    ]))
                                    .store(dst);
                                }))
                                .sub(view::Components::<3>::load(cam_pos))
                                .length_squared()
                                    <= (range * range)
                            } {
                                ffi::vector_push_back_2(
                                    near_instances,
                                    view::elements::<16>(
                                        this.add(DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCES),
                                    )
                                    .get(i_6),
                                );
                                ffi::vector_push_back_3(near_transforms, t);
                            }
                        }
                        i_6 = i_6.wrapping_add(1u64);
                    }
                }
                draw_instances = near_instances;
                draw_transforms = near_transforms;
            }
            {
                let _p490 = crate::graphics::frame_timers::zone(c"Issue draw calls");
                {
                    let mut i_7: i32 = 0i32;
                    let len: i32 = view::elements::<16>(draw_instances).len() as i32;
                    while i_7 < len {
                        {
                            let to_draw: i32 = {
                                crate::math::scalar::minimum::<i32>(
                                    k_batch_size,
                                    len.wrapping_sub(i_7),
                                )
                            };
                            if *indices.cast::<u32>() != 4294967295u32 {
                                ffi::memcpy(
                                    transforms,
                                    view::elements::<64>(draw_transforms).get(i_7 as u64),
                                    (to_draw as u64).wrapping_mul(64u64),
                                );
                            }
                            if *indices.wrapping_add(4).cast::<u32>() != 4294967295u32 {
                                ffi::memcpy(
                                    texcoords2,
                                    view::elements::<16>(draw_instances).get(i_7 as u64),
                                    (to_draw as u64).wrapping_mul(16u64),
                                );
                            }
                            // Copying over the whole block because fields aren't contiguous (struct of arrays), so at best can only save the final field's gap until the end of the buffer
                            ffi::uniform_ring_buffer_fill(
                                detail_object_instance_buffer,
                                block_size,
                                block_buffer,
                            );
                            // (Overgrowth Online stage 5.0: InstanceInfo gets UBO_INSTANCE_INFO at link)
                            ffi::graphics_bind_uniform_ring(
                                graphics,
                                0i32,
                                detail_object_instance_buffer,
                            );
                            ffi::graphics_draw_elements_instanced(
                                graphics,
                                4i32 as u32,
                                *this
                                    .add(DETAIL_OBJECT_SURFACE_BM)
                                    .add(BATCH_MODEL_INSTANCE_NUM_FACES)
                                    .cast::<u32>(),
                                5125i32 as u32,
                                NULL,
                                to_draw as u32,
                            );
                            {
                                let place = ffi::global_num_detail_object_draw_calls();
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                            };
                        }
                        i_7 = i_7.wrapping_add(k_batch_size);
                    }
                }
            }
        }
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
        ffi::draw_batch_set_end_state(this.add(DETAIL_OBJECT_SURFACE_BATCH));
    }
}

// DetailObjectSurface::ColorTexture
pub(crate) unsafe extern "C" fn detail_object_surface_color_texture(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        if !(ffi::asset_ref_valid(this.add(DETAIL_OBJECT_SURFACE_OFR)))
            || !(ffi::asset_ref_valid_2(
                (ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR)))
                    .add(OBJECT_FILE_COLOR_MAP_TEXTURE),
            ))
        {
            ffi::init_texture_ref(output);
            return output;
        }
        ffi::texture_asset_get_texture_ref(
            output,
            ffi::asset_ref_get_2(
                (ffi::asset_ref_get(this.add(DETAIL_OBJECT_SURFACE_OFR)))
                    .add(OBJECT_FILE_COLOR_MAP_TEXTURE),
            ),
        );
        output
    }
}

// DetailObjectSurface::SetBaseTextures
pub(crate) unsafe extern "C" fn detail_object_surface_set_base_textures(
    this: Ptr,
    color_ref: Ptr,
    normal_ref: Ptr,
) {
    unsafe {
        ffi::asset_ref_assign_2(this.add(DETAIL_OBJECT_SURFACE_BASE_COLOR_REF), color_ref);
        ffi::asset_ref_assign_2(this.add(DETAIL_OBJECT_SURFACE_BASE_NORMAL_REF), normal_ref);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Tile([i32; 3]);

// DetailObjectSurface::ClearPatch
pub(crate) unsafe extern "C" fn detail_object_surface_clear_patch(_this: Ptr, patch: Ptr) {
    unsafe {
        ffi::vector_clear(patch.add(DO_PATCH_DETAIL_INSTANCES));
        ffi::vector_clear_2(patch.add(DO_PATCH_DETAIL_INSTANCE_TRANSFORMS));
        ffi::vector_clear_4(patch.add(DO_PATCH_DETAIL_INSTANCE_ORIGINS_X));
        ffi::vector_clear_4(patch.add(DO_PATCH_DETAIL_INSTANCE_ORIGINS_Y));
        ffi::vector_clear_4(patch.add(DO_PATCH_DETAIL_INSTANCE_ORIGINS_Z));
        *patch.add(DO_PATCH_CALCULATED).cast::<bool>() = false;
    }
}

// DetailObjectSurface::SetDensity
pub(crate) unsafe extern "C" fn detail_object_surface_set_density(this: Ptr, density: f32) {
    unsafe {
        *this.add(DETAIL_OBJECT_SURFACE_DENSITY).cast::<f32>() = density;
    }
}

// DetailObjectSurface::LoadWeightMap
pub(crate) unsafe extern "C" fn detail_object_surface_load_weight_map(this: Ptr, weight_path: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
            ffi::asset_ref_assign_3(
                this.add(DETAIL_OBJECT_SURFACE_WEIGHT_MAP),
                tmp.create(|dst| {
                    ffi::asset_manager_load_sync_2(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        weight_path,
                    );
                }),
            );
        }
    }
}

// DetailObjectSurface::SetMinEmbed
pub(crate) unsafe extern "C" fn detail_object_surface_set_min_embed(this: Ptr, min_embed: f32) {
    unsafe {
        *this.add(DETAIL_OBJECT_SURFACE_MIN_EMBED).cast::<f32>() = min_embed;
    }
}

// DetailObjectSurface::SetMaxEmbed
pub(crate) unsafe extern "C" fn detail_object_surface_set_max_embed(this: Ptr, max_embed: f32) {
    unsafe {
        *this.add(DETAIL_OBJECT_SURFACE_MAX_EMBED).cast::<f32>() = max_embed;
    }
}

// DetailObjectSurface::SetMinScale
pub(crate) unsafe extern "C" fn detail_object_surface_set_min_scale(this: Ptr, min_scale: f32) {
    unsafe {
        *this.add(DETAIL_OBJECT_SURFACE_MIN_SCALE).cast::<f32>() = min_scale;
    }
}

// DetailObjectSurface::SetMaxScale
pub(crate) unsafe extern "C" fn detail_object_surface_set_max_scale(this: Ptr, max_scale: f32) {
    unsafe {
        *this.add(DETAIL_OBJECT_SURFACE_MAX_SCALE).cast::<f32>() = max_scale;
    }
}

// DetailObjectSurface::SetViewDist
pub(crate) unsafe extern "C" fn detail_object_surface_set_view_dist(this: Ptr, view_dist: f32) {
    unsafe {
        *this.add(DETAIL_OBJECT_SURFACE_VIEW_DIST).cast::<f32>() = view_dist;
    }
}

// DetailObjectSurface::SetCollisionType
pub(crate) unsafe extern "C" fn detail_object_surface_set_collision_type(
    this: Ptr,
    collision: u32,
) {
    unsafe {
        *this.add(DETAIL_OBJECT_SURFACE_COLLISION_TYPE).cast::<u32>() = collision;
    }
}

// DetailObjectSurface::SetNormalConform
pub(crate) unsafe extern "C" fn detail_object_surface_set_normal_conform(
    this: Ptr,
    normal_conform: f32,
) {
    unsafe {
        *this.add(DETAIL_OBJECT_SURFACE_NORMAL_CONFORM).cast::<f32>() = normal_conform;
    }
}

// DetailObjectSurface::SetOverbright
pub(crate) unsafe extern "C" fn detail_object_surface_set_overbright(this: Ptr, overbright: f32) {
    unsafe {
        *this.add(DETAIL_OBJECT_SURFACE_OVERBRIGHT).cast::<f32>() = overbright;
    }
}

// DetailObjectSurface::SetJitterDegrees
pub(crate) unsafe extern "C" fn detail_object_surface_set_jitter_degrees(
    this: Ptr,
    jitter_degrees: f32,
) {
    unsafe {
        *this.add(DETAIL_OBJECT_SURFACE_JITTER_DEGREES).cast::<f32>() = jitter_degrees;
    }
}

// DetailObjectSurface::SetColorTint
pub(crate) unsafe extern "C" fn detail_object_surface_set_color_tint(this: Ptr, tint: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::draw_batch_set_uniform_vec3(
                this.add(DETAIL_OBJECT_SURFACE_BATCH),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"color_tint"));
                }),
                tint,
            );
        }
    }
}

// TriInt::operator<

// TriInt::operator==

// BatchModel::Create
pub(crate) unsafe extern "C" fn batch_model_create(this: Ptr, detail_model: Ptr) {
    unsafe {
        if *this.add(BATCH_MODEL_CREATED).cast::<bool>() {
            return;
        }
        *this.add(BATCH_MODEL_CREATED).cast::<bool>() = true;
        let bvs_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let bvs = bvs_storage.create(|dst| {
            ffi::init_vector_8(
                dst,
                (view::elements::<4>(detail_model.add(MODEL_VERTICES)).len())
                    .wrapping_div(3i32 as u64),
            );
        });
        let faces_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let faces = faces_storage.create(|dst| {
            ffi::init_vector_9(dst, detail_model.add(MODEL_FACES));
        });
        {
            let tmp = std::pin::pin!(Storage::<80>::new(None));
            *this.add(BATCH_MODEL_HEIGHT).cast::<f32>() =
                ffi::anonymous_namespace_lich_detail_batch(
                    tmp.create(|dst| {
                        ffi::anonymous_namespace_geometry_of(dst, detail_model);
                    }),
                    view::elements::<4>(detail_model.add(MODEL_TANGENTS)).first,
                    (view::elements::<4>(detail_model.add(MODEL_TANGENTS)).len())
                        .wrapping_div(3i32 as u64),
                    view::elements::<4>(detail_model.add(MODEL_BITANGENTS)).first,
                    (view::elements::<4>(detail_model.add(MODEL_BITANGENTS)).len())
                        .wrapping_div(3i32 as u64),
                    view::elements::<64>(bvs).first,
                );
        }
        ffi::vbo_container_fill(
            this.add(BATCH_MODEL_VBOC),
            ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
            64u64.wrapping_mul(view::elements::<64>(bvs).len()) as u32,
            view::elements::<64>(bvs).first,
        );
        ffi::vbo_container_fill(
            this.add(BATCH_MODEL_VBOC_EL),
            ((K_VBO_ELEMENT as i32) | (K_VBO_STATIC as i32)) as i8,
            4u64.wrapping_mul(view::elements::<4>(faces).len()) as u32,
            view::elements::<4>(faces).first,
        );
        *this.add(BATCH_MODEL_INSTANCE_NUM_FACES).cast::<u32>() =
            view::elements::<4>(detail_model.add(MODEL_FACES)).len() as u32;
    }
}

// BatchModel::BatchModel
pub(crate) unsafe extern "C" fn initialize_batch_model_batch_model(this: Ptr) {
    unsafe {
        *this.add(BATCH_MODEL_CREATED).cast::<bool>() = false;
        ffi::init_vbo_container(this.add(BATCH_MODEL_VBOC));
        ffi::init_vbo_container(this.add(BATCH_MODEL_VBOC_EL));
    }
}

// CalculatedPatch::operator<

// CalculatedPatch::operator==

pub(crate) unsafe extern "C" fn drawn_instances(this: Ptr) -> Ptr {
    unsafe { this.add(DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCES) }
}

#[unsafe(no_mangle)]
static mut num_detail_object_draw_calls: i32 = 0;

pub(crate) mod lifetime;
