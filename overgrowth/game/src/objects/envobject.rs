//! Objects/envobject from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: envobject.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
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
#[path = "bindings/envobject.rs"]
mod ffi;
pub(crate) mod plants;
use crate::scripting::angelscript::callable::HostCall;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_WRITE: usize = 3;
const GL_STATE_BLEND: usize = 2;
const OBJECT_FILE_M_DETAIL_OBJECT_LAYERS: usize = 664;
const DETAIL_OBJECT_LAYER_OBJ_PATH: usize = 0;
const DETAIL_OBJECT_LAYER_WEIGHT_PATH: usize = 32;
const DETAIL_OBJECT_LAYER_DENSITY: usize = 64;
const DETAIL_OBJECT_LAYER_NORMAL_CONFORM: usize = 68;
const DETAIL_OBJECT_LAYER_MIN_EMBED: usize = 72;
const DETAIL_OBJECT_LAYER_TINT_WEIGHT: usize = 100;
const DETAIL_OBJECT_SURFACE_TINT_WEIGHT: usize = 1420;
const DETAIL_OBJECT_LAYER_MAX_EMBED: usize = 76;
const DETAIL_OBJECT_LAYER_MIN_SCALE: usize = 80;
const DETAIL_OBJECT_LAYER_MAX_SCALE: usize = 84;
const DETAIL_OBJECT_LAYER_VIEW_DIST: usize = 88;
const DETAIL_OBJECT_LAYER_JITTER_DEGREES: usize = 92;
const DETAIL_OBJECT_LAYER_OVERBRIGHT: usize = 96;
const DETAIL_OBJECT_LAYER_COLLISION_TYPE: usize = 104;
pub(crate) const ENV_OBJECT_BULLET_OBJECT: usize = 680;
const ENV_OBJECT_NO_NAVMESH: usize = 800;
const ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY: usize = 1068;
const ENV_OBJECT_CSG_MODIFIED: usize = 1069;
const ENV_OBJECT_MODEL_ID: usize = 1072;
const ENV_OBJECT_ATTACHED: usize = 1080;
const ENV_OBJECT_PLACEHOLDER: usize = 1088;
const ENV_OBJECT_ADDED_TO_PHYSICS_SCENE: usize = 1076;
const OBJECT_COLLIDABLE: usize = 224;
const OBJECT_PARENT: usize = 240;
const ENV_OBJECT_OFR_MATERIAL: usize = 1264;
const ENV_OBJECT_DETAIL_OBJECT_SURFACES: usize = 1120;
const CAMERA_PREV_VIEW_MAT: usize = 596;
const CAMERA_BIAS_MATRIX: usize = 1168;
const GRAPHICS_CASCADE_SHADOW_MAT: usize = 652;
const ENV_OBJECT_NORMAL_OVERRIDE: usize = 992;
const MODEL_FACES: usize = 200;
const ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM: usize = 1016;
const MODEL_VERTICES: usize = 8;
const MODEL_VBO_VERTICES: usize = 408;
const MODEL_VBO_TANGENTS: usize = 448;
const MODEL_VBO_BITANGENTS: usize = 468;
const MODEL_VBO_NORMALS: usize = 428;
const MODEL_VBO_TEX_COORDS: usize = 488;
const MODEL_VBO_AUX: usize = 528;
const MODEL_VBO_FACES: usize = 548;
const OBJECT_TRANSPARENT: usize = 226;
const ENV_OBJECT_OFR: usize = 664;
const OBJECT_FILE_NO_COLLISION: usize = 740;
const OBJECT_FILE_DOUBLE_SIDED: usize = 737;
const GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE: usize = 1496;
const OBJECT_FILE_SHADER_NAME: usize = 184;
const GRAPHICS_SIMPLE_SHADOW_MAT: usize = 908;
const OBJECT_SCENEGRAPH: usize = 344;
const SCENE_GRAPH_PRIMARY_LIGHT: usize = 0;
const SCENE_LIGHT_POS: usize = 0;
const SCENE_LIGHT_COLOR: usize = 12;
const SCENE_LIGHT_INTENSITY: usize = 24;
const ENV_OBJECT_TEXTURE_REF: usize = 808;
const ENV_OBJECT_NORMAL_TEXTURE_REF: usize = 832;
const ENV_OBJECT_TRANSLUCENCY_TEXTURE_REF: usize = 856;
const ENV_OBJECT_WEIGHT_MAP_REF: usize = 880;
const ENV_OBJECT_DETAIL_TEXTURE_COLOR_INDICES: usize = 896;
const ENV_OBJECT_DETAIL_TEXTURE_NORMAL_INDICES: usize = 920;
const ENV_OBJECT_DETAIL_TEXTURE_COLOR_SRGB: usize = 968;
const SCENE_GRAPH_SKY: usize = 48;
const GRAPHICS_STATIC_SHADOW_DEPTH_REF: usize = 300;
const GRAPHICS_CASCADE_SHADOW_DEPTH_REF: usize = 304;
const SCENE_GRAPH_LIGHT_PROBE_COLLECTION: usize = 272;
const LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED: usize = 292;
const LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX: usize = 4;
const SCENE_GRAPH_HAZE_MULT: usize = 704;
const SCENE_GRAPH_REF_CAP_MATRIX: usize = 616;
const SCENE_GRAPH_REF_CAP_MATRIX_INVERSE: usize = 640;
const SCENE_GRAPH_LIGHT_VOLUME_OBJECTS: usize = 13528;
const LIGHT_PROBE_COLLECTION_GRID_LOOKUP: usize = 224;
const GRID_LOOKUP_BOUNDS: usize = 0;
const GRID_LOOKUP_SUBDIVISIONS: usize = 24;
const SCENE_GRAPH_CUBEMAPS: usize = 664;
const GRAPHICS_POST_EFFECTS: usize = 196;
const POST_EFFECTS_TEMP_SCREEN_TEX: usize = 0;
const GRAPHICS_SCREEN_DEPTH_TEX: usize = 1412;
const MODEL_VBO_LOADED: usize = 404;
const UNIFORM_RING_BUFFER_GL_ID: usize = 4;
const ENV_OBJECT_PLANT_COMPONENT: usize = 656;
const OBJECT_SCALE: usize = 544;
const OBJECT_TRANSLATION: usize = 556;
const ENV_OBJECT_SPHERE_RADIUS: usize = 688;
const OBJECT_TRANSFORM: usize = 416;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const ENV_OBJECT_SPHERE_CENTER: usize = 692;
const MODEL_TEXEL_DENSITY: usize = 652;
const OBJECT_FILE_M_DETAIL_MAP_SCALE: usize = 640;
const OBJECT_ROTATION_MAT: usize = 480;
const ENV_OBJECT_NORMAL_OVERRIDE_BUFFER: usize = 1064;
const ENV_OBJECT_DETAIL_TEXTURE_COLOR: usize = 944;
const OBJECT_ENABLED: usize = 45;
const DISTANCE_SORTER_DISTANCE: usize = 0;
const MODEL_TEX_COORDS: usize = 128;
const DISTANCE_SORTER_ID: usize = 4;
const OBJECT_FILE_BUSH_COLLISION: usize = 742;
const SCENE_GRAPH_PLANT_BULLET_WORLD: usize = 33416;
const PAIR_SECOND: usize = 32;
const OBJECT_FILE_MODEL_NAME: usize = 56;
const MODEL_OLD_CENTER: usize = 624;
const MODEL_CENTER_COORDS: usize = 392;
const BULLET_OBJECT_OWNER_OBJECT: usize = 208;
const OBJECT_FILE_TRANSPARENT: usize = 736;
const OBJECT_FILE_TERRAIN_FIXED: usize = 738;
const OBJECT_PERMISSION_FLAGS: usize = 40;
const ENV_OBJECT_M_TRANSFORM_STARTING_SPHERE_CENTER: usize = 1200;
const ENV_OBJECT_M_TRANSFORM_STARTING_SPHERE_RADIUS: usize = 1212;
const OBJECT_UPDATE_LIST_ENTRY: usize = 232;
const ENV_OBJECT_INCOMING_ONLINE_ENV_UPDATE: usize = 1096;
const ENV_OBJECT_UPDATE_TRANSFORM: usize = 16;
const OBJECT_BOX: usize = 64;
const BOX_DIMS: usize = 12;
const OBJECT_SELECTED: usize = 352;
const GRAPHICS_NAV_MESH_OUT_OF_DATE: usize = 1720;
const OBJECT_FILE_DYNAMIC: usize = 739;
const SCENE_GRAPH_VISIBLE_STATIC_MESHES: usize = 13192;
const SCENE_GRAPH_VISIBLE_STATIC_MESHES_SHADOW_CACHE_BOUNDS: usize = 13216;
const SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_CALCULATED: usize = 16;
const OBJECT_OBJ_FILE: usize = 144;
const ENV_OBJECT_MODSOURCE: usize = 804;
const OBJECT_FILE_MODSOURCE: usize = 760;
const OBJECT_FILE_MATERIAL_PATH: usize = 312;
const OBJECT_FILE_WEIGHT_MAP: usize = 344;
const OBJECT_FILE_M_DETAIL_COLOR_MAPS: usize = 568;
const OBJECT_FILE_M_DETAIL_NORMAL_MAPS: usize = 592;
const ENV_OBJECT_AVERAGE_COLOR_REFS: usize = 1216;
const OBJECT_FILE_CLAMP_TEXTURE: usize = 741;
const OBJECT_FILE_COLOR_MAP: usize = 88;
const OBJECT_FILE_NORMAL_MAP: usize = 120;
const OBJECT_FILE_TRANSLUCENCY_MAP: usize = 152;
const OBJECT_FILE_WIND_MAP: usize = 216;
const ENV_OBJECT_BASE_COLOR_TINT: usize = 1176;
const OBJECT_FILE_COLOR_TINT: usize = 748;
const ENV_OBJECT_WINDING_FLIP: usize = 1077;
const OBJECT_FILE_LABEL: usize = 280;
const ENV_OBJECT_COLOR_TINT_COMPONENT: usize = 1144;
const COLOR_TINT_COMPONENT_TINT: usize = 12;
const COLOR_TINT_COMPONENT_OVERBRIGHT: usize = 24;
const OBJECT_SP: usize = 360;
const PAIR_SECOND_2: usize = 32;
const HULL_CACHE_VERTS: usize = 24;
const HULL_CACHE_FACES: usize = 48;
const HULL_CACHE_POINT_CLOUD: usize = 0;
const PLANT_COMPONENT_ANGLE: usize = 4;
const PLANT_COMPONENT_ANG_VEL: usize = 16;
const PLANT_COMPONENT_PLANT_SHAKE: usize = 0;
const PLANT_COMPONENT_PIVOT: usize = 28;
const PLANT_COMPONENT_WAS_ACTIVE: usize = 40;
const PLANT_COMPONENT_NEEDS_SET_INACTIVE: usize = 41;
const PLANT_COMPONENT_HULL_CACHE: usize = 48;
const SCENE_GRAPH_PARTICLE_SYSTEM: usize = 256;
const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const ASSET_PATH: usize = 16;
const MODEL_MIN_COORDS: usize = 368;
const MODEL_MAX_COORDS: usize = 380;
const BOX_CENTER: usize = 0;
const ENV_OBJECT_CACHED_COMBINED_TINT: usize = 1188;
const ENV_OBJECT_LEDGE_LINES: usize = 1040;
const MOVEMENT_OBJECT: u32 = 21u32;
const K_FULL_DRAW: u32 = 4u32;
const K_DRAW_DEPTH_ONLY: u32 = 1u32;
const K_DECAL: u32 = 6u32;
const K_DRAW_DEPTH_NO_AA: u32 = 3u32;
const K_DRAW_ALL_SHADOW_CASCADES: u32 = 2u32;
const K_WIREFRAME: u32 = 5u32;
const K_TESSELATION: u32 = 2u32;
const K_NONE: u32 = 0u32;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_STREAM: u32 = 16u32;
const K_VBO_FRAME: u32 = 64u32;
const ENVOBJECT: u32 = 1u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const BW_NO_FLAGS: u32 = 0u32;
const BW_DECALS_ONLY: u32 = 16u32;
const CAN_ROTATE: u32 = 1u32;
const CAN_SCALE: u32 = 4u32;
const CAN_TRANSLATE: u32 = 2u32;
const OK: u32 = 2u32;
const K_PRELOAD_TYPE_ALL: u32 = 127u32;
const K_SCALE: u32 = 4u32;
const ERROR: u32 = 16u32;
const PX_SRGB: u32 = 1u32;
const MDL_USE_TANGENT: u32 = 8u32;
const MDL_CENTER: u32 = 1u32;
const EDF_NAME: u32 = 1u32;
const EDF_SCALE: u32 = 3u32;
const EDF_ENTITY_TYPE: u32 = 0u32;
const EDF_ID: u32 = 8u32;
const EDF_SCRIPT_PARAMS: u32 = 21u32;
const EDF_FILE_PATH: u32 = 9u32;
const EDF_NO_NAVMESH: u32 = 31u32;
const K_WRITE_DIR: u32 = 2u32;
const K_MOD_WRITE_DIRS: u32 = 16u32;
const PLANT_MOVEMENT_MSG: u32 = 0u32;
const SET_COLOR: u32 = 4u32;
const SET_OVERBRIGHT: u32 = 5u32;
const FATAL: u32 = 32u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOCOUNT: u32 = 262144u32;
const AS_CALL_THISCALL: u32 = 3u32;

// UpdateDetailObjectSurfaces
unsafe fn update_detail_object_surfaces(
    detail_object_surfaces: Ptr,
    ofr: Ptr,
    base_color: Ptr,
    base_normal: Ptr,
    transform: Ptr,
    model_id: i32,
) {
    unsafe {
        let mut matrix = transform.cast::<[f32; 16]>().read_unaligned();
        let transform = (&raw mut matrix).cast::<u8>();
        // TODO: Make sure we aren't duplicating code from Terrain.cpp
        {
            let range1: Ptr = detail_object_surfaces;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let detail_object_surface: Ptr = view::cursor(begin1);
                    {
                        ffi::delete_detail_object_surface(*detail_object_surface.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::vector_clear(detail_object_surfaces);
        ffi::vector_resize(
            detail_object_surfaces,
            view::elements::<112>(ffi::asset_ref_get(ofr).add(OBJECT_FILE_M_DETAIL_OBJECT_LAYERS))
                .len(),
        );
        let mut counter: i32 = 0i32;
        {
            let range1_2: Ptr = detail_object_surfaces;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let dos: Ptr = view::cursor(begin1_2);
                    {
                        *dos.cast::<Ptr>() = ffi::new_detail_object_surface();
                        let dol: Ptr = view::elements::<112>(
                            ffi::asset_ref_get(ofr).add(OBJECT_FILE_M_DETAIL_OBJECT_LAYERS),
                        )
                        .get(counter as u64);
                        {
                            let tmp = std::pin::pin!(Storage::<64>::new(None));
                            ffi::detail_object_surface_attach_to(
                                *dos.cast::<Ptr>(),
                                ffi::models_get_model(ffi::models_instance(), model_id),
                                tmp.create(|dst| {
                                    ffi::init_mat4(dst, transform);
                                }),
                            );
                        }
                        {
                            let tmp_2 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::detail_object_surface_get_tris_in_patches(
                                *dos.cast::<Ptr>(),
                                tmp_2.create(|dst| {
                                    ffi::init_mat4(dst, transform);
                                }),
                            );
                        }
                        ffi::detail_object_surface_load_detail_model(
                            *dos.cast::<Ptr>(),
                            dol.add(DETAIL_OBJECT_LAYER_OBJ_PATH),
                        );
                        ffi::detail_object_surface_load_weight_map(
                            *dos.cast::<Ptr>(),
                            dol.add(DETAIL_OBJECT_LAYER_WEIGHT_PATH),
                        );
                        ffi::detail_object_surface_set_density(
                            *dos.cast::<Ptr>(),
                            *dol.add(DETAIL_OBJECT_LAYER_DENSITY).cast::<f32>(),
                        );
                        ffi::detail_object_surface_set_normal_conform(
                            *dos.cast::<Ptr>(),
                            *dol.add(DETAIL_OBJECT_LAYER_NORMAL_CONFORM).cast::<f32>(),
                        );
                        ffi::detail_object_surface_set_min_embed(
                            *dos.cast::<Ptr>(),
                            *dol.add(DETAIL_OBJECT_LAYER_MIN_EMBED).cast::<f32>(),
                        );
                        *((*dos.cast::<Ptr>()).add(DETAIL_OBJECT_SURFACE_TINT_WEIGHT))
                            .cast::<f32>() =
                            *dol.add(DETAIL_OBJECT_LAYER_TINT_WEIGHT).cast::<f32>();
                        ffi::detail_object_surface_set_max_embed(
                            *dos.cast::<Ptr>(),
                            *dol.add(DETAIL_OBJECT_LAYER_MAX_EMBED).cast::<f32>(),
                        );
                        ffi::detail_object_surface_set_min_scale(
                            *dos.cast::<Ptr>(),
                            *dol.add(DETAIL_OBJECT_LAYER_MIN_SCALE).cast::<f32>(),
                        );
                        ffi::detail_object_surface_set_max_scale(
                            *dos.cast::<Ptr>(),
                            *dol.add(DETAIL_OBJECT_LAYER_MAX_SCALE).cast::<f32>(),
                        );
                        ffi::detail_object_surface_set_view_dist(
                            *dos.cast::<Ptr>(),
                            *dol.add(DETAIL_OBJECT_LAYER_VIEW_DIST).cast::<f32>(),
                        );
                        ffi::detail_object_surface_set_jitter_degrees(
                            *dos.cast::<Ptr>(),
                            *dol.add(DETAIL_OBJECT_LAYER_JITTER_DEGREES).cast::<f32>(),
                        );
                        ffi::detail_object_surface_set_overbright(
                            *dos.cast::<Ptr>(),
                            *dol.add(DETAIL_OBJECT_LAYER_OVERBRIGHT).cast::<f32>(),
                        );
                        ffi::detail_object_surface_set_collision_type(
                            *dos.cast::<Ptr>(),
                            *dol.add(DETAIL_OBJECT_LAYER_COLLISION_TYPE).cast::<u32>(),
                        );
                        ffi::detail_object_surface_set_base_textures(
                            *dos.cast::<Ptr>(),
                            base_color,
                            base_normal,
                        );
                        counter = counter.wrapping_add(1i32);
                    }
                }
                view::advance_cursor(begin1_2, 8);
            }
        }
    }
}

// EnvObject::EnvObject
pub(crate) unsafe extern "C" fn initialize_env_object_env_object(this: Ptr) {
    unsafe {
        *this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>() = NULL;
        *this.add(ENV_OBJECT_NO_NAVMESH).cast::<bool>() = false;
        *this
            .add(ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY)
            .cast::<bool>() = true;
        *this.add(ENV_OBJECT_CSG_MODIFIED).cast::<bool>() = false;
        *this.add(ENV_OBJECT_MODEL_ID).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(ENV_OBJECT_ATTACHED).cast::<Ptr>() = NULL;
        *this.add(ENV_OBJECT_PLACEHOLDER).cast::<bool>() = false;
        *this.add(ENV_OBJECT_ADDED_TO_PHYSICS_SCENE).cast::<bool>() = false;
        *this.add(OBJECT_COLLIDABLE).cast::<bool>() = true;
    }
}

// EnvObject::UpdateParentHierarchy
pub(crate) unsafe extern "C" fn env_object_update_parent_hierarchy(this: Ptr) {
    unsafe {
        let mut found_movement_object: bool = false;
        let mut obj: Ptr = this;
        'cycle_1: while !(*obj.add(OBJECT_PARENT).cast::<Ptr>()).is_null() {
            obj = *obj.add(OBJECT_PARENT).cast::<Ptr>();
            if (ffi::object_get_type(obj) as i32) == (MOVEMENT_OBJECT as i32) {
                found_movement_object = true;
                break 'cycle_1;
            }
        }
        if found_movement_object && (*this.add(ENV_OBJECT_ATTACHED).cast::<Ptr>()).is_null() {
            // object was not attached to a character and now is
            ffi::env_object_remove_physics_shape(this);
            *this.add(ENV_OBJECT_ATTACHED).cast::<Ptr>() = obj;
        } else {
            if !found_movement_object && !(*this.add(ENV_OBJECT_ATTACHED).cast::<Ptr>()).is_null() {
                // object was attached to a character and now is not
                ffi::env_object_create_physics_shape(this);
                *this.add(ENV_OBJECT_ATTACHED).cast::<Ptr>() = NULL;
            }
        }
    }
}

// EnvObject::HandleMaterialEvent
pub(crate) unsafe extern "C" fn env_object_handle_material_event(
    this: Ptr,
    the_event: Ptr,
    event_pos: Ptr,
    _tri: Ptr,
) {
    unsafe {
        let material_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let material = material_storage.create(|dst| {
            ffi::init_asset_ref(dst, this.add(ENV_OBJECT_OFR_MATERIAL));
        });
        ffi::material_handle_event(ffi::asset_ref_get_2(material), the_event, event_pos);
    }
}

// EnvObject::GetMaterialEvent
pub(crate) unsafe extern "C" fn env_object_get_material_event(
    this: Ptr,
    the_event: Ptr,
    _event_pos: Ptr,
    _tri: Ptr,
) -> Ptr {
    unsafe {
        let material_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let material = material_storage.create(|dst| {
            ffi::init_asset_ref(dst, this.add(ENV_OBJECT_OFR_MATERIAL));
        });
        ffi::material_get_event(ffi::asset_ref_get_2(material), the_event)
    }
}

// EnvObject::GetMaterialEvent
pub(crate) unsafe extern "C" fn env_object_get_material_event_2(
    this: Ptr,
    the_event: Ptr,
    _event_pos: Ptr,
    mod_value: Ptr,
    _tri: Ptr,
) -> Ptr {
    unsafe {
        let material_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let material = material_storage.create(|dst| {
            ffi::init_asset_ref(dst, this.add(ENV_OBJECT_OFR_MATERIAL));
        });
        ffi::material_get_event_2(ffi::asset_ref_get_2(material), the_event, mod_value)
    }
}

// EnvObject::~EnvObject
pub(crate) unsafe extern "C" fn destroy_env_object_env_object(this: Ptr) {
    unsafe {
        ffi::env_object_remove_physics_shape(this);
        {
            let range1: Ptr = this.add(ENV_OBJECT_DETAIL_OBJECT_SURFACES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let detail_object_surface: Ptr = view::cursor(begin1);
                    {
                        ffi::delete_detail_object_surface(*detail_object_surface.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// EnvObject::Draw
pub(crate) unsafe extern "C" fn env_object_draw(this: Ptr) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_env_object_draw().cast::<bool>() {
            return;
        }
        let instances_storage = std::pin::pin!(Storage::<8>::new(None));
        let instances = instances_storage.zeroed();
        *instances.cast::<Ptr>() = this;
        let camera: Ptr = ffi::active_cameras_get();
        let graphics: Ptr = ffi::graphics_instance();
        let proj_view_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj_view_mat = {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<64>::new(None));
            proj_view_mat_storage.create(|dst| {
                ffi::mat4_star(
                    dst,
                    tmp.create(|dst| {
                        ffi::camera_get_proj_matrix(dst, camera);
                    }),
                    tmp_2.create(|dst| {
                        ffi::camera_get_view_matrix(dst, camera);
                    }),
                );
            })
        };
        let prev_proj_view_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let prev_proj_view_mat = {
            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
            prev_proj_view_mat_storage.create(|dst| {
                ffi::mat4_star(
                    dst,
                    tmp_3.create(|dst| {
                        ffi::camera_get_proj_matrix(dst, camera);
                    }),
                    camera.add(CAMERA_PREV_VIEW_MAT),
                );
            })
        };
        let cam_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let cam_pos = cam_pos_storage.create(|dst| {
            ffi::camera_get_pos(camera).store(dst);
        });
        let shadow_matrix_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let shadow_matrix = shadow_matrix_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        ffi::vector_resize_2(shadow_matrix, 4i32 as u64);
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    {
                        let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::mat4_assign(
                            view::elements::<64>(shadow_matrix).get(i as u64),
                            tmp_4.create(|dst| {
                                ffi::mat4_star(
                                    dst,
                                    camera.add(CAMERA_BIAS_MATRIX),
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
        *ffi::global_last_ofr_is_valid().cast::<bool>() = false;
        ffi::env_object_draw_instances(
            this,
            instances,
            1i32,
            proj_view_mat,
            prev_proj_view_mat,
            shadow_matrix,
            cam_pos,
            K_FULL_DRAW,
        );
        ffi::env_object_after_draw_instances();
        ffi::env_object_draw_detail_object_instances(this, instances, 1i32, K_FULL_DRAW);
    }
}

// UpdateNormalOverride
pub(crate) unsafe extern "C" fn update_normal_override(obj: Ptr, model: Ptr) {
    unsafe {
        let _p240 = crate::graphics::frame_timers::zone(c"UpdateNormalOverride");
        ffi::vector_resize_3(
            obj.add(ENV_OBJECT_NORMAL_OVERRIDE),
            (view::elements::<4>(model.add(MODEL_FACES)).len()).wrapping_div(3i32 as u64),
        );
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::vector_resize_4(
                obj.add(ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM),
                (view::elements::<4>(model.add(MODEL_FACES)).len()).wrapping_div(3i32 as u64),
                tmp.create(|dst| {
                    (view::Components::<4>::splat(0.0f32)).store(dst);
                }),
            );
        }
        {
            let mut i: i32 = 0i32;
            let len: i32 = view::elements::<12>(obj.add(ENV_OBJECT_NORMAL_OVERRIDE)).len() as i32;
            while i < len {
                {
                    let vert_storage = std::pin::pin!(Storage::<36>::new(None));
                    let vert = vert_storage.create(|dst| crate::math::values::clear::<9>(dst));
                    {
                        let mut vert_index: i32 = 0i32;
                        while vert_index < 3i32 {
                            {
                                let start: i32 = (*(view::elements::<4>(model.add(MODEL_FACES))
                                    .get(i.wrapping_mul(3i32).wrapping_add(vert_index) as u64))
                                .cast::<u32>())
                                .wrapping_mul(3i32 as u32)
                                    as i32;
                                {
                                    let mut axis: i32 = 0i32;
                                    while axis < 3i32 {
                                        {
                                            *((array_element::<12>(vert, vert_index as isize))
                                                .wrapping_offset(
                                                    (axis as isize).wrapping_mul(4),
                                                ))
                                            .cast::<f32>() =
                                                *(view::elements::<4>(model.add(MODEL_VERTICES))
                                                    .get(start.wrapping_add(axis) as u64))
                                                .cast::<f32>();
                                        }
                                        axis = axis.wrapping_add(1i32);
                                    }
                                }
                                {
                                    let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                                    view::Components::<3>::load(tmp_2.create(|dst| {
                                        ffi::mat4_star_2(
                                            ffi::object_get_transform(obj),
                                            array_element::<12>(vert, vert_index as isize),
                                        )
                                        .store(dst);
                                    }))
                                    .store(array_element::<12>(vert, vert_index as isize));
                                }
                            }
                            vert_index = vert_index.wrapping_add(1i32);
                        }
                    }
                    let normal_storage = std::pin::pin!(Storage::<12>::new(None));
                    let normal = {
                        let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                        normal_storage.create(|dst| {
                            ffi::normalize(
                                dst,
                                tmp_5.create(|dst| {
                                    view::Components::<3>::load(tmp_3.create(|dst| {
                                        view::Components::<3>::load(vert.wrapping_add(12))
                                            .sub(view::Components::<3>::load(vert))
                                            .store(dst);
                                    }))
                                    .cross(view::Components::<3>::load(tmp_4.create(|dst| {
                                        view::Components::<3>::load(vert.wrapping_add(24))
                                            .sub(view::Components::<3>::load(vert))
                                            .store(dst);
                                    })))
                                    .store(dst);
                                }),
                            );
                        })
                    };
                    {
                        let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_8.create(|dst| {
                            ffi::mix(
                                dst,
                                tmp_6.create(|dst| {
                                    copy_bytes(normal, dst, 12);
                                }),
                                tmp_7.create(|dst| {
                                    ffi::vec4_xyz(
                                        dst,
                                        view::elements::<16>(
                                            obj.add(ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM),
                                        )
                                        .get(i as u64),
                                    );
                                }),
                                *((view::elements::<16>(
                                    obj.add(ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM),
                                )
                                .get(i as u64))
                                .wrapping_offset((3i32 as isize).wrapping_mul(4)))
                                .cast::<f32>(),
                            );
                        }))
                        .store(
                            view::elements::<12>(obj.add(ENV_OBJECT_NORMAL_OVERRIDE)).get(i as u64),
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// EnvObjectLayout
pub(crate) unsafe extern "C" fn env_object_layout() -> Ptr {
    unsafe {
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            let names_storage = std::pin::pin!(Storage::<88>::new(None));
            let names = names_storage.create(|dst| {
                {
                    zero_bytes(dst, 88);
                    *dst.add(0).cast::<Ptr>() = c_text(c"vertex_attrib");
                    *dst.add(8).cast::<Ptr>() = c_text(c"tangent_attrib");
                    *dst.add(16).cast::<Ptr>() = c_text(c"bitangent_attrib");
                    *dst.add(24).cast::<Ptr>() = c_text(c"normal_attrib");
                    *dst.add(32).cast::<Ptr>() = c_text(c"tex_coord_attrib");
                    *dst.add(40).cast::<Ptr>() = c_text(c"plant_stability_attrib");
                    *dst.add(48).cast::<Ptr>() = c_text(c"model_translation_attrib");
                    *dst.add(56).cast::<Ptr>() = c_text(c"model_scale_attrib");
                    *dst.add(64).cast::<Ptr>() = c_text(c"model_rotation_quat_attrib");
                    *dst.add(72).cast::<Ptr>() = c_text(c"color_tint_attrib");
                    *dst.add(80).cast::<Ptr>() = c_text(c"detail_scale_attrib");
                };
            });
            let sizes_storage = std::pin::pin!(Storage::<44>::new(None));
            let sizes = sizes_storage.create(|dst| {
                {
                    zero_bytes(dst, 44);
                    *dst.add(0).cast::<i32>() = 3i32;
                    *dst.add(4).cast::<i32>() = 3i32;
                    *dst.add(8).cast::<i32>() = 3i32;
                    *dst.add(12).cast::<i32>() = 3i32;
                    *dst.add(16).cast::<i32>() = 2i32;
                    *dst.add(20).cast::<i32>() = 3i32;
                    *dst.add(24).cast::<i32>() = 3i32;
                    *dst.add(28).cast::<i32>() = 3i32;
                    *dst.add(32).cast::<i32>() = 4i32;
                    *dst.add(36).cast::<i32>() = 4i32;
                    *dst.add(40).cast::<i32>() = 4i32;
                };
            });
            {
                let mut i: i32 = 0i32;
                while i < (11u64 as i32) {
                    {
                        ffi::vertex_layout_add(
                            layout,
                            *(array_element::<8>(names, i as isize)).cast::<Ptr>(),
                            i as u32,
                            *(array_element::<4>(sizes, i as isize)).cast::<i32>(),
                        );
                        ffi::vertex_layout_set_divisor(
                            layout,
                            i as u32,
                            (if i >= 6i32 { 1i32 } else { 0i32 }) as u32,
                        );
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
        layout
    }
}

// BeginEnvObjectLayout

// The model's buffers and this batch's instance data, into the layout (what
// SetupAttribPointers did with the engine's VAO)
pub(crate) unsafe extern "C" fn begin_env_object_layout(
    shader_is_v1_5_or_greater: bool,
    model: Ptr,
    instance_vbos: Ptr,
    the_shader: i32,
    graphics: Ptr,
) {
    unsafe {
        let attrib_envobj_instancing: bool = *ffi::global_g_attrib_envobj_instancing_support()
            .cast::<bool>()
            && *ffi::global_g_attrib_envobj_instancing_enabled().cast::<bool>();
        let attrib_count: i32 = (if shader_is_v1_5_or_greater {
            if attrib_envobj_instancing {
                11u64
            } else {
                7u64
            }
        } else {
            6u64
        }) as i32;
        let model_vbos_storage = std::pin::pin!(Storage::<48>::new(None));
        let model_vbos = model_vbos_storage.create(|dst| {
            {
                zero_bytes(dst, 48);
                *dst.add(0).cast::<Ptr>() = model.add(MODEL_VBO_VERTICES);
                *dst.add(8).cast::<Ptr>() = model.add(MODEL_VBO_TANGENTS);
                *dst.add(16).cast::<Ptr>() = model.add(MODEL_VBO_BITANGENTS);
                *dst.add(24).cast::<Ptr>() = model.add(MODEL_VBO_NORMALS);
                *dst.add(32).cast::<Ptr>() = model.add(MODEL_VBO_TEX_COORDS);
                *dst.add(40).cast::<Ptr>() = model.add(MODEL_VBO_AUX);
            };
        });
        let sizes_storage = std::pin::pin!(Storage::<44>::new(None));
        let sizes = sizes_storage.create(|dst| {
            {
                zero_bytes(dst, 44);
                *dst.add(0).cast::<i32>() = 3i32;
                *dst.add(4).cast::<i32>() = 3i32;
                *dst.add(8).cast::<i32>() = 3i32;
                *dst.add(12).cast::<i32>() = 3i32;
                *dst.add(16).cast::<i32>() = 2i32;
                *dst.add(20).cast::<i32>() = 3i32;
                *dst.add(24).cast::<i32>() = 3i32;
                *dst.add(28).cast::<i32>() = 3i32;
                *dst.add(32).cast::<i32>() = 4i32;
                *dst.add(36).cast::<i32>() = 4i32;
                *dst.add(40).cast::<i32>() = 4i32;
            };
        });
        let buffers_storage = std::pin::pin!(Storage::<44>::new(None));
        let buffers = buffers_storage.create(|dst| {
            {
                zero_bytes(dst, 44);
                *dst.add(0).cast::<u32>() = 0i32 as u32;
            };
        });
        let offsets_storage = std::pin::pin!(Storage::<88>::new(None));
        let offsets = offsets_storage.create(|dst| {
            {
                zero_bytes(dst, 88);
                *dst.add(0).cast::<i64>() = 0i32 as i64;
            };
        });
        let strides_storage = std::pin::pin!(Storage::<44>::new(None));
        let strides = strides_storage.create(|dst| {
            {
                zero_bytes(dst, 44);
                *dst.add(0).cast::<i32>() = 0i32;
            };
        });
        let mut enabled: u32 = 0i32 as u32;
        {
            let mut i: i32 = 0i32;
            while i < attrib_count {
                {
                    if i < 6i32 {
                        if ffi::vbo_container_valid(
                            *(array_element::<8>(model_vbos, i as isize)).cast::<Ptr>(),
                        ) {
                            *(array_element::<4>(buffers, i as isize)).cast::<u32>() =
                                ffi::vbo_container_id(
                                    *(array_element::<8>(model_vbos, i as isize)).cast::<Ptr>(),
                                );
                            enabled = enabled | 1u32.wrapping_shl(i as u32);
                        }
                    } else {
                        let ring: Ptr =
                            *(array_element::<8>(instance_vbos, i.wrapping_sub(6i32) as isize))
                                .cast::<Ptr>();
                        if ffi::vbo_ring_container_valid(ring) {
                            *(array_element::<4>(buffers, i as isize)).cast::<u32>() =
                                ffi::vbo_ring_container_id(ring);
                            *(array_element::<8>(offsets, i as isize)).cast::<i64>() =
                                ffi::vbo_ring_container_offset(ring) as i64;
                            enabled = enabled | 1u32.wrapping_shl(i as u32);
                        }
                    }
                    *(array_element::<4>(strides, i as isize)).cast::<i32>() =
                        (*(array_element::<4>(sizes, i as isize)).cast::<i32>() as u64)
                            .wrapping_mul(4u64) as i32;
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::graphics_begin_vertex_layout(
            graphics,
            ffi::env_object_layout(),
            the_shader,
            enabled,
            buffers,
            offsets,
            strides,
            ffi::vbo_container_id(model.add(MODEL_VBO_FACES)),
        );
    }
}

// EnvObject::DrawInstances
pub(crate) unsafe extern "C" fn env_object_draw_instances(
    this: Ptr,
    instance_array: Ptr,
    num_instances: i32,
    proj_view_matrix: Ptr,
    prev_proj_view_matrix: Ptr,
    shadow_matrix: Ptr,
    cam_pos: Ptr,
    type_value: u32,
) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_env_object_draw_instances().cast::<bool>() {
            return;
        }
        if *ffi::global_g_debug_runtime_disable_env_object_draw_instances_transparent()
            .cast::<bool>()
            && *this.add(OBJECT_TRANSPARENT).cast::<bool>()
        {
            return;
        }
        if ((type_value as i32) == (K_DRAW_DEPTH_ONLY as i32))
            && *this.add(OBJECT_TRANSPARENT).cast::<bool>()
        {
            return;
        }
        let _p324 = crate::graphics::frame_timers::gpu_zone(c"EnvObject::DrawInstances");
        if *ffi::global_g_draw_collision().cast::<bool>() {
            if (ffi::env_object_get_collision_model_id(this) == 1i32.wrapping_neg())
                || *((ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_NO_COLLISION))
                    .cast::<bool>()
            {
                return;
            }
        }
        // Tessellation is ignored when preloading shaders right now because the use-case isn't obvious.
        // Is it set once? Is it per-object? Where would it be set?
        let use_tesselation: bool = false;
        let shaders: Ptr = ffi::shaders_instance();
        let models: Ptr = ffi::models_instance();
        let graphics: Ptr = ffi::graphics_instance();
        let textures: Ptr = ffi::textures_instance();
        let timer: Ptr = ffi::global_game_timer();
        let mut model: Ptr =
            ffi::models_get_model(models, *this.add(ENV_OBJECT_MODEL_ID).cast::<i32>());
        if *ffi::global_g_draw_collision().cast::<bool>() {
            model = ffi::models_get_model(models, ffi::env_object_get_collision_model_id(this));
        }
        let cam: Ptr = ffi::active_cameras_get();
        let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
        let gl_state = gl_state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() =
            !(*((ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_DOUBLE_SIDED))
                .cast::<bool>());
        *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = true;
        if (type_value as i32) == (K_DECAL as i32) {
            *gl_state.add(GL_STATE_BLEND).cast::<bool>() = true;
            *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
        } else {
            if *this.add(OBJECT_TRANSPARENT).cast::<bool>() {
                *gl_state.add(GL_STATE_BLEND).cast::<bool>() = false;
                *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
                if *ffi::global_g_simple_water().cast::<bool>() {
                    *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = true;
                }
            } else {
                *gl_state.add(GL_STATE_BLEND).cast::<bool>() = false;
                *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = true;
            }
        }
        ffi::graphics_set_gl_state(graphics, gl_state);
        if *graphics
            .add(GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE)
            .cast::<bool>()
        {
            ffi::graphics_set_alpha_to_coverage(
                graphics,
                !(*this.add(OBJECT_TRANSPARENT).cast::<bool>()),
            );
        }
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
        let mut the_shader: i32 = *ffi::global_last_shader().cast::<i32>();
        let mut use_textures: bool = true;
        if (((type_value as i32) == (K_DRAW_DEPTH_ONLY as i32))
            || ((type_value as i32) == (K_DRAW_DEPTH_NO_AA as i32)))
            || ((type_value as i32) == (K_DRAW_ALL_SHADOW_CASCADES as i32))
        {
            use_textures = false;
        }
        let mut shader_changed: bool = true;
        if *ffi::global_last_ofr_is_valid().cast::<bool>()
            && ffi::std_equal(
                (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_SHADER_NAME),
                ffi::global_last_ofr_shader_name(),
            )
        {
            shader_changed = false;
        }
        if shader_changed {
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
            if (*ffi::global_g_make_invisible_visible().cast::<bool>()
                && (ffi::basic_string_find(
                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_SHADER_NAME),
                    c_text(c"#INVISIBLE"),
                ) != u64::MAX))
                && ((type_value as i32) == (K_FULL_DRAW as i32))
            {
                let index: u64 = ffi::basic_string_find(
                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_SHADER_NAME),
                    c_text(c"#INVISIBLE"),
                );
                let name_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let name = name_storage.create(|dst| {
                    ffi::basic_string_substr(
                        dst,
                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_SHADER_NAME),
                        0i32 as u64,
                        index,
                    );
                });
                {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_add_assign(
                        name,
                        tmp.create(|dst| {
                            ffi::basic_string_substr_2(
                                dst,
                                (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                    .add(OBJECT_FILE_SHADER_NAME),
                                index.wrapping_add(ffi::strlen(c_text(c"#INVISIBLE"))),
                            );
                        }),
                    );
                }
                ffi::strcpy(*shader_str.cast::<Ptr>(), view::characters(name).first);
                *this.add(ENV_OBJECT_PLACEHOLDER).cast::<bool>() = true;
            } else {
                ffi::strcpy(
                    *shader_str.cast::<Ptr>(),
                    view::characters(
                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_SHADER_NAME),
                    )
                    .first,
                );
            }
            if ((((type_value as i32) == (K_DRAW_DEPTH_ONLY as i32))
                || ((type_value as i32) == (K_DRAW_DEPTH_NO_AA as i32)))
                || ((type_value as i32) == (K_DRAW_ALL_SHADOW_CASCADES as i32)))
                || ((type_value as i32) == (K_WIREFRAME as i32))
            {
            } else {
                if (type_value as i32) == (K_DECAL as i32) {
                    ffi::format_string(
                        *shader_str.wrapping_add(8).cast::<Ptr>(),
                        k_shader_str_size,
                        c_text(c"%s #DECAL"),
                        *shader_str.cast::<Ptr>(),
                    );
                    ffi::std_swap(shader_str, shader_str.wrapping_add(8));
                }
            }
            if crate::internal::config::lookup::boolean("decal_normals") {
                ffi::format_string(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #DECAL_NORMALS"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            }
            if *ffi::global_g_draw_collision().cast::<bool>() {
                ffi::format_string(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #COLLISION"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            }
            if *this.add(ENV_OBJECT_PLACEHOLDER).cast::<bool>() {
                ffi::format_string(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #HALFTONE_STIPPLE"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            }
            if (type_value as i32) == (K_WIREFRAME as i32) {
                ffi::format_string(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #WIREFRAME"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            }
            ffi::format_string_2(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s %s"),
                *shader_str.cast::<Ptr>(),
                *ffi::global_global_shader_suffix().cast::<Ptr>(),
            );
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                the_shader = ffi::shaders_return_program(
                    shaders,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, *shader_str.wrapping_add(8).cast::<Ptr>());
                    }),
                    if use_tesselation {
                        K_TESSELATION
                    } else {
                        K_NONE
                    },
                );
            }
            *ffi::global_last_shader().cast::<i32>() = the_shader;
            ffi::shaders_set_program(shaders, the_shader);
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4(
                    shaders,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"projection_view_mat"));
                    }),
                    ffi::mat4_as_const_float(proj_view_matrix),
                );
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4(
                    shaders,
                    tmp_5.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"prev_projection_view_mat"));
                    }),
                    ffi::mat4_as_const_float(prev_proj_view_matrix),
                );
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_float(
                    shaders,
                    tmp_6.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"time"));
                    }),
                    tmp_7.put(ffi::timer_get_render_time(timer)),
                );
            }
            {
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_vec3(
                    shaders,
                    tmp_8.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"cam_pos"));
                    }),
                    cam_pos,
                );
            }
            if (type_value as i32) == (K_FULL_DRAW as i32) {
                if !shadow_matrix.is_null() {
                    let temp_shadow_matrix_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                    let temp_shadow_matrix = temp_shadow_matrix_storage.create(|dst| {
                        ffi::init_vector_2(dst, shadow_matrix);
                    });
                    if *ffi::global_g_simple_shadows().cast::<bool>()
                        || !(*ffi::global_g_level_shadows().cast::<bool>())
                    {
                        {
                            let tmp_9 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::mat4_assign(
                                view::elements::<64>(temp_shadow_matrix).get(3i32 as u64),
                                tmp_9.create(|dst| {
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
                        let tmp_10 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_mat4_array(
                            shaders,
                            tmp_10.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"shadow_matrix"));
                            }),
                            temp_shadow_matrix,
                        );
                    }
                }
                {
                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_vec3(
                        shaders,
                        tmp_11.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"ws_light"));
                        }),
                        ((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_PRIMARY_LIGHT))
                        .add(SCENE_LIGHT_POS),
                    );
                }
                {
                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_13 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::shaders_set_uniform_vec4(
                        shaders,
                        tmp_12.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"primary_light_color"));
                        }),
                        tmp_13.create(|dst| {
                            ({
                                let v = view::Components::<3>::load(
                                    ((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                        .add(SCENE_GRAPH_PRIMARY_LIGHT))
                                    .add(SCENE_LIGHT_COLOR),
                                )
                                .0;
                                view::Components::<4>([
                                    v[0],
                                    v[1],
                                    v[2],
                                    *(((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                        .add(SCENE_GRAPH_PRIMARY_LIGHT))
                                    .add(SCENE_LIGHT_INTENSITY))
                                    .cast::<f32>(),
                                ])
                            })
                            .store(dst);
                        }),
                    );
                }
            }
        }
        ffi::textures_bind_texture(
            textures,
            view::elements::<16>(this.add(ENV_OBJECT_TEXTURE_REF)).get(0i32 as u64),
            0i32,
        );
        if use_textures {
            ffi::textures_bind_texture(
                textures,
                view::elements::<16>(this.add(ENV_OBJECT_NORMAL_TEXTURE_REF)).get(0i32 as u64),
                1i32,
            );
            if !(view::elements::<16>(this.add(ENV_OBJECT_TRANSLUCENCY_TEXTURE_REF)).is_empty()) {
                ffi::textures_bind_texture(
                    textures,
                    view::elements::<16>(this.add(ENV_OBJECT_TRANSLUCENCY_TEXTURE_REF))
                        .get(0i32 as u64),
                    5i32,
                );
            }
            if ffi::asset_ref_valid(this.add(ENV_OBJECT_WEIGHT_MAP_REF)) {
                ffi::textures_bind_texture(textures, this.add(ENV_OBJECT_WEIGHT_MAP_REF), 5i32);
                let temp_2_storage = std::pin::pin!(Storage::<16>::new(None));
                let temp_2 = temp_2_storage.create(|dst| {
                    (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 0.0f32])).store(dst);
                });
                {
                    let mut i: u32 = 0i32 as u32;
                    while (i as u64)
                        < view::elements::<4>(this.add(ENV_OBJECT_DETAIL_TEXTURE_COLOR_INDICES))
                            .len()
                    {
                        {
                            *(temp_2.wrapping_offset(((i as i32) as isize).wrapping_mul(4)))
                                .cast::<f32>() = *(view::elements::<4>(
                                this.add(ENV_OBJECT_DETAIL_TEXTURE_COLOR_INDICES),
                            )
                            .get(i as u64))
                            .cast::<u32>() as f32;
                        }
                        i = i.wrapping_add(1u32);
                    }
                }
                {
                    let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_vec4(
                        shaders,
                        tmp_14.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"detail_color_indices"));
                        }),
                        temp_2,
                    );
                }
                {
                    let mut i_2: u32 = 0i32 as u32;
                    while (i_2 as u64)
                        < view::elements::<4>(this.add(ENV_OBJECT_DETAIL_TEXTURE_NORMAL_INDICES))
                            .len()
                    {
                        {
                            *(temp_2.wrapping_offset(((i_2 as i32) as isize).wrapping_mul(4)))
                                .cast::<f32>() = *(view::elements::<4>(
                                this.add(ENV_OBJECT_DETAIL_TEXTURE_NORMAL_INDICES),
                            )
                            .get(i_2 as u64))
                            .cast::<u32>() as f32;
                        }
                        i_2 = i_2.wrapping_add(1u32);
                    }
                }
                {
                    let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_vec4(
                        shaders,
                        tmp_15.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"detail_normal_indices"));
                        }),
                        temp_2,
                    );
                }
                {
                    let mut i_3: u32 = 0i32 as u32;
                    while (i_3 as u64)
                        < view::elements::<16>(this.add(ENV_OBJECT_DETAIL_TEXTURE_COLOR_SRGB)).len()
                    {
                        {
                            let k_buf_size: i32 = 256i32;
                            let buf_2_storage = std::pin::pin!(Storage::<256>::new(None));
                            let buf_2 = buf_2_storage.zeroed();
                            ffi::format_string_3(buf_2, k_buf_size, c_text(c"avg_color%d"), i_3);
                            {
                                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_set_uniform_vec4(
                                    shaders,
                                    tmp_16.create(|dst| {
                                        ffi::init_basic_string(dst, buf_2);
                                    }),
                                    view::elements::<16>(
                                        this.add(ENV_OBJECT_DETAIL_TEXTURE_COLOR_SRGB),
                                    )
                                    .get(i_3 as u64),
                                );
                            }
                        }
                        i_3 = i_3.wrapping_add(1u32);
                    }
                }
            }
            if shader_changed {
                {
                    let tmp_17 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::textures_bind_texture_2(
                        textures,
                        tmp_17.create(|dst| {
                            ffi::sky_get_specular_cube_map_texture(
                                dst,
                                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_SKY))
                                .cast::<Ptr>(),
                            );
                        }),
                        2i32,
                    );
                }
                if *ffi::global_g_simple_shadows().cast::<bool>()
                    || !(*ffi::global_g_level_shadows().cast::<bool>())
                {
                    ffi::textures_bind_texture_2(
                        textures,
                        graphics.add(GRAPHICS_STATIC_SHADOW_DEPTH_REF),
                        4i32,
                    );
                } else {
                    ffi::textures_bind_texture_2(
                        textures,
                        graphics.add(GRAPHICS_CASCADE_SHADOW_DEPTH_REF),
                        4i32,
                    );
                }
                if *(((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                .add(LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED))
                .cast::<bool>()
                    && ffi::texture_ref_valid(
                        ((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                        .add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX),
                    )
                {
                    ffi::textures_bind_texture_2(
                        textures,
                        ((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                        .add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX),
                        16i32,
                    );
                }
                if ffi::asset_ref_valid(this.add(ENV_OBJECT_WEIGHT_MAP_REF)) {
                    {
                        let tmp_18 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::textures_bind_texture_2(
                            textures,
                            tmp_18.create(|dst| {
                                ffi::textures_get_detail_color_array(dst, textures);
                            }),
                            6i32,
                        );
                    }
                    {
                        let tmp_19 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::textures_bind_texture_2(
                            textures,
                            tmp_19.create(|dst| {
                                ffi::textures_get_detail_normal_array(dst, textures);
                            }),
                            7i32,
                        );
                    }
                }
            }
        }
        if (((type_value as i32) == (K_FULL_DRAW as i32))
            || ((type_value as i32) == (K_WIREFRAME as i32)))
            && shader_changed
        {
            let _p516 = crate::graphics::frame_timers::zone(c"kFullDraw uniforms");
            {
                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_float(
                    shaders,
                    tmp_20.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"haze_mult"));
                    }),
                    (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_HAZE_MULT),
                );
            }
            {
                let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_22 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int(
                    shaders,
                    tmp_21.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"reflection_capture_num"));
                    }),
                    tmp_22.put(
                        view::elements::<64>(
                            (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_REF_CAP_MATRIX),
                        )
                        .len() as i32,
                    ),
                );
            }
            if !(view::elements::<64>(
                (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_REF_CAP_MATRIX),
            )
            .is_empty())
            {
                {};
                {
                    let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_mat4_array(
                        shaders,
                        tmp_23.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"reflection_capture_matrix"));
                        }),
                        (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_REF_CAP_MATRIX),
                    );
                }
                {
                    let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_mat4_array(
                        shaders,
                        tmp_24.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"reflection_capture_matrix_inverse"),
                            );
                        }),
                        (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_REF_CAP_MATRIX_INVERSE),
                    );
                }
            }
            if ffi::light_probe_collection_shader_num_light_probes(
                (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
            ) == 0i32
            {
                {
                    let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_26 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_25.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"light_volume_num"));
                        }),
                        tmp_26.put(0i32),
                    );
                }
                {
                    let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_28 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_27.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"num_tetrahedra"));
                        }),
                        tmp_28.put(0i32),
                    );
                }
                {
                    let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_30 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_29.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"num_light_probes"));
                        }),
                        tmp_30.put(0i32),
                    );
                }
            } else {
                let light_volume_matrix_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let light_volume_matrix = light_volume_matrix_storage.create(|dst| {
                    ffi::init_vector(dst);
                });
                let light_volume_matrix_inverse_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let light_volume_matrix_inverse =
                    light_volume_matrix_inverse_storage.create(|dst| {
                        ffi::init_vector(dst);
                    });
                {
                    let range3: Ptr = (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_LIGHT_VOLUME_OBJECTS);
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3).last);
                    });
                    while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let obj: Ptr = *view::cursor(begin3).cast::<Ptr>();
                            {
                                let mat: Ptr = ffi::object_get_transform(obj);
                                ffi::vector_push_back(light_volume_matrix, mat);
                                {
                                    let tmp_31 = std::pin::pin!(Storage::<64>::new(None));
                                    ffi::vector_push_back_2(
                                        light_volume_matrix_inverse,
                                        tmp_31.create(|dst| {
                                            ffi::invert(dst, mat);
                                        }),
                                    );
                                }
                            }
                        }
                        view::advance_cursor(begin3, 8);
                    }
                }
                {
                    let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_33 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_32.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"light_volume_num"));
                        }),
                        tmp_33.put(view::elements::<64>(light_volume_matrix).len() as i32),
                    );
                }
                if !(view::elements::<64>(light_volume_matrix).is_empty()) {
                    {};
                    {
                        let tmp_34 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_mat4_array(
                            shaders,
                            tmp_34.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"light_volume_matrix"));
                            }),
                            light_volume_matrix,
                        );
                    }
                    {
                        let tmp_35 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_mat4_array(
                            shaders,
                            tmp_35.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"light_volume_matrix_inverse"));
                            }),
                            light_volume_matrix_inverse,
                        );
                    }
                }
                {
                    let tmp_36 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_37 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_36.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"num_tetrahedra"));
                        }),
                        tmp_37.put(ffi::light_probe_collection_shader_num_tetrahedra(
                            (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                        )),
                    );
                }
                {
                    let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_39 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_38.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"num_light_probes"));
                        }),
                        tmp_39.put(ffi::light_probe_collection_shader_num_light_probes(
                            (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                        )),
                    );
                }
                {
                    let tmp_40 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_vec3(
                        shaders,
                        tmp_40.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"grid_bounds_min"));
                        }),
                        (((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                        .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP))
                        .add(GRID_LOOKUP_BOUNDS),
                    );
                }
                {
                    let tmp_41 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_vec3(
                        shaders,
                        tmp_41.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"grid_bounds_max"));
                        }),
                        ((((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                        .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP))
                        .add(GRID_LOOKUP_BOUNDS))
                        .wrapping_add(12),
                    );
                }
                {
                    let tmp_42 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_42.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"subdivisions_x"));
                        }),
                        (((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                        .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP))
                        .add(GRID_LOOKUP_SUBDIVISIONS),
                    );
                }
                {
                    let tmp_43 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_43.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"subdivisions_y"));
                        }),
                        ((((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                        .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP))
                        .add(GRID_LOOKUP_SUBDIVISIONS))
                        .wrapping_add(4),
                    );
                }
                {
                    let tmp_44 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_44.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"subdivisions_z"));
                        }),
                        ((((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                        .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP))
                        .add(GRID_LOOKUP_SUBDIVISIONS))
                        .wrapping_add(8),
                    );
                }
                {
                    let tmp_45 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int_2(
                        shaders,
                        ffi::shaders_get_tex_uniform(shaders, 12i32),
                        tmp_45.put(12i32),
                    );
                }
                {
                    let tmp_46 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int_2(
                        shaders,
                        ffi::shaders_get_tex_uniform(shaders, 11i32),
                        tmp_46.put(11i32),
                    );
                }
            }
            if (*ffi::global_g_no_reflection_capture().cast::<bool>() as i32) == (false as i32) {
                ffi::textures_bind_texture_2(
                    textures,
                    (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_CUBEMAPS),
                    19i32,
                );
            }
            if use_textures {
                let _p560 = crate::graphics::frame_timers::zone(c"Decals and lights");
                ffi::scene_graph_bind_decals(
                    *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                    the_shader,
                );
                ffi::scene_graph_bind_lights(
                    *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                    the_shader,
                );
            }
            ffi::textures_bind_texture_2(
                textures,
                graphics
                    .add(GRAPHICS_POST_EFFECTS)
                    .add(POST_EFFECTS_TEMP_SCREEN_TEX),
                17i32,
            );
            ffi::textures_bind_texture_2(textures, graphics.add(GRAPHICS_SCREEN_DEPTH_TEX), 18i32);
        }
        if !(*model.add(MODEL_VBO_LOADED).cast::<bool>()) {
            ffi::model_create_vbo(model);
        }
        let mut vertex_version_major: i32 = 0i32;
        let mut vertex_version_minor: i32 = 0i32;
        let mut fragment_version_major: i32 = 0i32;
        let mut fragment_version_minor: i32 = 0i32;
        ffi::shaders_get_program_overgrowth_version(
            shaders,
            the_shader,
            (&raw mut vertex_version_major).cast::<u8>(),
            (&raw mut vertex_version_minor).cast::<u8>(),
            (&raw mut fragment_version_major).cast::<u8>(),
            (&raw mut fragment_version_minor).cast::<u8>(),
        );
        let shader_is_v1_5_or_greater: bool = (((vertex_version_major >= 1i32)
            && (vertex_version_minor >= 5i32))
            && (fragment_version_major >= 1i32))
            && (fragment_version_minor >= 5i32);
        let mut k_batch_size: i32 = if shader_is_v1_5_or_greater {
            256i32.wrapping_mul(
                if !(*ffi::global_g_ubo_batch_multiplier_force_1x().cast::<bool>()) {
                    ubo_batch_size_multiplier
                } else {
                    1i32
                },
            )
        } else {
            100i32
        };
        let ignore_multiplier: bool = true;
        static ONCE_ENV_OBJECT_MODEL_TRANSLATION_INSTANCE_VBO: OnceValue<64> =
            OnceValue::new(Some(ffi::drop_vbo_ring_container));
        let env_object_model_translation_instance_vbo =
            ONCE_ENV_OBJECT_MODEL_TRANSLATION_INSTANCE_VBO.get(|dst| {
                ffi::init_vbo_ring_container(
                    dst,
                    (12u64.wrapping_mul(k_batch_size as u64)).wrapping_mul(16i32 as u64) as u32,
                    (((K_VBO_FLOAT as i32) | (K_VBO_STREAM as i32)) | (K_VBO_FRAME as i32)) as i8,
                    ignore_multiplier,
                );
            });
        static ONCE_ENV_OBJECT_MODEL_SCALE_INSTANCE_VBO: OnceValue<64> =
            OnceValue::new(Some(ffi::drop_vbo_ring_container));
        let env_object_model_scale_instance_vbo =
            ONCE_ENV_OBJECT_MODEL_SCALE_INSTANCE_VBO.get(|dst| {
                ffi::init_vbo_ring_container(
                    dst,
                    (12u64.wrapping_mul(k_batch_size as u64)).wrapping_mul(15i32 as u64) as u32,
                    (((K_VBO_FLOAT as i32) | (K_VBO_STREAM as i32)) | (K_VBO_FRAME as i32)) as i8,
                    ignore_multiplier,
                );
            });
        static ONCE_ENV_OBJECT_MODEL_ROTATION_QUAT_INSTANCE_VBO: OnceValue<64> =
            OnceValue::new(Some(ffi::drop_vbo_ring_container));
        let env_object_model_rotation_quat_instance_vbo =
            ONCE_ENV_OBJECT_MODEL_ROTATION_QUAT_INSTANCE_VBO.get(|dst| {
                ffi::init_vbo_ring_container(
                    dst,
                    (16u64.wrapping_mul(k_batch_size as u64)).wrapping_mul(17i32 as u64) as u32,
                    (((K_VBO_FLOAT as i32) | (K_VBO_STREAM as i32)) | (K_VBO_FRAME as i32)) as i8,
                    ignore_multiplier,
                );
            });
        static ONCE_ENV_OBJECT_COLOR_TINT_INSTANCE_VBO: OnceValue<64> =
            OnceValue::new(Some(ffi::drop_vbo_ring_container));
        let env_object_color_tint_instance_vbo =
            ONCE_ENV_OBJECT_COLOR_TINT_INSTANCE_VBO.get(|dst| {
                ffi::init_vbo_ring_container(
                    dst,
                    (16u64.wrapping_mul(k_batch_size as u64)).wrapping_mul(14i32 as u64) as u32,
                    (((K_VBO_FLOAT as i32) | (K_VBO_STREAM as i32)) | (K_VBO_FRAME as i32)) as i8,
                    ignore_multiplier,
                );
            });
        static ONCE_ENV_OBJECT_DETAIL_SCALE_INSTANCE_VBO: OnceValue<64> =
            OnceValue::new(Some(ffi::drop_vbo_ring_container));
        let env_object_detail_scale_instance_vbo =
            ONCE_ENV_OBJECT_DETAIL_SCALE_INSTANCE_VBO.get(|dst| {
                ffi::init_vbo_ring_container(
                    dst,
                    (16u64.wrapping_mul(k_batch_size as u64)).wrapping_mul(18i32 as u64) as u32,
                    (((K_VBO_FLOAT as i32) | (K_VBO_STREAM as i32)) | (K_VBO_FRAME as i32)) as i8,
                    ignore_multiplier,
                );
            });
        let attrib_envobj_instancing: bool = (shader_is_v1_5_or_greater
            && *ffi::global_g_attrib_envobj_instancing_support().cast::<bool>())
            && *ffi::global_g_attrib_envobj_instancing_enabled().cast::<bool>();
        let instance_block_index: i32 =
            ffi::shaders_get_ubo_bind_index(shaders, the_shader, c_text(c"InstanceInfo"));
        if attrib_envobj_instancing || ((instance_block_index as u32) != 4294967295u32) {
            let block_size: i32 = if !attrib_envobj_instancing {
                ffi::shaders_return_shader_block_size(shaders, instance_block_index, the_shader)
            } else {
                1i32.wrapping_neg()
            };
            static ONCE_ENV_OBJECT_INSTANCE_BUFFER: OnceValue<24> = OnceValue::new(None);
            let env_object_instance_buffer = ONCE_ENV_OBJECT_INSTANCE_BUFFER.get(|dst| {
                ffi::init_uniform_ring_buffer(dst);
            });
            if !attrib_envobj_instancing
                && (*env_object_instance_buffer
                    .add(UNIFORM_RING_BUFFER_GL_ID)
                    .cast::<i32>()
                    == 1i32.wrapping_neg())
            {
                ffi::uniform_ring_buffer_create(
                    env_object_instance_buffer,
                    2i32.wrapping_mul(1024i32).wrapping_mul(1024i32),
                );
            }
            if *ffi::global_g_draw_collision().cast::<bool>() {
                k_batch_size = 1i32;
            }
            static ONCE_BLOCK_BUFFER: OnceValue<131072> = OnceValue::new(None);
            let block_buffer = ONCE_BLOCK_BUFFER.get(|_dst| {});
            // For shaders v1.5 or greater
            static ONCE_MODEL_TRANSLATION_BUFFER: OnceValue<24> =
                OnceValue::new(Some(ffi::drop_vector_2));
            let model_translation_buffer = ONCE_MODEL_TRANSLATION_BUFFER.get(|dst| {
                ffi::init_vector_3(dst);
            });
            if shader_is_v1_5_or_greater {
                ffi::vector_resize_3(model_translation_buffer, k_batch_size as u64);
            }
            static ONCE_MODEL_SCALE_BUFFER: OnceValue<24> =
                OnceValue::new(Some(ffi::drop_vector_2));
            let model_scale_buffer = ONCE_MODEL_SCALE_BUFFER.get(|dst| {
                ffi::init_vector_3(dst);
            });
            static ONCE_MODEL_ROTATION_QUAT_BUFFER: OnceValue<24> =
                OnceValue::new(Some(ffi::drop_vector_3));
            let model_rotation_quat_buffer = ONCE_MODEL_ROTATION_QUAT_BUFFER.get(|dst| {
                ffi::init_vector_4(dst);
            });
            static ONCE_COLOR_TINT_BUFFER: OnceValue<24> = OnceValue::new(Some(ffi::drop_vector_3));
            let color_tint_buffer = ONCE_COLOR_TINT_BUFFER.get(|dst| {
                ffi::init_vector_4(dst);
            });
            static ONCE_DETAIL_SCALE_BUFFER: OnceValue<24> =
                OnceValue::new(Some(ffi::drop_vector_3));
            let detail_scale_buffer = ONCE_DETAIL_SCALE_BUFFER.get(|dst| {
                ffi::init_vector_4(dst);
            });
            if attrib_envobj_instancing {
                ffi::vector_resize_3(model_scale_buffer, k_batch_size as u64);
                ffi::vector_resize_5(model_rotation_quat_buffer, k_batch_size as u64);
                ffi::vector_resize_5(color_tint_buffer, k_batch_size as u64);
                ffi::vector_resize_5(detail_scale_buffer, k_batch_size as u64);
            }
            // For legacy shaders
            static ONCE_MODEL_MAT_BUFFER: OnceValue<24> = OnceValue::new(Some(ffi::drop_vector));
            let _model_mat_buffer = ONCE_MODEL_MAT_BUFFER.get(|dst| {
                ffi::init_vector(dst);
            });
            static ONCE_MODEL_ROTATION_MAT_BUFFER: OnceValue<24> =
                OnceValue::new(Some(ffi::drop_vector_3));
            let _model_rotation_mat_buffer = ONCE_MODEL_ROTATION_MAT_BUFFER.get(|dst| {
                ffi::init_vector_4(dst);
            });
            {
                let mut i_4: i32 = 0i32;
                while i_4 < num_instances {
                    {
                        // For shaders v1.5 or greater
                        let mut model_translation_attrib: Ptr = NULL;
                        let mut model_scale: Ptr = NULL;
                        let mut model_rotation_quat: Ptr = NULL;
                        let mut color_tint: Ptr = NULL;
                        let mut detail_scale: Ptr = NULL;
                        // For legacy shaders
                        let mut model_mat: Ptr = NULL;
                        let mut model_rotation_mat: Ptr = NULL;
                        if shader_is_v1_5_or_greater {
                            // For shaders v1.5 or greater
                            model_translation_attrib =
                                view::elements::<12>(model_translation_buffer).get(0i32 as u64);
                            model_scale = if attrib_envobj_instancing {
                                view::elements::<12>(model_scale_buffer).get(0i32 as u64)
                            } else {
                                (block_buffer as u64).wrapping_add(
                                    ((0i32 as u64).wrapping_mul(4u64)).wrapping_mul(4i32 as u64),
                                ) as Ptr
                            };
                            model_rotation_quat = if attrib_envobj_instancing {
                                view::elements::<16>(model_rotation_quat_buffer).get(0i32 as u64)
                            } else {
                                (block_buffer as u64).wrapping_add(
                                    ((1i32 as u64).wrapping_mul(4u64)).wrapping_mul(4i32 as u64),
                                ) as Ptr
                            };
                            color_tint = if attrib_envobj_instancing {
                                view::elements::<16>(color_tint_buffer).get(0i32 as u64)
                            } else {
                                (block_buffer as u64).wrapping_add(
                                    ((2i32 as u64).wrapping_mul(4u64)).wrapping_mul(4i32 as u64),
                                ) as Ptr
                            };
                            detail_scale = if attrib_envobj_instancing {
                                view::elements::<16>(detail_scale_buffer).get(0i32 as u64)
                            } else {
                                (block_buffer as u64).wrapping_add(
                                    ((3i32 as u64).wrapping_mul(4u64)).wrapping_mul(4i32 as u64),
                                ) as Ptr
                            };
                        } else {
                            // For legacy shaders
                            model_mat = (block_buffer as u64).wrapping_add(
                                ((0i32 as u64).wrapping_mul(4u64)).wrapping_mul(4i32 as u64),
                            ) as Ptr;
                            model_rotation_mat = (block_buffer as u64).wrapping_add(
                                ((4i32 as u64).wrapping_mul(4u64)).wrapping_mul(4i32 as u64),
                            ) as Ptr;
                            color_tint = (block_buffer as u64).wrapping_add(
                                ((7i32 as u64).wrapping_mul(4u64)).wrapping_mul(4i32 as u64),
                            ) as Ptr;
                            detail_scale = (block_buffer as u64).wrapping_add(
                                ((8i32 as u64).wrapping_mul(4u64)).wrapping_mul(4i32 as u64),
                            ) as Ptr;
                        }
                        let to_draw: i32 = {
                            crate::math::scalar::minimum::<i32>(
                                k_batch_size,
                                num_instances.wrapping_sub(i_4),
                            )
                        };
                        {
                            let mut j: i32 = 0i32;
                            while j < to_draw {
                                {
                                    let obj_2: Ptr = *(array_element::<8>(
                                        instance_array,
                                        i_4.wrapping_add(j) as isize,
                                    ))
                                    .cast::<Ptr>();
                                    let plant_component: Ptr =
                                        ffi::unique_ptr_get(obj_2.add(ENV_OBJECT_PLANT_COMPONENT));
                                    {
                                        if shader_is_v1_5_or_greater {
                                            // For shaders v1.5 or greater
                                            view::Components::<3>::load(obj_2.add(OBJECT_SCALE))
                                                .store(model_scale);
                                            view::Components::<4>::load(ffi::object_get_rotation(
                                                obj_2,
                                            ))
                                            .store(model_rotation_quat);
                                            view::Components::<3>::load(
                                                obj_2.add(OBJECT_TRANSLATION),
                                            )
                                            .store(model_translation_attrib);
                                            if !plant_component.is_null()
                                                && ffi::plant_component_is_active(plant_component)
                                            {
                                                let plant_rotation_storage =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                let plant_rotation = {
                                                    let tmp_48 =
                                                        std::pin::pin!(Storage::<16>::new(None));
                                                    plant_rotation_storage.create(|dst|{
                                                        ffi::star(
                                                            dst,
                                                             tmp_48.create(|dst|{
                                                                ffi::plant_component_get_quaternion(
                                                                    dst,
                                                                     plant_component,
                                                                     *obj_2.add(ENV_OBJECT_SPHERE_RADIUS).cast::<f32>()
                                                                );
                                                            }),
                                                             ffi::object_get_rotation(obj_2)
                                                        );
                                                    })
                                                };
                                                view::Components::<4>::load(plant_rotation)
                                                    .store(model_rotation_quat);
                                            }
                                        } else {
                                            // For legacy shaders
                                            ffi::mat4_assign(
                                                model_mat,
                                                obj_2.add(OBJECT_TRANSFORM),
                                            );
                                            if !plant_component.is_null()
                                                && ffi::plant_component_is_active(plant_component)
                                            {
                                                if !ffi::plant_component_is_pivot_calculated(
                                                    plant_component,
                                                ) {
                                                    ffi::plant_component_set_pivot(
                                                        plant_component,
                                                        *((*this
                                                            .add(OBJECT_SCENEGRAPH)
                                                            .cast::<Ptr>())
                                                        .add(SCENE_GRAPH_BULLET_WORLD))
                                                        .cast::<Ptr>(),
                                                        obj_2.add(ENV_OBJECT_SPHERE_CENTER),
                                                        *obj_2
                                                            .add(ENV_OBJECT_SPHERE_RADIUS)
                                                            .cast::<f32>(),
                                                    );
                                                }
                                                let tmp_49 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let pivot: Ptr = tmp_49.create(|dst| {
                                                    ffi::plant_component_get_pivot(plant_component)
                                                        .store(dst);
                                                });
                                                let base_mat_storage =
                                                    std::pin::pin!(Storage::<64>::new(None));
                                                let base_mat = base_mat_storage.create(|dst| {
                                                    ffi::init_mat4(
                                                        dst,
                                                        obj_2.add(OBJECT_TRANSFORM),
                                                    );
                                                });
                                                let base_trans_storage =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let base_trans = base_trans_storage.create(|dst| {
                                                    ffi::mat4_get_translation_part(base_mat)
                                                        .store(dst);
                                                });
                                                {
                                                    let tmp_50 =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    ffi::mat4_set_translation_part(
                                                        base_mat,
                                                        tmp_50.create(|dst| {
                                                            view::Components::<3>::load(base_trans)
                                                                .sub(view::Components::<3>::load(
                                                                    pivot,
                                                                ))
                                                                .store(dst);
                                                        }),
                                                    );
                                                }
                                                let transform_storage =
                                                    std::pin::pin!(Storage::<64>::new(None));
                                                let transform = {
                                                    let tmp_51 =
                                                        std::pin::pin!(Storage::<64>::new(None));
                                                    transform_storage.create(|dst|{
                                                        ffi::mat4_star(
                                                            dst,
                                                             tmp_51.create(|dst|{
                                                                ffi::plant_component_get_transform(
                                                                    dst,
                                                                     plant_component,
                                                                     *obj_2.add(ENV_OBJECT_SPHERE_RADIUS).cast::<f32>()
                                                                );
                                                            }),
                                                             base_mat
                                                        );
                                                    })
                                                };
                                                {
                                                    let tmp_52 =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    ffi::mat4_add_translation(
                                                        transform,
                                                        tmp_52.create(|dst| {
                                                            view::Components::<3>::load(pivot)
                                                                .sub(view::Components::<3>::load(
                                                                    base_trans,
                                                                ))
                                                                .store(dst);
                                                        }),
                                                    );
                                                }
                                                ffi::mat4_add_translation(transform, base_trans);
                                                ffi::mat4_assign(model_mat, transform);
                                            }
                                        }
                                    }
                                    {
                                        {
                                            let tmp_53 = std::pin::pin!(Storage::<12>::new(None));
                                            ffi::vec4_assign(
                                                color_tint,
                                                tmp_53.create(|dst| {
                                                    ffi::env_object_get_display_tint(obj_2)
                                                        .store(dst);
                                                }),
                                            );
                                        }
                                        if !plant_component.is_null() {
                                            *(color_tint.wrapping_offset(
                                                (3i32 as isize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>() = ffi::plant_component_get_plant_shake(
                                                plant_component,
                                                *obj_2.add(ENV_OBJECT_SPHERE_RADIUS).cast::<f32>(),
                                            );
                                        } else {
                                            *(color_tint.wrapping_offset(
                                                (3i32 as isize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>() = 0.0f32;
                                        }
                                        if *this.add(ENV_OBJECT_ATTACHED).cast::<Ptr>() != NULL {
                                            *(color_tint.wrapping_offset(
                                                (3i32 as isize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>() = -1.0f32;
                                        }
                                    }
                                    {
                                        let scale_storage =
                                            std::pin::pin!(Storage::<16>::new(None));
                                        let scale = scale_storage.create(|dst| {
                                            ({
                                                let v = view::Components::<3>::load(
                                                    ffi::object_get_scale(obj_2),
                                                )
                                                .0;
                                                view::Components::<4>([v[0], v[1], v[2], 1.0])
                                            })
                                            .store(dst);
                                        });
                                        let scaled_up: f32 = crate::math::scalar::maximum::<f32>(
                                            (scale
                                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                            .read(),
                                            crate::math::scalar::maximum::<f32>(
                                                (scale.wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                .read(),
                                                (scale.wrapping_offset(
                                                    (2i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                .read(),
                                            ),
                                        );
                                        let texel_scale: f32 = (scaled_up
                                            / *model.add(MODEL_TEXEL_DENSITY).cast::<f32>())
                                            * 0.15_f32;
                                        let scale_vec_storage =
                                            std::pin::pin!(Storage::<16>::new(None));
                                        let scale_vec = scale_vec_storage.create(|dst| {
                                            (view::Components::<4>::splat(1.0f32)).store(dst);
                                        });
                                        {
                                            let mut k: i32 = 0i32;
                                            while k
                                                < (view::elements::<4>(
                                                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                                        .add(OBJECT_FILE_M_DETAIL_MAP_SCALE),
                                                )
                                                .len()
                                                    as i32)
                                            {
                                                {
                                                    *(scale_vec.wrapping_offset(
                                                        (k as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>() = texel_scale
                                                        * *(view::elements::<4>(
                                                            (ffi::asset_ref_get(
                                                                this.add(ENV_OBJECT_OFR),
                                                            ))
                                                            .add(OBJECT_FILE_M_DETAIL_MAP_SCALE),
                                                        )
                                                        .get(k as u64))
                                                        .cast::<f32>();
                                                }
                                                k = k.wrapping_add(1i32);
                                            }
                                        }
                                        view::Components::<4>::load(scale_vec).store(detail_scale);
                                    }
                                    if shader_is_v1_5_or_greater {
                                        // For shaders v1.5 or greater
                                        model_translation_attrib = model_translation_attrib
                                            .wrapping_offset((1i32 as isize) * 12);
                                        if attrib_envobj_instancing {
                                            model_scale =
                                                model_scale.wrapping_offset((1i32 as isize) * 12);
                                            model_rotation_quat = model_rotation_quat
                                                .wrapping_offset((1i32 as isize) * 16);
                                            color_tint =
                                                color_tint.wrapping_offset((1i32 as isize) * 16);
                                            detail_scale =
                                                detail_scale.wrapping_offset((1i32 as isize) * 16);
                                        } else {
                                            model_scale = (model_scale as u64)
                                                .wrapping_add(64i32 as u64)
                                                as Ptr;
                                            model_rotation_quat = (model_rotation_quat as u64)
                                                .wrapping_add(64i32 as u64)
                                                as Ptr;
                                            color_tint = (color_tint as u64)
                                                .wrapping_add(64i32 as u64)
                                                as Ptr;
                                            detail_scale = (detail_scale as u64)
                                                .wrapping_add(64i32 as u64)
                                                as Ptr;
                                        }
                                    } else {
                                        // For legacy shaders
                                        ffi::memcpy(
                                            model_rotation_mat,
                                            obj_2.add(OBJECT_ROTATION_MAT),
                                            16u64.wrapping_mul(3i32 as u64),
                                        );
                                        model_mat =
                                            (model_mat as u64).wrapping_add(144i32 as u64) as Ptr;
                                        model_rotation_mat = (model_rotation_mat as u64)
                                            .wrapping_add(144i32 as u64)
                                            as Ptr;
                                        color_tint =
                                            (color_tint as u64).wrapping_add(144i32 as u64) as Ptr;
                                        detail_scale = (detail_scale as u64)
                                            .wrapping_add(144i32 as u64)
                                            as Ptr;
                                    }
                                    if *ffi::global_g_draw_collision().cast::<bool>() {
                                        if *obj_2
                                            .add(ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY)
                                            .cast::<bool>()
                                        {
                                            if !(ffi::texture_ref_valid(
                                                obj_2.add(ENV_OBJECT_NORMAL_OVERRIDE_BUFFER),
                                            )) {
                                                {
                                                    let tmp_54 = std::pin::pin!(Storage::<4>::new(
                                                        Some(ffi::drop_texture_ref,)
                                                    ));
                                                    ffi::texture_ref_assign(
                                                        obj_2
                                                            .add(ENV_OBJECT_NORMAL_OVERRIDE_BUFFER),
                                                        tmp_54.create(|dst| {
                                                            ffi::textures_make_buffer_texture(
                                                                dst,
                                                                ffi::textures_instance(),
                                                                ((view::elements::<12>(
                                                                    obj_2.add(
                                                                        ENV_OBJECT_NORMAL_OVERRIDE,
                                                                    ),
                                                                )
                                                                .len())
                                                                .wrapping_mul(4i32 as u64))
                                                                .wrapping_mul(3i32 as u64),
                                                                34837i32,
                                                            );
                                                        }),
                                                    );
                                                }
                                            }
                                            ffi::update_normal_override(obj_2, model);
                                            let _p753 = crate::graphics::frame_timers::zone(
                                                c"UpdateNormalOverride buffer texture",
                                            );
                                            ffi::textures_update_buffer_texture(
                                                ffi::textures_instance(),
                                                obj_2.add(ENV_OBJECT_NORMAL_OVERRIDE_BUFFER),
                                                ((view::elements::<12>(
                                                    obj_2.add(ENV_OBJECT_NORMAL_OVERRIDE),
                                                )
                                                .len())
                                                .wrapping_mul(4i32 as u64))
                                                .wrapping_mul(3i32 as u64),
                                                view::elements::<12>(
                                                    obj_2.add(ENV_OBJECT_NORMAL_OVERRIDE),
                                                )
                                                .get(0i32 as u64),
                                            );
                                            *obj_2
                                                .add(ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY)
                                                .cast::<bool>() = false;
                                        }
                                        ffi::textures_bind_texture_2(
                                            textures,
                                            obj_2.add(ENV_OBJECT_NORMAL_OVERRIDE_BUFFER),
                                            15i32,
                                        );
                                    }
                                }
                                j = j.wrapping_add(1i32);
                            }
                        }
                        {
                            if shader_is_v1_5_or_greater {
                                ffi::vbo_ring_container_fill(
                                    env_object_model_translation_instance_vbo,
                                    12u64.wrapping_mul(to_draw as u64) as u32,
                                    view::elements::<12>(model_translation_buffer).get(0i32 as u64),
                                );
                            }
                            if attrib_envobj_instancing {
                                ffi::vbo_ring_container_fill(
                                    env_object_model_scale_instance_vbo,
                                    12u64.wrapping_mul(to_draw as u64) as u32,
                                    view::elements::<12>(model_scale_buffer).get(0i32 as u64),
                                );
                                ffi::vbo_ring_container_fill(
                                    env_object_model_rotation_quat_instance_vbo,
                                    16u64.wrapping_mul(to_draw as u64) as u32,
                                    view::elements::<16>(model_rotation_quat_buffer)
                                        .get(0i32 as u64),
                                );
                                ffi::vbo_ring_container_fill(
                                    env_object_color_tint_instance_vbo,
                                    16u64.wrapping_mul(to_draw as u64) as u32,
                                    view::elements::<16>(color_tint_buffer).get(0i32 as u64),
                                );
                                ffi::vbo_ring_container_fill(
                                    env_object_detail_scale_instance_vbo,
                                    16u64.wrapping_mul(to_draw as u64) as u32,
                                    view::elements::<16>(detail_scale_buffer).get(0i32 as u64),
                                );
                            }
                            let instance_vbos_storage = std::pin::pin!(Storage::<40>::new(None));
                            let instance_vbos = instance_vbos_storage.create(|dst| {
                                {
                                    zero_bytes(dst, 40);
                                    *dst.add(0).cast::<Ptr>() =
                                        env_object_model_translation_instance_vbo;
                                    *dst.add(8).cast::<Ptr>() = env_object_model_scale_instance_vbo;
                                    *dst.add(16).cast::<Ptr>() =
                                        env_object_model_rotation_quat_instance_vbo;
                                    *dst.add(24).cast::<Ptr>() = env_object_color_tint_instance_vbo;
                                    *dst.add(32).cast::<Ptr>() =
                                        env_object_detail_scale_instance_vbo;
                                };
                            });
                            ffi::begin_env_object_layout(
                                shader_is_v1_5_or_greater,
                                model,
                                instance_vbos,
                                the_shader,
                                graphics,
                            );
                            shader_changed = false;
                            if !attrib_envobj_instancing {
                                ffi::uniform_ring_buffer_fill(
                                    env_object_instance_buffer,
                                    block_size.wrapping_div(k_batch_size).wrapping_mul(to_draw),
                                    block_buffer,
                                );
                                // (Overgrowth Online stage 5.0: InstanceInfo gets UBO_INSTANCE_INFO at link)
                                ffi::graphics_bind_uniform_ring(
                                    graphics,
                                    0i32,
                                    env_object_instance_buffer,
                                );
                            }
                        }
                        {
                            let _p786 =
                                crate::graphics::frame_timers::zone(c"glDrawElementsInstanced");
                            ffi::graphics_draw_elements_instanced(
                                graphics,
                                (if use_tesselation { 14i32 } else { 4i32 }) as u32,
                                view::elements::<4>(model.add(MODEL_FACES)).len() as u32,
                                5125i32 as u32,
                                NULL,
                                to_draw as u32,
                            );
                            ffi::graphics_end_vertex_layout(graphics);
                        }
                    }
                    i_4 = i_4.wrapping_add(k_batch_size);
                }
            }
        }
        *ffi::global_last_ofr_is_valid().cast::<bool>() =
            ffi::asset_ref_valid_2(this.add(ENV_OBJECT_OFR));
        if *ffi::global_last_ofr_is_valid().cast::<bool>() {
            ffi::basic_string_assign(
                ffi::global_last_ofr_shader_name(),
                (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_SHADER_NAME),
            );
        }
    }
}

// EnvObject::AfterDrawInstances
pub(crate) unsafe extern "C" fn env_object_after_draw_instances() {
    unsafe {
        ffi::after_draw_instances_impl();
    }
}

// AfterDrawInstancesImpl
pub(crate) unsafe extern "C" fn after_draw_instances_impl() {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        let _attrib_envobj_instancing: bool = *ffi::global_g_attrib_envobj_instancing_support()
            .cast::<bool>()
            && *ffi::global_g_attrib_envobj_instancing_enabled().cast::<bool>();
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
        ffi::graphics_bind_array_vbo(graphics, 0i32);
        ffi::graphics_bind_element_vbo(graphics, 0i32);
        if *graphics
            .add(GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE)
            .cast::<bool>()
        {
            ffi::graphics_set_alpha_to_coverage(graphics, false);
        }
    }
}

// EnvObject::DrawDetailObjectInstances
pub(crate) unsafe extern "C" fn env_object_draw_detail_object_instances(
    this: Ptr,
    instance_array: Ptr,
    num_instances: i32,
    type_value: u32,
) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_env_object_draw_detail_object_instances()
            .cast::<bool>()
        {
            return;
        }
        // (Overgrowth Online RT: kDrawDepthOnly too, the depth prepass's cut-out, where its grass
        // is ray traced: SceneGraph::DrawDepthMap calls it then)
        let depth_only: bool = (type_value as i32) == (K_DRAW_DEPTH_ONLY as i32);
        if !(view::elements::<8>(this.add(ENV_OBJECT_DETAIL_OBJECT_SURFACES)).is_empty())
            && (((type_value as i32) == (K_FULL_DRAW as i32)) || depth_only)
        {
            {
                let mut i: i32 = 0i32;
                while i < num_instances {
                    {
                        let obj: Ptr =
                            *(array_element::<8>(instance_array, i as isize)).cast::<Ptr>();
                        {
                            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
                            let iter = iter_storage.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<8>(obj.add(ENV_OBJECT_DETAIL_OBJECT_SURFACES))
                                        .first,
                                );
                            });
                            while {
                                let tmp = std::pin::pin!(Storage::<8>::new(None));
                                view::cursor(iter)
                                    != view::cursor(tmp.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<8>(
                                                obj.add(ENV_OBJECT_DETAIL_OBJECT_SURFACES),
                                            )
                                            .last,
                                        );
                                    }))
                            } {
                                {
                                    {
                                        let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                                        let tmp_3 = std::pin::pin!(Storage::<4>::new(Some(
                                            ffi::drop_texture_ref
                                        )));
                                        ffi::detail_object_surface_draw(
                                            *view::cursor(iter).cast::<Ptr>(),
                                            ffi::object_get_transform(obj),
                                            ENVOBJECT,
                                            crate::view::Components::<3>::load(tmp_2.create(
                                                |dst| {
                                                    ffi::env_object_get_display_tint(obj)
                                                        .store(dst);
                                                },
                                            )),
                                            tmp_3.create(|dst| {
                                                ffi::sky_get_specular_cube_map_texture(
                                                    dst,
                                                    *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                                        .add(SCENE_GRAPH_SKY))
                                                    .cast::<Ptr>(),
                                                );
                                            }),
                                            (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                                            *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                                            depth_only,
                                        );
                                    }
                                }
                                view::advance_cursor(iter, 8);
                            }
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
    }
}

// EnvObject::PreDrawCamera
pub(crate) unsafe extern "C" fn env_object_pre_draw_camera(this: Ptr, _curr_game_time: f32) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_env_object_pre_draw_camera().cast::<bool>() {
            return;
        }
        {
            let range1: Ptr = this.add(ENV_OBJECT_DETAIL_OBJECT_SURFACES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let detail_object_surface: Ptr = view::cursor(begin1);
                    {
                        ffi::detail_object_surface_pre_draw_camera(
                            *detail_object_surface.cast::<Ptr>(),
                            this.add(OBJECT_TRANSFORM),
                        );
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// EnvObject::UpdateDetailScale
pub(crate) unsafe extern "C" fn env_object_update_detail_scale(this: Ptr) {
    unsafe {
        if !(view::elements::<16>(this.add(ENV_OBJECT_DETAIL_TEXTURE_COLOR)).is_empty()) {
            let scale_storage = std::pin::pin!(Storage::<16>::new(None));
            let scale = scale_storage.create(|dst| {
                ({
                    let v = view::Components::<3>::load(ffi::object_get_scale(this)).0;
                    view::Components::<4>([v[0], v[1], v[2], 1.0])
                })
                .store(dst);
            });
            let scaled_up: f32 = crate::math::scalar::maximum::<f32>(
                (scale.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                    .cast::<f32>()
                    .read(),
                crate::math::scalar::maximum::<f32>(
                    (scale.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                    (scale.wrapping_offset((2i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        .read(),
                ),
            );
            let model: Ptr = ffi::models_get_model(
                ffi::models_instance(),
                *this.add(ENV_OBJECT_MODEL_ID).cast::<i32>(),
            );
            let texel_scale: f32 =
                (scaled_up / *model.add(MODEL_TEXEL_DENSITY).cast::<f32>()) * 0.15_f32;
            let scale_vec_storage = std::pin::pin!(Storage::<16>::new(None));
            let scale_vec = scale_vec_storage.create(|dst| {
                (view::Components::<4>::splat(1.0f32)).store(dst);
            });
            {
                let mut i: i32 = 0i32;
                while i
                    < (view::elements::<4>(
                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                            .add(OBJECT_FILE_M_DETAIL_MAP_SCALE),
                    )
                    .len() as i32)
                {
                    {
                        *(scale_vec.wrapping_offset((i as isize).wrapping_mul(4))).cast::<f32>() =
                            texel_scale
                                * *(view::elements::<4>(
                                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                        .add(OBJECT_FILE_M_DETAIL_MAP_SCALE),
                                )
                                .get(i as u64))
                                .cast::<f32>();
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
    }
}

// EnvObject::DrawDepthMap
pub(crate) unsafe extern "C" fn env_object_draw_depth_map(
    this: Ptr,
    proj_view_matrix: Ptr,
    _cull_planes: Ptr,
    _num_cull_planes: i32,
    draw_type: u32,
) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_env_object_draw_depth_map().cast::<bool>() {
            return;
        }
        let instances_storage = std::pin::pin!(Storage::<8>::new(None));
        let instances = instances_storage.zeroed();
        *instances.cast::<Ptr>() = this;
        let camera: Ptr = ffi::active_cameras_get();
        let graphics: Ptr = ffi::graphics_instance();
        let cam_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let cam_pos = cam_pos_storage.create(|dst| {
            ffi::camera_get_pos(camera).store(dst);
        });
        let shadow_matrix_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let shadow_matrix = shadow_matrix_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        ffi::vector_resize_2(shadow_matrix, 4i32 as u64);
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    {
                        let tmp = std::pin::pin!(Storage::<64>::new(None));
                        ffi::mat4_assign(
                            view::elements::<64>(shadow_matrix).get(i as u64),
                            tmp.create(|dst| {
                                ffi::mat4_star(
                                    dst,
                                    camera.add(CAMERA_BIAS_MATRIX),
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
        *ffi::global_last_ofr_is_valid().cast::<bool>() = false;
        ffi::env_object_draw_instances(
            this,
            instances,
            1i32,
            proj_view_matrix,
            proj_view_matrix,
            shadow_matrix,
            cam_pos,
            draw_type,
        );
        ffi::env_object_after_draw_instances();
    }
}

// EnvObject::SetEnabled
pub(crate) unsafe extern "C" fn env_object_set_enabled(this: Ptr, val: bool) {
    unsafe {
        if val != *this.add(OBJECT_ENABLED).cast::<bool>() {
            crate::main::scenegraph::meshes::invalidate();
            ffi::object_set_enabled(this, val);
            if !(*this.add(OBJECT_ENABLED).cast::<bool>()) {
                ffi::env_object_remove_physics_shape(this);
            } else {
                if (*this.add(ENV_OBJECT_ATTACHED).cast::<Ptr>()).is_null() {
                    ffi::env_object_create_physics_shape(this);
                }
            }
            *ffi::global_shadow_cache_dirty().cast::<bool>() = true;
        }
    }
}

// EnvObject::SetCollisionEnabled
pub(crate) unsafe extern "C" fn env_object_set_collision_enabled(this: Ptr, val: bool) {
    unsafe {
        if val && (*this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>()).is_null() {
            if (*this.add(ENV_OBJECT_ATTACHED).cast::<Ptr>()).is_null() {
                ffi::env_object_create_physics_shape(this);
            }
        } else {
            if !val && !(*this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>()).is_null() {
                ffi::env_object_remove_physics_shape(this);
            }
        }
    }
}

// DistanceSorterCompare::operator()
pub(crate) unsafe extern "C" fn distance_sorter_compare_invoke(_this: Ptr, a: Ptr, b: Ptr) -> bool {
    unsafe {
        *a.add(DISTANCE_SORTER_DISTANCE).cast::<f32>()
            < *b.add(DISTANCE_SORTER_DISTANCE).cast::<f32>()
    }
}

// CreatePointCloud
pub(crate) unsafe extern "C" fn create_point_cloud(points: Ptr, model: Ptr, image: Ptr) {
    unsafe {
        let mut total_triangle_area: f32 = 0.0f32;
        let triangle_area_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let triangle_area = triangle_area_storage.create(|dst| {
            ffi::init_vector_5(
                dst,
                (view::elements::<4>(model.add(MODEL_FACES)).len()).wrapping_div(3i32 as u64),
            );
        });
        {
            let verts_storage = std::pin::pin!(Storage::<36>::new(None));
            let verts = verts_storage.create(|dst| crate::math::values::clear::<9>(dst));
            let mut face_index: i32 = 0i32;
            let mut vert_index: i32 = 0i32;
            {
                let range1: Ptr = triangle_area;
                let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1 = begin1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range1).first);
                });
                let end1_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1 = end1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range1).last);
                });
                while view::cursor(begin1) != view::cursor(end1) {
                    {
                        let i: Ptr = view::cursor(begin1);
                        {
                            {
                                let mut j: u32 = 0i32 as u32;
                                while j < (3i32 as u32) {
                                    {
                                        vert_index =
                                            (*(view::elements::<4>(model.add(MODEL_FACES))
                                                .get((face_index as u32).wrapping_add(j) as u64))
                                            .cast::<u32>())
                                            .wrapping_mul(3i32 as u32)
                                                as i32;
                                        {
                                            let tmp = std::pin::pin!(Storage::<12>::new(None));
                                            view::Components::<3>::load(tmp.create(|dst| {
                                                (view::Components::<3>([
                                                    *(view::elements::<4>(
                                                        model.add(MODEL_VERTICES),
                                                    )
                                                    .get(vert_index.wrapping_add(0i32) as u64))
                                                    .cast::<f32>(),
                                                    *(view::elements::<4>(
                                                        model.add(MODEL_VERTICES),
                                                    )
                                                    .get(vert_index.wrapping_add(1i32) as u64))
                                                    .cast::<f32>(),
                                                    *(view::elements::<4>(
                                                        model.add(MODEL_VERTICES),
                                                    )
                                                    .get(vert_index.wrapping_add(2i32) as u64))
                                                    .cast::<f32>(),
                                                ]))
                                                .store(dst);
                                            }))
                                            .store(array_element::<12>(verts, j as isize));
                                        }
                                    }
                                    j = j.wrapping_add(1u32);
                                }
                            }
                            {
                                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                                *i.cast::<f32>() = ffi::length(tmp_4.create(|dst| {
                                    view::Components::<3>::load(tmp_2.create(|dst| {
                                        view::Components::<3>::load(verts.wrapping_add(24))
                                            .sub(view::Components::<3>::load(verts))
                                            .store(dst);
                                    }))
                                    .cross(view::Components::<3>::load(tmp_3.create(|dst| {
                                        view::Components::<3>::load(verts.wrapping_add(12))
                                            .sub(view::Components::<3>::load(verts))
                                            .store(dst);
                                    })))
                                    .store(dst);
                                })) * 0.5f32;
                            }
                            total_triangle_area = total_triangle_area + *i.cast::<f32>();
                            face_index = face_index.wrapping_add(3i32);
                        }
                    }
                    view::advance_cursor(begin1, 4);
                }
            }
        }
        let mut density: f32 = 100.0f32;
        if (total_triangle_area * density) > 1.0E+4f32 {
            density = 1.0E+4f32 / total_triangle_area;
        }
        let mut vert_index_2: i32 = 0i32;
        let mut tex_index: i32 = 0i32;
        let verts_2_storage = std::pin::pin!(Storage::<36>::new(None));
        let verts_2 = verts_2_storage.create(|dst| crate::math::values::clear::<9>(dst));
        let tex_coords_storage = std::pin::pin!(Storage::<24>::new(None));
        let tex_coords = tex_coords_storage.create(|dst| crate::math::values::clear::<6>(dst));
        let temp_points_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let temp_points = temp_points_storage.create(|dst| {
            ffi::init_vector_3(dst);
        });
        {
            let mut face_index_2: u32 = 0i32 as u32;
            while (face_index_2 as u64) < view::elements::<4>(model.add(MODEL_FACES)).len() {
                {
                    {
                        let mut j_2: u32 = 0i32 as u32;
                        while j_2 < (3i32 as u32) {
                            {
                                vert_index_2 = (*(view::elements::<4>(model.add(MODEL_FACES))
                                    .get(face_index_2.wrapping_add(j_2) as u64))
                                .cast::<u32>())
                                .wrapping_mul(3i32 as u32)
                                    as i32;
                                tex_index = (*(view::elements::<4>(model.add(MODEL_FACES))
                                    .get(face_index_2.wrapping_add(j_2) as u64))
                                .cast::<u32>())
                                .wrapping_mul(2i32 as u32)
                                    as i32;
                                {
                                    let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                                    view::Components::<3>::load(tmp_5.create(|dst| {
                                        (view::Components::<3>([
                                            *(view::elements::<4>(model.add(MODEL_VERTICES))
                                                .get(vert_index_2.wrapping_add(0i32) as u64))
                                            .cast::<f32>(),
                                            *(view::elements::<4>(model.add(MODEL_VERTICES))
                                                .get(vert_index_2.wrapping_add(1i32) as u64))
                                            .cast::<f32>(),
                                            *(view::elements::<4>(model.add(MODEL_VERTICES))
                                                .get(vert_index_2.wrapping_add(2i32) as u64))
                                            .cast::<f32>(),
                                        ]))
                                        .store(dst);
                                    }))
                                    .store(array_element::<12>(verts_2, j_2 as isize));
                                }
                                {
                                    let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                                    view::Components::<2>::load(tmp_6.create(|dst| {
                                        (view::Components::<2>([
                                            *(view::elements::<4>(model.add(MODEL_TEX_COORDS))
                                                .get(tex_index.wrapping_add(0i32) as u64))
                                            .cast::<f32>(),
                                            *(view::elements::<4>(model.add(MODEL_TEX_COORDS))
                                                .get(tex_index.wrapping_add(1i32) as u64))
                                            .cast::<f32>(),
                                        ]))
                                        .store(dst);
                                    }))
                                    .store(array_element::<8>(tex_coords, j_2 as isize));
                                }
                            }
                            j_2 = j_2.wrapping_add(1u32);
                        }
                    }
                    let num_dots: u32 = {
                        crate::math::scalar::maximum::<u32>(
                            5i32 as u32,
                            (*(view::elements::<4>(triangle_area)
                                .get(face_index_2.wrapping_div(3i32 as u32) as u64))
                            .cast::<f32>()
                                * density) as u32,
                        )
                    };
                    {
                        let mut j_3: u32 = 0i32 as u32;
                        while j_3 < num_dots {
                            {
                                let coord_storage = std::pin::pin!(Storage::<8>::new(None));
                                let coord = coord_storage.create(|dst| {
                                    (view::Components::<2>([
                                        ffi::ranged_random_float(0.0f32, 1.0f32),
                                        ffi::ranged_random_float(0.0f32, 1.0f32),
                                    ]))
                                    .store(dst);
                                });
                                if (*(coord.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                    + *(coord.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>())
                                    > 1.0f32
                                {
                                    ffi::std_swap_2(
                                        coord.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                                        coord.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                                    );
                                    *(coord.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>() = 1.0f32
                                        - *(coord.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>();
                                    *(coord.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>() = 1.0f32
                                        - *(coord.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>();
                                }
                                let pos_storage = std::pin::pin!(Storage::<12>::new(None));
                                let pos = {
                                    let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
                                    pos_storage.create(|dst| {
                                        view::Components::<3>::load(tmp_11.create(|dst| {
                                            view::Components::<3>::load(verts_2)
                                                .add(view::Components::<3>::load(tmp_10.create(
                                                    |dst| {
                                                        ffi::star_2(
                                                            dst,
                                                            tmp_9.create(|dst| {
                                                                view::Components::<3>::load(
                                                                    verts_2.wrapping_add(12),
                                                                )
                                                                .sub(view::Components::<3>::load(
                                                                    verts_2,
                                                                ))
                                                                .store(dst);
                                                            }),
                                                            *(coord.wrapping_offset(
                                                                (0i32 as isize).wrapping_mul(4),
                                                            ))
                                                            .cast::<f32>(),
                                                        );
                                                    },
                                                )))
                                                .store(dst);
                                        }))
                                        .add(view::Components::<3>::load(tmp_13.create(|dst| {
                                            ffi::star_2(
                                                dst,
                                                tmp_12.create(|dst| {
                                                    view::Components::<3>::load(
                                                        verts_2.wrapping_add(24),
                                                    )
                                                    .sub(view::Components::<3>::load(verts_2))
                                                    .store(dst);
                                                }),
                                                *(coord.wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>(),
                                            );
                                        })))
                                        .store(dst);
                                    })
                                };
                                let tex_coord_storage = std::pin::pin!(Storage::<8>::new(None));
                                let tex_coord = tex_coord_storage.create(|dst| {
                                    (view::Components::<2>::splat(0.0)).store(dst);
                                });
                                {
                                    let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                                    view::Components::<2>::load(tmp_19.create(|dst| {
                                        ffi::vec2_add(
                                            dst,
                                            tmp_16.create(|dst| {
                                                ffi::vec2_add(
                                                    dst,
                                                    tex_coords,
                                                    tmp_15.create(|dst| {
                                                        view::Components::<2>::load(tmp_14.create(
                                                            |dst| {
                                                                ffi::vec2_sub(
                                                                    dst,
                                                                    tex_coords.wrapping_add(8),
                                                                    tex_coords,
                                                                );
                                                            },
                                                        ))
                                                        .mul(view::Components::<2>::splat(
                                                            *(coord.wrapping_offset(
                                                                (0i32 as isize).wrapping_mul(4),
                                                            ))
                                                            .cast::<f32>(),
                                                        ))
                                                        .store(dst);
                                                    }),
                                                );
                                            }),
                                            tmp_18.create(|dst| {
                                                view::Components::<2>::load(tmp_17.create(|dst| {
                                                    ffi::vec2_sub(
                                                        dst,
                                                        tex_coords.wrapping_add(16),
                                                        tex_coords,
                                                    );
                                                }))
                                                .mul(view::Components::<2>::splat(
                                                    *(coord.wrapping_offset(
                                                        (1i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>(),
                                                ))
                                                .store(dst);
                                            }),
                                        );
                                    }))
                                    .store(tex_coord);
                                }
                                if {
                                    let tmp_20 = std::pin::pin!(Storage::<16>::new(None));
                                    *((tmp_20.create(|dst| {
                                        ffi::image_sampler_get_interpolated_color_uv(
                                            ffi::asset_ref_get_3(image),
                                            *(tex_coord
                                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>(),
                                            *(tex_coord
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>(),
                                        )
                                        .store(dst);
                                    }))
                                    .wrapping_add(12))
                                    .cast::<f32>()
                                        > 0.0f32
                                } {
                                    ffi::vector_push_back_3(temp_points, pos);
                                }
                            }
                            j_3 = j_3.wrapping_add(1u32);
                        }
                    }
                }
                face_index_2 = face_index_2.wrapping_add(3i32 as u32);
            }
        }
        let center_storage = std::pin::pin!(Storage::<12>::new(None));
        let center = center_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            let range1_2: Ptr = temp_points;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let temp_point: Ptr = view::cursor(begin1_2);
                    {
                        {
                            let target = center;
                            view::Components::<3>::load(target)
                                .add(view::Components::<3>::load(temp_point))
                                .store(target)
                        };
                    }
                }
                view::advance_cursor(begin1_2, 12);
            }
        }
        {
            let target = center;
            view::Components::<3>::load(target)
                .div(view::Components::<3>::splat(
                    view::elements::<12>(temp_points).len() as f32,
                ))
                .store(target)
        };
        let ds_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let ds = ds_storage.create(|dst| {
            ffi::init_vector_6(dst, view::elements::<12>(temp_points).len());
        });
        {
            let mut i_2: u32 = 0i32 as u32;
            while (i_2 as u64) < view::elements::<12>(temp_points).len() {
                {
                    *((view::elements::<8>(ds).get(i_2 as u64)).add(DISTANCE_SORTER_ID))
                        .cast::<i32>() = i_2 as i32;
                    *((view::elements::<8>(ds).get(i_2 as u64)).add(DISTANCE_SORTER_DISTANCE))
                        .cast::<f32>() = view::Components::<3>::load(
                        view::elements::<12>(temp_points).get(i_2 as u64),
                    )
                    .sub(view::Components::<3>::load(center))
                    .length_squared();
                }
                i_2 = i_2.wrapping_add(1u32);
            }
        }
        {
            let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_23 = std::pin::pin!(Storage::<1>::new(None));
            ffi::std_sort(
                tmp_21.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(ds).first);
                }),
                tmp_22.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(ds).last);
                }),
                tmp_23.create(|dst| {
                    zero_bytes(dst, 1);
                }),
            );
        }
        ffi::vector_resize_3(points, view::elements::<8>(ds).len());
        {
            let mut i_3: u32 = 0i32 as u32;
            while (i_3 as u64) < view::elements::<12>(points).len() {
                {
                    view::Components::<3>::load(
                        view::elements::<12>(temp_points).get(
                            *((view::elements::<8>(ds).get(i_3 as u64)).add(DISTANCE_SORTER_ID))
                                .cast::<i32>() as u64,
                        ),
                    )
                    .store(view::elements::<12>(points).get(i_3 as u64));
                }
                i_3 = i_3.wrapping_add(1u32);
            }
        }
    }
}

// EnvObject::GetBulletWorld
pub(crate) unsafe extern "C" fn env_object_get_bullet_world(this: Ptr) -> Ptr {
    unsafe {
        if *((ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_BUSH_COLLISION))
            .cast::<bool>()
        {
            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_PLANT_BULLET_WORLD))
                .cast::<Ptr>()
        } else {
            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                .cast::<Ptr>()
        }
    }
}

// ShortName
pub(crate) unsafe extern "C" fn short_name(input: Ptr, output_2: Ptr) {
    unsafe {
        let slash: i32 = ffi::basic_string_rfind(input, 47i8) as i32;
        let dot: i32 = ffi::basic_string_rfind(input, 46i8) as i32;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign_2(
                output_2,
                tmp.create(|dst| {
                    ffi::basic_string_substr(
                        dst,
                        input,
                        slash.wrapping_add(1i32) as u64,
                        dot.wrapping_sub(slash).wrapping_sub(1i32) as u64,
                    );
                }),
            );
        }
    }
}

// DoesHullFileExist
pub(crate) unsafe extern "C" fn does_hull_file_exist(hull_path: Ptr) -> bool {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            iter_storage.create(|dst| {
                ffi::init_rb_tree_const_iterator(
                    dst,
                    tmp.create(|dst| {
                        ffi::map_find(dst, ffi::global_hull_exists_cache(), hull_path);
                    }),
                );
            })
        };
        let mut hull_file_exists: bool = false;
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                iter,
                tmp_3.create(|dst| {
                    ffi::init_rb_tree_const_iterator(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::map_end(dst, ffi::global_hull_exists_cache());
                        }),
                    );
                }),
            )
        } {
            hull_file_exists = *ffi::rb_tree_const_iterator_get(iter)
                .add(PAIR_SECOND)
                .cast::<bool>();
        } else {
            hull_file_exists = ffi::file_exists(
                view::characters(hull_path).first,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            );
            *(ffi::map_at(ffi::global_hull_exists_cache(), hull_path)).cast::<bool>() =
                hull_file_exists;
        }
        hull_file_exists
    }
}

// EnvObject::GetCollisionModelID
pub(crate) unsafe extern "C" fn env_object_get_collision_model_id(this: Ptr) -> i32 {
    unsafe {
        if *((ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_BUSH_COLLISION))
            .cast::<bool>()
        {
            1i32.wrapping_neg()
        } else {
            let collision_model_path_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let collision_model_path = {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                collision_model_path_storage.create(|dst| {
                    ffi::std_add(
                        dst,
                        tmp.create(|dst| {
                            ffi::basic_string_substr(
                                dst,
                                (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                    .add(OBJECT_FILE_MODEL_NAME),
                                0i32 as u64,
                                (view::characters(
                                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                        .add(OBJECT_FILE_MODEL_NAME),
                                )
                                .len())
                                .wrapping_sub(4i32 as u64),
                            );
                        }),
                        c_text(c"_col.obj"),
                    );
                })
            };
            if ffi::does_hull_file_exist(collision_model_path) {
                let collision_model_id: i32 = {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::models_load_model(
                        ffi::models_instance(),
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                view::characters(collision_model_path).first,
                            );
                        }),
                    )
                };
                let collision_model: Ptr =
                    ffi::models_get_model(ffi::models_instance(), collision_model_id);
                if view::Components::<3>::load(collision_model.add(MODEL_OLD_CENTER)).0
                    == view::Components::<3>::load(collision_model.add(MODEL_CENTER_COORDS)).0
                {
                    let model: Ptr = ffi::models_get_model(
                        ffi::models_instance(),
                        *this.add(ENV_OBJECT_MODEL_ID).cast::<i32>(),
                    );
                    view::Components::<3>::load(model.add(MODEL_OLD_CENTER))
                        .store(collision_model.add(MODEL_CENTER_COORDS));
                    ffi::model_center_model(collision_model);
                }
                collision_model_id
            } else {
                *this.add(ENV_OBJECT_MODEL_ID).cast::<i32>()
            }
        }
    }
}

// EnvObject::CreatePhysicsShape
pub(crate) unsafe extern "C" fn env_object_create_physics_shape(this: Ptr) {
    unsafe {
        let mut flags: u8 = BW_NO_FLAGS as u8;
        if *((ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_NO_COLLISION))
            .cast::<bool>()
        {
            flags = ((flags as i32) | (BW_DECALS_ONLY as i32)) as u8;
        }
        let bw: Ptr = ffi::env_object_get_bullet_world(this);
        if *((ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_BUSH_COLLISION))
            .cast::<bool>()
        {
            ffi::env_object_create_bush_physics_shape(this);
        } else {
            let id: i32 = ffi::env_object_get_collision_model_id(this);
            let model: Ptr = ffi::models_get_model(ffi::models_instance(), id);
            *this
                .add(ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY)
                .cast::<bool>() = true;
            *this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>() =
                ffi::bullet_world_create_static_mesh(bw, model, id, flags);
        }
        if !(*this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>()).is_null() {
            *((*this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>())
                .add(BULLET_OBJECT_OWNER_OBJECT))
            .cast::<Ptr>() = this;
            {
                let tmp = std::pin::pin!(Storage::<16>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                ffi::bullet_object_set_transform(
                    *this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                    tmp.create(|dst| {
                        ({
                            let v =
                                view::Components::<3>::load(ffi::object_get_translation(this)).0;
                            view::Components::<4>([v[0], v[1], v[2], 1.0])
                        })
                        .store(dst);
                    }),
                    tmp_2.create(|dst| {
                        ffi::mat4_from_quaternion(dst, ffi::object_get_rotation(this));
                    }),
                    tmp_3.create(|dst| {
                        ({
                            let v = view::Components::<3>::load(ffi::object_get_scale(this)).0;
                            view::Components::<4>([v[0], v[1], v[2], 1.0])
                        })
                        .store(dst);
                    }),
                );
            }
            ffi::bullet_object_update_transform(*this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>());
            ffi::bullet_object_update_transform(*this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>());
            ffi::bullet_world_update_single_aabb(
                bw,
                *this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
            );
        }
    }
}

// EnvObject::RemovePhysicsShape
pub(crate) unsafe extern "C" fn env_object_remove_physics_shape(this: Ptr) {
    unsafe {
        if !(*this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>()).is_null() {
            ffi::bullet_world_remove_static_object(
                ffi::env_object_get_bullet_world(this),
                this.add(ENV_OBJECT_BULLET_OBJECT),
            );
        }
    }
}

// EnvObject::Initialize
pub(crate) unsafe extern "C" fn env_object_initialize(this: Ptr) -> bool {
    crate::main::scenegraph::meshes::invalidate();
    unsafe {
        *this.add(OBJECT_TRANSPARENT).cast::<bool>() = false;
        if *((ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_TRANSPARENT))
            .cast::<bool>()
        {
            *this.add(OBJECT_TRANSPARENT).cast::<bool>() = true;
        }
        if *((ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_TERRAIN_FIXED))
            .cast::<bool>()
        {
            ffi::object_set_translation(
                this,
                (ffi::models_get_model(
                    ffi::models_instance(),
                    *this.add(ENV_OBJECT_MODEL_ID).cast::<i32>(),
                ))
                .add(MODEL_OLD_CENTER),
            );
            {
                let place = this.add(OBJECT_PERMISSION_FLAGS);
                *place.cast::<i32>() = *place.cast::<i32>()
                    & !(((CAN_ROTATE as i32) | (CAN_SCALE as i32)) | (CAN_TRANSLATE as i32));
            };
        }
        if (!(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).is_null()
            && !(*this.add(ENV_OBJECT_ADDED_TO_PHYSICS_SCENE).cast::<bool>()))
            && (*this.add(ENV_OBJECT_ATTACHED).cast::<Ptr>()).is_null()
        {
            if !(*((ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_BUSH_COLLISION))
                .cast::<bool>())
            {
                let id: i32 = ffi::env_object_get_collision_model_id(this);
                let model: Ptr = ffi::models_get_model(ffi::models_instance(), id);
                if view::elements::<4>(model.add(MODEL_FACES)).is_empty() {
                    ffi::display_error(
                        c_text(c"Couldn't find model"),
                         c_text(
                            c"The given envobject doesn't have a valid collision mesh. Make sure the model/collision mesh exists. The object will not be spawned"
                        ),
                         OK
                    );
                    return false;
                }
            }
            ffi::env_object_create_physics_shape(this);
            *this.add(ENV_OBJECT_ADDED_TO_PHYSICS_SCENE).cast::<bool>() = true;
            ffi::env_object_update_physics_transform(this);
        }
        ffi::env_object_update_bounding_sphere(this);
        view::Components::<3>::load(this.add(ENV_OBJECT_SPHERE_CENTER))
            .store(this.add(ENV_OBJECT_M_TRANSFORM_STARTING_SPHERE_CENTER));
        *this
            .add(ENV_OBJECT_M_TRANSFORM_STARTING_SPHERE_RADIUS)
            .cast::<f32>() = *this.add(ENV_OBJECT_SPHERE_RADIUS).cast::<f32>();
        true
    }
}

// EnvObject::GetShaderNames
pub(crate) unsafe extern "C" fn env_object_get_shader_names(this: Ptr, shaders: Ptr) {
    unsafe {
        *(ffi::map_at_2(
            shaders,
            (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_SHADER_NAME),
        ))
        .cast::<i32>() = K_PRELOAD_TYPE_ALL as i32;
    }
}

// EnvObject::Update
pub(crate) unsafe extern "C" fn env_object_update(this: Ptr, timestep: f32) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        if !(ffi::unique_ptr_get(this.add(ENV_OBJECT_PLANT_COMPONENT))).is_null() {
            if plants::advance(ffi::unique_ptr_get_2(this.add(ENV_OBJECT_PLANT_COMPONENT))) {
                ffi::plant_component_update(
                    ffi::unique_ptr_get_2(this.add(ENV_OBJECT_PLANT_COMPONENT)),
                    timestep,
                );
            } else {
                if !(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).is_null()
                    && (*this.add(OBJECT_UPDATE_LIST_ENTRY).cast::<i32>() != 1i32.wrapping_neg())
                {
                    ffi::scene_graph_unlink_update_object(
                        *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                        this,
                        *this.add(OBJECT_UPDATE_LIST_ENTRY).cast::<i32>(),
                    );
                    *this.add(OBJECT_UPDATE_LIST_ENTRY).cast::<i32>() = 1i32.wrapping_neg();
                }
            }
        }
        if ffi::online_is_client(online) {
            let frames: Ptr = this.add(ENV_OBJECT_INCOMING_ONLINE_ENV_UPDATE);
            if (*this.add(OBJECT_PARENT).cast::<Ptr>() != NULL)
                && ((ffi::object_get_type(*this.add(OBJECT_PARENT).cast::<Ptr>()) as i32)
                    == (MOVEMENT_OBJECT as i32))
            {
                ffi::list_clear(frames);
            } else {
                if ffi::list_size(frames) > (0i32 as u64) {
                    let eou: Ptr = {
                        let tmp = std::pin::pin!(Storage::<8>::new(None));
                        ffi::online_message_ref_get_data(ffi::list_iterator_get(tmp.create(
                            |dst| {
                                ffi::list_begin(dst, frames);
                            },
                        )))
                    };
                    if eou != NULL {
                        ffi::object_set_transformation_matrix(
                            this,
                            eou.add(ENV_OBJECT_UPDATE_TRANSFORM),
                        );
                    }
                    ffi::list_pop_front(frames);
                }
            }
        }
    }
}

// EnvObject::UpdateBoundingSphere
pub(crate) unsafe extern "C" fn env_object_update_bounding_sphere(this: Ptr) {
    crate::main::scenegraph::meshes::moved(this);
    unsafe {
        let radius_vec_storage = std::pin::pin!(Storage::<12>::new(None));
        let radius_vec = radius_vec_storage.create(|dst| {
            ffi::star_2(dst, this.add(OBJECT_BOX).add(BOX_DIMS), 0.5f32);
        });
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            *this.add(ENV_OBJECT_SPHERE_RADIUS).cast::<f32>() = ffi::length(tmp.create(|dst| {
                ffi::mat4_get_rotatedvec3(this.add(OBJECT_TRANSFORM), radius_vec).store(dst);
            }));
        }
        view::Components::<3>::load(ffi::object_get_translation(this))
            .store(this.add(ENV_OBJECT_SPHERE_CENTER));
    }
}

// EnvObject::lineCheck
pub(crate) unsafe extern "C" fn env_object_line_check(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    point: Ptr,
    normal: Ptr,
) -> i32 {
    unsafe {
        if *this.add(OBJECT_SELECTED).cast::<u32>() != 0u32 {
            if !(ffi::sphere_line_intersection(
                start,
                end,
                this.add(ENV_OBJECT_SPHERE_CENTER),
                this.add(ENV_OBJECT_SPHERE_RADIUS),
            )) {
                return 1i32.wrapping_neg();
            }
            return ffi::object_line_check_editor_cube(this, start, end, point, normal);
        }
        if !(*this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>()).is_null() {
            return ffi::bullet_world_check_ray_collision_obj(
                ffi::env_object_get_bullet_world(this),
                start,
                end,
                *this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                point,
                normal,
            );
        }
        if (*this.add(ENV_OBJECT_MODEL_ID).cast::<i32>() == 1i32.wrapping_neg())
            || !(ffi::sphere_line_intersection(
                start,
                end,
                this.add(ENV_OBJECT_SPHERE_CENTER),
                this.add(ENV_OBJECT_SPHERE_RADIUS),
            ))
        {
            return 1i32.wrapping_neg();
        }
        let model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(ENV_OBJECT_MODEL_ID).cast::<i32>(),
        );
        let intersecting: i32 = {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            ffi::model_line_check_no_backface(
                model,
                tmp_2.create(|dst| {
                    ffi::mat4_star_2(
                        tmp.create(|dst| {
                            ffi::invert(dst, this.add(OBJECT_TRANSFORM));
                        }),
                        start,
                    )
                    .store(dst);
                }),
                tmp_4.create(|dst| {
                    ffi::mat4_star_2(
                        tmp_3.create(|dst| {
                            ffi::invert(dst, this.add(OBJECT_TRANSFORM));
                        }),
                        end,
                    )
                    .store(dst);
                }),
                point,
                normal,
            )
        };
        if intersecting != 1i32.wrapping_neg() {
            if !point.is_null() {
                {
                    let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                    view::Components::<3>::load(tmp_5.create(|dst| {
                        ffi::mat4_star_2(this.add(OBJECT_TRANSFORM), point).store(dst);
                    }))
                    .store(point);
                }
            }
            if !normal.is_null() {
                {
                    let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                    view::Components::<3>::load(tmp_6.create(|dst| {
                        ffi::star_3(dst, ffi::object_get_rotation(this), normal);
                    }))
                    .store(normal);
                }
            }
        }
        intersecting
    }
}

// EnvObject::Moved
pub(crate) unsafe extern "C" fn env_object_moved(this: Ptr, type_value: u32) {
    unsafe {
        ffi::object_moved(this, type_value);
        if ((type_value as i32) & (K_SCALE as i32)) != 0i32 {
            ffi::env_object_update_detail_scale(this);
        }
        ffi::env_object_update_detail_scale(this);
        ffi::env_object_update_bounding_sphere(this);
        ffi::env_object_load_model(this);
        if !(ffi::unique_ptr_get(this.add(ENV_OBJECT_PLANT_COMPONENT))).is_null() {
            ffi::plant_component_clear_pivot(ffi::unique_ptr_get_2(
                this.add(ENV_OBJECT_PLANT_COMPONENT),
            ));
        }
        *ffi::graphics_instance()
            .add(GRAPHICS_NAV_MESH_OUT_OF_DATE)
            .cast::<bool>() = true;
        if ffi::asset_ref_valid_2(this.add(ENV_OBJECT_OFR)) {
            {
                let tmp = std::pin::pin!(Storage::<64>::new(None));
                update_detail_object_surfaces(
                    this.add(ENV_OBJECT_DETAIL_OBJECT_SURFACES),
                    this.add(ENV_OBJECT_OFR),
                    view::elements::<16>(this.add(ENV_OBJECT_TEXTURE_REF)).get(0i32 as u64),
                    view::elements::<16>(this.add(ENV_OBJECT_NORMAL_TEXTURE_REF)).get(0i32 as u64),
                    tmp.create(|dst| {
                        ffi::init_mat4(dst, this.add(OBJECT_TRANSFORM));
                    }),
                    *this.add(ENV_OBJECT_MODEL_ID).cast::<i32>(),
                );
            }
            if (!(*((ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_DYNAMIC))
                .cast::<bool>())
                && (*this.add(ENV_OBJECT_ATTACHED).cast::<Ptr>()).is_null())
                && !(*this.add(ENV_OBJECT_PLACEHOLDER).cast::<bool>())
            {
                *ffi::global_shadow_cache_dirty().cast::<bool>() = true;
                if !(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).is_null() {
                    let it_storage = std::pin::pin!(Storage::<8>::new(None));
                    let it = {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        it_storage.create(|dst| {
                            ffi::std_find(
                                dst,
                                tmp_2.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<8>(
                                            (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                                .add(SCENE_GRAPH_VISIBLE_STATIC_MESHES),
                                        )
                                        .first,
                                    );
                                }),
                                tmp_3.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<8>(
                                            (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                                .add(SCENE_GRAPH_VISIBLE_STATIC_MESHES),
                                        )
                                        .last,
                                    );
                                }),
                                tmp_4.put(this),
                            );
                        })
                    };
                    // Dirty shadow cache bounds for current object
                    if {
                        let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                        view::cursor(it)
                            != view::cursor(tmp_5.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<8>(
                                        (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                            .add(SCENE_GRAPH_VISIBLE_STATIC_MESHES),
                                    )
                                    .last,
                                );
                            }))
                    } {
                        let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                        let shadow_cache_bounds:Ptr=view::cursor(
                            tmp_9.create(|dst|{
                                view::set_pointer(
                                    dst,
                                    view::cursor(
                                        tmp_6.create(|dst|{
                                            view::set_pointer(
                                                dst,
                                                view::elements::<20>(
                                                    (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_VISIBLE_STATIC_MESHES_SHADOW_CACHE_BOUNDS)
                                                ).first
                                            );
                                        })
                                    ).wrapping_offset((ffi::std_distance(
                                        tmp_7.create(|dst|{
                                            view::set_pointer(
                                                dst,
                                                view::elements::<8>(
                                                    (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_VISIBLE_STATIC_MESHES)
                                                ).first
                                            );
                                        }),
                                         tmp_8.create(|dst|{copy_bytes(it, dst, 8);})
                                    ) as isize).wrapping_mul(20))
                                );
                            })
                        );
                        *shadow_cache_bounds
                            .add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_CALCULATED)
                            .cast::<bool>() = false;
                    }
                }
                *this
                    .add(ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY)
                    .cast::<bool>() = true;
            }
        }
    }
}

// EnvObject::UpdatePhysicsTransform

// returns true iff an update occured
pub(crate) unsafe extern "C" fn env_object_update_physics_transform(this: Ptr) -> bool {
    unsafe {
        if (*this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>()).is_null() {
            return false;
        }
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
            ffi::bullet_object_set_transform(
                *this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
                tmp.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(ffi::object_get_translation(this)).0;
                        view::Components::<4>([v[0], v[1], v[2], 1.0])
                    })
                    .store(dst);
                }),
                tmp_2.create(|dst| {
                    ffi::mat4_from_quaternion(dst, ffi::object_get_rotation(this));
                }),
                tmp_3.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(ffi::object_get_scale(this)).0;
                        view::Components::<4>([v[0], v[1], v[2], 1.0])
                    })
                    .store(dst);
                }),
            );
        }
        ffi::bullet_object_update_transform(*this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>());
        ffi::bullet_object_update_transform(*this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>());
        ffi::bullet_world_update_single_aabb(
            ffi::env_object_get_bullet_world(this),
            *this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>(),
        );
        true
    }
}

// EnvObject::GetDisplayName
pub(crate) unsafe extern "C" fn env_object_get_display_name(this: Ptr, buf: Ptr, buf_size: i32) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            view::characters(tmp.create(|dst| {
                ffi::object_get_name(dst, this);
            }))
            .is_empty()
        } {
            ffi::format_string_4(
                buf,
                buf_size,
                c_text(c"%d, Static Mesh from %s"),
                ffi::object_get_id(this),
                view::characters(this.add(OBJECT_OBJ_FILE)).first,
            );
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string_5(
                    buf,
                    buf_size,
                    c_text(c"%s, Static Mesh from %s"),
                    view::characters(tmp_2.create(|dst| {
                        ffi::object_get_name(dst, this);
                    }))
                    .first,
                    view::characters(this.add(OBJECT_OBJ_FILE)).first,
                );
            }
        }
    }
}

// EnvObject::GetModel
pub(crate) unsafe extern "C" fn env_object_get_model(this: Ptr) -> Ptr {
    unsafe {
        ffi::models_get_model(
            ffi::models_instance(),
            *this.add(ENV_OBJECT_MODEL_ID).cast::<i32>(),
        )
    }
}

// EnvObject::GetMaterialDecal
pub(crate) unsafe extern "C" fn env_object_get_material_decal(
    this: Ptr,
    type_value: Ptr,
    _pos: Ptr,
    _tri: Ptr,
) -> Ptr {
    unsafe {
        let material_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let material = material_storage.create(|dst| {
            ffi::init_asset_ref(dst, this.add(ENV_OBJECT_OFR_MATERIAL));
        });
        ffi::material_get_decal(ffi::asset_ref_get_2(material), type_value)
    }
}

// EnvObject::GetMaterialParticle
pub(crate) unsafe extern "C" fn env_object_get_material_particle(
    this: Ptr,
    type_value: Ptr,
    _pos: Ptr,
    _tri: Ptr,
) -> Ptr {
    unsafe {
        let material_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let material = material_storage.create(|dst| {
            ffi::init_asset_ref(dst, this.add(ENV_OBJECT_OFR_MATERIAL));
        });
        ffi::material_get_particle(ffi::asset_ref_get_2(material), type_value)
    }
}

// EnvObject::Load
pub(crate) unsafe extern "C" fn env_object_load(this: Ptr, type_file: Ptr) -> bool {
    crate::main::scenegraph::meshes::invalidate();
    unsafe {
        let mut ret: bool = true;
        let textures: Ptr = ffi::textures_instance();
        ffi::textures_set_wrap(textures, 10497i32 as u32);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
            ffi::asset_ref_assign(
                this.add(ENV_OBJECT_OFR),
                tmp.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        type_file,
                    );
                }),
            );
        }
        if ffi::asset_ref_valid_2(this.add(ENV_OBJECT_OFR)) {
            ffi::mod_id_assign(
                this.add(ENV_OBJECT_MODSOURCE),
                (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_MODSOURCE),
            );
            {
                let tmp_2 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_ref_assign_2(
                    this.add(ENV_OBJECT_OFR_MATERIAL),
                    tmp_2.create(|dst| {
                        ffi::asset_manager_load_sync_2(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                .add(OBJECT_FILE_MATERIAL_PATH),
                        );
                    }),
                );
            }
            if ffi::asset_ref_valid_3(this.add(ENV_OBJECT_OFR_MATERIAL)) {
                if !(view::characters(
                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_WEIGHT_MAP),
                )
                .is_empty())
                {
                    {
                        let tmp_3 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
                        ffi::asset_ref_assign_3(
                            this.add(ENV_OBJECT_WEIGHT_MAP_REF),
                            tmp_3.create(|dst| {
                                ffi::asset_manager_load_sync_3(
                                    dst,
                                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                        .add(OBJECT_FILE_WEIGHT_MAP),
                                );
                            }),
                        );
                    }
                    if (ffi::asset_ref_valid(this.add(ENV_OBJECT_WEIGHT_MAP_REF)) as i32)
                        == (false as i32)
                    {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"envobject.cpp", 1293)
                                .bytes(b"Failed at loading weight_map ")
                                .text(
                                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                        .add(OBJECT_FILE_WEIGHT_MAP),
                                )
                                .bytes(b" for envobject ")
                                .text(type_file)
                                .newline();
                        }
                        ret = false;
                    }
                }
                let detail_color_map_ref_storage =
                    std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                let detail_color_map_ref = detail_color_map_ref_storage.create(|dst| {
                    ffi::textures_get_detail_color_array(dst, textures);
                });
                ffi::vector_resize_6(
                    this.add(ENV_OBJECT_DETAIL_TEXTURE_COLOR_INDICES),
                    view::elements::<32>(
                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                            .add(OBJECT_FILE_M_DETAIL_COLOR_MAPS),
                    )
                    .len(),
                );
                {
                    let mut i: u32 = 0i32 as u32;
                    while (i as u64)
                        < view::elements::<32>(
                            (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                .add(OBJECT_FILE_M_DETAIL_COLOR_MAPS),
                        )
                        .len()
                    {
                        {
                            *(view::elements::<4>(
                                this.add(ENV_OBJECT_DETAIL_TEXTURE_COLOR_INDICES),
                            )
                            .get(i as u64))
                            .cast::<u32>() = ffi::textures_load_array_slice(
                                textures,
                                detail_color_map_ref,
                                view::elements::<32>(
                                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                        .add(OBJECT_FILE_M_DETAIL_COLOR_MAPS),
                                )
                                .get(i as u64),
                            );
                        }
                        i = i.wrapping_add(1u32);
                    }
                }
                ffi::vector_resize_6(
                    this.add(ENV_OBJECT_DETAIL_TEXTURE_NORMAL_INDICES),
                    view::elements::<32>(
                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                            .add(OBJECT_FILE_M_DETAIL_NORMAL_MAPS),
                    )
                    .len(),
                );
                let detail_normal_map_ref_storage =
                    std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                let detail_normal_map_ref = detail_normal_map_ref_storage.create(|dst| {
                    ffi::textures_get_detail_normal_array(dst, textures);
                });
                {
                    let mut i_2: u32 = 0i32 as u32;
                    while (i_2 as u64)
                        < view::elements::<32>(
                            (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                .add(OBJECT_FILE_M_DETAIL_NORMAL_MAPS),
                        )
                        .len()
                    {
                        {
                            *(view::elements::<4>(
                                this.add(ENV_OBJECT_DETAIL_TEXTURE_NORMAL_INDICES),
                            )
                            .get(i_2 as u64))
                            .cast::<u32>() = ffi::textures_load_array_slice(
                                textures,
                                detail_normal_map_ref,
                                view::elements::<32>(
                                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                        .add(OBJECT_FILE_M_DETAIL_NORMAL_MAPS),
                                )
                                .get(i_2 as u64),
                            );
                        }
                        i_2 = i_2.wrapping_add(1u32);
                    }
                }
                ffi::vector_resize_5(
                    this.add(ENV_OBJECT_DETAIL_TEXTURE_COLOR),
                    view::elements::<32>(
                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                            .add(OBJECT_FILE_M_DETAIL_COLOR_MAPS),
                    )
                    .len(),
                );
                ffi::vector_resize_5(
                    this.add(ENV_OBJECT_DETAIL_TEXTURE_COLOR_SRGB),
                    view::elements::<32>(
                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                            .add(OBJECT_FILE_M_DETAIL_COLOR_MAPS),
                    )
                    .len(),
                );
                {
                    let mut i_3: u32 = 0i32 as u32;
                    while (i_3 as u64)
                        < view::elements::<32>(
                            (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                .add(OBJECT_FILE_M_DETAIL_COLOR_MAPS),
                        )
                        .len()
                    {
                        {
                            let dtc: Ptr =
                                view::elements::<16>(this.add(ENV_OBJECT_DETAIL_TEXTURE_COLOR))
                                    .get(i_3 as u64);
                            let dtc_srgb: Ptr = view::elements::<16>(
                                this.add(ENV_OBJECT_DETAIL_TEXTURE_COLOR_SRGB),
                            )
                            .get(i_3 as u64);
                            let color_ref_storage =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_4)));
                            let color_ref = color_ref_storage.create(|dst| {
                                ffi::asset_manager_load_sync_4(
                                    dst,
                                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                                    view::elements::<32>(
                                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                            .add(OBJECT_FILE_M_DETAIL_COLOR_MAPS),
                                    )
                                    .get(i_3 as u64),
                                );
                            });
                            if ffi::asset_ref_valid_4(color_ref) {
                                {
                                    let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_5.create(|dst| {
                                        ffi::set_insert(
                                            dst,
                                            this.add(ENV_OBJECT_AVERAGE_COLOR_REFS),
                                            color_ref,
                                        );
                                    });
                                }
                                view::Components::<4>::load(ffi::average_color_color(
                                    ffi::asset_ref_get_4(color_ref),
                                ))
                                .store(dtc);
                                *(dtc_srgb.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>() = ffi::std_pow(
                                    *(dtc.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>(),
                                    2.2_f32,
                                );
                                *(dtc_srgb.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>() = ffi::std_pow(
                                    *(dtc.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>(),
                                    2.2_f32,
                                );
                                *(dtc_srgb.wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>() = ffi::std_pow(
                                    *(dtc.wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>(),
                                    2.2_f32,
                                );
                                *(dtc_srgb.wrapping_offset((3i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>() = *(dtc
                                    .wrapping_offset((3i32 as isize).wrapping_mul(4)))
                                .cast::<f32>();
                            } else {
                                {
                                    crate::logging::Line::new(ERROR, b"__", b"envobject.cpp", 1329)
                                        .bytes(b"Failed at loading AverageColor ")
                                        .text(
                                            view::elements::<32>(
                                                (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                                    .add(OBJECT_FILE_M_DETAIL_COLOR_MAPS),
                                            )
                                            .get(i_3 as u64),
                                        )
                                        .bytes(b" for EnvObject ")
                                        .text(type_file)
                                        .newline();
                                }
                                ret = false;
                            }
                        }
                        i_3 = i_3.wrapping_add(1u32);
                    }
                }
                ffi::basic_string_assign(this.add(OBJECT_OBJ_FILE), type_file);
                if *((ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_CLAMP_TEXTURE))
                    .cast::<bool>()
                {
                    ffi::textures_set_wrap(ffi::textures_instance(), 33071i32 as u32);
                } else {
                    ffi::textures_set_wrap(ffi::textures_instance(), 10497i32 as u32);
                }
                ffi::vector_clear_2(this.add(ENV_OBJECT_TEXTURE_REF));
                let tex_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
                let tex = {
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    tex_storage.create(|dst| {
                        ffi::asset_manager_load_sync_5(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            tmp_7.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    view::characters(
                                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                            .add(OBJECT_FILE_COLOR_MAP),
                                    )
                                    .first,
                                );
                            }),
                            PX_SRGB,
                            0i32 as u32,
                        );
                    })
                };
                if ffi::asset_ref_valid(tex) {
                    ffi::vector_push_back_4(this.add(ENV_OBJECT_TEXTURE_REF), tex);
                } else {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"envobject.cpp", 1350)
                            .bytes(b"Failed at loading color map TextureAsset ")
                            .c_string(
                                view::characters(
                                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                        .add(OBJECT_FILE_COLOR_MAP),
                                )
                                .first,
                            )
                            .bytes(b" for EnvObject ")
                            .text(type_file)
                            .newline();
                    }
                    ret = false;
                }
                ffi::vector_clear_2(this.add(ENV_OBJECT_NORMAL_TEXTURE_REF));
                {
                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_10 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
                    ffi::asset_ref_assign_3(
                        tex,
                        tmp_10.create(|dst| {
                            ffi::asset_manager_load_sync_3(
                                dst,
                                ffi::engine_get_asset_manager(ffi::engine_instance()),
                                tmp_9.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        view::characters(
                                            (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                                .add(OBJECT_FILE_NORMAL_MAP),
                                        )
                                        .first,
                                    );
                                }),
                            );
                        }),
                    );
                }
                if ffi::asset_ref_valid(tex) {
                    ffi::vector_push_back_4(this.add(ENV_OBJECT_NORMAL_TEXTURE_REF), tex);
                } else {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"envobject.cpp", 1361)
                            .bytes(b"Failed at loading normal map TextureAsset ")
                            .c_string(
                                view::characters(
                                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                        .add(OBJECT_FILE_NORMAL_MAP),
                                )
                                .first,
                            )
                            .bytes(b" for EnvObject ")
                            .text(type_file)
                            .newline();
                    }
                    ret = false;
                }
                ffi::vector_clear_2(this.add(ENV_OBJECT_TRANSLUCENCY_TEXTURE_REF));
                if !(view::characters(
                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                        .add(OBJECT_FILE_TRANSLUCENCY_MAP),
                )
                .is_empty())
                {
                    {
                        let tmp_12 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_13 =
                            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
                        ffi::asset_ref_assign_3(
                            tex,
                            tmp_13.create(|dst| {
                                ffi::asset_manager_load_sync_5(
                                    dst,
                                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                                    tmp_12.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            view::characters(
                                                (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                                    .add(OBJECT_FILE_TRANSLUCENCY_MAP),
                                            )
                                            .first,
                                        );
                                    }),
                                    PX_SRGB,
                                    0i32 as u32,
                                );
                            }),
                        );
                    }
                    if ffi::asset_ref_valid(tex) {
                        ffi::vector_push_back_4(this.add(ENV_OBJECT_TRANSLUCENCY_TEXTURE_REF), tex);
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"envobject.cpp", 1371)
                                .bytes(b"Failed at loading translucency map TextureAsset ")
                                .c_string(
                                    view::characters(
                                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                            .add(OBJECT_FILE_TRANSLUCENCY_MAP),
                                    )
                                    .first,
                                )
                                .bytes(b" for EnvObject ")
                                .text(type_file)
                                .newline();
                        }
                        ret = false;
                    }
                }
                if ffi::std_equal_2(
                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_SHADER_NAME),
                    c_text(c"cubemap"),
                ) {
                    ffi::basic_string_assign_3(
                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_SHADER_NAME),
                        c_text(c"envobject #TANGENT"),
                    );
                } else {
                    if (ffi::std_equal_2(
                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_SHADER_NAME),
                        c_text(c"cubemapobj"),
                    ) || ffi::std_equal_2(
                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_SHADER_NAME),
                        c_text(c"cubemapobjchar"),
                    )) || ffi::std_equal_2(
                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_SHADER_NAME),
                        c_text(c"cubemapobjitem"),
                    ) {
                        ffi::basic_string_assign_3(
                            (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                .add(OBJECT_FILE_SHADER_NAME),
                            c_text(c"envobject"),
                        );
                    } else {
                        if ffi::std_equal_2(
                            (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                .add(OBJECT_FILE_SHADER_NAME),
                            c_text(c"cubemapalpha"),
                        ) {
                            ffi::basic_string_assign_3(
                                (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                    .add(OBJECT_FILE_SHADER_NAME),
                                c_text(c"envobject #TANGENT #ALPHA"),
                            );
                        } else {
                            if ffi::std_equal_2(
                                (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                    .add(OBJECT_FILE_SHADER_NAME),
                                c_text(c"plant"),
                            ) || ffi::std_equal_2(
                                (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                    .add(OBJECT_FILE_SHADER_NAME),
                                c_text(c"plant_less_movement"),
                            ) {
                                ffi::basic_string_assign_3(
                                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                        .add(OBJECT_FILE_SHADER_NAME),
                                    c_text(c"envobject #TANGENT #ALPHA #PLANT"),
                                );
                            } else {
                                if ffi::std_equal_2(
                                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                        .add(OBJECT_FILE_SHADER_NAME),
                                    c_text(c"plant_foliage"),
                                ) {
                                    ffi::basic_string_assign_3(
                                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                            .add(OBJECT_FILE_SHADER_NAME),
                                        c_text(c"envobject #TANGENT #ALPHA #PLANT #NO_DECALS"),
                                    );
                                } else {
                                    if ffi::std_equal_2(
                                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                            .add(OBJECT_FILE_SHADER_NAME),
                                        c_text(c"detailmap4"),
                                    ) {
                                        ffi::basic_string_assign_3(
                                            (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                                .add(OBJECT_FILE_SHADER_NAME),
                                            c_text(c"envobject #DETAILMAP4 #TANGENT"),
                                        );
                                    } else {
                                        if ffi::std_equal_2(
                                            (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                                .add(OBJECT_FILE_SHADER_NAME),
                                            c_text(c"detailmap4tangent"),
                                        ) {
                                            ffi::basic_string_assign_3(
                                                (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                                    .add(OBJECT_FILE_SHADER_NAME),
                                                c_text(
                                                    c"envobject #DETAILMAP4 #TANGENT #BASE_TANGENT",
                                                ),
                                            );
                                        } else {
                                            if ffi::std_equal_2(
                                                (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                                    .add(OBJECT_FILE_SHADER_NAME),
                                                c_text(c"MagmaFloor"),
                                            ) {
                                                ffi::basic_string_assign_3(
                                                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                                        .add(OBJECT_FILE_SHADER_NAME),
                                                    c_text(c"envobject #MAGMA_FLOOR"),
                                                );
                                            } else {
                                                if ffi::std_equal_2(
                                                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                                        .add(OBJECT_FILE_SHADER_NAME),
                                                    c_text(c"MagmaFlow"),
                                                ) {
                                                    ffi::basic_string_assign_3(
                                                        (ffi::asset_ref_get(
                                                            this.add(ENV_OBJECT_OFR),
                                                        ))
                                                        .add(OBJECT_FILE_SHADER_NAME),
                                                        c_text(c"envobject #MAGMA_FLOW"),
                                                    );
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if ffi::basic_string_find(
                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_SHADER_NAME),
                    c_text(c"#ALPHA"),
                ) != u64::MAX
                {
                    *this.add(OBJECT_TRANSPARENT).cast::<bool>() = true;
                } else {
                    *this.add(OBJECT_TRANSPARENT).cast::<bool>() =
                        *((ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                            .add(OBJECT_FILE_TRANSPARENT))
                        .cast::<bool>();
                }
                ffi::env_object_load_model(this);
                if !(view::characters(
                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_WIND_MAP),
                )
                .is_empty())
                {
                    if (ffi::model_load_aux_from_image(
                        ffi::models_get_model(
                            ffi::models_instance(),
                            *this.add(ENV_OBJECT_MODEL_ID).cast::<i32>(),
                        ),
                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_WIND_MAP),
                    ) as i32)
                        == (false as i32)
                    {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"envobject.cpp", 1409)
                                .bytes(b"Failed to acceptably load AuxFromImage ")
                                .text(
                                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                        .add(OBJECT_FILE_WIND_MAP),
                                )
                                .bytes(b" for envobject ")
                                .text(type_file)
                                .newline();
                        }
                        ret = false;
                    }
                }
                view::Components::<3>::load(
                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_COLOR_TINT),
                )
                .store(this.add(ENV_OBJECT_BASE_COLOR_TINT));
                if *((ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_BUSH_COLLISION))
                    .cast::<bool>()
                {
                    ffi::unique_ptr_reset(
                        this.add(ENV_OBJECT_PLANT_COMPONENT),
                        ffi::new_plant_component(),
                    );
                }
                {
                    let tmp_16 = std::pin::pin!(Storage::<64>::new(None));
                    update_detail_object_surfaces(
                        this.add(ENV_OBJECT_DETAIL_OBJECT_SURFACES),
                        this.add(ENV_OBJECT_OFR),
                        view::elements::<16>(this.add(ENV_OBJECT_TEXTURE_REF)).get(0i32 as u64),
                        view::elements::<16>(this.add(ENV_OBJECT_NORMAL_TEXTURE_REF))
                            .get(0i32 as u64),
                        tmp_16.create(|dst| {
                            ffi::init_mat4(dst, this.add(OBJECT_TRANSFORM));
                        }),
                        *this.add(ENV_OBJECT_MODEL_ID).cast::<i32>(),
                    );
                }
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"envobject.cpp", 1423)
                        .bytes(b"Failure loading Material ")
                        .text(
                            (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                .add(OBJECT_FILE_MATERIAL_PATH),
                        )
                        .bytes(b" for envobject ")
                        .text(type_file)
                        .newline();
                }
                ret = false;
            }
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"envobject.cpp", 1427)
                    .bytes(b"Failure loading envobject when loading its base ObjectFile ")
                    .text(type_file)
                    .newline();
            }
            ret = false;
        }
        ret
    }
}

// NeedsWindingFlip
pub(crate) unsafe extern "C" fn needs_winding_flip(scale: Ptr) -> bool {
    unsafe {
        let mut needs_flip: i32 = 0i32;
        {
            let mut i: i32 = 0i32;
            while i < 3i32 {
                {
                    if *(scale.wrapping_offset((i as isize).wrapping_mul(4))).cast::<f32>()
                        < (0i32 as f32)
                    {
                        needs_flip = needs_flip.wrapping_add(1i32);
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        needs_flip.wrapping_rem(2i32) == 1i32
    }
}

// EnvObject::LoadModel
pub(crate) unsafe extern "C" fn env_object_load_model(this: Ptr) {
    crate::main::scenegraph::meshes::invalidate();
    unsafe {
        if !(ffi::asset_ref_valid_2(this.add(ENV_OBJECT_OFR))) {
            return;
        }
        let use_tangent: bool = true;
        let mut flags: i8 = 0i32 as i8;
        if use_tangent {
            flags = ((flags as i32) | (MDL_USE_TANGENT as i32)) as i8;
        }
        flags = ((flags as i32) | (MDL_CENTER as i32)) as i8;
        let mut physics_recalc: bool = false;
        if !(*this.add(ENV_OBJECT_CSG_MODIFIED).cast::<bool>()) {
            let old_model_id: i32 = *this.add(ENV_OBJECT_MODEL_ID).cast::<i32>();
            if ffi::needs_winding_flip(ffi::object_get_scale(this)) {
                {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    *this.add(ENV_OBJECT_MODEL_ID).cast::<i32>() = ffi::models_load_flipped_model(
                        ffi::models_instance(),
                        tmp.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                view::characters(
                                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                        .add(OBJECT_FILE_MODEL_NAME),
                                )
                                .first,
                            );
                        }),
                        flags,
                    );
                }
                *this.add(ENV_OBJECT_WINDING_FLIP).cast::<bool>() = true;
            } else {
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    *this.add(ENV_OBJECT_MODEL_ID).cast::<i32>() = ffi::models_load_model_2(
                        ffi::models_instance(),
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                view::characters(
                                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                        .add(OBJECT_FILE_MODEL_NAME),
                                )
                                .first,
                            );
                        }),
                        flags,
                    );
                }
                *this.add(ENV_OBJECT_WINDING_FLIP).cast::<bool>() = false;
            }
            if (old_model_id != 1i32.wrapping_neg())
                && (old_model_id != *this.add(ENV_OBJECT_MODEL_ID).cast::<i32>())
            {
                physics_recalc = true;
            }
        }
        if !(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).is_null() && physics_recalc {
            ffi::env_object_remove_physics_shape(this);
            if (*this.add(ENV_OBJECT_ATTACHED).cast::<Ptr>()).is_null() {
                ffi::env_object_create_physics_shape(this);
            }
        }
    }
}

// EnvObject::SetCSGModified
pub(crate) unsafe extern "C" fn env_object_set_csg_modified(this: Ptr) {
    unsafe {
        *this.add(ENV_OBJECT_CSG_MODIFIED).cast::<bool>() = true;
        ffi::env_object_remove_physics_shape(this);
        if (*this.add(ENV_OBJECT_ATTACHED).cast::<Ptr>()).is_null() {
            ffi::env_object_create_physics_shape(this);
        }
    }
}

// EnvObject::Reload
pub(crate) unsafe extern "C" fn env_object_reload(this: Ptr) {
    unsafe {
        if view::Components::<3>::load(
            (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_COLOR_TINT),
        )
        .0 != view::Components::<3>::load(this.add(ENV_OBJECT_BASE_COLOR_TINT)).0
        {
            view::Components::<3>::load(
                (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_COLOR_TINT),
            )
            .store(this.add(ENV_OBJECT_BASE_COLOR_TINT));
        }
    }
}

// EnvObject::GetLabel
pub(crate) unsafe extern "C" fn env_object_get_label(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_LABEL),
        );
        output
    }
}

// EnvObject::GetColorTint
pub(crate) unsafe extern "C" fn env_object_get_color_tint(this: Ptr) -> Ptr {
    unsafe {
        this.add(ENV_OBJECT_COLOR_TINT_COMPONENT)
            .add(COLOR_TINT_COMPONENT_TINT)
    }
}

// EnvObject::GetOverbright
pub(crate) unsafe extern "C" fn env_object_get_overbright(this: Ptr) -> Ptr {
    unsafe {
        this.add(ENV_OBJECT_COLOR_TINT_COMPONENT)
            .add(COLOR_TINT_COMPONENT_OVERBRIGHT)
    }
}

// EnvObject::GetDesc
pub(crate) unsafe extern "C" fn env_object_get_desc(this: Ptr, desc: Ptr) {
    unsafe {
        if (*this.add(ENV_OBJECT_ATTACHED).cast::<Ptr>()).is_null()
            || ((!(*this.add(ENV_OBJECT_ATTACHED).cast::<Ptr>()).is_null()
                && !(*this.add(OBJECT_PARENT).cast::<Ptr>()).is_null())
                && ffi::object_is_group_derived(*this.add(OBJECT_PARENT).cast::<Ptr>()))
        {
            // Save everything if part of a group
            ffi::object_get_desc(this, desc);
        } else {
            // Skip transform info if object is attached to character
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::entity_description_add_string(
                    desc,
                    EDF_NAME,
                    tmp.create(|dst| {
                        ffi::object_get_name(dst, this);
                    }),
                );
            }
            ffi::entity_description_add_vec3(desc, EDF_SCALE, ffi::object_get_scale(this));
            {
                let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                ffi::entity_description_add_entity_type(
                    desc,
                    EDF_ENTITY_TYPE,
                    tmp_2.put(ffi::env_object_get_type(this)),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                ffi::entity_description_add_int(desc, EDF_ID, tmp_3.put(ffi::object_get_id(this)));
            }
            ffi::entity_description_add_script_params(
                desc,
                EDF_SCRIPT_PARAMS,
                ffi::script_params_get_parameter_map(this.add(OBJECT_SP)),
            );
        }
        ffi::color_tint_component_add_to_description(
            this.add(ENV_OBJECT_COLOR_TINT_COMPONENT),
            desc,
        );
        ffi::entity_description_add_string(desc, EDF_FILE_PATH, this.add(OBJECT_OBJ_FILE));
        ffi::entity_description_add_bool(desc, EDF_NO_NAVMESH, this.add(ENV_OBJECT_NO_NAVMESH));
    }
}

// EnvObject::GetMaterial
pub(crate) unsafe extern "C" fn env_object_get_material(
    output: Ptr,
    this: Ptr,
    _pos: Ptr,
    _tri: Ptr,
) -> Ptr {
    unsafe {
        // TODO: Make sure that the reference is sent up instead, so that the asset isn't dropped.
        ffi::init_asset_ref(output, this.add(ENV_OBJECT_OFR_MATERIAL));
        output
    }
}

// EnvObject::GetBoundingBoxSize
pub(crate) unsafe extern "C" fn env_object_get_bounding_box_size(
    this: Ptr,
) -> crate::view::Components<3> {
    unsafe { crate::view::Components::<3>::load(this.add(OBJECT_BOX).add(BOX_DIMS)) }
}

// EnvObject::CreateBushPhysicsShape
pub(crate) unsafe extern "C" fn env_object_create_bush_physics_shape(this: Ptr) {
    unsafe {
        let bw: Ptr = ffi::env_object_get_bullet_world(this);
        let model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(ENV_OBJECT_MODEL_ID).cast::<i32>(),
        );
        let cache_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let cache_path = cache_path_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        {
            let texture_short_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let texture_short = texture_short_storage.create(|dst| {
                ffi::init_basic_string_3(dst);
            });
            let model_short_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let model_short = model_short_storage.create(|dst| {
                ffi::init_basic_string_3(dst);
            });
            ffi::short_name(
                (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_COLOR_MAP),
                texture_short,
            );
            ffi::short_name(
                (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_MODEL_NAME),
                model_short,
            );
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_2(
                    cache_path,
                    tmp_5.create(|dst| {
                        ffi::std_add(
                            dst,
                            tmp_4.create(|dst| {
                                ffi::std_add_2(
                                    dst,
                                    tmp_3.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            tmp_2.create(|dst| {
                                                ffi::std_add_2(
                                                    dst,
                                                    tmp.create(|dst| {
                                                        ffi::basic_string_substr(
                                                            dst,
                                                            (ffi::asset_ref_get(
                                                                this.add(ENV_OBJECT_OFR),
                                                            ))
                                                            .add(OBJECT_FILE_MODEL_NAME),
                                                            0i32 as u64,
                                                            (ffi::basic_string_rfind(
                                                                (ffi::asset_ref_get(
                                                                    this.add(ENV_OBJECT_OFR),
                                                                ))
                                                                .add(OBJECT_FILE_MODEL_NAME),
                                                                47i8,
                                                            ))
                                                            .wrapping_add(1i32 as u64),
                                                        );
                                                    }),
                                                    model_short,
                                                );
                                            }),
                                            c_text(c"_"),
                                        );
                                    }),
                                    texture_short,
                                );
                            }),
                            c_text(c".hull"),
                        );
                    }),
                );
            }
        }
        let mut hc: Ptr = NULL;
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find_2(dst, ffi::global_hull_cache(), cache_path);
        });
        if {
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                iter,
                tmp_6.create(|dst| {
                    ffi::map_end_2(dst, ffi::global_hull_cache());
                }),
            )
        } {
            hc = ffi::rb_tree_iterator_get(iter).add(PAIR_SECOND_2);
        }
        if hc.is_null() {
            let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
            let abs_path = abs_path_storage.zeroed();
            let mut found_cache: bool = ffi::find_file_path(
                view::characters(cache_path).first,
                abs_path,
                2048i32,
                (((K_DATA_PATHS as i32) | (K_MOD_PATHS as i32)) | (K_WRITE_DIR as i32))
                    | (K_MOD_WRITE_DIRS as i32),
                false,
            ) != 1i32.wrapping_neg();
            if found_cache {
                let file: Ptr = ffi::my_fopen(abs_path, c_text(c"rb"));
                let mut version: i8 = 0i8;
                ffi::fread((&raw mut version).cast::<u8>(), 1u64, 1i32 as u64, file);
                if (version as i32) != (2i8 as i32) {
                    found_cache = false;
                } else {
                    hc = ffi::map_at_3(ffi::global_hull_cache(), cache_path);
                    let verts: Ptr = hc.add(HULL_CACHE_VERTS);
                    let faces: Ptr = hc.add(HULL_CACHE_FACES);
                    let point_cloud: Ptr = hc.add(HULL_CACHE_POINT_CLOUD);
                    {
                        let mut num_verts: i8 = 0i8;
                        ffi::fread((&raw mut num_verts).cast::<u8>(), 1u64, 1i32 as u64, file);
                        ffi::vector_resize_3(verts, num_verts as u64);
                        ffi::fread(
                            view::elements::<12>(verts).get(0i32 as u64),
                            12u64,
                            num_verts as u64,
                            file,
                        );
                    }
                    {
                        let mut num_face_indices: u8 = 0u8;
                        ffi::fread(
                            (&raw mut num_face_indices).cast::<u8>(),
                            1u64,
                            1i32 as u64,
                            file,
                        );
                        ffi::vector_resize_7(faces, num_face_indices as u64);
                        ffi::fread(
                            view::elements::<4>(faces).get(0i32 as u64),
                            4u64,
                            num_face_indices as u64,
                            file,
                        );
                    }
                    {
                        let mut num_points: i32 = 0i32;
                        ffi::fread((&raw mut num_points).cast::<u8>(), 4u64, 1i32 as u64, file);
                        ffi::vector_resize_3(point_cloud, num_points as u64);
                        ffi::fread(
                            view::elements::<12>(point_cloud).get(0i32 as u64),
                            12u64,
                            num_points as u64,
                            file,
                        );
                    }
                    *this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>() =
                        ffi::bullet_world_create_convex_object(bw, verts, faces, true);
                }
                ffi::fclose(file);
            }
            if !found_cache {
                let image_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_5)));
                let image = image_storage.create(|dst| {
                    ffi::asset_manager_load_sync_6(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_COLOR_MAP),
                    );
                });
                hc = ffi::map_at_3(ffi::global_hull_cache(), cache_path);
                let points: Ptr = hc.add(HULL_CACHE_POINT_CLOUD);
                let verts_2: Ptr = hc.add(HULL_CACHE_VERTS);
                let faces_2: Ptr = hc.add(HULL_CACHE_FACES);
                ffi::create_point_cloud(points, model, image);
                ffi::get_simplified_hull(points, verts_2, faces_2);
                *this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>() =
                    ffi::bullet_world_create_convex_object(bw, verts_2, faces_2, true);
                let write_path_storage = std::pin::pin!(Storage::<2048>::new(None));
                let write_path = write_path_storage.zeroed();
                {
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::format_string_5(
                        write_path,
                        2048i32,
                        c_text(c"%s%s"),
                        view::characters(tmp_7.create(|dst| {
                            ffi::get_write_path(dst, this.add(ENV_OBJECT_MODSOURCE));
                        }))
                        .first,
                        view::characters(cache_path).first,
                    );
                }
                let file_2: Ptr = ffi::my_fopen(write_path, c_text(c"wb"));
                ffi::fwrite(
                    {
                        static CONSTANT: i8 = 2i8;
                        (&raw const CONSTANT).cast_mut().cast::<u8>()
                    },
                    1u64,
                    1i32 as u64,
                    file_2,
                );
                {
                    let mut num_verts_2: i8 = view::elements::<12>(verts_2).len() as i8;
                    ffi::fwrite(
                        (&raw mut num_verts_2).cast::<u8>(),
                        1u64,
                        1i32 as u64,
                        file_2,
                    );
                    ffi::fwrite(
                        view::elements::<12>(verts_2).get(0i32 as u64),
                        12u64,
                        num_verts_2 as u64,
                        file_2,
                    );
                }
                {
                    let mut num_face_indices_2: u8 = view::elements::<4>(faces_2).len() as u8;
                    ffi::fwrite(
                        (&raw mut num_face_indices_2).cast::<u8>(),
                        1u64,
                        1i32 as u64,
                        file_2,
                    );
                    ffi::fwrite(
                        view::elements::<4>(faces_2).get(0i32 as u64),
                        4u64,
                        num_face_indices_2 as u64,
                        file_2,
                    );
                }
                {
                    let mut num_points_2: i32 = view::elements::<12>(points).len() as i32;
                    ffi::fwrite(
                        (&raw mut num_points_2).cast::<u8>(),
                        4u64,
                        1i32 as u64,
                        file_2,
                    );
                    ffi::fwrite(
                        view::elements::<12>(points).get(0i32 as u64),
                        12u64,
                        num_points_2 as u64,
                        file_2,
                    );
                }
                ffi::fclose(file_2);
            }
        } else {
            *this.add(ENV_OBJECT_BULLET_OBJECT).cast::<Ptr>() =
                ffi::bullet_world_create_convex_object(
                    bw,
                    hc.add(HULL_CACHE_VERTS),
                    hc.add(HULL_CACHE_FACES),
                    true,
                );
        }
        if !(ffi::unique_ptr_get(this.add(ENV_OBJECT_PLANT_COMPONENT))).is_null() {
            ffi::plant_component_set_hull_cache(
                ffi::unique_ptr_get_2(this.add(ENV_OBJECT_PLANT_COMPONENT)),
                hc,
            );
        }
    }
}

// EnvObject::ReceiveASVec3Message
pub(crate) unsafe extern "C" fn env_object_receive_as_vec3_message(
    this: Ptr,
    type_value: i32,
    vec_a: Ptr,
    vec_b: Ptr,
) {
    unsafe {
        if (type_value == (PLANT_MOVEMENT_MSG as i32))
            && !(ffi::unique_ptr_get(this.add(ENV_OBJECT_PLANT_COMPONENT))).is_null()
        {
            let pos: Ptr = vec_a;
            let vel: Ptr = vec_b;
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                ffi::plant_component_handle_collision(
                    ffi::unique_ptr_get_2(this.add(ENV_OBJECT_PLANT_COMPONENT)),
                    tmp.create(|dst| {
                        view::Components::<3>::load(pos)
                            .sub(view::Components::<3>::load(ffi::object_get_translation(
                                this,
                            )))
                            .store(dst);
                    }),
                    vel,
                );
            }
            if *this.add(OBJECT_UPDATE_LIST_ENTRY).cast::<i32>() == 1i32.wrapping_neg() {
                *this.add(OBJECT_UPDATE_LIST_ENTRY).cast::<i32>() =
                    ffi::scene_graph_link_update_object(
                        *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                        this,
                    );
            }
        }
    }
}

// PlantComponent::Update
pub(crate) unsafe extern "C" fn plant_component_update(this: Ptr, timestep: f32) {
    unsafe { plants::integrate(this, timestep) }
}

// PlantComponent::PlantComponent
pub(crate) unsafe fn initialize_plant_component_plant_component(this: Ptr) {
    unsafe {
        *this.add(PLANT_COMPONENT_PLANT_SHAKE).cast::<f32>() = 0.0f32;
        (view::Components::<3>::splat(0.0)).store(this.add(PLANT_COMPONENT_ANGLE));
        (view::Components::<3>::splat(0.0)).store(this.add(PLANT_COMPONENT_ANG_VEL));
        (view::Components::<3>::splat(0.0)).store(this.add(PLANT_COMPONENT_PIVOT));
        *this.add(PLANT_COMPONENT_WAS_ACTIVE).cast::<bool>() = false;
        *this.add(PLANT_COMPONENT_NEEDS_SET_INACTIVE).cast::<bool>() = false;
    }
}

// PlantComponent::HandleCollision
pub(crate) unsafe extern "C" fn plant_component_handle_collision(
    this: Ptr,
    position: Ptr,
    velocity: Ptr,
) {
    unsafe { plants::impact(this, position, velocity) }
}

// PlantComponent::GetTransform
pub(crate) unsafe extern "C" fn plant_component_get_transform(
    output: Ptr,
    this: Ptr,
    scale: f32,
) -> Ptr {
    unsafe {
        let rotation_storage = std::pin::pin!(Storage::<64>::new(None));
        let rotation = rotation_storage.create(|dst| {
            ffi::init_mat4_2(dst);
        });
        let angle_len2: f32 =
            view::Components::<3>::load(this.add(PLANT_COMPONENT_ANGLE)).length_squared();
        if angle_len2 > 1E-5_f32 {
            let angle_len: f32 = f32::sqrt(angle_len2);
            {
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                ffi::mat4_set_rotation_axis_rad(
                    rotation,
                    (angle_len / crate::math::scalar::maximum::<f32>(1.0f32, scale * 0.6_f32))
                        as f64,
                    tmp_3.create(|dst| {
                        ffi::div(dst, this.add(PLANT_COMPONENT_ANGLE), angle_len);
                    }),
                );
            }
        }
        ffi::init_mat4(output, rotation);
        output
    }
}

// PlantComponent::GetQuaternion
pub(crate) unsafe extern "C" fn plant_component_get_quaternion(
    output: Ptr,
    this: Ptr,
    scale: f32,
) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<16>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_quaternion(dst);
        });
        let angle_len2: f32 =
            view::Components::<3>::load(this.add(PLANT_COMPONENT_ANGLE)).length_squared();
        if angle_len2 > 1E-5_f32 {
            let angle_len: f32 = f32::sqrt(angle_len2);
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                ffi::quaternion_assign(
                    result_2,
                    tmp_4.create(|dst| {
                        ffi::quaternion_from_axis_angle(
                            dst,
                            tmp.create(|dst| {
                                ffi::div(dst, this.add(PLANT_COMPONENT_ANGLE), angle_len);
                            }),
                            angle_len
                                / crate::math::scalar::maximum::<f32>(1.0f32, scale * 0.6_f32),
                        );
                    }),
                );
            }
        }
        ffi::init_quaternion_2(output, result_2);
        output
    }
}

// PlantComponent::GetPlantShake
pub(crate) unsafe extern "C" fn plant_component_get_plant_shake(this: Ptr, scale: f32) -> f32 {
    unsafe { (*this.add(PLANT_COMPONENT_PLANT_SHAKE).cast::<f32>() * scale) * 0.03_f32 }
}

// PlantComponent::GetPivot
pub(crate) unsafe extern "C" fn plant_component_get_pivot(this: Ptr) -> crate::view::Components<3> {
    unsafe { crate::view::Components::<3>::load(this.add(PLANT_COMPONENT_PIVOT)) }
}

// PlantComponent::SetPivot
pub(crate) unsafe extern "C" fn plant_component_set_pivot(
    this: Ptr,
    bw: Ptr,
    pos: Ptr,
    radius: f32,
) {
    unsafe {
        view::Components::<3>::load(pos).store(this.add(PLANT_COMPONENT_PIVOT));
        let interval: f32 = 1.25f32;
        let mut temp_rad: f32 = radius / ffi::std_pow(interval, 20.0f32);
        let offset_storage = std::pin::pin!(Storage::<12>::new(None));
        let offset = offset_storage.create(|dst| {
            (view::Components::<3>::splat(0.0f32)).store(dst);
        });
        while {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            (view::Components::<3>::load(offset).0
                == view::Components::<3>::load(tmp.create(|dst| {
                    (view::Components::<3>::splat(0.0f32)).store(dst);
                }))
                .0)
                && (temp_rad <= radius)
        } {
            temp_rad = temp_rad * interval;
            {
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_3.create(|dst| {
                    view::Components::<3>::load(tmp_2.create(|dst| {
                        ffi::bullet_world_check_sphere_collision_slide(bw, pos, temp_rad)
                            .store(dst);
                    }))
                    .sub(view::Components::<3>::load(pos))
                    .store(dst);
                }))
                .store(offset);
            }
        }
        if {
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(offset).0
                != view::Components::<3>::load(tmp_4.create(|dst| {
                    (view::Components::<3>::splat(0.0f32)).store(dst);
                }))
                .0
        } {
            {
                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_8.create(|dst| {
                    view::Components::<3>::load(tmp_7.create(|dst| {
                        view::Components::<3>::load(pos)
                            .sub(view::Components::<3>::load(tmp_6.create(|dst| {
                                ffi::star_2(
                                    dst,
                                    tmp_5.create(|dst| {
                                        ffi::normalize(dst, offset);
                                    }),
                                    temp_rad,
                                );
                            })))
                            .store(dst);
                    }))
                    .add(view::Components::<3>::load(offset))
                    .store(dst);
                }))
                .store(this.add(PLANT_COMPONENT_PIVOT));
            }
        }
    }
}

// PlantComponent::IsPivotCalculated
pub(crate) unsafe extern "C" fn plant_component_is_pivot_calculated(this: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(this.add(PLANT_COMPONENT_PIVOT)).0
                != view::Components::<3>::load(tmp.create(|dst| {
                    (view::Components::<3>::splat(0.0f32)).store(dst);
                }))
                .0
        }
    }
}

// PlantComponent::ClearPivot
pub(crate) unsafe extern "C" fn plant_component_clear_pivot(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(0.0f32)).store(dst);
            }))
            .store(this.add(PLANT_COMPONENT_PIVOT));
        }
    }
}

// PlantComponent::IsActive
pub(crate) unsafe extern "C" fn plant_component_is_active(this: Ptr) -> bool {
    unsafe {
        if crate::main::scenegraph::placements::fixed_updates() {
            plants::moving(this)
        } else {
            plants::advance(this)
        }
    }
}

// PlantComponent::NeedsSetInactive
pub(crate) unsafe extern "C" fn plant_component_needs_set_inactive(this: Ptr) -> bool {
    unsafe {
        let val: bool = *this.add(PLANT_COMPONENT_NEEDS_SET_INACTIVE).cast::<bool>();
        *this.add(PLANT_COMPONENT_NEEDS_SET_INACTIVE).cast::<bool>() = false;
        val
    }
}

// PlantComponent::GetHullCache
pub(crate) unsafe extern "C" fn plant_component_get_hull_cache(this: Ptr) -> Ptr {
    unsafe { *this.add(PLANT_COMPONENT_HULL_CACHE).cast::<Ptr>() }
}

// PlantComponent::SetHullCache
pub(crate) unsafe extern "C" fn plant_component_set_hull_cache(this: Ptr, hc: Ptr) {
    unsafe {
        *this.add(PLANT_COMPONENT_HULL_CACHE).cast::<Ptr>() = hc;
    }
}

// EnvObject::CreateLeaf
pub(crate) unsafe extern "C" fn env_object_create_leaf(
    this: Ptr,
    mut pos: crate::view::Components<3>,
    mut vel: crate::view::Components<3>,
    iterations: i32,
) {
    let pos = (&raw mut pos).cast::<u8>();
    let vel = (&raw mut vel).cast::<u8>();
    unsafe {
        if (ffi::unique_ptr_get(this.add(ENV_OBJECT_PLANT_COMPONENT))).is_null() {
            return;
        }
        let transform: Ptr = this.add(OBJECT_TRANSFORM);
        let hc: Ptr = ffi::plant_component_get_hull_cache(ffi::unique_ptr_get_2(
            this.add(ENV_OBJECT_PLANT_COMPONENT),
        ));
        let mut closest_dist: f32 = 0.0f32;
        let closest_point_storage = std::pin::pin!(Storage::<12>::new(None));
        let closest_point = closest_point_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            let mut i: i32 = 0i32;
            while i < iterations {
                {
                    let point_storage = std::pin::pin!(Storage::<12>::new(None));
                    let point = point_storage.create(|dst| {
                        ffi::mat4_star_2(
                            transform,
                            view::elements::<12>(hc.add(HULL_CACHE_POINT_CLOUD)).get(
                                (crate::random::draw() as u64).wrapping_rem(
                                    view::elements::<12>(hc.add(HULL_CACHE_POINT_CLOUD)).len(),
                                ),
                            ),
                        )
                        .store(dst);
                    });
                    let dist: f32 = view::Components::<3>::load(point)
                        .sub(view::Components::<3>::load(pos))
                        .length_squared();
                    if (i == 0i32) || (dist < closest_dist) {
                        view::Components::<3>::load(point).store(closest_point);
                        closest_dist = dist;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            ffi::particle_system_make_particle(
                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_PARTICLE_SYSTEM))
                    .cast::<Ptr>(),
                *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Data/Particles/leaf.xml"));
                }),
                closest_point,
                vel,
                tmp_2.create(|dst| {
                    (view::Components::<3>::splat(1.0f32)).store(dst);
                }),
            );
        }
    }
}

// EnvObject::SetFromDesc
pub(crate) unsafe extern "C" fn env_object_set_from_desc(this: Ptr, desc: Ptr) -> bool {
    unsafe {
        let mut ret: bool = ffi::object_set_from_desc(this, desc);
        if ret {
            {
                let range2: Ptr = desc.add(ENTITY_DESCRIPTION_FIELDS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let field: Ptr = view::cursor(begin2);
                        {
                            'choice_2: {
                                match *field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>() {
                                    key if key == (EDF_FILE_PATH as i32) => {
                                        {
                                            let type_file_storage = std::pin::pin!(
                                                Storage::<32>::new(Some(ffi::drop_basic_string))
                                            );
                                            let type_file = type_file_storage.create(|dst| {
                                                ffi::init_basic_string_3(dst);
                                            });
                                            ffi::entity_description_field_read_string(
                                                field, type_file,
                                            );
                                            if !(ffi::asset_ref_valid_2(this.add(ENV_OBJECT_OFR)))
                                                || ffi::std_different_3(
                                                    (ffi::asset_ref_get(this.add(ENV_OBJECT_OFR)))
                                                        .add(ASSET_PATH),
                                                    type_file,
                                                )
                                            {
                                                if (ffi::env_object_load(this, type_file) as i32)
                                                    == (false as i32)
                                                {
                                                    {
                                                        crate::logging::Line::new(
                                                            ERROR,
                                                            b"__",
                                                            b"envobject.cpp",
                                                            1769,
                                                        )
                                                        .bytes(b"Failed to load data for EnvObject")
                                                        .newline();
                                                    }
                                                    ret = false;
                                                }
                                            }
                                            break 'choice_2;
                                        }
                                        {
                                            ffi::entity_description_field_read_bool(
                                                field,
                                                this.add(ENV_OBJECT_NO_NAVMESH),
                                            );
                                            break 'choice_2;
                                        }
                                    }
                                    key if key == (EDF_NO_NAVMESH as i32) => {
                                        ffi::entity_description_field_read_bool(
                                            field,
                                            this.add(ENV_OBJECT_NO_NAVMESH),
                                        );
                                        break 'choice_2;
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 32);
                }
            }
            if ret {
                ffi::color_tint_component_set_from_description(
                    this.add(ENV_OBJECT_COLOR_TINT_COMPONENT),
                    desc,
                );
                ffi::object_receive_object_message(
                    this,
                    SET_COLOR,
                    this.add(ENV_OBJECT_COLOR_TINT_COMPONENT)
                        .add(COLOR_TINT_COMPONENT_TINT),
                );
                ffi::object_receive_object_message_2(
                    this,
                    SET_OVERBRIGHT,
                    this.add(ENV_OBJECT_COLOR_TINT_COMPONENT)
                        .add(COLOR_TINT_COMPONENT_OVERBRIGHT),
                );
                let model: Ptr = ffi::models_get_model(
                    ffi::models_instance(),
                    *this.add(ENV_OBJECT_MODEL_ID).cast::<i32>(),
                );
                let min_storage = std::pin::pin!(Storage::<12>::new(None));
                let min = min_storage.create(|dst| {
                    copy_bytes(model.add(MODEL_MIN_COORDS), dst, 12);
                });
                let max_storage = std::pin::pin!(Storage::<12>::new(None));
                let max = max_storage.create(|dst| {
                    copy_bytes(model.add(MODEL_MAX_COORDS), dst, 12);
                });
                view::Components::<3>::load(model.add(MODEL_CENTER_COORDS))
                    .store(this.add(OBJECT_BOX).add(BOX_CENTER));
                {
                    let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                    view::Components::<3>::load(tmp_2.create(|dst| {
                        view::Components::<3>::load(max)
                            .sub(view::Components::<3>::load(min))
                            .store(dst);
                    }))
                    .store(this.add(OBJECT_BOX).add(BOX_DIMS));
                }
            }
        }
        ret
    }
}

// EnvObject::ReceiveObjectMessageVAList
pub(crate) unsafe extern "C" fn env_object_receive_object_message_va_list(
    this: Ptr,
    type_value: u32,
    args: Ptr,
) {
    unsafe {
        'choice_1: {
            match type_value as i32 {
                key if key == (SET_COLOR as i32) => {
                    {
                        ffi::color_tint_component_receive_object_message_va_list(
                            this.add(ENV_OBJECT_COLOR_TINT_COMPONENT),
                            type_value,
                            args,
                        );
                        {
                            let range2: Ptr = this.add(ENV_OBJECT_DETAIL_OBJECT_SURFACES);
                            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2 = begin2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range2).first);
                            });
                            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2 = end2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range2).last);
                            });
                            while view::cursor(begin2) != view::cursor(end2) {
                                {
                                    let detail_object_surface: Ptr = view::cursor(begin2);
                                    {
                                        {
                                            let tmp = std::pin::pin!(Storage::<12>::new(None));
                                            ffi::detail_object_surface_set_color_tint(
                                                *detail_object_surface.cast::<Ptr>(),
                                                tmp.create(|dst| {
                                                    ffi::env_object_get_display_tint(this)
                                                        .store(dst);
                                                }),
                                            );
                                        }
                                    }
                                }
                                view::advance_cursor(begin2, 8);
                            }
                        }
                        ffi::env_object_calculate_display_tint(this);
                        break 'choice_1;
                    }
                    {
                        ffi::color_tint_component_receive_object_message_va_list(
                            this.add(ENV_OBJECT_COLOR_TINT_COMPONENT),
                            type_value,
                            args,
                        );
                        {
                            let mut range2_2: Ptr = this.add(ENV_OBJECT_DETAIL_OBJECT_SURFACES);
                            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_2 = begin2_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range2_2).first);
                            });
                            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_2 = end2_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range2_2).last);
                            });
                            while view::cursor(begin2_2) != view::cursor(end2_2) {
                                {
                                    let mut detail_object_surface_2: Ptr = view::cursor(begin2_2);
                                    {
                                        ffi::detail_object_surface_set_overbright(
                                            *detail_object_surface_2.cast::<Ptr>(),
                                            *ffi::env_object_get_overbright(this).cast::<f32>(),
                                        );
                                    }
                                }
                                view::advance_cursor(begin2_2, 8);
                            }
                        }
                        ffi::env_object_calculate_display_tint(this);
                        break 'choice_1;
                    }
                    ffi::object_receive_object_message_va_list(this, type_value, args);
                }
                key if key == (SET_OVERBRIGHT as i32) => {
                    {
                        ffi::color_tint_component_receive_object_message_va_list(
                            this.add(ENV_OBJECT_COLOR_TINT_COMPONENT),
                            type_value,
                            args,
                        );
                        {
                            let range2_2: Ptr = this.add(ENV_OBJECT_DETAIL_OBJECT_SURFACES);
                            let begin2_2_storage_2 = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_2 = begin2_2_storage_2.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range2_2).first);
                            });
                            let end2_2_storage_2 = std::pin::pin!(Storage::<8>::new(None));
                            let end2_2 = end2_2_storage_2.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range2_2).last);
                            });
                            while view::cursor(begin2_2) != view::cursor(end2_2) {
                                {
                                    let detail_object_surface_2: Ptr = view::cursor(begin2_2);
                                    {
                                        ffi::detail_object_surface_set_overbright(
                                            *detail_object_surface_2.cast::<Ptr>(),
                                            *ffi::env_object_get_overbright(this).cast::<f32>(),
                                        );
                                    }
                                }
                                view::advance_cursor(begin2_2, 8);
                            }
                        }
                        ffi::env_object_calculate_display_tint(this);
                        break 'choice_1;
                    }
                    ffi::object_receive_object_message_va_list(this, type_value, args);
                }
                _ => {
                    ffi::object_receive_object_message_va_list(this, type_value, args);
                }
            }
        }
    }
}

// EnvObject::CalculateDisplayTint_
pub(crate) unsafe extern "C" fn env_object_calculate_display_tint(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_2.create(|dst| {
                view::Components::<3>::load(tmp.create(|dst| {
                    ffi::star_2(
                        dst,
                        this.add(ENV_OBJECT_COLOR_TINT_COMPONENT)
                            .add(COLOR_TINT_COMPONENT_TINT),
                        1.0f32
                            + (*this
                                .add(ENV_OBJECT_COLOR_TINT_COMPONENT)
                                .add(COLOR_TINT_COMPONENT_OVERBRIGHT)
                                .cast::<f32>()
                                * 0.3_f32),
                    );
                }))
                .mul(view::Components::<3>::load(
                    this.add(ENV_OBJECT_BASE_COLOR_TINT),
                ))
                .store(dst);
            }))
            .store(this.add(ENV_OBJECT_CACHED_COMBINED_TINT));
        }
    }
}

// EnvObject::GetDisplayTint
pub(crate) unsafe extern "C" fn env_object_get_display_tint(
    this: Ptr,
) -> crate::view::Components<3> {
    unsafe { crate::view::Components::<3>::load(this.add(ENV_OBJECT_CACHED_COMBINED_TINT)) }
}

// ASGetCollisionFace
pub(crate) unsafe extern "C" fn as_get_collision_face(eo: Ptr, index: i32) -> i32 {
    unsafe {
        if !(index >= 0i32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"envobject.cpp", 1831)
                    .bytes(b"Failed assert \x22index >= 0\x22")
                    .newline();
            }
        }
        if (ffi::env_object_get_collision_model_id(eo) == 1i32.wrapping_neg())
            || *((ffi::asset_ref_get(eo.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_NO_COLLISION))
                .cast::<bool>()
        {
            1i32.wrapping_neg()
        } else {
            let model: Ptr = ffi::models_get_model(
                ffi::models_instance(),
                ffi::env_object_get_collision_model_id(eo),
            );
            if model.is_null()
                || ((view::elements::<4>(model.add(MODEL_FACES)).len() as i32) <= index)
            {
                1i32.wrapping_neg()
            } else {
                *(view::elements::<4>(model.add(MODEL_FACES)).get(index as u64)).cast::<u32>()
                    as i32
            }
        }
    }
}

// ASGetCollisionVertex
pub(crate) unsafe extern "C" fn as_get_collision_vertex(
    eo: Ptr,
    index: i32,
) -> view::Components<3> {
    unsafe {
        if !(index >= 0i32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"envobject.cpp", 1845)
                    .bytes(b"Failed assert \x22index >= 0\x22")
                    .newline();
            }
        }
        if (ffi::env_object_get_collision_model_id(eo) == 1i32.wrapping_neg())
            || *((ffi::asset_ref_get(eo.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_NO_COLLISION))
                .cast::<bool>()
        {
            view::Components::<3>::splat(0.)
        } else {
            let model: Ptr = ffi::models_get_model(
                ffi::models_instance(),
                ffi::env_object_get_collision_model_id(eo),
            );
            if model.is_null()
                || ((view::elements::<4>(model.add(MODEL_FACES)).len() as i32) <= index)
            {
                view::Components::<3>::splat(0.)
            } else {
                let vec_storage = std::pin::pin!(Storage::<12>::new(None));
                let vec = vec_storage.create(|dst| {
                    (view::Components::<3>::splat(0.0)).store(dst);
                });
                ffi::memcpy(
                    vec,
                    view::elements::<4>(model.add(MODEL_VERTICES))
                        .get(index.wrapping_mul(3i32) as u64),
                    12u64,
                );
                view::Components::load(vec)
            }
        }
    }
}

// ASGetLedgeLine
pub(crate) unsafe extern "C" fn as_get_ledge_line(eo: Ptr, index: i32) -> i32 {
    unsafe {
        *(view::elements::<4>(eo.add(ENV_OBJECT_LEDGE_LINES)).get(index as u64)).cast::<i32>()
    }
}

// ASGetNumLedgeLines
pub(crate) unsafe extern "C" fn as_get_num_ledge_lines(eo: Ptr) -> i32 {
    unsafe { view::elements::<4>(eo.add(ENV_OBJECT_LEDGE_LINES)).len() as i32 }
}

// DefineEnvObjectTypePublic
pub(crate) unsafe extern "C" fn define_env_object_type_public(as_context: Ptr) {
    unsafe {
        ffi::as_context_register_object_type(
            as_context,
            c_text(c"EnvObject"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        HostCall::Method(crate::objects::object::id as *const ()).method(
            as_context,
            c"EnvObject",
            c"int GetID()",
            None,
        );
        {
            let tmp_2 = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_object_method_2(
                as_context,
                 c_text(c"EnvObject"),
                 c_text(c"void CreateLeaf(vec3 target_position, vec3 velocity, int iterations)"),
                 tmp_2.create(|dst|{
                    crate::scripting::angelscript::callable::bound(dst,crate::objects::envobject::env_object_create_leaf as *const () as Ptr,);
                }),
                 AS_CALL_THISCALL,
                 c_text(
                    c"Spawn leaf particles from random point on object's surface; more iterations = closer to target_position"
                )
            );
        }
        HostCall::ObjectFirst(crate::objects::envobject::as_get_collision_face as *const ())
            .method(
                as_context,
                c"EnvObject",
                c"int GetCollisionFace(int index)",
                None,
            );
        HostCall::ObjectFirst(self::as_get_collision_vertex as *const ()).method(
            as_context,
            c"EnvObject",
            c"vec3 GetCollisionVertex(int index)",
            None,
        );
        HostCall::ObjectFirst(crate::objects::envobject::as_get_num_ledge_lines as *const ())
            .method(as_context, c"EnvObject", c"int GetNumLedgeLines()", None);
        HostCall::ObjectFirst(crate::objects::envobject::as_get_ledge_line as *const ()).method(
            as_context,
            c"EnvObject",
            c"int GetLedgeLine(int index)",
            None,
        );
        ffi::as_context_docs_close_brace(as_context);
    }
}

// A visual override must change frustum culling without dispatching Moved,
// updating collision bodies or mutating the navigation mesh.
pub(crate) struct DisplayBounds([std::mem::MaybeUninit<u8>; 16]);
const _: () = assert!(ENV_OBJECT_SPHERE_CENTER == ENV_OBJECT_SPHERE_RADIUS + 4);
impl DisplayBounds {
    pub(crate) unsafe fn capture(p: Ptr) -> Self {
        unsafe { Self(p.add(ENV_OBJECT_SPHERE_RADIUS).cast::<[_; 16]>().read()) }
    }

    pub(crate) unsafe fn restore(self, p: Ptr) {
        crate::main::scenegraph::meshes::moved(p);
        unsafe {
            p.add(ENV_OBJECT_SPHERE_RADIUS)
                .cast::<[_; 16]>()
                .write(self.0);
        }
    }
}

pub(crate) unsafe fn lich_env_queue(object: Ptr, packet: Ptr) {
    unsafe {
        crate::online::online::data_queue::append_packet(
            object.add(ENV_OBJECT_INCOMING_ONLINE_ENV_UPDATE),
            packet,
        )
    }
}

pub(crate) unsafe extern "C" fn has_detail_object_surfaces(this: Ptr) -> bool {
    unsafe { !view::elements::<8>(this.add(ENV_OBJECT_DETAIL_OBJECT_SURFACES)).is_empty() }
}

pub(in crate::objects) mod lifetime;
