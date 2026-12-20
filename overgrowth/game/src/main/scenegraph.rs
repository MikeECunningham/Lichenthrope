//! Main/scenegraph from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: scenegraph.cpp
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
#[path = "bindings/scenegraph.rs"]
mod ffi;
pub(crate) mod lighting;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const SCENE_GRAPH_PRIMARY_LIGHT: usize = 0;
const SCENE_GRAPH_FLARES: usize = 56;
const SCENE_GRAPH_PARTICLE_SYSTEM: usize = 256;
const SCENE_GRAPH_TERRAIN_OBJECT: usize = 264;
const SCENE_GRAPH_LIGHT_PROBE_COLLECTION: usize = 272;
const SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION: usize = 584;
const SCENE_GRAPH_REF_CAP_MATRIX: usize = 616;
const SCENE_GRAPH_REF_CAP_MATRIX_INVERSE: usize = 640;
const SCENE_GRAPH_CUBEMAPS: usize = 664;
const SCENE_GRAPH_SUB_CUBEMAPS: usize = 672;
const SCENE_GRAPH_REFLECTION_DATA_LOADED: usize = 697;
const SCENE_GRAPH_FOG_AMOUNT: usize = 700;
const SCENE_GRAPH_HAZE_MULT: usize = 704;
const SCENE_GRAPH_INFREQ_UPDATE_INDEX: usize = 708;
const SCENE_GRAPH_LEVEL_PATH: usize = 712;
const SCENE_GRAPH_LEVEL_HAS_BEEN_PREVIOUSLY_SAVED: usize = 4820;
const SCENE_GRAPH_LEVEL_NAME: usize = 4824;
const SCENE_GRAPH_LEVEL_VISIBLE_NAME: usize = 4856;
const SCENE_GRAPH_LEVEL_VISIBLE_DESCRIPTION: usize = 4888;
const SCENE_GRAPH_NUM_UPDATE_OBJECTS: usize = 13112;
const SCENE_GRAPH_OBJECTS: usize = 13120;
const SCENE_GRAPH_COLLIDE_OBJECTS: usize = 13144;
const SCENE_GRAPH_VISIBLE_OBJECTS: usize = 13168;
const SCENE_GRAPH_VISIBLE_STATIC_MESHES: usize = 13192;
const SCENE_GRAPH_VISIBLE_STATIC_MESHES_SHADOW_CACHE_BOUNDS: usize = 13216;
const SCENE_GRAPH_VISIBLE_STATIC_MESH_INDICES: usize = 13240;
const SCENE_GRAPH_TERRAIN_OBJECTS: usize = 13264;
const SCENE_GRAPH_TERRAIN_OBJECTS_SHADOW_CACHE_BOUNDS: usize = 13288;
const SCENE_GRAPH_DECAL_OBJECTS: usize = 13312;
const SCENE_GRAPH_MOVEMENT_OBJECTS: usize = 13336;
const SCENE_GRAPH_POSING: usize = 13360;
const SCENE_GRAPH_TWISTING: usize = 13384;
const SCENE_GRAPH_ITEM_OBJECTS: usize = 13408;
const SCENE_GRAPH_HOTSPOTS: usize = 13432;
const SCENE_GRAPH_NAVMESH_HINTS: usize = 13456;
const SCENE_GRAPH_NAVMESH_CONNECTIONS: usize = 13480;
const SCENE_GRAPH_PATH_POINTS: usize = 13504;
const SCENE_GRAPH_LIGHT_VOLUME_OBJECTS: usize = 13528;
const SCENE_GRAPH_OBJECT_IDS_TO_DELETE: usize = 13552;
const SCENE_GRAPH_HOTSPOTS_MODIFIED: usize = 13576;
const SCENE_GRAPH_DESTRUCTION_SANITY_INSERT_POSITION: usize = 13584;
const SCENE_GRAPH_DESTRUCTION_MEMORY_INSERT_POSITION: usize = 15640;
const SCENE_GRAPH_SANITY_LIST: usize = 32544;
const SCENE_GRAPH_PARTIAL_OBJECT_LOOP_COUNTER: usize = 33312;
const SCENE_GRAPH_DYNAMIC_DECALS: usize = 33320;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const SCENE_GRAPH_ABSTRACT_BULLET_WORLD: usize = 33408;
const SCENE_GRAPH_PLANT_BULLET_WORLD: usize = 33416;
const SCENE_GRAPH_QUEUED_LEVEL_RESET: usize = 33425;
const SCENE_GRAPH_OBJECT_FROM_ID_MAP: usize = 33432;
const SCENE_GRAPH_NAV_MESH: usize = 33456;
const SCENE_GRAPH_NAV_MESH_RENDERER: usize = 33464;
const SCENE_GRAPH_DECAL_DATA_TEXTURE: usize = 33608;
const SCENE_GRAPH_DECAL_CLUSTER_TEXTURE: usize = 33640;
const SCENE_GRAPH_PRELOAD_SHADERS: usize = 33648;
const SCENE_GRAPH_CLUSTER_SIZE: usize = 33696;
const SCENE_GRAPH_NUM_Z_CLUSTERS: usize = 33700;
const SCENE_GRAPH_DESTRUCTION_SANITY: usize = 13592;
const SCENE_GRAPH_DESTRUCTION_MEMORY_IDS: usize = 15648;
const SCENE_GRAPH_DESTRUCTION_MEMORY_STRINGS: usize = 16160;
const SCENE_GRAPH_LEVEL: usize = 40;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const SCENE_GRAPH_SKY: usize = 48;
const SDL_ASSERT_DATA_ALWAYS_IGNORE: usize = 0;
const SDL_ASSERT_DATA_TRIGGER_COUNT: usize = 4;
const SDL_ASSERT_DATA_CONDITION: usize = 8;
const SDL_ASSERT_DATA_FILENAME: usize = 16;
const SDL_ASSERT_DATA_LINENUM: usize = 24;
const SDL_ASSERT_DATA_FUNCTION: usize = 32;
const SDL_ASSERT_DATA_NEXT: usize = 40;
const OBJECT_SCENEGRAPH: usize = 344;
const OBJECT_COLLIDABLE: usize = 224;
const SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MIN_BOUNDS: usize = 0;
const SCENE_GRAPH_VISIBLE_OBJECTS_NEED_SORT: usize = 33424;
const COLLISION_HIT_WHERE: usize = 32;
const COLLISION_HIT_WHAT: usize = 8;
const COLLISION_HIT: usize = 0;
const COLLISION_HIT_NORMAL: usize = 20;
const COLLISION_HIT_HOW: usize = 16;
const OBJECT_TRANSPARENT: usize = 226;
const ENV_OBJECT_OFR: usize = 664;
const OBJECT_FILE_SHADER_NAME: usize = 184;
const ASSET_PATH: usize = 16;
const ENV_OBJECT_WINDING_FLIP: usize = 1077;
const LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED: usize = 291;
const LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER: usize = 136;
const LIGHT_PROBE_COLLECTION_LIGHT_PROBES: usize = 8;
const GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE: usize = 1496;
const LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED: usize = 292;
const LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX: usize = 4;
const GRAPHICS_CONFIG: usize = 100;
const GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT: usize = 4;
const GRAPHICS_QUEUED_SCREENSHOT: usize = 248;
const GRAPHICS_SCREENSHOT_MODE: usize = 292;
const RENDER_TARGET_NUM_COLOR: usize = 96;
const OBJECT_ENABLED: usize = 45;
const ENV_OBJECT_SPHERE_CENTER: usize = 692;
const ENV_OBJECT_SPHERE_RADIUS: usize = 688;
const CAMERA_PREV_VIEW_MAT: usize = 596;
const CAMERA_BIAS_MATRIX: usize = 1168;
const GRAPHICS_CASCADE_SHADOW_MAT: usize = 652;
const GRAPHICS_DRAWING_SHADOW: usize = 1004;
const OBJECT_FILE_BUSH_COLLISION: usize = 742;
const ENV_OBJECT_PLANT_COMPONENT: usize = 656;
const HULL_CACHE_FACES: usize = 48;
const HULL_CACHE_VERTS: usize = 24;
const GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS: usize = 1160;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_DEPTH_WRITE: usize = 3;
const GRAPHICS_RENDER_DIMS: usize = 1756;
const GRAPHICS_POST_SHADER_NAME: usize = 1464;
const GRAPHICS_SCREEN_COLOR_TEX: usize = 1404;
const GRAPHICS_POST_EFFECTS: usize = 196;
const POST_EFFECTS_TEMP_SCREEN_TEX: usize = 0;
const MAP_EDITOR_STATE: usize = 0;
const OBJECT_EDITOR_VISIBLE: usize = 88;
const SCENE_GRAPH_UPDATE_OBJECTS: usize = 4920;
const MOVEMENT_OBJECT_NETWORK_PROXY: usize = 1584;
const RIGGED_OBJECT_ANIMATED: usize = 5896;
const RIGGED_OBJECT_FIRST_RAGDOLL_FRAME: usize = 2736;
const OBJECT_WALLTIME_LAST_UPDATE: usize = 140;
const PAIR_SECOND: usize = 8;
const GRAPHICS_NAV_MESH_OUT_OF_DATE: usize = 1720;
const GRAPHICS_NAV_MESH_OUT_OF_DATE_CHUNK: usize = 1724;
const LEVEL_NAV_MESH_PARAMETERS: usize = 52;
const OBJECT_FILE_NO_COLLISION: usize = 740;
const ENV_OBJECT_NO_NAVMESH: usize = 800;
const ENV_OBJECT_ATTACHED: usize = 1080;
const MODEL_VERTICES: usize = 8;
const MODEL_FACES: usize = 200;
const NAVMESH_CONNECTION_OBJECT_CONNECTIONS: usize = 648;
const NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID: usize = 0;
const NAV_MESH_CONNECTION_DATA_OFFMESH_CONNECTION_ID: usize = 4;
const NAV_MESH_CONNECTION_DATA_POLY_AREA: usize = 8;
const CONTACT_INFO_CALLBACK_CONTACT_INFO: usize = 24;
const CONTACT_INFO_OBJECT: usize = 0;
const BULLET_OBJECT_OWNER_OBJECT: usize = 208;
const CONTACT_INFO_POINT: usize = 8;
const CONTACT_INFO_TRI: usize = 24;
const MOVEMENT_OBJECT_IS_PLAYER: usize = 1488;
const MOVEMENT_OBJECT_CONTROLLER_ID: usize = 1208;
const SPHERE_COLLISION_POSITION: usize = 4;
const PHYSICS_BONE_BONE: usize = 0;
const MOVEMENT_OBJECT_CONTROLLED: usize = 792;
const OBJECT_UPDATE_LIST_ENTRY: usize = 232;
const DECAL_OBJECT_DECAL_FILE_REF: usize = 704;
const DECAL_FILE_COLOR_MAP: usize = 56;
const OBJECT_OBJ_FILE: usize = 144;
const GRAPHICS_VIEWPORT_DIM: usize = 1088;
const DECAL_FILE_SPECIAL_TYPE: usize = 152;
const OBJECT_BOX: usize = 64;
const DECAL_OBJECT_COLOR_TINT_COMPONENT: usize = 648;
const COLOR_TINT_COMPONENT_TINT: usize = 12;
const COLOR_TINT_COMPONENT_OVERBRIGHT: usize = 24;
const DECAL_OBJECT_SPAWN_TIME: usize = 680;
const QUATERNION_ENTRIES: usize = 0;
const DECAL_OBJECT_TEXTURE: usize = 688;
const DECAL_TEXTURE_COLOR_TEXTURE_REF: usize = 32;
const TEXTURE_ATLAS_REF_UV_START: usize = 16;
const DECAL_TEXTURE_NORMAL_TEXTURE_REF: usize = 72;
const DYNAMIC_LIGHT_COLLECTION_DYNAMIC_LIGHTS: usize = 0;
const UNIFORM_RING_BUFFER_GL_ID: usize = 4;
const DECAL_TEXTURES_COLORATLAS: usize = 16;
const TEXTURE_ATLAS_ATLAS_TEXTURE: usize = 84;
const DECAL_TEXTURES_NORMALATLAS: usize = 24;
const GRAPHICS_SCENE_DIMS: usize = 1440;
const PAIR_SECOND_3: usize = 32;
const SKY_SKY_ROTATION: usize = 2976;
const SKY_SKY_TINT: usize = 2980;
const SKY_SKY_BASE_TINT: usize = 2992;
const GRAPHICS_HDR_WHITE_POINT: usize = 988;
const GRAPHICS_HDR_BLACK_POINT: usize = 992;
const GRAPHICS_HDR_BLOOM_MULT: usize = 996;
const PAIR_SECOND_4: usize = 32;
const PAIR_FIRST_2: usize = 0;
const REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF: usize = 652;
const REFLECTION_CAPTURE_OBJECT_DIRTY: usize = 648;
const FATAL: u32 = 32u32;
const SDL_ASSERTION_RETRY: u32 = 0u32;
const SDL_ASSERTION_BREAK: u32 = 1u32;
const TERRAIN_TYPE: u32 = 11u32;
const INFO: u32 = 4u32;
const ERROR: u32 = 16u32;
const LIGHT_PROBE_OBJECT: u32 = 36u32;
const DYNAMIC_LIGHT_OBJECT: u32 = 37u32;
const ENV_OBJECT: u32 = 20u32;
const MOVEMENT_OBJECT: u32 = 21u32;
const ITEM_OBJECT: u32 = 32u32;
const DECAL_OBJECT: u32 = 24u32;
const HOTSPOT_OBJECT: u32 = 26u32;
const NAVMESH_HINT_OBJECT: u32 = 38u32;
const NAVMESH_CONNECTION_OBJECT: u32 = 40u32;
const PATH_POINT_OBJECT: u32 = 33u32;
const LIGHT_VOLUME_OBJECT: u32 = 42u32;
const K_FULL_DRAW: u32 = 4u32;
const K_DRAW_DEPTH_ONLY: u32 = 1u32;
const K_DRAW_DEPTH_NO_AA: u32 = 3u32;
const K_DRAW_ALL_SHADOW_CASCADES: u32 = 2u32;
const K_TRANSPARENT_GAMEPLAY: u32 = 1u32;
const K_DIFFUSE: u32 = 0u32;
const DELETE_ON_DRAW: u32 = 0u32;
const K_WIREFRAME: u32 = 5u32;
const GROUP: u32 = 29u32;
const K_STATIC_ONLY: u32 = 0u32;
const DRAW: u32 = 7u32;
const K_IN_GAME: u32 = 0u32;
const RESET: u32 = 2u32;
const UPDATE: u32 = 11u32;
const INFREQUENT_UPDATE: u32 = 12u32;
const WARNING: u32 = 8u32;
const NAVMESH_REGION_OBJECT: u32 = 39u32;
const SAMPLE_POLYAREA_DISABLED: u32 = 11u32;
const SAMPLE_POLYFLAGS_JUMP5: u32 = 128u32;
const SAMPLE_POLYAREA_JUMP1: u32 = 6u32;
const SAMPLE_POLYFLAGS_JUMP1: u32 = 8u32;
const SAMPLE_POLYAREA_JUMP2: u32 = 7u32;
const SAMPLE_POLYFLAGS_JUMP2: u32 = 16u32;
const SAMPLE_POLYAREA_JUMP3: u32 = 8u32;
const SAMPLE_POLYFLAGS_JUMP3: u32 = 32u32;
const SAMPLE_POLYAREA_JUMP4: u32 = 9u32;
const SAMPLE_POLYFLAGS_JUMP4: u32 = 64u32;
const SAMPLE_POLYFLAGS_DISABLED: u32 = 256u32;
const SCRIPT: u32 = 8u32;
const K_UNKNOWN: u32 = 0u32;
const K_DEPTH_PRE_PASS: u32 = 2u32;
const K_DEPTH_SHADOW: u32 = 0u32;
const K_DEPTH_ALL_SHADOW_CASCADES: u32 = 1u32;
const K_STATIC_AND_DYNAMIC: u32 = 1u32;
const INVALID_WORLD: i32 = 3i32;
const INVALID_VIEW: i32 = 4i32;
const INVALID_PROJECTION: i32 = 5i32;
const K_DATA_PATHS: u32 = 1u32;
const K_FULL_DRAW_2: u32 = 16u32;
const K_OPTIONAL_NONE: u32 = 128u32;
const K_OPTIONAL_GEOMETRY: u32 = 256u32;
const K_OPTIONAL_TESSELLATION: u32 = 512u32;
const K_DRAW_DEPTH_ONLY_2: u32 = 2u32;
const K_DRAW_ALL_SHADOW_CASCADES_2: u32 = 4u32;
const K_DRAW_DEPTH_NO_AA_2: u32 = 8u32;
const K_WIREFRAME_2: u32 = 32u32;
const K_DECAL: u32 = 64u32;
const K_DECAL_2: u32 = 6u32;
const K_NONE: u32 = 0u32;
const K_GEOMETRY: u32 = 1u32;
const K_TESSELATION: u32 = 2u32;
const K_PRELOAD_TYPE_ALL: u32 = 127u32;
const REFLECTION_CAPTURE_OBJECT: u32 = 41u32;
const K_ANY_PATH: u32 = 31u32;

// SceneGraph::SceneGraph
pub(crate) unsafe fn initialize_scene_graph_scene_graph(this: Ptr) {
    meshes::invalidate();
    unsafe {
        ffi::init_scene_light(this.add(SCENE_GRAPH_PRIMARY_LIGHT));
        ffi::init_flares(this.add(SCENE_GRAPH_FLARES));
        *this.add(SCENE_GRAPH_PARTICLE_SYSTEM).cast::<Ptr>() = NULL;
        *this.add(SCENE_GRAPH_TERRAIN_OBJECT).cast::<Ptr>() = NULL;
        ffi::init_light_probe_collection(this.add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION));
        ffi::init_dynamic_light_collection(this.add(SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION));
        ffi::init_vector(this.add(SCENE_GRAPH_REF_CAP_MATRIX));
        ffi::init_vector(this.add(SCENE_GRAPH_REF_CAP_MATRIX_INVERSE));
        ffi::init_texture_ref(this.add(SCENE_GRAPH_CUBEMAPS));
        ffi::init_vector_2(this.add(SCENE_GRAPH_SUB_CUBEMAPS));
        *this.add(SCENE_GRAPH_REFLECTION_DATA_LOADED).cast::<bool>() = false;
        *this.add(SCENE_GRAPH_FOG_AMOUNT).cast::<f32>() = 1.0f32;
        *this.add(SCENE_GRAPH_HAZE_MULT).cast::<f32>() = 8E-4_f32;
        *this.add(SCENE_GRAPH_INFREQ_UPDATE_INDEX).cast::<u32>() = 0i32 as u32;
        ffi::init_path(this.add(SCENE_GRAPH_LEVEL_PATH));
        *this
            .add(SCENE_GRAPH_LEVEL_HAS_BEEN_PREVIOUSLY_SAVED)
            .cast::<bool>() = false;
        ffi::init_basic_string(this.add(SCENE_GRAPH_LEVEL_NAME));
        ffi::init_basic_string(this.add(SCENE_GRAPH_LEVEL_VISIBLE_NAME));
        ffi::init_basic_string(this.add(SCENE_GRAPH_LEVEL_VISIBLE_DESCRIPTION));
        *this.add(SCENE_GRAPH_NUM_UPDATE_OBJECTS).cast::<i32>() = 0i32;
        ffi::init_vector_3(this.add(SCENE_GRAPH_OBJECTS));
        ffi::init_vector_3(this.add(SCENE_GRAPH_COLLIDE_OBJECTS));
        ffi::init_vector_3(this.add(SCENE_GRAPH_VISIBLE_OBJECTS));
        ffi::init_vector_4(this.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES));
        ffi::init_vector_5(this.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES_SHADOW_CACHE_BOUNDS));
        ffi::init_vector_6(this.add(SCENE_GRAPH_VISIBLE_STATIC_MESH_INDICES));
        ffi::init_vector_7(this.add(SCENE_GRAPH_TERRAIN_OBJECTS));
        ffi::init_vector_5(this.add(SCENE_GRAPH_TERRAIN_OBJECTS_SHADOW_CACHE_BOUNDS));
        ffi::init_vector_3(this.add(SCENE_GRAPH_DECAL_OBJECTS));
        ffi::init_vector_3(this.add(SCENE_GRAPH_MOVEMENT_OBJECTS));
        ffi::init_vector_8(this.add(SCENE_GRAPH_POSING));
        ffi::init_vector_9(this.add(SCENE_GRAPH_TWISTING));
        ffi::init_vector_3(this.add(SCENE_GRAPH_ITEM_OBJECTS));
        ffi::init_vector_3(this.add(SCENE_GRAPH_HOTSPOTS));
        ffi::init_vector_3(this.add(SCENE_GRAPH_NAVMESH_HINTS));
        ffi::init_vector_3(this.add(SCENE_GRAPH_NAVMESH_CONNECTIONS));
        ffi::init_vector_3(this.add(SCENE_GRAPH_PATH_POINTS));
        ffi::init_vector_10(this.add(SCENE_GRAPH_LIGHT_VOLUME_OBJECTS));
        ffi::init_vector_11(this.add(SCENE_GRAPH_OBJECT_IDS_TO_DELETE));
        *this.add(SCENE_GRAPH_HOTSPOTS_MODIFIED).cast::<bool>() = false;
        *this
            .add(SCENE_GRAPH_DESTRUCTION_SANITY_INSERT_POSITION)
            .cast::<u64>() = 0i32 as u64;
        *this
            .add(SCENE_GRAPH_DESTRUCTION_MEMORY_INSERT_POSITION)
            .cast::<u64>() = 0i32 as u64;
        ffi::init_array_object_sanity_state(this.add(SCENE_GRAPH_SANITY_LIST));
        *this
            .add(SCENE_GRAPH_PARTIAL_OBJECT_LOOP_COUNTER)
            .cast::<u32>() = 0i32 as u32;
        ffi::init_deque(this.add(SCENE_GRAPH_DYNAMIC_DECALS));
        *this.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>() = NULL;
        *this.add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD).cast::<Ptr>() = NULL;
        *this.add(SCENE_GRAPH_PLANT_BULLET_WORLD).cast::<Ptr>() = NULL;
        *this.add(SCENE_GRAPH_QUEUED_LEVEL_RESET).cast::<bool>() = false;
        ffi::init_vector_3(this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP));
        *this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>() = NULL;
        ffi::init_nav_mesh_renderer(this.add(SCENE_GRAPH_NAV_MESH_RENDERER));
        ffi::init_texture_ref(this.add(SCENE_GRAPH_DECAL_DATA_TEXTURE));
        ffi::init_texture_ref(this.add(SCENE_GRAPH_DECAL_CLUSTER_TEXTURE));
        ffi::init_map(this.add(SCENE_GRAPH_PRELOAD_SHADERS));
        *this.add(SCENE_GRAPH_CLUSTER_SIZE).cast::<u32>() = 128i32 as u32;
        *this.add(SCENE_GRAPH_NUM_Z_CLUSTERS).cast::<u32>() = 16i32 as u32;
        ffi::memset(
            this.add(SCENE_GRAPH_DESTRUCTION_SANITY),
            0i32,
            256u64.wrapping_mul(8u64),
        );
        {
            let range1: Ptr = this.add(SCENE_GRAPH_DESTRUCTION_MEMORY_IDS);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((128i64 as isize) * 4);
            while begin1 != end1 {
                {
                    let destruction_memory_id: Ptr = begin1;
                    {
                        *destruction_memory_id.cast::<i32>() = 1i32.wrapping_neg();
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 4);
            }
        }
        ffi::memset(
            this.add(SCENE_GRAPH_DESTRUCTION_MEMORY_STRINGS),
            0i8 as i32,
            128u64.wrapping_mul(128u64),
        );
        // The shader expects two bound texture buffers even for an empty scene.
        // Each populated view uploads its own compact data.
        let mut empty = [0u32; 4];
        {
            let tmp_6 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(SCENE_GRAPH_DECAL_DATA_TEXTURE),
                tmp_6.create(|dst| {
                    ffi::textures_make_buffer_texture(
                        dst,
                        ffi::textures_instance(),
                        16u64,
                        34836i32,
                    );
                }),
            );
        }
        ffi::textures_set_texture_name(
            ffi::textures_instance(),
            this.add(SCENE_GRAPH_DECAL_DATA_TEXTURE),
            c_text(c"Decal Data"),
        );
        // TODO: should use 3D texture instead
        {
            let tmp_7 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(SCENE_GRAPH_DECAL_CLUSTER_TEXTURE),
                tmp_7.create(|dst| {
                    ffi::textures_make_buffer_texture_2(
                        dst,
                        ffi::textures_instance(),
                        16u64,
                        33334i32,
                        empty.as_mut_ptr().cast(),
                    );
                }),
            );
        }
        ffi::textures_set_texture_name(
            ffi::textures_instance(),
            this.add(SCENE_GRAPH_DECAL_CLUSTER_TEXTURE),
            c_text(c"Decal Clusters"),
        );
    }
}

// SceneGraph::~SceneGraph
#[unsafe(export_name = "_ZN10SceneGraphD1Ev")]
pub(crate) unsafe extern "C" fn destroy_scene_graph_scene_graph(this: Ptr) {
    meshes::invalidate();
    unsafe {
        if !(*this.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>() == NULL) {
            {
                crate::logging::Line::new(FATAL, b"__", b"scene.cpp", 222)
                    .bytes(b"Failed assert \x22bullet_world_ == NULL\x22")
                    .newline();
            }
        }
        if !(*this.add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD).cast::<Ptr>() == NULL) {
            {
                crate::logging::Line::new(FATAL, b"__", b"scene.cpp", 223)
                    .bytes(b"Failed assert \x22abstract_bullet_world_ == NULL\x22")
                    .newline();
            }
        }
        if !(*this.add(SCENE_GRAPH_PLANT_BULLET_WORLD).cast::<Ptr>() == NULL) {
            {
                crate::logging::Line::new(FATAL, b"__", b"scene.cpp", 224)
                    .bytes(b"Failed assert \x22plant_bullet_world_ == NULL\x22")
                    .newline();
            }
        }
        if !(*this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>() == NULL) {
            {
                crate::logging::Line::new(FATAL, b"__", b"scene.cpp", 225)
                    .bytes(b"Failed assert \x22nav_mesh_ == NULL\x22")
                    .newline();
            }
        }
        if !(*this.add(SCENE_GRAPH_PARTICLE_SYSTEM).cast::<Ptr>() == NULL) {
            {
                crate::logging::Line::new(FATAL, b"__", b"scene.cpp", 226)
                    .bytes(b"Failed assert \x22particle_system == NULL\x22")
                    .newline();
            }
        }
        if !(*this.add(SCENE_GRAPH_LEVEL).cast::<Ptr>() == NULL) {
            {
                crate::logging::Line::new(FATAL, b"__", b"scene.cpp", 227)
                    .bytes(b"Failed assert \x22level == NULL\x22")
                    .newline();
            }
        }
        if !(*this.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>() == NULL) {
            {
                crate::logging::Line::new(FATAL, b"__", b"scene.cpp", 228)
                    .bytes(b"Failed assert \x22map_editor == NULL\x22")
                    .newline();
            }
        }
        if !(*this.add(SCENE_GRAPH_SKY).cast::<Ptr>() == NULL) {
            {
                crate::logging::Line::new(FATAL, b"__", b"scene.cpp", 229)
                    .bytes(b"Failed assert \x22sky == NULL\x22")
                    .newline();
            }
        }
        loop {
            {
                'cycle_2: while !(*this.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>() == NULL) {
                    'body_2: {
                        static ONCE_SDL_ASSERT_DATA: OnceValue<48> = OnceValue::new(None);
                        let sdl_assert_data = ONCE_SDL_ASSERT_DATA.get(|dst| {
                            {
                                zero_bytes(dst, 48);
                                *dst.add(SDL_ASSERT_DATA_ALWAYS_IGNORE).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_TRIGGER_COUNT).cast::<u32>() = 0i32 as u32;
                                *dst.add(SDL_ASSERT_DATA_CONDITION).cast::<Ptr>() =
                                    c_text(c"bullet_world_ == __null");
                                *dst.add(SDL_ASSERT_DATA_FILENAME).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_LINENUM).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_FUNCTION).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_NEXT).cast::<Ptr>() = NULL;
                            };
                        });
                        let sdl_assert_state: u32 = ffi::sdl_report_assertion(
                            sdl_assert_data,
                            c_text(c"~SceneGraph"),
                            c_text(c"overgrowth/game/scene.cpp"),
                            230i32,
                        );
                        if (sdl_assert_state as i32) == (SDL_ASSERTION_RETRY as i32) {
                            break 'body_2;
                        } else {
                            if (sdl_assert_state as i32) == (SDL_ASSERTION_BREAK as i32) {
                                ffi::builtin_debugtrap();
                            }
                        }
                        break 'cycle_2;
                    }
                }
            }
            if !false {
                break;
            }
        }
        loop {
            {
                'cycle_4: while !(*this.add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD).cast::<Ptr>()
                    == NULL)
                {
                    'body_4: {
                        static ONCE_SDL_ASSERT_DATA_2: OnceValue<48> = OnceValue::new(None);
                        let sdl_assert_data_2 = ONCE_SDL_ASSERT_DATA_2.get(|dst| {
                            {
                                zero_bytes(dst, 48);
                                *dst.add(SDL_ASSERT_DATA_ALWAYS_IGNORE).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_TRIGGER_COUNT).cast::<u32>() = 0i32 as u32;
                                *dst.add(SDL_ASSERT_DATA_CONDITION).cast::<Ptr>() =
                                    c_text(c"abstract_bullet_world_ == __null");
                                *dst.add(SDL_ASSERT_DATA_FILENAME).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_LINENUM).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_FUNCTION).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_NEXT).cast::<Ptr>() = NULL;
                            };
                        });
                        let sdl_assert_state_2: u32 = ffi::sdl_report_assertion(
                            sdl_assert_data_2,
                            c_text(c"~SceneGraph"),
                            c_text(c"overgrowth/game/scene.cpp"),
                            231i32,
                        );
                        if (sdl_assert_state_2 as i32) == (SDL_ASSERTION_RETRY as i32) {
                            break 'body_4;
                        } else {
                            if (sdl_assert_state_2 as i32) == (SDL_ASSERTION_BREAK as i32) {
                                ffi::builtin_debugtrap();
                            }
                        }
                        break 'cycle_4;
                    }
                }
            }
            if !false {
                break;
            }
        }
        loop {
            {
                'cycle_6: while !(*this.add(SCENE_GRAPH_PLANT_BULLET_WORLD).cast::<Ptr>() == NULL) {
                    'body_6: {
                        static ONCE_SDL_ASSERT_DATA_3: OnceValue<48> = OnceValue::new(None);
                        let sdl_assert_data_3 = ONCE_SDL_ASSERT_DATA_3.get(|dst| {
                            {
                                zero_bytes(dst, 48);
                                *dst.add(SDL_ASSERT_DATA_ALWAYS_IGNORE).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_TRIGGER_COUNT).cast::<u32>() = 0i32 as u32;
                                *dst.add(SDL_ASSERT_DATA_CONDITION).cast::<Ptr>() =
                                    c_text(c"plant_bullet_world_ == __null");
                                *dst.add(SDL_ASSERT_DATA_FILENAME).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_LINENUM).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_FUNCTION).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_NEXT).cast::<Ptr>() = NULL;
                            };
                        });
                        let sdl_assert_state_3: u32 = ffi::sdl_report_assertion(
                            sdl_assert_data_3,
                            c_text(c"~SceneGraph"),
                            c_text(c"overgrowth/game/scene.cpp"),
                            232i32,
                        );
                        if (sdl_assert_state_3 as i32) == (SDL_ASSERTION_RETRY as i32) {
                            break 'body_6;
                        } else {
                            if (sdl_assert_state_3 as i32) == (SDL_ASSERTION_BREAK as i32) {
                                ffi::builtin_debugtrap();
                            }
                        }
                        break 'cycle_6;
                    }
                }
            }
            if !false {
                break;
            }
        }
        loop {
            {
                'cycle_8: while !(*this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>() == NULL) {
                    'body_8: {
                        static ONCE_SDL_ASSERT_DATA_4: OnceValue<48> = OnceValue::new(None);
                        let sdl_assert_data_4 = ONCE_SDL_ASSERT_DATA_4.get(|dst| {
                            {
                                zero_bytes(dst, 48);
                                *dst.add(SDL_ASSERT_DATA_ALWAYS_IGNORE).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_TRIGGER_COUNT).cast::<u32>() = 0i32 as u32;
                                *dst.add(SDL_ASSERT_DATA_CONDITION).cast::<Ptr>() =
                                    c_text(c"nav_mesh_ == __null");
                                *dst.add(SDL_ASSERT_DATA_FILENAME).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_LINENUM).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_FUNCTION).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_NEXT).cast::<Ptr>() = NULL;
                            };
                        });
                        let sdl_assert_state_4: u32 = ffi::sdl_report_assertion(
                            sdl_assert_data_4,
                            c_text(c"~SceneGraph"),
                            c_text(c"overgrowth/game/scene.cpp"),
                            233i32,
                        );
                        if (sdl_assert_state_4 as i32) == (SDL_ASSERTION_RETRY as i32) {
                            break 'body_8;
                        } else {
                            if (sdl_assert_state_4 as i32) == (SDL_ASSERTION_BREAK as i32) {
                                ffi::builtin_debugtrap();
                            }
                        }
                        break 'cycle_8;
                    }
                }
            }
            if !false {
                break;
            }
        }
        loop {
            {
                'cycle_10: while !(*this.add(SCENE_GRAPH_PARTICLE_SYSTEM).cast::<Ptr>() == NULL) {
                    'body_10: {
                        static ONCE_SDL_ASSERT_DATA_5: OnceValue<48> = OnceValue::new(None);
                        let sdl_assert_data_5 = ONCE_SDL_ASSERT_DATA_5.get(|dst| {
                            {
                                zero_bytes(dst, 48);
                                *dst.add(SDL_ASSERT_DATA_ALWAYS_IGNORE).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_TRIGGER_COUNT).cast::<u32>() = 0i32 as u32;
                                *dst.add(SDL_ASSERT_DATA_CONDITION).cast::<Ptr>() =
                                    c_text(c"particle_system == __null");
                                *dst.add(SDL_ASSERT_DATA_FILENAME).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_LINENUM).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_FUNCTION).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_NEXT).cast::<Ptr>() = NULL;
                            };
                        });
                        let sdl_assert_state_5: u32 = ffi::sdl_report_assertion(
                            sdl_assert_data_5,
                            c_text(c"~SceneGraph"),
                            c_text(c"overgrowth/game/scene.cpp"),
                            234i32,
                        );
                        if (sdl_assert_state_5 as i32) == (SDL_ASSERTION_RETRY as i32) {
                            break 'body_10;
                        } else {
                            if (sdl_assert_state_5 as i32) == (SDL_ASSERTION_BREAK as i32) {
                                ffi::builtin_debugtrap();
                            }
                        }
                        break 'cycle_10;
                    }
                }
            }
            if !false {
                break;
            }
        }
        loop {
            {
                'cycle_12: while !(*this.add(SCENE_GRAPH_LEVEL).cast::<Ptr>() == NULL) {
                    'body_12: {
                        static ONCE_SDL_ASSERT_DATA_6: OnceValue<48> = OnceValue::new(None);
                        let sdl_assert_data_6 = ONCE_SDL_ASSERT_DATA_6.get(|dst| {
                            {
                                zero_bytes(dst, 48);
                                *dst.add(SDL_ASSERT_DATA_ALWAYS_IGNORE).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_TRIGGER_COUNT).cast::<u32>() = 0i32 as u32;
                                *dst.add(SDL_ASSERT_DATA_CONDITION).cast::<Ptr>() =
                                    c_text(c"level == __null");
                                *dst.add(SDL_ASSERT_DATA_FILENAME).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_LINENUM).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_FUNCTION).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_NEXT).cast::<Ptr>() = NULL;
                            };
                        });
                        let sdl_assert_state_6: u32 = ffi::sdl_report_assertion(
                            sdl_assert_data_6,
                            c_text(c"~SceneGraph"),
                            c_text(c"overgrowth/game/scene.cpp"),
                            235i32,
                        );
                        if (sdl_assert_state_6 as i32) == (SDL_ASSERTION_RETRY as i32) {
                            break 'body_12;
                        } else {
                            if (sdl_assert_state_6 as i32) == (SDL_ASSERTION_BREAK as i32) {
                                ffi::builtin_debugtrap();
                            }
                        }
                        break 'cycle_12;
                    }
                }
            }
            if !false {
                break;
            }
        }
        loop {
            {
                'cycle_14: while !(*this.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>() == NULL) {
                    'body_14: {
                        static ONCE_SDL_ASSERT_DATA_7: OnceValue<48> = OnceValue::new(None);
                        let sdl_assert_data_7 = ONCE_SDL_ASSERT_DATA_7.get(|dst| {
                            {
                                zero_bytes(dst, 48);
                                *dst.add(SDL_ASSERT_DATA_ALWAYS_IGNORE).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_TRIGGER_COUNT).cast::<u32>() = 0i32 as u32;
                                *dst.add(SDL_ASSERT_DATA_CONDITION).cast::<Ptr>() =
                                    c_text(c"map_editor == __null");
                                *dst.add(SDL_ASSERT_DATA_FILENAME).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_LINENUM).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_FUNCTION).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_NEXT).cast::<Ptr>() = NULL;
                            };
                        });
                        let sdl_assert_state_7: u32 = ffi::sdl_report_assertion(
                            sdl_assert_data_7,
                            c_text(c"~SceneGraph"),
                            c_text(c"overgrowth/game/scene.cpp"),
                            236i32,
                        );
                        if (sdl_assert_state_7 as i32) == (SDL_ASSERTION_RETRY as i32) {
                            break 'body_14;
                        } else {
                            if (sdl_assert_state_7 as i32) == (SDL_ASSERTION_BREAK as i32) {
                                ffi::builtin_debugtrap();
                            }
                        }
                        break 'cycle_14;
                    }
                }
            }
            if !false {
                break;
            }
        }
        loop {
            {
                'cycle_16: while !(*this.add(SCENE_GRAPH_SKY).cast::<Ptr>() == NULL) {
                    'body_16: {
                        static ONCE_SDL_ASSERT_DATA_8: OnceValue<48> = OnceValue::new(None);
                        let sdl_assert_data_8 = ONCE_SDL_ASSERT_DATA_8.get(|dst| {
                            {
                                zero_bytes(dst, 48);
                                *dst.add(SDL_ASSERT_DATA_ALWAYS_IGNORE).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_TRIGGER_COUNT).cast::<u32>() = 0i32 as u32;
                                *dst.add(SDL_ASSERT_DATA_CONDITION).cast::<Ptr>() =
                                    c_text(c"sky == __null");
                                *dst.add(SDL_ASSERT_DATA_FILENAME).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_LINENUM).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_FUNCTION).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_NEXT).cast::<Ptr>() = NULL;
                            };
                        });
                        let sdl_assert_state_8: u32 = ffi::sdl_report_assertion(
                            sdl_assert_data_8,
                            c_text(c"~SceneGraph"),
                            c_text(c"overgrowth/game/scene.cpp"),
                            237i32,
                        );
                        if (sdl_assert_state_8 as i32) == (SDL_ASSERTION_RETRY as i32) {
                            break 'body_16;
                        } else {
                            if (sdl_assert_state_8 as i32) == (SDL_ASSERTION_BREAK as i32) {
                                ffi::builtin_debugtrap();
                            }
                        }
                        break 'cycle_16;
                    }
                }
            }
            if !false {
                break;
            }
        }
        lifetime::release(this);
    }
}

mod lifetime;

// SetIdToObjectMapValue
pub(crate) unsafe extern "C" fn set_id_to_object_map_value(
    object_from_id_map: Ptr,
    id: i32,
    value: Ptr,
) {
    unsafe {
        if id < 0 {
            return;
        }
        if id >= effects::FIRST {
            effects::set(object_from_id_map, id, value);
            return;
        }
        if view::elements::<8>(object_from_id_map).len() <= (id as u64) {
            ffi::vector_resize_3(
                object_from_id_map,
                id.wrapping_add(1i32).wrapping_mul(2i32) as u64,
            );
        }
        *(view::elements::<8>(object_from_id_map).get(id as u64)).cast::<Ptr>() = value;
    }
}

// GetIdToObjectMapValue
pub(crate) unsafe extern "C" fn get_id_to_object_map_value(
    object_from_id_map: Ptr,
    id: i32,
) -> Ptr {
    unsafe {
        let mut result_2: Ptr = NULL;
        if id >= effects::FIRST {
            return effects::get(object_from_id_map, id);
        }
        if (id >= 0i32) && ((id as u64) < view::elements::<8>(object_from_id_map).len()) {
            result_2 = *(view::elements::<8>(object_from_id_map).get(id as u64)).cast::<Ptr>();
        }
        result_2
    }
}

// SceneGraph::AssignID
pub(crate) unsafe extern "C" fn scene_graph_assign_id(this: Ptr, obj: Ptr) {
    unsafe {
        let kind = ffi::object_get_type(obj);
        if kind == DYNAMIC_LIGHT_OBJECT && ffi::object_get_id(obj) < 0 && effects::local_light() {
            let id = effects::next(this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP), effects::LIGHTS);
            ffi::object_set_id(obj, id);
        }
        if kind == DECAL_OBJECT && ffi::object_get_id(obj) < 0 {
            let name = view::characters(obj.add(OBJECT_OBJ_FILE));
            if name.len() == effects::SHADOW_PATH.len() as u64
                && std::slice::from_raw_parts(name.first, name.len() as usize)
                    == effects::SHADOW_PATH.as_bytes()
            {
                let id = effects::next(this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP), effects::SHADOWS);
                ffi::object_set_id(obj, id);
            }
        }
        let mut temp_id: i32 = ffi::object_get_id(obj);
        let mut say_new_id: bool = false;
        // The id 0 is reserved for the terrain.
        if (temp_id == 0i32) && ((ffi::object_get_type(obj) as i32) != (TERRAIN_TYPE as i32)) {
            temp_id = 1i32.wrapping_neg();
        }
        if temp_id != 1i32.wrapping_neg() {
            let obj_with_id: Ptr =
                get_id_to_object_map_value(this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP), temp_id);
            if (temp_id < 0i32) || ((obj_with_id != obj) && (obj_with_id != NULL)) {
                if temp_id != 1i32.wrapping_neg() {
                    {
                        crate::logging::Line::new(INFO, b"__", b"scene.cpp", 272)
                            .bytes(b"Object has a taken id: ")
                            .detail(crate::main::scenegraph::log_object, obj)
                            .bytes(b" giving it a new id")
                            .newline();
                    }
                    {
                        crate::logging::Line::new(INFO, b"__", b"scene.cpp", 273)
                            .bytes(b"It collided with: ")
                            .detail(crate::main::scenegraph::log_object, obj_with_id)
                            .newline();
                    }
                    say_new_id = true;
                }
                temp_id = 1i32.wrapping_neg();
            }
        }
        let mut id: i32 = 0i32;
        if temp_id != 1i32.wrapping_neg() {
            id = temp_id;
        } else {
            id = ffi::scene_graph_get_and_reserve_id(this);
            if say_new_id {
                {
                    crate::logging::Line::new(INFO, b"__", b"scene.cpp", 286)
                        .bytes(b"Gave object id ")
                        .number((id) as i32)
                        .newline();
                }
            }
            ffi::object_set_id(obj, id);
        }
        ffi::set_id_to_object_map_value(this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP), id, obj);
        static TRACE_FROM: std::sync::OnceLock<Option<i32>> = std::sync::OnceLock::new();
        if TRACE_FROM
            .get_or_init(|| std::env::var("LICH_TRACE_ALLOCATION").ok()?.parse().ok())
            .is_some_and(|first| id >= first)
        {
            eprintln!(
                "Object assignment {:?} id {id} kind {}\n{}",
                crate::timeline::current_tick(),
                ffi::object_get_type(obj),
                std::backtrace::Backtrace::force_capture()
            );
        }
    }
}

// SceneGraph::addObject
pub(crate) unsafe extern "C" fn scene_graph_add_object(this: Ptr, new_object: Ptr) -> bool {
    unsafe {
        ffi::scene_graph_link_object(this, new_object);
        *new_object.add(OBJECT_SCENEGRAPH).cast::<Ptr>() = this;
        if (ffi::object_initialize(new_object) as i32) == (false as i32) {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                crate::logging::Line::new(ERROR, b"__", b"scene.cpp", 298)
                    .bytes(b"Failed at initializing object on addObject in scenegraph, unlinking. Type: ")
                    .c_string(ffi::c_string_from_entity_type(ffi::object_get_type(new_object)))
                    .bytes(b" name: ")
                    .text(tmp_2.create(|dst|{ffi::object_get_name(dst, new_object);}))
                    .newline();
            }
            ffi::scene_graph_unlink_object(this, new_object);
            return false;
        }
        ffi::object_get_shader_names(new_object, this.add(SCENE_GRAPH_PRELOAD_SHADERS));
        true
    }
}

// SceneGraph::LinkObject
pub(crate) unsafe extern "C" fn scene_graph_link_object(this: Ptr, mut new_object: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(SCENE_GRAPH_DESTRUCTION_SANITY);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((256i64 as isize) * 8);
            while begin1 != end1 {
                {
                    let i: Ptr = begin1;
                    {
                        if *i.cast::<Ptr>() == new_object {
                            *i.cast::<Ptr>() = NULL;
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 8);
            }
        }
        {
            let range1_2: Ptr = this.add(SCENE_GRAPH_DESTRUCTION_MEMORY_IDS);
            let mut begin1_2: Ptr = range1_2;
            let end1_2: Ptr = range1_2.wrapping_offset((128i64 as isize) * 4);
            while begin1_2 != end1_2 {
                {
                    let destruction_memory_id: Ptr = begin1_2;
                    {
                        if *destruction_memory_id.cast::<i32>() == ffi::object_get_id(new_object) {
                            *destruction_memory_id.cast::<i32>() = 0i32;
                        }
                    }
                }
                begin1_2 = begin1_2.wrapping_offset((1i32 as isize) * 4);
            }
        }
        ffi::vector_push_back(
            this.add(SCENE_GRAPH_OBJECTS),
            (&raw mut new_object).cast::<u8>(),
        );
        placements::link(this, new_object, false);
        if *new_object.add(OBJECT_COLLIDABLE).cast::<bool>() {
            ffi::vector_push_back(
                this.add(SCENE_GRAPH_COLLIDE_OBJECTS),
                (&raw mut new_object).cast::<u8>(),
            );
        }
        if ((ffi::object_get_type(new_object) as i32) != (LIGHT_PROBE_OBJECT as i32))
            || ((ffi::object_get_type(new_object) as i32) != (DYNAMIC_LIGHT_OBJECT as i32))
        {
            ffi::vector_push_back(
                this.add(SCENE_GRAPH_VISIBLE_OBJECTS),
                (&raw mut new_object).cast::<u8>(),
            );
            if (ffi::object_get_type(new_object) as i32) == (ENV_OBJECT as i32) {
                meshes::invalidate();
                ffi::vector_push_back_2(
                    this.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES),
                    (&raw mut new_object).cast::<u8>(),
                );
                let env_object_light_bounds_storage = std::pin::pin!(Storage::<20>::new(None));
                let env_object_light_bounds = env_object_light_bounds_storage.create(|dst| {
                    {
                        zero_bytes(dst, 20);
                        {
                            zero_bytes(dst.add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MIN_BOUNDS), 8);
                            *dst.add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MIN_BOUNDS)
                                .add(0)
                                .cast::<f32>() = 0i32 as f32;
                        };
                    };
                });
                ffi::vector_push_back_3(
                    this.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES_SHADOW_CACHE_BOUNDS),
                    env_object_light_bounds,
                );
                {
                    let tmp = std::pin::pin!(Storage::<2>::new(None));
                    ffi::vector_push_back_4(
                        this.add(SCENE_GRAPH_VISIBLE_STATIC_MESH_INDICES),
                        tmp.put(
                            view::elements::<2>(this.add(SCENE_GRAPH_VISIBLE_STATIC_MESH_INDICES))
                                .len() as u16,
                        ),
                    );
                }
                *this
                    .add(SCENE_GRAPH_VISIBLE_OBJECTS_NEED_SORT)
                    .cast::<bool>() = true;
            }
        }
        'choice_3: {
            match ffi::object_get_type(new_object) as i32 {
                key if key == (TERRAIN_TYPE as i32) => {
                    {
                        ffi::vector_push_back_5(
                            this.add(SCENE_GRAPH_TERRAIN_OBJECTS),
                            (&raw mut new_object).cast::<u8>(),
                        );
                        let terrain_light_bounds_storage = std::pin::pin!(Storage::<20>::new(None));
                        let terrain_light_bounds = terrain_light_bounds_storage.create(|dst| {
                            {
                                zero_bytes(dst, 20);
                                {
                                    zero_bytes(
                                        dst.add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MIN_BOUNDS),
                                        8,
                                    );
                                    *dst.add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MIN_BOUNDS)
                                        .add(0)
                                        .cast::<f32>() = 0i32 as f32;
                                };
                            };
                        });
                        ffi::vector_push_back_3(
                            this.add(SCENE_GRAPH_TERRAIN_OBJECTS_SHADOW_CACHE_BOUNDS),
                            terrain_light_bounds,
                        );
                        break 'choice_3;
                    }
                    ffi::vector_push_back(
                        this.add(SCENE_GRAPH_MOVEMENT_OBJECTS),
                        (&raw mut new_object).cast::<u8>(),
                    );
                }
                key if key == (MOVEMENT_OBJECT as i32) => {
                    ffi::vector_push_back(
                        this.add(SCENE_GRAPH_MOVEMENT_OBJECTS),
                        (&raw mut new_object).cast::<u8>(),
                    );
                }
                key if key == (ITEM_OBJECT as i32) => {
                    ffi::vector_push_back(
                        this.add(SCENE_GRAPH_ITEM_OBJECTS),
                        (&raw mut new_object).cast::<u8>(),
                    );
                }
                key if key == (DECAL_OBJECT as i32) => {
                    ffi::vector_push_back(
                        this.add(SCENE_GRAPH_DECAL_OBJECTS),
                        (&raw mut new_object).cast::<u8>(),
                    );
                }
                key if key == (HOTSPOT_OBJECT as i32) => {
                    ffi::vector_push_back_6(
                        this.add(SCENE_GRAPH_HOTSPOTS),
                        (&raw mut new_object).cast::<u8>(),
                    );
                    *this.add(SCENE_GRAPH_HOTSPOTS_MODIFIED).cast::<bool>() = true;
                }
                key if key == (NAVMESH_HINT_OBJECT as i32) => {
                    ffi::vector_push_back_6(
                        this.add(SCENE_GRAPH_NAVMESH_HINTS),
                        (&raw mut new_object).cast::<u8>(),
                    );
                }
                key if key == (NAVMESH_CONNECTION_OBJECT as i32) => {
                    ffi::vector_push_back_6(
                        this.add(SCENE_GRAPH_NAVMESH_CONNECTIONS),
                        (&raw mut new_object).cast::<u8>(),
                    );
                }
                key if key == (PATH_POINT_OBJECT as i32) => {
                    ffi::vector_push_back(
                        this.add(SCENE_GRAPH_PATH_POINTS),
                        (&raw mut new_object).cast::<u8>(),
                    );
                }
                key if key == (LIGHT_VOLUME_OBJECT as i32) => {
                    ffi::vector_push_back_7(
                        this.add(SCENE_GRAPH_LIGHT_VOLUME_OBJECTS),
                        (&raw mut new_object).cast::<u8>(),
                    );
                }
                _ => {}
            }
        }
        let id: i32 = ffi::object_get_id(new_object);
        if id != 1i32.wrapping_neg() {
            let object_at_id: Ptr =
                ffi::get_id_to_object_map_value(this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP), id);
            if object_at_id != NULL {
                if new_object != object_at_id {
                    if (object_at_id != NULL) && (new_object != NULL) {}
                } else {
                }
            }
            ffi::set_id_to_object_map_value(
                this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP),
                id,
                new_object,
            );
        }
    }
}

// SceneGraph::QueueLevelReset
pub(crate) unsafe extern "C" fn scene_graph_queue_level_reset(this: Ptr) {
    unsafe {
        *this.add(SCENE_GRAPH_QUEUED_LEVEL_RESET).cast::<bool>() = true;
    }
}

// SceneGraph::lineCheckCollidable
pub(crate) unsafe extern "C" fn scene_graph_line_check_collidable(
    output: Ptr,
    this: Ptr,
    start: Ptr,
    end: Ptr,
    not_hit: Ptr,
) -> Ptr {
    unsafe {
        let collisions_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let collisions = collisions_storage.create(|dst| {
            ffi::init_vector_15(dst);
        });
        ffi::scene_graph_line_check_all(this, start, end, collisions);
        let mut closest: Ptr = NULL;
        let mut closest_distance: f32 = 0.0f32;
        {
            let range1: Ptr = collisions;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let c: Ptr = view::cursor(begin1);
                    {
                        if *((*c.add(COLLISION_HIT_WHAT).cast::<Ptr>()).add(OBJECT_COLLIDABLE))
                            .cast::<bool>()
                            && (*c.add(COLLISION_HIT_WHAT).cast::<Ptr>() != not_hit)
                        {
                            let dist: f32 = view::Components::<3>::load(start)
                                .sub(view::Components::<3>::load(c.add(COLLISION_HIT_WHERE)))
                                .length_squared();
                            if closest.is_null() || (dist < closest_distance) {
                                closest = c;
                                closest_distance = dist;
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
        if !closest.is_null() {
            copy_bytes(closest, output, 48);
            output
        } else {
            ffi::init_collision(output);
            output
        }
    }
}

// SceneGraph::LineCheckAll
pub(crate) unsafe extern "C" fn scene_graph_line_check_all(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    collisions: Ptr,
) {
    unsafe {
        let _p432 = crate::graphics::frame_timers::zone(c"SceneGraph::LineCheckAll");
        {
            let range1: Ptr = this.add(SCENE_GRAPH_OBJECTS);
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
                    let obj: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        let point_storage = std::pin::pin!(Storage::<12>::new(None));
                        let point = point_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        let normal_storage = std::pin::pin!(Storage::<12>::new(None));
                        let normal = normal_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        let collision_tri: i32 =
                            ffi::object_line_check(obj, start, end, point, normal);
                        if collision_tri != 1i32.wrapping_neg() {
                            let c_storage = std::pin::pin!(Storage::<48>::new(None));
                            let c = c_storage.create(|dst| {
                                ffi::init_collision(dst);
                            });
                            *c.add(COLLISION_HIT).cast::<bool>() = true;
                            view::Components::<3>::load(normal).store(c.add(COLLISION_HIT_NORMAL));
                            *c.add(COLLISION_HIT_WHAT).cast::<Ptr>() = obj;
                            *c.add(COLLISION_HIT_HOW).cast::<i32>() = collision_tri;
                            view::Components::<3>::load(point).store(c.add(COLLISION_HIT_WHERE));
                            ffi::vector_push_back_8(collisions, c);
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

pub(crate) mod meshes;
pub(crate) mod navigation;

// DrawQuad
pub(crate) unsafe extern "C" fn draw_quad(shader_id: i32, vert_vbo: Ptr, index_vbo: Ptr) {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        // Overgrowth Online (GL 4.6 stage 2.4): the screen quad's 2D corners
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(layout, c_text(c"vert_attrib"), 0i32 as u32, 2i32);
        }
        let buffers_storage = std::pin::pin!(Storage::<4>::new(None));
        let buffers = buffers_storage.create(|dst| {
            {
                zero_bytes(dst, 4);
                *dst.add(0).cast::<u32>() = ffi::vbo_container_id(vert_vbo);
            };
        });
        let offsets_storage = std::pin::pin!(Storage::<8>::new(None));
        let offsets = offsets_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<i64>() = 0i32 as i64;
            };
        });
        let strides_storage = std::pin::pin!(Storage::<4>::new(None));
        let strides = strides_storage.create(|dst| {
            {
                zero_bytes(dst, 4);
                *dst.add(0).cast::<i32>() = (2i32 as u64).wrapping_mul(4u64) as i32;
            };
        });
        ffi::graphics_begin_vertex_layout(
            graphics,
            layout,
            shader_id,
            if ffi::vbo_container_valid(vert_vbo) {
                1u32
            } else {
                0u32
            },
            buffers,
            offsets,
            strides,
            ffi::vbo_container_id(index_vbo),
        );
        ffi::graphics_draw_elements(graphics, 4i32 as u32, 6i32 as u32, 5125i32 as u32, NULL);
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
    }
}

// UpdateShaderSuffix
pub(crate) unsafe extern "C" fn update_shader_suffix(scenegraph: Ptr, object_draw_type: u32) {
    unsafe {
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
        ffi::format_string(*shader_str.cast::<Ptr>(), k_shader_str_size, c_text(c""));
        if (object_draw_type as i32) == (K_FULL_DRAW as i32) {
            if *ffi::global_g_simple_shadows().cast::<bool>()
                || !(*ffi::global_g_level_shadows().cast::<bool>())
            {
                ffi::format_string_2(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #SIMPLE_SHADOW"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            }
            if (*scenegraph
                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                .add(LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED)
                .cast::<bool>()
                && ffi::texture_ref_valid(
                    scenegraph
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                        .add(LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER),
                ))
                && !(view::elements::<164>(
                    scenegraph
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                        .add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES),
                )
                .is_empty())
            {
                ffi::format_string_2(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #CAN_USE_LIGHT_PROBES"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            }
            if *ffi::global_g_albedo_only().cast::<bool>() {
                ffi::format_string_2(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #ALBEDO_ONLY"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            }
            if ffi::raytrace_mask_ready() {
                ffi::format_string_2(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #RT_LIGHTING"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
                if crate::internal::config::lookup::integer("rt_debug") > 0i32 {
                    {
                        ffi::format_string_2(
                            *shader_str.wrapping_add(8).cast::<Ptr>(),
                            k_shader_str_size,
                            if crate::internal::config::lookup::integer("rt_debug") == 2i32 {
                                c_text(c"%s #RT_AMBIENT_DEBUG")
                            } else {
                                c_text(c"%s #RT_LIGHTING_DEBUG")
                            },
                            *shader_str.cast::<Ptr>(),
                        );
                    }
                    ffi::std_swap(shader_str, shader_str.wrapping_add(8));
                }
                if ffi::raytrace_reflections_ready() {
                    ffi::format_string_2(
                        *shader_str.wrapping_add(8).cast::<Ptr>(),
                        k_shader_str_size,
                        c_text(c"%s #RT_REFLECTIONS"),
                        *shader_str.cast::<Ptr>(),
                    );
                    ffi::std_swap(shader_str, shader_str.wrapping_add(8));
                }
                if ffi::raytrace_gi_ready() {
                    ffi::format_string_2(
                        *shader_str.wrapping_add(8).cast::<Ptr>(),
                        k_shader_str_size,
                        c_text(c"%s #RT_GI"),
                        *shader_str.cast::<Ptr>(),
                    );
                    ffi::std_swap(shader_str, shader_str.wrapping_add(8));
                }
            }
            if ffi::temporal_ray_reconstruction() {
                ffi::format_string_2(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #RR_GUIDES"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            }
            if *ffi::global_g_simple_water().cast::<bool>() {
                ffi::format_string_2(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #SIMPLE_WATER"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            }
            if *ffi::global_g_disable_fog().cast::<bool>() {
                ffi::format_string_2(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #DISABLE_FOG"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            }
            if *ffi::global_g_no_reflection_capture().cast::<bool>() {
                ffi::format_string_2(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #NO_REFLECTION_CAPTURE"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            }
            if *ffi::global_g_no_detailmaps().cast::<bool>() {
                ffi::format_string_2(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #NO_DETAILMAPS"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            }
            if *ffi::global_g_no_decals().cast::<bool>() {
                ffi::format_string_2(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #NO_DECALS"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            }
            if crate::internal::config::lookup::boolean("ssao") {
                ffi::format_string_2(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #SSAO_TEST"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            }
            if crate::internal::config::lookup::boolean("volume_shadows") {
                ffi::format_string_2(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #VOLUME_SHADOWS"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            }
        }
        if ((((object_draw_type as i32) == (K_FULL_DRAW as i32))
            || ((object_draw_type as i32) == (K_DRAW_DEPTH_ONLY as i32)))
            || ((object_draw_type as i32) == (K_DRAW_DEPTH_NO_AA as i32)))
            || (K_DRAW_ALL_SHADOW_CASCADES != 0u32)
        {
            static mut ubo_batch_size_multiplier: i32 = 1i32;
            static ONCE_MAX_UBO_SIZE: OnceValue<4> = OnceValue::new(None);
            let max_ubo_size = ONCE_MAX_UBO_SIZE.get(|dst| {
                *dst.cast::<i32>() = 1i32.wrapping_neg();
            });
            if *max_ubo_size.cast::<i32>() == 1i32.wrapping_neg() {
                *max_ubo_size.cast::<i32>() =
                    ffi::graphics_max_uniform_block_size(ffi::graphics_instance());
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
            if !(*ffi::global_g_ubo_batch_multiplier_force_1x().cast::<bool>())
                && (ubo_batch_size_multiplier >= 8i32)
            {
                ffi::format_string_2(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #UBO_BATCH_SIZE_8X"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            } else {
                if !(*ffi::global_g_ubo_batch_multiplier_force_1x().cast::<bool>())
                    && (ubo_batch_size_multiplier >= 4i32)
                {
                    ffi::format_string_2(
                        *shader_str.wrapping_add(8).cast::<Ptr>(),
                        k_shader_str_size,
                        c_text(c"%s #UBO_BATCH_SIZE_4X"),
                        *shader_str.cast::<Ptr>(),
                    );
                    ffi::std_swap(shader_str, shader_str.wrapping_add(8));
                } else {
                    if !(*ffi::global_g_ubo_batch_multiplier_force_1x().cast::<bool>())
                        && (ubo_batch_size_multiplier >= 2i32)
                    {
                        ffi::format_string_2(
                            *shader_str.wrapping_add(8).cast::<Ptr>(),
                            k_shader_str_size,
                            c_text(c"%s #UBO_BATCH_SIZE_2X"),
                            *shader_str.cast::<Ptr>(),
                        );
                        ffi::std_swap(shader_str, shader_str.wrapping_add(8));
                    }
                }
            }
            if *ffi::global_g_attrib_envobj_instancing_support().cast::<bool>()
                && *ffi::global_g_attrib_envobj_instancing_enabled().cast::<bool>()
            {
                ffi::format_string_2(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s #ATTRIB_ENVOBJ_INSTANCING"),
                    *shader_str.cast::<Ptr>(),
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            }
        }
        if (*ffi::graphics_instance()
            .add(GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE)
            .cast::<bool>()
            && ((object_draw_type as i32) != (K_DRAW_DEPTH_NO_AA as i32)))
            && ((object_draw_type as i32) != (K_DRAW_ALL_SHADOW_CASCADES as i32))
        {
            ffi::format_string_2(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s #ALPHA_TO_COVERAGE"),
                *shader_str.cast::<Ptr>(),
            );
            ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        }
        if (object_draw_type as i32) != (K_FULL_DRAW as i32) {
            ffi::format_string_2(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s #DEPTH_ONLY #NO_INSTANCE_ID"),
                *shader_str.cast::<Ptr>(),
            );
            ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        }
        if (object_draw_type as i32) == (K_DRAW_ALL_SHADOW_CASCADES as i32) {
            ffi::format_string_2(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s #SHADOW_CASCADE"),
                *shader_str.cast::<Ptr>(),
            );
            ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        }
        if *scenegraph
            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
            .add(LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED)
            .cast::<bool>()
            && ffi::texture_ref_valid(
                scenegraph
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION)
                    .add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX),
            )
        {
            ffi::format_string_2(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s #CAN_USE_3D_TEX"),
                *shader_str.cast::<Ptr>(),
            );
            ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        }
        // (Overgrowth Online RT: with Ray Reconstruction's guides the opaque part writes every
        // attachment, its velocity none for what doesn't move)
        if !(*ffi::graphics_instance()
            .add(GRAPHICS_CONFIG)
            .add(GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT)
            .cast::<f32>()
            > 0.01_f32)
            && !ffi::temporal_ray_reconstruction()
        {
            ffi::format_string_2(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s #NO_VELOCITY_BUF"),
                *shader_str.cast::<Ptr>(),
            );
            ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        }
        if {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_has_param(
                ffi::level_script_params(*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()),
                tmp_5.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"Custom Shader"));
                }),
            ) && crate::internal::config::lookup::boolean("custom_level_shaders")
        } {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let custom_shader: Ptr = ffi::script_params_get_string_val(
                ffi::level_script_params(*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()),
                tmp_7.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"Custom Shader"));
                }),
            );
            if !view::characters(custom_shader).is_empty() {
                ffi::format_string_3(
                    *shader_str.wrapping_add(8).cast::<Ptr>(),
                    k_shader_str_size,
                    c_text(c"%s %s"),
                    *shader_str.cast::<Ptr>(),
                    view::characters(custom_shader).first,
                );
                ffi::std_swap(shader_str, shader_str.wrapping_add(8));
            }
        }
        if ffi::graphics_config_simple_fog(ffi::graphics_instance().add(GRAPHICS_CONFIG)) {
            ffi::format_string_3(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s %s"),
                *shader_str.cast::<Ptr>(),
                c_text(c"#SIMPLE_FOG"),
            );
            ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        }
        {
            let length: i32 = ffi::strlen(*shader_str.cast::<Ptr>()) as i32;
            let mut i: i32 = 0i32;
            while (i < length)
                && ((*(*shader_str.cast::<Ptr>()).cast::<i8>() as i32) == (32i8 as i32))
            {
                {}
                {
                    {
                        i = i.wrapping_add(1i32);
                        i
                    };
                    {
                        let place = shader_str;
                        let previous = *place.cast::<Ptr>();
                        *place.cast::<Ptr>() =
                            (*place.cast::<Ptr>()).wrapping_offset(1i32 as isize);
                        previous
                    }
                };
            }
        }
        ffi::format_string_2(
            ffi::global_global_shader_suffix_storage(),
            1024i32,
            c_text(c"%s"),
            *shader_str.cast::<Ptr>(),
        );
    }
}

// SceneGraph::Draw

// Draw all objects
pub(crate) unsafe extern "C" fn scene_graph_draw(this: Ptr, scene_draw_type: u32) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_scene_graph_draw().cast::<bool>() {
            return;
        }
        let graphics: Ptr = ffi::graphics_instance();
        let camera: Ptr = ffi::active_cameras_get();
        ffi::update_shader_suffix(this, K_FULL_DRAW);
        ffi::graphics_set_depth_func(graphics, 515i32);
        if !(*this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>()).is_null()
            && (ffi::nav_mesh_renderer_is_nav_mesh_visible(this.add(SCENE_GRAPH_NAV_MESH_RENDERER))
                || ffi::nav_mesh_renderer_is_collision_mesh_visible(
                    this.add(SCENE_GRAPH_NAV_MESH_RENDERER),
                ))
        {
            {
                let tmp = std::pin::pin!(Storage::<16>::new(None));
                ffi::graphics_set_clear_color(
                    graphics,
                    tmp.create(|dst| {
                        (view::Components::<4>([0.4_f32, 0.4_f32, 0.4_f32, 1.0f32])).store(dst);
                    }),
                );
            }
            ffi::graphics_clear(graphics, true);
            ffi::nav_mesh_renderer_draw(this.add(SCENE_GRAPH_NAV_MESH_RENDERER));
        }
        if (*graphics.add(GRAPHICS_QUEUED_SCREENSHOT).cast::<i32>() != 0i32)
            && ((*graphics.add(GRAPHICS_SCREENSHOT_MODE).cast::<u32>() as i32)
                == (K_TRANSPARENT_GAMEPLAY as i32))
        {
            {
                let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                ffi::graphics_set_clear_color(
                    graphics,
                    tmp_2.create(|dst| {
                        (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 0.0f32])).store(dst);
                    }),
                );
            }
            ffi::graphics_clear(graphics, true);
        }
        // leave them as the surface behind has them
        let mut opaque_draw_count: i32 = if ffi::temporal_ray_reconstruction()
            && (*ffi::graphics_current_render_target(graphics)
                .add(RENDER_TARGET_NUM_COLOR)
                .cast::<i32>()
                >= 6i32)
        {
            6i32
        } else {
            1i32
        };
        if opaque_draw_count > 1i32 {
            ffi::graphics_set_draw_buffers(graphics, opaque_draw_count);
        }
        let proj_view_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj_view_mat = {
            let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<64>::new(None));
            proj_view_mat_storage.create(|dst| {
                ffi::mat4_star(
                    dst,
                    tmp_6.create(|dst| {
                        ffi::camera_get_proj_matrix(dst, camera);
                    }),
                    tmp_7.create(|dst| {
                        ffi::camera_get_view_matrix(dst, camera);
                    }),
                );
            })
        };
        let prev_proj_view_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let prev_proj_view_mat = {
            let tmp_8 = std::pin::pin!(Storage::<64>::new(None));
            prev_proj_view_mat_storage.create(|dst| {
                ffi::mat4_star(
                    dst,
                    tmp_8.create(|dst| {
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
        let shadow_matrix_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let shadow_matrix = shadow_matrix_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        ffi::vector_resize_4(shadow_matrix, 4i32 as u64);
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    {
                        let tmp_9 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::mat4_assign(
                            view::elements::<64>(shadow_matrix).get(i as u64),
                            tmp_9.create(|dst| {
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
        if !(*graphics.add(GRAPHICS_DRAWING_SHADOW).cast::<bool>())
            && !((*graphics.add(GRAPHICS_QUEUED_SCREENSHOT).cast::<i32>() != 0i32)
                && ((*graphics.add(GRAPHICS_SCREENSHOT_MODE).cast::<u32>() as i32) == 1i32))
        {
            let _p695 = crate::graphics::frame_timers::gpu_zone(c"Draw sky");
            ffi::sky_draw(*this.add(SCENE_GRAPH_SKY).cast::<Ptr>(), this);
        }
        {
            let _p700 = crate::graphics::frame_timers::gpu_zone(c"Draw flares");
            ffi::flares_draw(this.add(SCENE_GRAPH_FLARES), K_DIFFUSE);
        }
        meshes::color(
            this,
            camera,
            graphics,
            proj_view_mat,
            prev_proj_view_mat,
            shadow_matrix,
            cam_pos,
        );
        {
            // Update whether character decals should be enabled/disabled
            let mut character_decals_enabled: bool = false;
            if {
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                crate::internal::config::lookup::boolean("custom_level_shaders")
                    && ffi::script_params_has_param(
                        ffi::level_script_params(*this.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()),
                        tmp_15.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"Custom Shader"));
                        }),
                    )
            } {
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let custom_shader: Ptr = ffi::script_params_get_string_val(
                    ffi::level_script_params(*this.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()),
                    tmp_16.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"Custom Shader"));
                    }),
                );
                if !view::characters(custom_shader).is_empty() {
                    character_decals_enabled =
                        ffi::basic_string_find(custom_shader, c_text(c"#CHARACTER_DECALS"))
                            != u64::MAX;
                }
            }
            *ffi::global_g_character_decals_enabled().cast::<bool>() = character_decals_enabled;
        }
        {
            let _p777 = crate::graphics::frame_timers::zone(c"Draw objects");
            {
                let range1_2: Ptr = this.add(SCENE_GRAPH_VISIBLE_OBJECTS);
                let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1_2 = begin1_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range1_2).first);
                });
                let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1_2 = end1_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range1_2).last);
                });
                while view::cursor(begin1_2) != view::cursor(end1_2) {
                    'body_9: {
                        let visible_object: Ptr = view::cursor(begin1_2);
                        {
                            let obj: Ptr = *visible_object.cast::<Ptr>();
                            let tmp_17 = std::pin::pin!(Storage::<4>::new(None));
                            let obj_type: Ptr = tmp_17.put(ffi::object_get_type(obj));
                            {
                                match *obj_type.cast::<u32>() as i32 {
                                    key if key == (DECAL_OBJECT as i32)
                                        || key == (ENV_OBJECT as i32)
                                        || key == (HOTSPOT_OBJECT as i32)
                                        || key == (GROUP as i32) =>
                                    {
                                        break 'body_9;
                                    }
                                    key if key == (TERRAIN_TYPE as i32) => {}
                                    _ => {
                                        if (scene_draw_type as i32) == (K_STATIC_ONLY as i32) {
                                            break 'body_9;
                                        }
                                    }
                                }
                            }
                            if *obj.add(OBJECT_ENABLED).cast::<bool>()
                                && !(*obj.add(OBJECT_TRANSPARENT).cast::<bool>())
                            {
                                let _p795 = crate::graphics::frame_timers::gpu_draw(
                                    ffi::c_string_from_entity_type(ffi::object_get_type(obj)),
                                    ffi::object_get_id(obj),
                                );
                                let moves: bool = ((*obj_type.cast::<u32>() as i32)
                                    == (MOVEMENT_OBJECT as i32))
                                    || ((*obj_type.cast::<u32>() as i32) == (ITEM_OBJECT as i32));
                                // (Overgrowth Online TAA: and the motion, for the temporal resolve)
                                let output_motion: bool = moves && ffi::temporal_in_scene();
                                let output_velocity_buffer: bool = ((*graphics
                                    .add(GRAPHICS_CONFIG)
                                    .add(GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT)
                                    .cast::<f32>()
                                    > 0.01_f32)
                                    && moves)
                                    || output_motion;
                                if output_velocity_buffer {
                                    {
                                        let tmp_18 = std::pin::pin!(Storage::<4>::new(None));
                                        let tmp_19 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::graphics_set_draw_buffers(
                                            graphics,
                                            *(ffi::std_max(
                                                (&raw mut opaque_draw_count).cast::<u8>(),
                                                if output_motion {
                                                    tmp_18.put(3i32)
                                                } else {
                                                    tmp_19.put(2i32)
                                                },
                                            ))
                                            .cast::<i32>(),
                                        );
                                    }
                                }
                                // We want to hide the terrain if we're rendering the navmesh.
                                if ((*obj_type.cast::<u32>() as i32) == (TERRAIN_TYPE as i32))
                                    && ffi::nav_mesh_renderer_is_collision_mesh_visible(
                                        this.add(SCENE_GRAPH_NAV_MESH_RENDERER),
                                    )
                                {
                                    break 'body_9;
                                }
                                ffi::object_receive_object_message(obj, DRAW);
                                if output_velocity_buffer {
                                    ffi::graphics_set_draw_buffers(graphics, opaque_draw_count);
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin1_2, 8);
                }
            }
            if opaque_draw_count > 1i32 {
                ffi::graphics_set_draw_buffers(graphics, 1i32);
            }
            ffi::temporal_opaque_drawn();
            let mut draw_transparent: bool = false;
            if !(ffi::nav_mesh_renderer_is_collision_mesh_visible(
                this.add(SCENE_GRAPH_NAV_MESH_RENDERER),
            )) {
                // Iterating backwards because transparent objects are last in the list
                {
                    let it_storage = std::pin::pin!(Storage::<8>::new(None));
                    let it = it_storage.create(|dst| {
                        ffi::vector_rbegin(dst, this.add(SCENE_GRAPH_VISIBLE_STATIC_MESH_INDICES));
                    });
                    'cycle_11: while {
                        let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different_2(
                            it,
                            tmp_20.create(|dst| {
                                ffi::vector_rend(
                                    dst,
                                    this.add(SCENE_GRAPH_VISIBLE_STATIC_MESH_INDICES),
                                );
                            }),
                        )
                    } {
                        {
                            let index_2: u16 = *ffi::reverse_iterator_star(it).cast::<u16>();
                            let eo_3: Ptr =
                                *(view::elements::<8>(this.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES))
                                    .get(index_2 as u64))
                                .cast::<Ptr>();
                            if *eo_3.add(OBJECT_ENABLED).cast::<bool>() {
                                // Whatever the last enabled object in the list is will determine if there are any transparent objects
                                draw_transparent = *eo_3.add(OBJECT_TRANSPARENT).cast::<bool>();
                                break 'cycle_11;
                            }
                        }
                        ffi::reverse_iterator_next(it);
                    }
                }
            }
            if draw_transparent {
                if !(*ffi::global_g_simple_water().cast::<bool>()) {
                    let _p835 = crate::graphics::frame_timers::zone(c"Update depth/color textures");
                    if *graphics
                        .add(GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS)
                        .cast::<bool>()
                    {
                        let _p837 = crate::graphics::frame_timers::zone(c"Blit from MSAA buffers");
                        ffi::graphics_push_render_target(graphics);
                        ffi::graphics_blit_color_buffer(graphics);
                        ffi::graphics_blit_depth_buffer(graphics);
                        ffi::graphics_pop_render_target(graphics);
                    }
                    {
                        let _p845 = crate::graphics::frame_timers::zone(
                            c"Copy screen_color_tex to temp_screen_tex",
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
                        let shaders: Ptr = ffi::shaders_instance();
                        let textures: Ptr = ffi::textures_instance();
                        ffi::graphics_push_viewport(graphics);
                        ffi::graphics_push_render_target(graphics);
                        ffi::graphics_set_viewport(
                            graphics,
                            0i32,
                            0i32,
                            *graphics.add(GRAPHICS_RENDER_DIMS).cast::<i32>(),
                            *graphics
                                .add(GRAPHICS_RENDER_DIMS)
                                .wrapping_add(4)
                                .cast::<i32>(),
                        );
                        let shader_id: i32 = {
                            let tmp_21 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_return_program(
                                shaders,
                                tmp_21.create(|dst| {
                                    ffi::init_basic_string_3(
                                        dst,
                                        graphics.add(GRAPHICS_POST_SHADER_NAME),
                                    );
                                }),
                            )
                        };
                        ffi::shaders_set_program(shaders, shader_id);
                        {
                            let tmp_22 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_int(
                                shaders,
                                tmp_22.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"screen_width"));
                                }),
                                graphics.add(GRAPHICS_RENDER_DIMS),
                            );
                        }
                        {
                            let tmp_23 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_int(
                                shaders,
                                tmp_23.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"screen_height"));
                                }),
                                graphics.add(GRAPHICS_RENDER_DIMS).wrapping_add(4),
                            );
                        }
                        ffi::textures_bind_texture(
                            textures,
                            graphics.add(GRAPHICS_SCREEN_COLOR_TEX),
                        );
                        {
                            let tmp_24 =
                                std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                            ffi::graphics_bind_render_target(
                                graphics,
                                tmp_24.create(|dst| {
                                    ffi::init_texture_ref_2(
                                        dst,
                                        graphics
                                            .add(GRAPHICS_POST_EFFECTS)
                                            .add(POST_EFFECTS_TEMP_SCREEN_TEX),
                                    );
                                }),
                            );
                        }
                        ffi::draw_quad(
                            shader_id,
                            ffi::global_quad_vert_vbo(),
                            ffi::global_quad_index_vbo(),
                        );
                        ffi::graphics_pop_render_target(graphics);
                        ffi::graphics_pop_viewport(graphics);
                    }
                }
                {
                    let _p876 =
                        crate::graphics::frame_timers::gpu_zone(c"Draw transparent objects");
                    {
                        let range3: Ptr = this.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES);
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
                                let visible_static_meshe: Ptr = view::cursor(begin3);
                                {
                                    let obj_2: Ptr = *visible_static_meshe.cast::<Ptr>();
                                    if *obj_2.add(OBJECT_ENABLED).cast::<bool>()
                                        && *obj_2.add(OBJECT_TRANSPARENT).cast::<bool>()
                                    {
                                        let _p880 =
                                            crate::graphics::frame_timers::draw_zone(|| {
                                                (
                                                    ffi::c_string_from_entity_type(
                                                        ffi::object_get_type(obj_2),
                                                    ),
                                                    ffi::object_get_id(obj_2),
                                                )
                                            });
                                        // Avoid calling EnvObject::Draw repeatedly, so matrices etc can be shared instead of reacquired for every draw call
                                        // TODO: last_ofr_is_valid is set to false in EnvObject::Draw - is it important?
                                        ffi::env_object_draw_instances(
                                            obj_2,
                                            visible_static_meshe,
                                            1i32,
                                            proj_view_mat,
                                            prev_proj_view_mat,
                                            shadow_matrix,
                                            cam_pos,
                                            K_FULL_DRAW,
                                        );
                                        ffi::env_object_after_draw_instances();
                                        ffi::env_object_draw_detail_object_instances(
                                            obj_2,
                                            visible_static_meshe,
                                            1i32,
                                            K_FULL_DRAW,
                                        );
                                    }
                                }
                            }
                            view::advance_cursor(begin3, 8);
                        }
                    }
                }
            }
        }
        {
            ffi::graphics_set_blend_func(graphics, 770i32, 771i32);
            if *graphics
                .add(GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE)
                .cast::<bool>()
            {
                ffi::graphics_set_alpha_to_coverage(ffi::graphics_instance(), false);
            }
            if !(ffi::graphics_media_mode(ffi::graphics_instance()))
                && ((*((*this.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).add(MAP_EDITOR_STATE))
                    .cast::<u32>() as i32)
                    != (K_IN_GAME as i32))
            {
                {
                    let range2_2: Ptr = this.add(SCENE_GRAPH_DECAL_OBJECTS);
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
                            let decal_object: Ptr = view::cursor(begin2_2);
                            {
                                let obj_3: Ptr = *decal_object.cast::<Ptr>();
                                if (*obj_3.add(OBJECT_ENABLED).cast::<bool>()
                                    && (ffi::object_selected(obj_3) != 0u32))
                                    && *obj_3.add(OBJECT_EDITOR_VISIBLE).cast::<bool>()
                                {
                                    let _p901 = crate::graphics::frame_timers::draw_zone(|| {
                                        (
                                            ffi::c_string_from_entity_type(ffi::object_get_type(
                                                obj_3,
                                            )),
                                            ffi::object_get_id(obj_3),
                                        )
                                    });
                                    ffi::object_receive_object_message(obj_3, DRAW);
                                }
                            }
                        }
                        view::advance_cursor(begin2_2, 8);
                    }
                }
            }
        }
        if false {
            if !(*this.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>()).is_null() {
                {
                    let tmp_25 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::bullet_world_draw(
                        *this.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>(),
                        tmp_25.create(|dst| {
                            ffi::sky_get_specular_cube_map_texture(
                                dst,
                                *this.add(SCENE_GRAPH_SKY).cast::<Ptr>(),
                            );
                        }),
                    );
                }
            }
        }
        // Draw hotspots
        if ((*((*this.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).add(MAP_EDITOR_STATE))
            .cast::<u32>() as i32)
            == (K_IN_GAME as i32))
            || ffi::map_editor_is_type_enabled(
                *this.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                HOTSPOT_OBJECT,
            )
        {
            let _p916 = crate::graphics::frame_timers::zone(c"Draw Hotspots");
            {
                let range2_3: Ptr = this.add(SCENE_GRAPH_HOTSPOTS);
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_3).first);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_3).last);
                });
                while view::cursor(begin2_3) != view::cursor(end2_3) {
                    {
                        let hotspot: Ptr = view::cursor(begin2_3);
                        {
                            ffi::hotspot_draw(*hotspot.cast::<Ptr>());
                        }
                    }
                    view::advance_cursor(begin2_3, 8);
                }
            }
        }
        {
            if (*this.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>()).is_null() {
                ffi::fatal_error(c_text(c"Error"), c_text(c"No bullet world"));
            }
            let _p925 = crate::graphics::frame_timers::gpu_zone(c"Draw particles");
            ffi::particle_system_draw(*this.add(SCENE_GRAPH_PARTICLE_SYSTEM).cast::<Ptr>(), this);
            if {
                let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::script_params_has_param(
                    ffi::level_script_params(*this.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()),
                    tmp_26.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"GPU Particle Field"));
                    }),
                ) && crate::internal::config::lookup::boolean("particle_field")
            } {
                let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let gpu_particle_field: Ptr = ffi::script_params_get_string_val(
                    ffi::level_script_params(*this.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()),
                    tmp_28.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"GPU Particle Field"));
                    }),
                );
                if !view::characters(gpu_particle_field).is_empty() {
                    ffi::draw_gpu_particle_field(this, view::characters(gpu_particle_field).first);
                }
            }
        }
    }
}

// SceneGraph::ReturnSelected
pub(crate) unsafe extern "C" fn scene_graph_return_selected(this: Ptr, selected: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(SCENE_GRAPH_OBJECTS);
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
                    let object: Ptr = view::cursor(begin1);
                    {
                        if ffi::object_selected(*object.cast::<Ptr>()) != 0u32 {
                            ffi::vector_push_back(selected, object);
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// SceneGraph::UnselectAll
pub(crate) unsafe extern "C" fn scene_graph_unselect_all(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(SCENE_GRAPH_OBJECTS);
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
                    let object: Ptr = view::cursor(begin1);
                    {
                        if ffi::object_selected(*object.cast::<Ptr>()) != 0u32 {
                            ffi::object_select(*object.cast::<Ptr>(), false);
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

pub(crate) mod removals;
pub(crate) mod tick;

mod membership;

// SceneGraph::UnlinkObject
pub(crate) unsafe extern "C" fn scene_graph_unlink_object(this: Ptr, o: Ptr) {
    unsafe {
        let id: i32 = ffi::object_get_id(o);
        let object_at_id: Ptr =
            ffi::get_id_to_object_map_value(this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP), id);
        if object_at_id == o {
            if ffi::object_get_type(o) == MOVEMENT_OBJECT {
                crate::online::friendly_progression::retire(id, o);
            }
            roster::forget(this, id);
            removals::Removals::unlink(id, o.addr());
        }
        *this
            .add(SCENE_GRAPH_DESTRUCTION_SANITY_INSERT_POSITION)
            .cast::<u64>() = ((*this
            .add(SCENE_GRAPH_DESTRUCTION_SANITY_INSERT_POSITION)
            .cast::<u64>())
        .wrapping_add(1i32 as u64))
        .wrapping_rem(256u64);
        *(array_element::<8>(
            this.add(SCENE_GRAPH_DESTRUCTION_SANITY),
            *this
                .add(SCENE_GRAPH_DESTRUCTION_SANITY_INSERT_POSITION)
                .cast::<u64>() as isize,
        ))
        .cast::<Ptr>() = o;
        *this
            .add(SCENE_GRAPH_DESTRUCTION_MEMORY_INSERT_POSITION)
            .cast::<u64>() = ((*this
            .add(SCENE_GRAPH_DESTRUCTION_MEMORY_INSERT_POSITION)
            .cast::<u64>())
        .wrapping_add(1i32 as u64))
        .wrapping_rem(128u64);
        *(array_element::<4>(
            this.add(SCENE_GRAPH_DESTRUCTION_MEMORY_IDS),
            *this
                .add(SCENE_GRAPH_DESTRUCTION_MEMORY_INSERT_POSITION)
                .cast::<u64>() as isize,
        ))
        .cast::<i32>() = ffi::object_get_id(o);
        ffi::object_get_display_name(
            o,
            array_element::<1>(
                this.add(SCENE_GRAPH_DESTRUCTION_MEMORY_STRINGS),
                (*this
                    .add(SCENE_GRAPH_DESTRUCTION_MEMORY_INSERT_POSITION)
                    .cast::<u64>())
                .wrapping_mul(128u64) as isize,
            ),
            128u64.wrapping_sub(1i32 as u64) as i32,
        );
        if object_at_id != NULL {
            if o != object_at_id {
                {
                    crate::logging::Line::new(WARNING, b"__", b"scene.cpp", 1140)
                        .bytes(b"Object removal mismatch.")
                        .newline();
                }
            }
            ffi::set_id_to_object_map_value(this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP), id, NULL);
        }
        if o == *this.add(SCENE_GRAPH_TERRAIN_OBJECT).cast::<Ptr>() {
            *this.add(SCENE_GRAPH_TERRAIN_OBJECT).cast::<Ptr>() = NULL;
        }
        membership::remove(o, this.add(SCENE_GRAPH_VISIBLE_OBJECTS));
        let kind = ffi::object_get_type(o);
        match kind {
            ENV_OBJECT => {
                meshes::invalidate();
                membership::detach(
                    o,
                    this.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES),
                    Some(this.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES_SHADOW_CACHE_BOUNDS)),
                    Some(this.add(SCENE_GRAPH_VISIBLE_STATIC_MESH_INDICES)),
                );
            }
            TERRAIN_TYPE => {
                membership::detach(
                    o,
                    this.add(SCENE_GRAPH_TERRAIN_OBJECTS),
                    Some(this.add(SCENE_GRAPH_TERRAIN_OBJECTS_SHADOW_CACHE_BOUNDS)),
                    None,
                );
            }
            _ => {}
        }
        membership::remove(o, this.add(SCENE_GRAPH_COLLIDE_OBJECTS));
        membership::remove(o, this.add(SCENE_GRAPH_MOVEMENT_OBJECTS));
        membership::remove(o, this.add(SCENE_GRAPH_ITEM_OBJECTS));
        membership::remove(o, this.add(SCENE_GRAPH_DECAL_OBJECTS));
        membership::remove(o, this.add(SCENE_GRAPH_OBJECTS));
        if membership::remove(o, this.add(SCENE_GRAPH_HOTSPOTS)) {
            *this.add(SCENE_GRAPH_HOTSPOTS_MODIFIED).cast::<bool>() = true;
        }
        membership::remove(o, this.add(SCENE_GRAPH_NAVMESH_HINTS));
        membership::remove(o, this.add(SCENE_GRAPH_NAVMESH_CONNECTIONS));
        membership::remove(o, this.add(SCENE_GRAPH_PATH_POINTS));
        if kind == LIGHT_VOLUME_OBJECT {
            membership::remove(o, this.add(SCENE_GRAPH_LIGHT_VOLUME_OBJECTS));
        }
        {
            let it_storage = std::pin::pin!(Storage::<32>::new(None));
            let it = it_storage.create(|dst| {
                ffi::deque_begin(dst, this.add(SCENE_GRAPH_DYNAMIC_DECALS));
            });
            while {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(None));
                ffi::std_different_3(
                    it,
                    tmp_3.create(|dst| {
                        ffi::deque_end(dst, this.add(SCENE_GRAPH_DYNAMIC_DECALS));
                    }),
                )
            } {
                let obj: Ptr = *ffi::deque_iterator_star(it).cast::<Ptr>();
                if obj == o {
                    {
                        let tmp_4 = std::pin::pin!(Storage::<32>::new(None));
                        let tmp_5 = std::pin::pin!(Storage::<32>::new(None));
                        ffi::deque_iterator_assign(
                            it,
                            tmp_5.create(|dst| {
                                ffi::deque_erase(
                                    dst,
                                    this.add(SCENE_GRAPH_DYNAMIC_DECALS),
                                    tmp_4.create(|dst| {
                                        ffi::init_deque_iterator(dst, it);
                                    }),
                                );
                            }),
                        );
                    }
                } else {
                    ffi::deque_iterator_next(it);
                }
            }
        }
        {
            let range1: Ptr = this.add(SCENE_GRAPH_SANITY_LIST);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((64i64 as isize) * 12);
            while begin1 != end1 {
                {
                    let i: Ptr = begin1;
                    {
                        if ffi::object_sanity_state_get_id(i) == id {
                            {
                                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                                ffi::object_sanity_state_assign(
                                    i,
                                    tmp_6.create(|dst| {
                                        ffi::init_object_sanity_state(dst);
                                    }),
                                );
                            }
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 12);
            }
        }
    }
}

// SceneGraph::GetObjectFromID
pub(crate) unsafe extern "C" fn scene_graph_get_object_from_id(
    this: Ptr,
    mut object_id: i32,
) -> Ptr {
    unsafe {
        let object_at_id: Ptr =
            ffi::get_id_to_object_map_value(this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP), object_id);
        if object_at_id != NULL {
            return object_at_id;
        } else {
            // (Overgrowth Online: once per id: scripts asking about a removed object every step flooded the log)
            static ONCE_WARNED: OnceValue<8> = OnceValue::new(None);
            let warned = ONCE_WARNED.get(|dst| {
                *dst.cast::<Ptr>() = ffi::new_unordered_set();
            });
            let warned = *warned.cast::<Ptr>();
            if {
                let tmp = std::pin::pin!(Storage::<16>::new(None));
                *((tmp.create(|dst| {
                    ffi::unordered_set_insert(dst, warned, (&raw mut object_id).cast::<u8>());
                }))
                .add(PAIR_SECOND))
                .cast::<bool>()
            } {
                {
                    crate::logging::Line::new(WARNING, b"__", b"scene.cpp", 1189)
                        .bytes(b"Requested an object with id ")
                        .number((object_id) as i32)
                        .bytes(b" but found none. Last info known of this id is: ")
                        .c_string(ffi::scene_graph_get_destroyed_object_info(this, object_id))
                        .newline();
                }
            }
        }
        NULL
    }
}

// SceneGraph::DoesObjectWithIdExist
pub(crate) unsafe extern "C" fn scene_graph_does_object_with_id_exist(
    this: Ptr,
    object_id: i32,
) -> bool {
    unsafe {
        let object_at_id: Ptr =
            ffi::get_id_to_object_map_value(this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP), object_id);
        let result_2: bool = object_at_id != NULL;
        result_2
    }
}

// SceneGraph::GetObjectsOfType
pub(crate) unsafe extern "C" fn scene_graph_get_objects_of_type(
    output: Ptr,
    this: Ptr,
    type_value: u32,
) -> Ptr {
    unsafe {
        let ret_storage_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let ret = ret_storage_2.create(|dst| {
            ffi::init_vector_3(dst);
        });
        let objit_storage = std::pin::pin!(Storage::<8>::new(None));
        let objit = objit_storage.create(|dst| {
            ffi::init_normal_iterator_2(dst);
        });
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::normal_iterator_assign(
                    objit,
                    tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<8>(this.add(SCENE_GRAPH_OBJECTS)).first,
                        );
                    }),
                );
            }
            while {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(objit)
                    != view::cursor(tmp_3.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<8>(this.add(SCENE_GRAPH_OBJECTS)).last,
                        );
                    }))
            } {
                {
                    if (ffi::object_get_type(*view::cursor(objit).cast::<Ptr>()) as i32)
                        == (type_value as i32)
                    {
                        ffi::vector_push_back(ret, view::cursor(objit));
                    }
                }
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_2.create(|dst| {
                        ffi::normal_iterator_next(dst, objit, 0i32);
                    });
                }
            }
        }
        ffi::init_vector_17(output, ret);
        output
    }
}

// SceneGraph::CreateNavMesh
pub(crate) unsafe extern "C" fn scene_graph_create_nav_mesh(this: Ptr) {
    unsafe {
        if ffi::map_editor_get_terrain_preview_mode(*this.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>())
        {
            ffi::display_message(
                c_text(c"Cannot create navmesh"),
                c_text(c"It is not possible to create navmesh while previewing terrain"),
            );
            return;
        }
        let _p1221 = crate::graphics::frame_timers::zone(c"CreateNavMesh");
        if !(*this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>()).is_null() {
            ffi::delete_nav_mesh(*this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>());
        }
        *this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>() = ffi::new_nav_mesh();
        let nav = this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>().read();
        if nav.is_null() {
            return;
        }
        navigation::build(this, nav);
        ffi::nav_mesh_calc_nav_mesh(*this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>());
        *ffi::graphics_instance()
            .add(GRAPHICS_NAV_MESH_OUT_OF_DATE)
            .cast::<bool>() = false;
        ffi::nav_mesh_renderer_load_nav_mesh(
            this.add(SCENE_GRAPH_NAV_MESH_RENDERER),
            *this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>(),
        );
    }
}

// SceneGraph::SaveNavMesh
pub(crate) unsafe extern "C" fn scene_graph_save_nav_mesh(this: Ptr) {
    unsafe { save_navigation(this, crate::ai::navmesh::Store::Authored) }
}

pub(crate) unsafe fn save_navigation(this: Ptr, store: crate::ai::navmesh::Store) {
    unsafe {
        let _zone = crate::graphics::frame_timers::zone(c"SaveNavMesh");
        crate::ai::navmesh::save(
            this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>().read(),
            this.add(SCENE_GRAPH_LEVEL_NAME),
            this.add(SCENE_GRAPH_LEVEL_PATH),
            store,
        );
    }
}

// SceneGraph::LoadNavMesh
pub(crate) unsafe extern "C" fn scene_graph_load_nav_mesh(this: Ptr) -> bool {
    unsafe { load_navigation(this, crate::ai::navmesh::Store::Authored) }
}

pub(crate) unsafe fn load_navigation(this: Ptr, store: crate::ai::navmesh::Store) -> bool {
    unsafe {
        let slot = this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>();
        ffi::delete_nav_mesh(slot.replace(NULL));
        let candidate = ffi::new_nav_mesh();
        let loaded = !candidate.is_null()
            && crate::ai::navmesh::load(candidate, this.add(SCENE_GRAPH_LEVEL_PATH), store);
        if loaded {
            slot.write(candidate)
        } else {
            ffi::delete_nav_mesh(candidate)
        }
        *ffi::graphics_instance()
            .add(GRAPHICS_NAV_MESH_OUT_OF_DATE)
            .cast::<bool>() = !loaded;
        *ffi::graphics_instance()
            .add(GRAPHICS_NAV_MESH_OUT_OF_DATE_CHUNK)
            .cast::<i32>() = -1;
        ffi::nav_mesh_renderer_load_nav_mesh(
            this.add(SCENE_GRAPH_NAV_MESH_RENDERER),
            *this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>(),
        );
        *this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>() != NULL
    }
}

// SceneGraph::GetNavMesh
pub(crate) unsafe extern "C" fn scene_graph_get_nav_mesh(this: Ptr) -> Ptr {
    unsafe { *this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>() }
}

// SceneGraph::GetClosestObject
pub(crate) unsafe extern "C" fn scene_graph_get_closest_object(
    this: Ptr,
    pos: Ptr,
    excluded_object: Ptr,
    hit_pos: Ptr,
    hit_tri: Ptr,
) -> Ptr {
    unsafe {
        let cb_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_contact_info_callback)));
        let cb = cb_storage.create(|dst| {
            ffi::init_contact_info_callback(dst);
        });
        let mut size: f32 = 0.1_f32;
        let mut hit_something: bool = false;
        while !hit_something && (size < 0.5f32) {
            ffi::bullet_world_get_sphere_collisions(
                *this.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>(),
                pos,
                size,
                cb,
            );
            size = size + 0.1_f32;
            {
                let mut i: i32 = 0i32;
                while i < ffi::bt_aligned_object_array_size(
                    cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO),
                ) {
                    {
                        let bo: Ptr = *((ffi::bt_aligned_object_array_at(
                            cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO),
                            i,
                        ))
                        .add(CONTACT_INFO_OBJECT))
                        .cast::<Ptr>();
                        if ((!bo.is_null()
                            && !(*bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>()).is_null())
                            && ((ffi::object_get_type(
                                *bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>(),
                            ) as i32)
                                != (MOVEMENT_OBJECT as i32)))
                            && (*bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>()
                                != excluded_object)
                        {
                            hit_something = true;
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
        let mut closest_obj: Ptr = NULL;
        let mut closest_dist: f32 = 0.0f32;
        let closest_point_storage = std::pin::pin!(Storage::<12>::new(None));
        let closest_point = closest_point_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let mut closest_tri: i32 = 0i32;
        {
            let mut i_2: i32 = 0i32;
            while i_2
                < ffi::bt_aligned_object_array_size(cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO))
            {
                'body_3: {
                    let bo_2: Ptr = *((ffi::bt_aligned_object_array_at(
                        cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO),
                        i_2,
                    ))
                    .add(CONTACT_INFO_OBJECT))
                    .cast::<Ptr>();
                    if (!bo_2.is_null()
                        && !(*bo_2.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>()).is_null())
                        && (((ffi::object_get_type(
                            *bo_2.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>(),
                        ) as i32)
                            == (MOVEMENT_OBJECT as i32))
                            || (*bo_2.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>()
                                == excluded_object))
                    {
                        break 'body_3;
                    }
                    let tmp = std::pin::pin!(Storage::<12>::new(None));
                    let point: Ptr = tmp.create(|dst| {
                        (view::Components::<3>([
                            *(ffi::bt_vector3_as_float(
                                (ffi::bt_aligned_object_array_at(
                                    cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO),
                                    i_2,
                                ))
                                .add(CONTACT_INFO_POINT),
                            ))
                            .cast::<f32>(),
                            *((ffi::bt_vector3_as_float(
                                (ffi::bt_aligned_object_array_at(
                                    cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO),
                                    i_2,
                                ))
                                .add(CONTACT_INFO_POINT),
                            ))
                            .wrapping_add(4))
                            .cast::<f32>(),
                            *((ffi::bt_vector3_as_float(
                                (ffi::bt_aligned_object_array_at(
                                    cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO),
                                    i_2,
                                ))
                                .add(CONTACT_INFO_POINT),
                            ))
                            .wrapping_add(8))
                            .cast::<f32>(),
                        ]))
                        .store(dst);
                    });
                    if (closest_obj == NULL)
                        || (view::Components::<3>::load(pos)
                            .sub(view::Components::<3>::load(point))
                            .length_squared()
                            < closest_dist)
                    {
                        closest_dist = view::Components::<3>::load(pos)
                            .sub(view::Components::<3>::load(point))
                            .length_squared();
                        closest_obj = *bo_2.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>();
                        view::Components::<3>::load(point).store(closest_point);
                        closest_tri = *((ffi::bt_aligned_object_array_at(
                            cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO),
                            i_2,
                        ))
                        .add(CONTACT_INFO_TRI))
                        .cast::<i32>();
                    }
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        if closest_obj != NULL {
            if !hit_pos.is_null() {
                view::Components::<3>::load(closest_point).store(hit_pos);
            }
            if !hit_tri.is_null() {
                *hit_tri.cast::<i32>() = closest_tri;
            }
        }
        closest_obj
    }
}

// SceneGraph::GetMaterialEvent
pub(crate) unsafe extern "C" fn scene_graph_get_material_event(
    this: Ptr,
    the_event: Ptr,
    event_pos: Ptr,
) -> Ptr {
    unsafe {
        let mut hit_tri: i32 = 0i32;
        let hit_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let hit_pos = hit_pos_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let closest_obj: Ptr = ffi::scene_graph_get_closest_object(
            this,
            event_pos,
            NULL,
            hit_pos,
            (&raw mut hit_tri).cast::<u8>(),
        );
        if closest_obj.is_null() {
            return NULL;
        }
        ffi::object_get_material_event(
            closest_obj,
            the_event,
            event_pos,
            (&raw mut hit_tri).cast::<u8>(),
        )
    }
}

// SceneGraph::GetMaterialEvent
pub(crate) unsafe extern "C" fn scene_graph_get_material_event_3(
    this: Ptr,
    the_event: Ptr,
    event_pos: Ptr,
    mod_value: Ptr,
) -> Ptr {
    unsafe {
        let hit_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let hit_pos = hit_pos_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let mut hit_tri: i32 = 0i32;
        let closest_obj: Ptr = ffi::scene_graph_get_closest_object(
            this,
            event_pos,
            NULL,
            hit_pos,
            (&raw mut hit_tri).cast::<u8>(),
        );
        if closest_obj.is_null() {
            return NULL;
        }
        ffi::object_get_material_event_2(
            closest_obj,
            the_event,
            event_pos,
            mod_value,
            (&raw mut hit_tri).cast::<u8>(),
        )
    }
}

// SceneGraph::GetMaterialEvent
pub(crate) unsafe extern "C" fn scene_graph_get_material_event_4(
    this: Ptr,
    the_event: Ptr,
    event_pos: Ptr,
    mod_value: Ptr,
    excluded_object: Ptr,
) -> Ptr {
    unsafe {
        let hit_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let hit_pos = hit_pos_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let mut hit_tri: i32 = 0i32;
        let closest_obj: Ptr = ffi::scene_graph_get_closest_object(
            this,
            event_pos,
            excluded_object,
            hit_pos,
            (&raw mut hit_tri).cast::<u8>(),
        );
        if closest_obj.is_null() {
            return NULL;
        }
        ffi::object_get_material_event_2(
            closest_obj,
            the_event,
            event_pos,
            mod_value,
            (&raw mut hit_tri).cast::<u8>(),
        )
    }
}

// SceneGraph::GetMaterialParticle
pub(crate) unsafe extern "C" fn scene_graph_get_material_particle(
    this: Ptr,
    type_value: Ptr,
    pos: Ptr,
) -> Ptr {
    unsafe {
        let hit_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let hit_pos = hit_pos_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let mut hit_tri: i32 = 0i32;
        let closest_obj: Ptr = ffi::scene_graph_get_closest_object(
            this,
            pos,
            NULL,
            hit_pos,
            (&raw mut hit_tri).cast::<u8>(),
        );
        if closest_obj.is_null() {
            return NULL;
        }
        ffi::object_get_material_particle(
            closest_obj,
            type_value,
            pos,
            (&raw mut hit_tri).cast::<u8>(),
        )
    }
}

// SceneGraph::GetColorAtPoint
pub(crate) unsafe extern "C" fn scene_graph_get_color_at_point(
    this: Ptr,
    pos: Ptr,
) -> crate::view::Components<3> {
    let mut returned = crate::view::Components::<3>::splat(0.0);
    let output = (&raw mut returned).cast::<u8>();

    unsafe {
        let hit_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let hit_pos = hit_pos_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let mut hit_tri: i32 = 0i32;
        let closest_obj: Ptr = ffi::scene_graph_get_closest_object(
            this,
            pos,
            NULL,
            hit_pos,
            (&raw mut hit_tri).cast::<u8>(),
        );
        if closest_obj.is_null() {
            return view::Components::<3>::splat(0i32 as f32);
        }
        ffi::object_get_color_at_point(output, closest_obj, pos, (&raw mut hit_tri).cast::<u8>());
        returned
    }
}

// SceneGraph::UpdatePhysicsTransforms
pub(crate) unsafe extern "C" fn scene_graph_update_physics_transforms(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES);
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
                    let visible_static_meshe: Ptr = view::cursor(begin1);
                    {
                        ffi::env_object_update_physics_transform(
                            *visible_static_meshe.cast::<Ptr>(),
                        );
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// SceneGraph::GetPlayerCharacterIDs
pub(crate) unsafe extern "C" fn scene_graph_get_player_character_i_ds(this: Ptr, avatar_ids: Ptr) {
    unsafe {
        ffi::vector_clear_3(avatar_ids);
        {
            let range1: Ptr = this.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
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
                    let object: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        let movement_object: Ptr = object;
                        if *movement_object
                            .add(MOVEMENT_OBJECT_IS_PLAYER)
                            .cast::<bool>()
                        {
                            {
                                let tmp = std::pin::pin!(Storage::<4>::new(None));
                                ffi::vector_push_back_11(
                                    avatar_ids,
                                    tmp.put(ffi::object_get_id(movement_object)),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        // An actor inserted or reordered by a script must not steal another local
        // player's controller or screen. Initial equal IDs retain their level order.
        if !ffi::online_is_active(ffi::online_instance()) {
            // Stable sort keeps the scene order of equal controller IDs.
            // Online seats already have a host-supplied order.
            let ids = view::elements::<4>(avatar_ids).write_slice::<i32>();
            ids.sort_by_key(|&id| {
                let actor = ffi::scene_graph_get_object_from_id(this, id);
                *actor.add(MOVEMENT_OBJECT_CONTROLLER_ID).cast::<i32>()
            });
        }
    }
}

// SceneGraph::GetNPCCharacterIDs
pub(crate) unsafe extern "C" fn scene_graph_get_npc_character_i_ds(this: Ptr, avatar_ids: Ptr) {
    unsafe {
        ffi::vector_clear_3(avatar_ids);
        {
            let range1: Ptr = this.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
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
                    let object: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        let movement_object: Ptr = object;
                        if !(*movement_object
                            .add(MOVEMENT_OBJECT_IS_PLAYER)
                            .cast::<bool>())
                        {
                            {
                                let tmp = std::pin::pin!(Storage::<4>::new(None));
                                ffi::vector_push_back_11(
                                    avatar_ids,
                                    tmp.put(ffi::object_get_id(movement_object)),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// SceneGraph::GetCharacterIDs
pub(crate) unsafe extern "C" fn scene_graph_get_character_i_ds(this: Ptr, avatar_ids: Ptr) {
    unsafe {
        ffi::vector_clear_3(avatar_ids);
        {
            let range1: Ptr = this.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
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
                    let object: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        let movement_object: Ptr = object;
                        {
                            let tmp = std::pin::pin!(Storage::<4>::new(None));
                            ffi::vector_push_back_11(
                                avatar_ids,
                                tmp.put(ffi::object_get_id(movement_object)),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// SceneGraph::GetMaterialHardness
pub(crate) unsafe extern "C" fn scene_graph_get_material_hardness(
    this: Ptr,
    pos: Ptr,
    excluded_object: Ptr,
) -> f32 {
    unsafe {
        let hit_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let hit_pos = hit_pos_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let mut hit_tri: i32 = 0i32;
        let closest_obj: Ptr = ffi::scene_graph_get_closest_object(
            this,
            pos,
            excluded_object,
            hit_pos,
            (&raw mut hit_tri).cast::<u8>(),
        );
        if closest_obj.is_null() {
            return 1.0f32;
        }
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::material_get_hardness(ffi::asset_ref_get_2(tmp.create(|dst| {
                ffi::object_get_material(dst, closest_obj, pos, (&raw mut hit_tri).cast::<u8>());
            })))
        }
    }
}

// SceneGraph::GetMaterialFriction
pub(crate) unsafe extern "C" fn scene_graph_get_material_friction(
    this: Ptr,
    pos: Ptr,
    excluded_object: Ptr,
) -> f32 {
    unsafe {
        let hit_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let hit_pos = hit_pos_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let mut hit_tri: i32 = 0i32;
        let closest_obj: Ptr = ffi::scene_graph_get_closest_object(
            this,
            pos,
            excluded_object,
            hit_pos,
            (&raw mut hit_tri).cast::<u8>(),
        );
        if closest_obj.is_null() {
            return 1.0f32;
        }
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::material_get_friction(ffi::asset_ref_get_2(tmp.create(|dst| {
                ffi::object_get_material(dst, closest_obj, pos, (&raw mut hit_tri).cast::<u8>());
            })))
        }
    }
}

// SceneGraph::GetMaterialSharpPenetration
pub(crate) unsafe extern "C" fn scene_graph_get_material_sharp_penetration(
    this: Ptr,
    pos: Ptr,
    excluded_object: Ptr,
) -> f32 {
    unsafe {
        let hit_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let hit_pos = hit_pos_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let mut hit_tri: i32 = 0i32;
        let closest_obj: Ptr = ffi::scene_graph_get_closest_object(
            this,
            pos,
            excluded_object,
            hit_pos,
            (&raw mut hit_tri).cast::<u8>(),
        );
        if closest_obj.is_null() {
            return 0.0f32;
        }
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::material_get_sharp_penetration(ffi::asset_ref_get_2(tmp.create(|dst| {
                ffi::object_get_material(dst, closest_obj, pos, (&raw mut hit_tri).cast::<u8>());
            })))
        }
    }
}

// SceneGraph::GetSweptSphereCollisionCharacters
pub(crate) unsafe extern "C" fn scene_graph_get_swept_sphere_collision_characters(
    this: Ptr,
    pos: Ptr,
    pos2: Ptr,
    radius: f32,
    as_col: Ptr,
) {
    unsafe {
        let end_storage = std::pin::pin!(Storage::<12>::new(None));
        let end = end_storage.create(|dst| {
            copy_bytes(pos2, dst, 12);
        });
        {
            let range1: Ptr = this.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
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
                    let movement_object: Ptr = view::cursor(begin1);
                    {
                        let mo: Ptr = *movement_object.cast::<Ptr>();
                        ffi::skeleton_get_swept_sphere_collision_character(
                            ffi::rigged_object_skeleton(ffi::movement_object_rigged_object(mo)),
                            pos,
                            end,
                            radius,
                            as_col,
                        );
                        view::Components::<3>::load(as_col.add(SPHERE_COLLISION_POSITION))
                            .store(end);
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// SceneGraph::CheckRayCollisionCharacters
pub(crate) unsafe extern "C" fn scene_graph_check_ray_collision_characters(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    point: Ptr,
    normal: Ptr,
    bone: Ptr,
) -> i32 {
    unsafe {
        let new_end_storage = std::pin::pin!(Storage::<12>::new(None));
        let new_end = new_end_storage.create(|dst| {
            copy_bytes(end, dst, 12);
        });
        let temp_point_storage = std::pin::pin!(Storage::<12>::new(None));
        let temp_point = temp_point_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let temp_normal_storage = std::pin::pin!(Storage::<12>::new(None));
        let temp_normal = temp_normal_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let mut char_id: i32 = 1i32.wrapping_neg();
        {
            let range1: Ptr = this.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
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
                    let movement_object: Ptr = view::cursor(begin1);
                    {
                        let mo: Ptr = *movement_object.cast::<Ptr>();
                        let bone_col: Ptr = ffi::skeleton_check_ray_collision(
                            ffi::rigged_object_skeleton(ffi::movement_object_rigged_object(mo)),
                            start,
                            new_end,
                            temp_point,
                            temp_normal,
                        );
                        if bone_col != NULL {
                            if !point.is_null() {
                                view::Components::<3>::load(temp_point).store(point);
                            }
                            if !normal.is_null() {
                                view::Components::<3>::load(temp_normal).store(normal);
                            }
                            if !bone.is_null() {
                                let bullet_obj: Ptr =
                                    ffi::bt_collision_object_get_user_pointer(bone_col);
                                if !bullet_obj.is_null() {
                                    let pb: Ptr =
                                        *bullet_obj.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>();
                                    if !pb.is_null() {
                                        *bone.cast::<i32>() =
                                            *pb.add(PHYSICS_BONE_BONE).cast::<i32>();
                                    }
                                }
                            }
                            view::Components::<3>::load(temp_point).store(new_end);
                            char_id = ffi::object_get_id(mo);
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        char_id
    }
}

// SceneGraph::SendMessageToAllObjects
pub(crate) unsafe extern "C" fn scene_graph_send_message_to_all_objects(
    this: Ptr,
    type_value: u32,
) {
    unsafe {
        // This is a simple loop instead of an iterator because sometimes this would crash as an iterator after
        // passing way past the end. Likely because objects_ is sometimes changed as a result of this call.
        // This solution means that most objects get called, some might not if they are first destroyed.
        // New objects will also be called assuming they are added last to the list.
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<8>(this.add(SCENE_GRAPH_OBJECTS)).len() {
                {
                    let obj: Ptr = *(view::elements::<8>(this.add(SCENE_GRAPH_OBJECTS))
                        .get(i as u64))
                    .cast::<Ptr>();
                    if !obj.is_null() {
                        ffi::object_receive_object_message(obj, type_value);
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"scene.cpp", 1715)
                                .bytes(b"One of the objects is NULL when trying to SendMessageToAllObjects.")
                                .newline();
                        }
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
    }
}

// SceneGraph::SendScriptMessageToAllObjects
pub(crate) unsafe extern "C" fn scene_graph_send_script_message_to_all_objects(
    this: Ptr,
    msg: Ptr,
) {
    unsafe {
        // For consistency, I'm going to also make this a simple loop in case the same iterator problems affect
        // This function as well.
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<8>(this.add(SCENE_GRAPH_OBJECTS)).len() {
                {
                    let obj: Ptr = *(view::elements::<8>(this.add(SCENE_GRAPH_OBJECTS))
                        .get(i as u64))
                    .cast::<Ptr>();
                    if !obj.is_null() {
                        ffi::object_receive_object_message_3(obj, SCRIPT, msg);
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"scene.cpp", 1728)
                                .bytes(b"One of the objects is NULL when trying to SendScriptMessageToAllObjects.")
                                .newline();
                        }
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
    }
}

// SceneGraph::GetControlledMovementObjects
pub(crate) unsafe extern "C" fn scene_graph_get_controlled_movement_objects(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        let controlled_objects_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
        let controlled_objects = controlled_objects_storage.create(|dst| {
            ffi::init_vector_18(dst);
        });
        {
            let range1: Ptr = this.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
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
                    let obj: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        let mut mo: Ptr = obj;
                        if *mo.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>() {
                            ffi::vector_push_back_12(
                                controlled_objects,
                                (&raw mut mo).cast::<u8>(),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::init_vector_19(output, controlled_objects);
        output
    }
}

// SceneGraph::GetControllableMovementObjects
pub(crate) unsafe extern "C" fn scene_graph_get_controllable_movement_objects(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        let controllable_objects_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
        let controllable_objects = controllable_objects_storage.create(|dst| {
            ffi::init_vector_18(dst);
        });
        {
            let range1: Ptr = this.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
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
                    let obj: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        let mut mo: Ptr = obj;
                        if *mo.add(MOVEMENT_OBJECT_IS_PLAYER).cast::<bool>() {
                            ffi::vector_push_back_12(
                                controllable_objects,
                                (&raw mut mo).cast::<u8>(),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::init_vector_19(output, controllable_objects);
        output
    }
}

// orient2d

// Adapted from https://fgiesen.wordpress.com/2013/02/08/triangle-rasterization-in-practice/

// SceneGraph::DrawDepthMap
pub(crate) unsafe extern "C" fn scene_graph_draw_depth_map(
    this: Ptr,
    proj_view_matrix: Ptr,
    cull_planes: Ptr,
    num_cull_planes: i32,
    depth_type: u32,
    scene_draw_type: u32,
) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_scene_graph_draw_depth_map().cast::<bool>() {
            return;
        }
        let mut object_draw_type: u32 = K_UNKNOWN;
        if (depth_type as i32) == (K_DEPTH_PRE_PASS as i32) {
            object_draw_type = K_DRAW_DEPTH_ONLY;
        } else {
            if (depth_type as i32) == (K_DEPTH_SHADOW as i32) {
                object_draw_type = K_DRAW_DEPTH_NO_AA;
            } else {
                if (depth_type as i32) == (K_DEPTH_ALL_SHADOW_CASCADES as i32) {
                    object_draw_type = K_DRAW_ALL_SHADOW_CASCADES;
                }
            }
        }
        ffi::update_shader_suffix(this, object_draw_type);
        {
            static ONCE_VISIBLE_OBJECTS_COPY: OnceValue<24> =
                OnceValue::new(Some(ffi::drop_vector_5));
            let visible_objects_copy = ONCE_VISIBLE_OBJECTS_COPY.get(|dst| {
                ffi::init_vector_3(dst);
            });
            ffi::vector_assign(visible_objects_copy, this.add(SCENE_GRAPH_VISIBLE_OBJECTS));
            let _p1790 = crate::graphics::frame_timers::zone(c"Draw dynamic objects");
            if (scene_draw_type as i32) == (K_STATIC_AND_DYNAMIC as i32) {
                {
                    let range2: Ptr = visible_objects_copy;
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
                            let it: Ptr = view::cursor(begin2);
                            {
                                let obj: Ptr = *it.cast::<Ptr>();
                                if (*obj.add(OBJECT_ENABLED).cast::<bool>()
                                    && ((ffi::object_get_type(obj) as i32)
                                        != (DECAL_OBJECT as i32)))
                                    && ((ffi::object_get_type(obj) as i32) != (ENV_OBJECT as i32))
                                {
                                    ffi::object_draw_depth_map(
                                        obj,
                                        proj_view_matrix,
                                        cull_planes,
                                        num_cull_planes,
                                        object_draw_type,
                                    );
                                }
                            }
                        }
                        view::advance_cursor(begin2, 8);
                    }
                }
            } else {
                {
                    let range2_2: Ptr = visible_objects_copy;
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
                            let it_2: Ptr = view::cursor(begin2_2);
                            {
                                let obj_2: Ptr = *it_2.cast::<Ptr>();
                                if *obj_2.add(OBJECT_ENABLED).cast::<bool>()
                                    && ((ffi::object_get_type(obj_2) as i32)
                                        == (TERRAIN_TYPE as i32))
                                {
                                    ffi::object_draw_depth_map(
                                        obj_2,
                                        proj_view_matrix,
                                        cull_planes,
                                        num_cull_planes,
                                        object_draw_type,
                                    );
                                }
                            }
                        }
                        view::advance_cursor(begin2_2, 8);
                    }
                }
            }
        }
        if !*ffi::global_k_use_shadow_cache().cast::<bool>() {
            meshes::depth(
                this,
                cull_planes,
                num_cull_planes,
                proj_view_matrix,
                object_draw_type,
            );
        }
    }
}

// SceneGraph::GetAndReserveID
pub(crate) unsafe extern "C" fn scene_graph_get_and_reserve_id(this: Ptr) -> i32 {
    unsafe {
        let _curr_id: i32 = 0i32;
        let _last_id: i32 = 1i32.wrapping_neg();
        let mut free_id: i32 = 1i32.wrapping_neg();
        {
            let mut i: u32 = 0i32 as u32;
            'cycle_1: while (i as u64)
                < view::elements::<8>(this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP)).len()
            {
                {
                    if *(view::elements::<8>(this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP))
                        .get(i as u64))
                    .cast::<Ptr>()
                        == NULL
                    {
                        free_id = i as i32;
                        break 'cycle_1;
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        if free_id == 1i32.wrapping_neg() {
            free_id = view::elements::<8>(this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP)).len() as i32;
        }
        ffi::set_id_to_object_map_value(this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP), free_id, NULL);
        free_id
    }
}

// SceneGraph::LinkUpdateObject
pub(crate) unsafe extern "C" fn scene_graph_link_update_object(this: Ptr, obj: Ptr) -> i32 {
    unsafe {
        if *this.add(SCENE_GRAPH_NUM_UPDATE_OBJECTS).cast::<i32>() < 1024i32 {
            let id: i32 = {
                let place = this.add(SCENE_GRAPH_NUM_UPDATE_OBJECTS);
                let previous = *place.cast::<i32>();
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                previous
            };
            *(array_element::<8>(this.add(SCENE_GRAPH_UPDATE_OBJECTS), id as isize))
                .cast::<Ptr>() = obj;
            id
        } else {
            ffi::fatal_error(c_text(c"Error"), c_text(c"Too many update objects"));
            1i32.wrapping_neg()
        }
    }
}

// SceneGraph::UnlinkUpdateObject
pub(crate) unsafe extern "C" fn scene_graph_unlink_update_object(this: Ptr, obj: Ptr, entry: i32) {
    unsafe {
        loop {
            {
                'cycle_2: while !(*(array_element::<8>(
                    this.add(SCENE_GRAPH_UPDATE_OBJECTS),
                    entry as isize,
                ))
                .cast::<Ptr>()
                    == obj)
                {
                    'body_2: {
                        static ONCE_SDL_ASSERT_DATA: OnceValue<48> = OnceValue::new(None);
                        let sdl_assert_data = ONCE_SDL_ASSERT_DATA.get(|dst| {
                            {
                                zero_bytes(dst, 48);
                                *dst.add(SDL_ASSERT_DATA_ALWAYS_IGNORE).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_TRIGGER_COUNT).cast::<u32>() = 0i32 as u32;
                                *dst.add(SDL_ASSERT_DATA_CONDITION).cast::<Ptr>() =
                                    c_text(c"update_objects_[entry] == obj");
                                *dst.add(SDL_ASSERT_DATA_FILENAME).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_LINENUM).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_FUNCTION).cast::<Ptr>() = NULL;
                                *dst.add(SDL_ASSERT_DATA_NEXT).cast::<Ptr>() = NULL;
                            };
                        });
                        let sdl_assert_state: u32 = ffi::sdl_report_assertion(
                            sdl_assert_data,
                            c_text(c"UnlinkUpdateObject"),
                            c_text(c"overgrowth/game/scene.cpp"),
                            1918i32,
                        );
                        if (sdl_assert_state as i32) == (SDL_ASSERTION_RETRY as i32) {
                            break 'body_2;
                        } else {
                            if (sdl_assert_state as i32) == (SDL_ASSERTION_BREAK as i32) {
                                ffi::builtin_debugtrap();
                            }
                        }
                        break 'cycle_2;
                    }
                }
            }
            if !false {
                break;
            }
        }
        if entry != (*this.add(SCENE_GRAPH_NUM_UPDATE_OBJECTS).cast::<i32>()).wrapping_sub(1i32) {
            *(array_element::<8>(this.add(SCENE_GRAPH_UPDATE_OBJECTS), entry as isize))
                .cast::<Ptr>() = *(array_element::<8>(
                this.add(SCENE_GRAPH_UPDATE_OBJECTS),
                (*this.add(SCENE_GRAPH_NUM_UPDATE_OBJECTS).cast::<i32>()).wrapping_sub(1i32)
                    as isize,
            ))
            .cast::<Ptr>();
            *((*(array_element::<8>(this.add(SCENE_GRAPH_UPDATE_OBJECTS), entry as isize))
                .cast::<Ptr>())
            .add(OBJECT_UPDATE_LIST_ENTRY))
            .cast::<i32>() = entry;
        }
        {
            let place = this.add(SCENE_GRAPH_NUM_UPDATE_OBJECTS);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
        };
    }
}

// SceneGraph::Dispose
pub(crate) unsafe extern "C" fn scene_graph_dispose(this: Ptr) {
    roster::clear(this);
    unsafe {
        {
            let range1: Ptr = this.add(SCENE_GRAPH_OBJECTS);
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
                    let object: Ptr = view::cursor(begin1);
                    {
                        ffi::object_dispose(*object.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        {
            let range1_2: Ptr = this.add(SCENE_GRAPH_OBJECTS);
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
                    let object_2: Ptr = view::cursor(begin1_2);
                    {
                        ffi::delete_object(*object_2.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1_2, 8);
            }
        }
        effects::clear(this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP));
        ffi::vector_clear_4(this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP));
        if !(*this.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>()).is_null() {
            ffi::bullet_world_dispose(*this.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>());
            ffi::delete_bullet_world(*this.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>());
            *this.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>() = NULL;
        }
        if !(*this.add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD).cast::<Ptr>()).is_null() {
            ffi::bullet_world_dispose(*this.add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD).cast::<Ptr>());
            ffi::delete_bullet_world(*this.add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD).cast::<Ptr>());
            *this.add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD).cast::<Ptr>() = NULL;
        }
        if !(*this.add(SCENE_GRAPH_PLANT_BULLET_WORLD).cast::<Ptr>()).is_null() {
            ffi::bullet_world_dispose(*this.add(SCENE_GRAPH_PLANT_BULLET_WORLD).cast::<Ptr>());
            ffi::delete_bullet_world(*this.add(SCENE_GRAPH_PLANT_BULLET_WORLD).cast::<Ptr>());
            *this.add(SCENE_GRAPH_PLANT_BULLET_WORLD).cast::<Ptr>() = NULL;
        }
        if !(*this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>()).is_null() {
            ffi::delete_nav_mesh(*this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>());
            *this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>() = NULL;
            ffi::nav_mesh_renderer_load_nav_mesh(
                this.add(SCENE_GRAPH_NAV_MESH_RENDERER),
                *this.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>(),
            );
        }
        ffi::delete_particle_system(*this.add(SCENE_GRAPH_PARTICLE_SYSTEM).cast::<Ptr>());
        *this.add(SCENE_GRAPH_PARTICLE_SYSTEM).cast::<Ptr>() = NULL;
        ffi::light_probe_collection_dispose(this.add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION));
        ffi::dynamic_light_collection_dispose(this.add(SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION));
        ffi::level_dispose(*this.add(SCENE_GRAPH_LEVEL).cast::<Ptr>());
        ffi::delete_level(*this.add(SCENE_GRAPH_LEVEL).cast::<Ptr>());
        *this.add(SCENE_GRAPH_LEVEL).cast::<Ptr>() = NULL;
        ffi::delete_map_editor(*this.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>());
        *this.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>() = NULL;
        ffi::sky_dispose(*this.add(SCENE_GRAPH_SKY).cast::<Ptr>());
        ffi::delete_sky(*this.add(SCENE_GRAPH_SKY).cast::<Ptr>());
        *this.add(SCENE_GRAPH_SKY).cast::<Ptr>() = NULL;
        ffi::flares_cleanup_flares(this.add(SCENE_GRAPH_FLARES));
        ffi::decal_textures_clear(ffi::decal_textures_instance());
    }
}

// SceneGraph::SetNavMeshVisible
pub(crate) unsafe extern "C" fn scene_graph_set_nav_mesh_visible(this: Ptr, v: bool) {
    unsafe {
        ffi::nav_mesh_renderer_set_nav_mesh_visible(this.add(SCENE_GRAPH_NAV_MESH_RENDERER), v);
    }
}

// SceneGraph::SetCollisionNavMeshVisible
pub(crate) unsafe extern "C" fn scene_graph_set_collision_nav_mesh_visible(this: Ptr, v: bool) {
    unsafe {
        ffi::nav_mesh_renderer_set_collision_mesh_visible(
            this.add(SCENE_GRAPH_NAV_MESH_RENDERER),
            v,
        );
    }
}

// SceneGraph::IsNavMeshVisible
pub(crate) unsafe extern "C" fn scene_graph_is_nav_mesh_visible(this: Ptr) -> bool {
    unsafe { ffi::nav_mesh_renderer_is_nav_mesh_visible(this.add(SCENE_GRAPH_NAV_MESH_RENDERER)) }
}

// SceneGraph::IsCollisionNavMeshVisible
pub(crate) unsafe extern "C" fn scene_graph_is_collision_nav_mesh_visible(this: Ptr) -> bool {
    unsafe {
        ffi::nav_mesh_renderer_is_collision_mesh_visible(this.add(SCENE_GRAPH_NAV_MESH_RENDERER))
    }
}

// SceneGraph::AddDynamicDecal
pub(crate) unsafe extern "C" fn scene_graph_add_dynamic_decal(this: Ptr, mut decal: Ptr) -> bool {
    unsafe {
        if ffi::deque_size(this.add(SCENE_GRAPH_DYNAMIC_DECALS)) >= (1000u32 as u64) {
            let obj: Ptr = *(ffi::deque_front(this.add(SCENE_GRAPH_DYNAMIC_DECALS))).cast::<Ptr>();
            ffi::object_set_parent(obj, NULL);
            ffi::scene_graph_unlink_object(this, obj);
            ffi::decal_object_dispose(obj);
            ffi::delete_decal_object(obj);
        }
        // make sure we don't clump too many decals into one place
        let my_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let my_pos = my_pos_storage.create(|dst| {
            copy_bytes(ffi::object_get_translation(decal), dst, 12);
        });
        // find nearest decal which is same type
        // c++11 auto would be really helpful here
        let mut nearest_dist_sq: f32 = 3.402_823_5E38_f32;
        let mut nearest_obj: Ptr = NULL;
        let e_storage = std::pin::pin!(Storage::<32>::new(None));
        let e = e_storage.create(|dst| {
            ffi::deque_end(dst, this.add(SCENE_GRAPH_DYNAMIC_DECALS));
        });
        {
            let it_storage = std::pin::pin!(Storage::<32>::new(None));
            let it = it_storage.create(|dst| {
                ffi::deque_begin(dst, this.add(SCENE_GRAPH_DYNAMIC_DECALS));
            });
            while ffi::std_different_3(it, e) {
                'body_1: {
                    let obj_2: Ptr = *ffi::deque_iterator_star(it).cast::<Ptr>();
                    if !(obj_2 != NULL) {
                        {
                            crate::logging::Line::new(FATAL, b"__", b"scene.cpp", 2006)
                                .bytes(b"Failed assert \x22obj != NULL\x22")
                                .newline();
                        }
                    }
                    if ffi::std_different_5(
                        (ffi::asset_ref_get_3(obj_2.add(DECAL_OBJECT_DECAL_FILE_REF)))
                            .add(DECAL_FILE_COLOR_MAP),
                        c_text(c"Data/Textures/bloodsplat_c.tga"),
                    ) || ffi::std_different(
                        obj_2.add(OBJECT_OBJ_FILE),
                        decal.add(OBJECT_OBJ_FILE),
                    ) {
                        // not the same kind of decal, don't consider
                        break 'body_1;
                    }
                    let other_pos_storage = std::pin::pin!(Storage::<12>::new(None));
                    let other_pos = other_pos_storage.create(|dst| {
                        copy_bytes(ffi::object_get_translation(obj_2), dst, 12);
                    });
                    let dist_sq: f32 = {
                        let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_2.create(|dst| {
                            view::Components::<3>::load(my_pos)
                                .sub(view::Components::<3>::load(other_pos))
                                .store(dst);
                        }))
                        .length_squared()
                    };
                    if dist_sq < nearest_dist_sq {
                        nearest_dist_sq = dist_sq;
                        nearest_obj = obj_2;
                    }
                }
                ffi::deque_iterator_next(it);
            }
        }
        let scale_storage = std::pin::pin!(Storage::<12>::new(None));
        let scale = scale_storage.create(|dst| {
            copy_bytes(ffi::object_get_scale(decal), dst, 12);
        });
        let my_radius: f32 = crate::math::scalar::minimum::<f32>(
            (scale.wrapping_add(0)).cast::<f32>().read(),
            crate::math::scalar::minimum::<f32>(
                (scale.wrapping_add(4)).cast::<f32>().read(),
                (scale.wrapping_add(8)).cast::<f32>().read(),
            ),
        );
        let my_radius_sq: f32 = my_radius * my_radius;
        let mut other_radius_sq: f32 = 0.0f32;
        if !nearest_obj.is_null() {
            view::Components::<3>::load(ffi::object_get_scale(nearest_obj)).store(scale);
            let other_radius: f32 = crate::math::scalar::minimum::<f32>(
                (scale.wrapping_add(0)).cast::<f32>().read(),
                crate::math::scalar::minimum::<f32>(
                    (scale.wrapping_add(4)).cast::<f32>().read(),
                    (scale.wrapping_add(8)).cast::<f32>().read(),
                ),
            );
            other_radius_sq = other_radius * other_radius;
        }
        if (nearest_dist_sq > my_radius_sq) && (nearest_dist_sq > other_radius_sq) {
            let id = effects::next(this.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP), effects::FIRST);
            ffi::object_set_id(decal, id);
            if ffi::actors_editor_add_entity(this, decal, NULL, false) {
                ffi::deque_push_back(
                    this.add(SCENE_GRAPH_DYNAMIC_DECALS),
                    (&raw mut decal).cast::<u8>(),
                );
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"scene.cpp", 2033)
                        .bytes(b"Failed to add dynamic decal to scenegraph")
                        .newline();
                }
                return false;
            }
        } else {
            let cur_scale_storage = std::pin::pin!(Storage::<12>::new(None));
            let cur_scale = cur_scale_storage.create(|dst| {
                copy_bytes(ffi::object_get_scale(nearest_obj), dst, 12);
            });
            let add_scale_storage = std::pin::pin!(Storage::<12>::new(None));
            let add_scale = add_scale_storage.create(|dst| {
                copy_bytes(ffi::object_get_scale(decal), dst, 12);
            });
            let cur_volume: f32 = *(cur_scale.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                * *(cur_scale.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>();
            let mut add_volume: f32 = *(add_scale.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>()
                * *(add_scale.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>();
            if *(cur_scale.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                < *(cur_scale.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
            {
                let square_vol: f32 = *(cur_scale.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                    .cast::<f32>()
                    * *(cur_scale.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>();
                if (cur_volume + add_volume) > square_vol {
                    *(cur_scale.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>() =
                        *(cur_scale.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>();
                    add_volume = add_volume + (cur_volume - square_vol);
                } else {
                    {
                        let place = cur_scale.wrapping_offset((0i32 as isize).wrapping_mul(4));
                        *place.cast::<f32>() =
                            *place.cast::<f32>() * ((cur_volume + add_volume) / cur_volume);
                    };
                    add_volume = 0.0f32;
                }
            } else {
                if *(cur_scale.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                    > *(cur_scale.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                {
                    let square_vol_2: f32 =
                        *(cur_scale.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                            * *(cur_scale.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                .cast::<f32>();
                    if (cur_volume + add_volume) > square_vol_2 {
                        *(cur_scale.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                            .cast::<f32>() = *(cur_scale
                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>();
                        add_volume = add_volume + (cur_volume - square_vol_2);
                    } else {
                        {
                            let place = cur_scale.wrapping_offset((1i32 as isize).wrapping_mul(4));
                            *place.cast::<f32>() =
                                *place.cast::<f32>() * ((cur_volume + add_volume) / cur_volume);
                        };
                        add_volume = 0.0f32;
                    }
                }
            }
            let increase: f32 = (cur_volume + add_volume) / cur_volume;
            {
                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                ffi::object_set_scale(
                    nearest_obj,
                    tmp_4.create(|dst| {
                        ffi::star(dst, ffi::object_get_scale(nearest_obj), increase);
                    }),
                );
            }
            // on top of existing, don't add
            return false;
        }
        true
    }
}

// (anonymous namespace)::LogInvalidClusterBounds
pub(crate) unsafe extern "C" fn anonymous_namespace_log_invalid_cluster_bounds(
    result_2: i32,
    source: Ptr,
    context: Ptr,
) {
    unsafe {
        let category: i32 = if result_2 == INVALID_WORLD {
            0i32
        } else {
            if result_2 == INVALID_VIEW {
                1i32
            } else {
                if result_2 == INVALID_PROJECTION {
                    2i32
                } else {
                    3i32
                }
            }
        };
        static ONCE_LIMITS: OnceValue<64> = OnceValue::new(None);
        let limits = ONCE_LIMITS.get(|dst| {
            ffi::init_array(dst);
        });
        let limit: Ptr = limits.wrapping_add(((category as u64) as usize).wrapping_mul(16));
        let now = crate::wall::now();
        if now < *limit.cast() {
            {
                let place = limit.add(8);
                *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
            };
            return;
        }
        *limit.cast() = now.after_second();
        let stage: Ptr = if category == 0i32 {
            c_text(c"world transform")
        } else {
            if category == 1i32 {
                c_text(c"view bounds")
            } else {
                if category == 2i32 {
                    c_text(c"projection/w")
                } else {
                    c_text(c"cluster grid")
                }
            }
        };
        {
            let tmp_5 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            crate::logging::Line::new(WARNING, b"__", b"scene.cpp", 2102)
                .bytes(b"Skipping invalid clustered ")
                .c_string(context)
                .bytes(b" at ")
                .c_string(stage)
                .bytes(b"; source=")
                .number(
                    (if !source.is_null() {
                        tmp_5.put(ffi::object_get_id(source))
                    } else {
                        tmp_6.put(1i32.wrapping_neg())
                    })
                    .cast::<i32>()
                    .read(),
                )
                .bytes(b"; path=")
                .text(if !source.is_null() {
                    tmp_7.create(|dst| {
                        ffi::init_basic_string_3(dst, source.add(OBJECT_OBJ_FILE));
                    })
                } else {
                    tmp_8.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"<camera>"));
                    })
                })
                .bytes(b"; camera=")
                .number((ffi::active_cameras_get_id()) as i32)
                .bytes(b"; suppressed=")
                .number((limit.add(8)).cast::<u32>().read())
                .newline();
        }
        *limit.add(8).cast::<u32>() = 0i32 as u32;
    }
}

// SceneGraph::BindDecals
pub(crate) unsafe extern "C" fn scene_graph_bind_decals(_this: Ptr, the_shader: i32) {
    unsafe {
        let textures: Ptr = ffi::textures_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let cluster_block_index: i32 =
            ffi::shaders_get_ubo_bind_index(shaders, the_shader, c_text(c"ClusterInfo"));
        if cluster_block_index == (4294967295u32 as i32) {
            // no decals in this shader, skip the whole thing
            return;
        }
        // Pass in number of intersecting decals for each instance
        // For each instance of envobject
        // Pass in indices of each decal
        let decal_color_texture_ref_storage =
            std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
        let decal_color_texture_ref = decal_color_texture_ref_storage.create(|dst| {
            ffi::init_texture_ref(dst);
        });
        // Disabling normal texture as we've reached the texture limit.
        let decal_normal_texture_ref_storage =
            std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
        let decal_normal_texture_ref = decal_normal_texture_ref_storage.create(|dst| {
            ffi::init_texture_ref(dst);
        });
        ffi::texture_ref_assign(
            decal_color_texture_ref,
            (*ffi::decal_textures_instance()
                .add(DECAL_TEXTURES_COLORATLAS)
                .cast::<Ptr>())
            .add(TEXTURE_ATLAS_ATLAS_TEXTURE),
        );
        if ffi::texture_ref_valid(decal_color_texture_ref) {
            ffi::textures_bind_texture_2(textures, decal_color_texture_ref, 10i32);
            {
                let tmp = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int_2(
                    shaders,
                    ffi::shaders_get_tex_uniform(shaders, 10i32),
                    tmp.put(10i32),
                );
            }
        }
        if crate::internal::config::lookup::boolean("decal_normals") {
            ffi::texture_ref_assign(
                decal_normal_texture_ref,
                (*ffi::decal_textures_instance()
                    .add(DECAL_TEXTURES_NORMALATLAS)
                    .cast::<Ptr>())
                .add(TEXTURE_ATLAS_ATLAS_TEXTURE),
            );
            if ffi::texture_ref_valid(decal_normal_texture_ref) {
                ffi::textures_bind_texture_2(textures, decal_normal_texture_ref, 9i32);
                {
                    let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int_2(
                        shaders,
                        ffi::shaders_get_tex_uniform(shaders, 9i32),
                        tmp_3.put(9i32),
                    );
                }
            }
        }
    }
}

// SceneGraph::BindLights
pub(crate) unsafe extern "C" fn scene_graph_bind_lights(this: Ptr, the_shader: i32) {
    unsafe {
        let textures: Ptr = ffi::textures_instance();
        let shaders: Ptr = ffi::shaders_instance();
        if ffi::raytrace_mask_ready() {
            // The single-view depth prepass covers scene_dims even when decal clusters are disabled.
            let lighting_storage = std::pin::pin!(Storage::<8>::new(None));
            let lighting = lighting_storage.put(ffi::raytrace_lighting_size());
            let scene: Ptr = ffi::graphics_instance().add(GRAPHICS_SCENE_DIMS);
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::shaders_set_uniform_vec2(
                    shaders,
                    tmp.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"rt_lighting_scale"));
                    }),
                    tmp_2.create(|dst| {
                        (view::Components::<2>([
                            ((*ffi::ivec2_at(lighting, 0i32).cast::<i32>() as f32)
                                / (*scene.cast::<i32>() as f32)),
                            ((*ffi::ivec2_at(lighting, 1i32).cast::<i32>() as f32)
                                / (*scene.wrapping_add(4).cast::<i32>() as f32)),
                        ]))
                        .store(dst);
                    }),
                );
            }
        }
        let cluster_block_index: i32 =
            ffi::shaders_get_ubo_bind_index(shaders, the_shader, c_text(c"ClusterInfo"));
        if cluster_block_index == (4294967295u32 as i32) {
            // no decals in this shader, skip the whole thing
            return;
        }
        // Set up cluster parameters UBO
        {
            let block_size: i32 =
                ffi::shaders_return_shader_block_size(shaders, cluster_block_index, the_shader);
            if !(block_size < 16384i32) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"scene.cpp", 2717)
                        .bytes(b"Failed assert: \x22block_size(value: ")
                        .number((block_size) as i32)
                        .bytes(b")")
                        .bytes(b" < ")
                        .bytes(b"16384")
                        .bytes(b"(value:")
                        .number((16384i32) as i32)
                        .bytes(b")\x22")
                        .newline();
                }
            }
            if !((block_size as u64) == 128u64) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"scene.cpp", 2718)
                        .bytes(b"Failed assert: \x22block_size(value: ")
                        .number((block_size) as i32)
                        .bytes(b")")
                        .bytes(b" == ")
                        .bytes(b"sizeof(ShaderClusterInfo)")
                        .bytes(b"(value:")
                        .number((128u64) as u64)
                        .bytes(b")\x22")
                        .newline();
                }
            }
            if *ffi::global_uniform_ring_buffer()
                .add(UNIFORM_RING_BUFFER_GL_ID)
                .cast::<i32>()
                != 1i32.wrapping_neg()
            {
                if !(ffi::uniform_ring_buffer_filled_this_frame(ffi::global_uniform_ring_buffer()))
                {
                    // frame ring keeps a write for its own frame only
                    ffi::uniform_ring_buffer_fill(
                        ffi::global_uniform_ring_buffer(),
                        128u64 as i32,
                        ffi::global_last_cluster_info(),
                    );
                }
                ffi::graphics_bind_uniform_ring(
                    ffi::graphics_instance(),
                    1i32,
                    ffi::global_uniform_ring_buffer(),
                );
            }
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_int_2(
                shaders,
                ffi::shaders_get_tex_uniform(shaders, 15i32),
                tmp_7.put(15i32),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_int_2(
                shaders,
                ffi::shaders_get_tex_uniform(shaders, 13i32),
                tmp_8.put(13i32),
            );
        }
        ffi::textures_bind_texture_2(textures, this.add(SCENE_GRAPH_DECAL_DATA_TEXTURE), 15i32);
        ffi::textures_bind_texture_2(textures, this.add(SCENE_GRAPH_DECAL_CLUSTER_TEXTURE), 13i32);
    }
}

// ColorFromString
pub(crate) unsafe extern "C" fn color_from_string(str_value: Ptr) -> crate::view::Components<3> {
    unsafe {
        let mut char_ptr: Ptr = str_value;
        let mut color_id: i32 = 0i32;
        let mut val: i32 = 0i32;
        let color_storage = std::pin::pin!(Storage::<12>::new(None));
        let color = color_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let mut char_val: i8 = 32i8;
        while (char_val as i32) != (0i8 as i32) {
            char_val = *char_ptr.cast::<i8>();
            if ((char_val as i32) >= (48i8 as i32)) && ((char_val as i32) <= (57i8 as i32)) {
                val = val.wrapping_mul(10i32);
                val = val.wrapping_add((char_val as i32).wrapping_sub(48i8 as i32));
            } else {
                if ((char_val as i32) == (44i8 as i32)) || ((char_val as i32) == (0i8 as i32)) {
                    *(color.wrapping_offset((color_id as isize).wrapping_mul(4))).cast::<f32>() =
                        (val as f32) / 255.0f32;
                    color_id = color_id.wrapping_add(1i32);
                    val = 0i32;
                }
            }
            char_ptr = char_ptr.wrapping_offset(1i32 as isize);
        }
        crate::view::Components::<3>::load(color)
    }
}

// SceneGraph::ApplyScriptParams
pub(crate) unsafe extern "C" fn scene_graph_apply_script_params(scenegraph: Ptr, spm: Ptr) {
    unsafe {
        ffi::level_set_script_params(*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(), spm);
        {
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                iter_storage.create(|dst| {
                    ffi::map_find(
                        dst,
                        spm,
                        tmp.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"Sky Rotation"));
                        }),
                    );
                })
            };
            if {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_6(
                    iter,
                    tmp_2.create(|dst| {
                        ffi::map_end(dst, spm);
                    }),
                )
            } {
                let sp: Ptr = ffi::rb_tree_const_iterator_get_2(iter).add(PAIR_SECOND_3);
                let new_sky_rotation: f32 = ffi::script_param_get_float(sp);
                let sky: Ptr = *scenegraph.add(SCENE_GRAPH_SKY).cast::<Ptr>();
                if new_sky_rotation != *sky.add(SKY_SKY_ROTATION).cast::<f32>() {
                    *sky.add(SKY_SKY_ROTATION).cast::<f32>() = ffi::script_param_get_float(sp);
                    ffi::sky_lighting_changed(
                        sky,
                        *scenegraph.add(SCENE_GRAPH_TERRAIN_OBJECT).cast::<Ptr>() != NULL,
                    );
                }
            }
        }
        {
            let iter_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter_2 = {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                iter_2_storage.create(|dst| {
                    ffi::map_find(
                        dst,
                        spm,
                        tmp_3.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"Saturation"));
                        }),
                    );
                })
            };
            if {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_equal(
                    iter_2,
                    tmp_4.create(|dst| {
                        ffi::map_end(dst, spm);
                    }),
                )
            } {
                {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::script_params_as_add_float(
                        ffi::level_script_params(*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()),
                        tmp_5.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"Saturation"));
                        }),
                        1.0f32,
                    );
                }
            }
        }
        {
            let iter_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter_3 = {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                iter_3_storage.create(|dst| {
                    ffi::map_find(
                        dst,
                        spm,
                        tmp_6.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"Sky Tint"));
                        }),
                    );
                })
            };
            let iter2_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter2 = {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                iter2_storage.create(|dst| {
                    ffi::map_find(
                        dst,
                        spm,
                        tmp_7.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"Sky Brightness"));
                        }),
                    );
                })
            };
            if {
                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_6(
                    iter_3,
                    tmp_8.create(|dst| {
                        ffi::map_end(dst, spm);
                    }),
                ) && ffi::std_different_6(
                    iter2,
                    tmp_9.create(|dst| {
                        ffi::map_end(dst, spm);
                    }),
                )
            } {
                let sp_2: Ptr = ffi::rb_tree_const_iterator_get_2(iter_3).add(PAIR_SECOND_3);
                let new_sky_tint: Ptr = ffi::script_param_get_string(sp_2);
                let color_storage = std::pin::pin!(Storage::<12>::new(None));
                let color = color_storage.create(|dst| {
                    ffi::color_from_string(view::characters(new_sky_tint).first).store(dst);
                });
                {
                    let target = color;
                    view::Components::<3>::load(target)
                        .mul(view::Components::<3>::splat(ffi::script_param_get_float(
                            ffi::rb_tree_const_iterator_get_2(iter2).add(PAIR_SECOND_3),
                        )))
                        .store(target)
                };
                let sky_2: Ptr = *scenegraph.add(SCENE_GRAPH_SKY).cast::<Ptr>();
                if view::Components::<3>::load(color).0
                    != view::Components::<3>::load(sky_2.add(SKY_SKY_TINT)).0
                {
                    view::Components::<3>::load(color).store(sky_2.add(SKY_SKY_TINT));
                    view::Components::<3>::load(color).store(sky_2.add(SKY_SKY_BASE_TINT));
                    ffi::sky_lighting_changed(
                        sky_2,
                        *scenegraph.add(SCENE_GRAPH_TERRAIN_OBJECT).cast::<Ptr>() != NULL,
                    );
                }
            }
        }
        {
            let iter_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter_4 = {
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                iter_4_storage.create(|dst| {
                    ffi::map_find(
                        dst,
                        spm,
                        tmp_10.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"HDR White point"));
                        }),
                    );
                })
            };
            if {
                let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_6(
                    iter_4,
                    tmp_11.create(|dst| {
                        ffi::map_end(dst, spm);
                    }),
                )
            } {
                let sp_3: Ptr = ffi::rb_tree_const_iterator_get_2(iter_4).add(PAIR_SECOND_3);
                *ffi::graphics_instance()
                    .add(GRAPHICS_HDR_WHITE_POINT)
                    .cast::<f32>() = ffi::script_param_get_float(sp_3);
            }
        }
        {
            let iter_5_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter_5 = {
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                iter_5_storage.create(|dst| {
                    ffi::map_find(
                        dst,
                        spm,
                        tmp_12.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"HDR Black point"));
                        }),
                    );
                })
            };
            if {
                let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_6(
                    iter_5,
                    tmp_13.create(|dst| {
                        ffi::map_end(dst, spm);
                    }),
                )
            } {
                let sp_4: Ptr = ffi::rb_tree_const_iterator_get_2(iter_5).add(PAIR_SECOND_3);
                *ffi::graphics_instance()
                    .add(GRAPHICS_HDR_BLACK_POINT)
                    .cast::<f32>() = ffi::script_param_get_float(sp_4);
            }
        }
        {
            let iter_6_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter_6 = {
                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                iter_6_storage.create(|dst| {
                    ffi::map_find(
                        dst,
                        spm,
                        tmp_14.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"HDR Bloom multiplier"));
                        }),
                    );
                })
            };
            if {
                let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_6(
                    iter_6,
                    tmp_15.create(|dst| {
                        ffi::map_end(dst, spm);
                    }),
                )
            } {
                let sp_5: Ptr = ffi::rb_tree_const_iterator_get_2(iter_6).add(PAIR_SECOND_3);
                *ffi::graphics_instance()
                    .add(GRAPHICS_HDR_BLOOM_MULT)
                    .cast::<f32>() = ffi::script_param_get_float(sp_5);
            }
        }
        {
            let iter_7_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter_7 = {
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                iter_7_storage.create(|dst| {
                    ffi::map_find(
                        dst,
                        spm,
                        tmp_16.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"Fog amount"));
                        }),
                    );
                })
            };
            if {
                let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_6(
                    iter_7,
                    tmp_17.create(|dst| {
                        ffi::map_end(dst, spm);
                    }),
                )
            } {
                let sp_6: Ptr = ffi::rb_tree_const_iterator_get_2(iter_7).add(PAIR_SECOND_3);
                *scenegraph.add(SCENE_GRAPH_FOG_AMOUNT).cast::<f32>() =
                    ffi::script_param_get_float(sp_6);
                *scenegraph.add(SCENE_GRAPH_HAZE_MULT).cast::<f32>() = 8.0f32
                    * (crate::math::scalar::power(
                        10i32,
                        *scenegraph.add(SCENE_GRAPH_FOG_AMOUNT).cast::<f32>() - 5.0f32,
                    ) as f32);
            }
        }
    }
}

// SceneGraph::PrintCurrentObjects
pub(crate) unsafe extern "C" fn scene_graph_print_current_objects(this: Ptr) {
    unsafe {
        let objit_storage = std::pin::pin!(Storage::<8>::new(None));
        let objit = objit_storage.create(|dst| {
            view::set_pointer(
                dst,
                view::elements::<8>(this.add(SCENE_GRAPH_OBJECTS)).first,
            );
        });
        {
            crate::logging::Line::new(INFO, b"__", b"scene.cpp", 2852)
                .bytes(b"Listing current objects in scene")
                .newline();
        }
        while {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(objit)
                != view::cursor(tmp_3.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(this.add(SCENE_GRAPH_OBJECTS)).last);
                }))
        } {
            {
                {
                    crate::logging::Line::new(INFO, b"__", b"scene.cpp", 2854)
                        .detail(
                            crate::main::scenegraph::log_object,
                            *view::cursor(objit).cast::<Ptr>(),
                        )
                        .newline();
                }
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                tmp_2.create(|dst| {
                    ffi::normal_iterator_next(dst, objit, 0i32);
                });
            }
        }
    }
}

// SceneGraph::IsObjectSane
pub(crate) unsafe extern "C" fn scene_graph_is_object_sane(this: Ptr, obj: Ptr) -> bool {
    unsafe {
        if obj == NULL {
            return false;
        }
        {
            let range1: Ptr = this.add(SCENE_GRAPH_DESTRUCTION_SANITY);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((256i64 as isize) * 8);
            while begin1 != end1 {
                {
                    let i: Ptr = begin1;
                    {
                        if *i.cast::<Ptr>() == obj {
                            return false;
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 8);
            }
        }
        true
    }
}

// SceneGraph::GetDestroyedObjectInfo
pub(crate) unsafe extern "C" fn scene_graph_get_destroyed_object_info(
    this: Ptr,
    object_id: i32,
) -> Ptr {
    unsafe {
        if object_id >= 0i32 {
            {
                let mut i: u32 = 0i32 as u32;
                while (i as u64) < 128u64 {
                    {
                        if *(array_element::<4>(
                            this.add(SCENE_GRAPH_DESTRUCTION_MEMORY_IDS),
                            i as isize,
                        ))
                        .cast::<i32>()
                            == object_id
                        {
                            return array_element::<1>(
                                this.add(SCENE_GRAPH_DESTRUCTION_MEMORY_STRINGS),
                                (i as u64).wrapping_mul(128u64) as isize,
                            );
                        }
                    }
                    i = i.wrapping_add(1u32);
                }
            }
        }
        c_text(c"")
    }
}

// SceneGraph::DumpState
pub(crate) unsafe extern "C" fn scene_graph_dump_state(this: Ptr) {
    unsafe {
        let output_2_storage = std::pin::pin!(Storage::<512>::new(Some(ffi::drop_basic_ofstream)));
        let output_2 = output_2_storage.create(|dst| {
            ffi::init_basic_ofstream(dst);
        });
        let dump_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let dump_path = dump_path_storage.zeroed();
        ffi::get_scen_graph_dump_path(dump_path, 2048i32 as u64);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::my_ofstream_open(
                output_2,
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, dump_path);
                }),
            );
        }
        if ffi::basic_ofstream_is_open(output_2) {
            {
                crate::logging::Line::new(INFO, b"__", b"scene.cpp", 2901)
                    .bytes(b"Dumping all objects in scenegraph into ")
                    .c_string(dump_path)
                    .newline();
            }
            {
                let range2: Ptr = this.add(SCENE_GRAPH_OBJECTS);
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
                        let object: Ptr = view::cursor(begin2);
                        {
                            if ffi::basic_ios_good(ffi::cast_basic_ios(output_2)) {
                                {
                                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::basic_ostream_append_2(
                                        ffi::std_append_2(
                                            ffi::std_append(
                                                ffi::std_append(
                                                    ffi::std_append(
                                                        ffi::basic_ostream_append(
                                                            ffi::std_append(output_2, c_text(c"[")),
                                                            ffi::object_get_id(
                                                                *object.cast::<Ptr>(),
                                                            ),
                                                        ),
                                                        c_text(c"]: \x22"),
                                                    ),
                                                    ffi::c_string_from_entity_type(
                                                        ffi::object_get_type(*object.cast::<Ptr>()),
                                                    ),
                                                ),
                                                c_text(c"\x22 "),
                                            ),
                                            tmp_3.create(|dst| {
                                                ffi::object_get_name(dst, *object.cast::<Ptr>());
                                            }),
                                        ),
                                        ffi::pointer_std_endl(),
                                    );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"scene.cpp", 2908)
                    .bytes(b"Failed at opening ")
                    .c_string(dump_path)
                    .bytes(b" for dumping. ")
                    .newline();
            }
        }
    }
}

// SceneGraph::GetParticleShaderNames
pub(crate) unsafe extern "C" fn scene_graph_get_particle_shader_names(
    _this: Ptr,
    preload_shaders: Ptr,
) {
    unsafe {
        let p_storage = std::pin::pin!(Storage::<4108>::new(None));
        let p = p_storage.create(|dst| {
            ffi::find_file_path(
                dst,
                c_text(c"Data/shader_preload.xml"),
                K_DATA_PATHS as i32,
                true,
            );
        });
        if !ffi::path_is_valid(p) {
            {
                crate::logging::Line::new(WARNING, b"__", b"scene.cpp", 2915)
                    .bytes(b"Couldn't load ")
                    .c_string(ffi::path_get_original_path(p))
                    .newline();
            }
            return;
        }
        if !(ffi::check_file_access(ffi::path_get_full_path(p))) {
            {
                crate::logging::Line::new(WARNING, b"__", b"scene.cpp", 2920)
                    .bytes(b"Couldn't access ")
                    .c_string(ffi::path_get_full_path(p))
                    .newline();
            }
            return;
        }
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst);
        });
        if !(ffi::ti_xml_document_load_file(doc, ffi::path_get_full_path(p))) {
            {
                crate::logging::Line::new(ERROR, b"__", b"scene.cpp", 2926)
                    .bytes(b"Couldn't load ")
                    .c_string(ffi::path_get_full_path(p))
                    .bytes(b": ")
                    .c_string(ffi::ti_xml_document_error_desc(doc))
                    .bytes(b" on row ")
                    .number((ffi::ti_xml_document_error_row(doc)) as i32)
                    .newline();
            }
            return;
        }
        let mut root: Ptr = ffi::ti_xml_document_root_element(doc);
        if !root.is_null()
            && (ffi::strcmp(ffi::ti_xml_node_value(root), c_text(c"Shaders")) == 0i32)
        {
            root = ffi::ti_xml_node_first_child_element(root);
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"scene.cpp", 2934)
                    .c_string(ffi::path_get_full_path(p))
                    .bytes(b" root element null or not \x22Shaders\x22")
                    .newline();
            }
            return;
        }
        {
            let mut field: Ptr = root;
            while !field.is_null() {
                {
                    let field_value: Ptr = ffi::ti_xml_node_value(field);
                    if ffi::strcmp(field_value, c_text(c"Shader")) == 0i32 {
                        let attribute: Ptr = ffi::ti_xml_element_attribute(field, c_text(c"name"));
                        let suffix: Ptr = ffi::ti_xml_element_attribute(field, c_text(c"suffix"));
                        let optional: Ptr =
                            ffi::ti_xml_element_attribute(field, c_text(c"optional"));
                        let mut draw_type: i32 = 0i32;
                        if !suffix.is_null() {
                            draw_type = if ffi::strcmp(suffix, c_text(c"true")) == 0i32 {
                                K_FULL_DRAW_2 as i32
                            } else {
                                0i32
                            };
                        }
                        if !optional.is_null() {
                            if ffi::strcmp(optional, c_text(c"none")) == 0i32 {
                                draw_type = draw_type | (K_OPTIONAL_NONE as i32);
                            } else {
                                if ffi::strcmp(optional, c_text(c"geometry")) == 0i32 {
                                    draw_type = draw_type | (K_OPTIONAL_GEOMETRY as i32);
                                } else {
                                    if ffi::strcmp(optional, c_text(c"tessellation")) == 0i32 {
                                        draw_type = draw_type | (K_OPTIONAL_TESSELLATION as i32);
                                    }
                                }
                            }
                        }
                        if !attribute.is_null() {
                            {
                                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                *(ffi::map_at(
                                    preload_shaders,
                                    tmp_6.create(|dst| {
                                        ffi::init_basic_string_2(dst, attribute);
                                    }),
                                ))
                                .cast::<i32>() = draw_type;
                            }
                        } else {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"scene.cpp", 2963)
                                    .bytes(b"No name attribute found when parsing ")
                                    .c_string(ffi::path_get_full_path(p))
                                    .newline();
                            }
                        }
                    }
                }
                field = ffi::ti_xml_node_next_sibling_element(field);
            }
        }
    }
}

// SceneGraph::PreloadForDrawType
pub(crate) unsafe extern "C" fn scene_graph_preload_for_draw_type(
    this: Ptr,
    preload_shaders: Ptr,
    type_value: u32,
) {
    unsafe {
        let shaders: Ptr = ffi::shaders_instance();
        let mut draw_type: u32 = 0u32;
        {
            match type_value as i32 {
                key if key == (K_DRAW_DEPTH_ONLY_2 as i32) => {
                    draw_type = K_DRAW_DEPTH_ONLY;
                }
                key if key == (K_DRAW_ALL_SHADOW_CASCADES_2 as i32) => {
                    draw_type = K_DRAW_ALL_SHADOW_CASCADES;
                }
                key if key == (K_DRAW_DEPTH_NO_AA_2 as i32) => {
                    draw_type = K_DRAW_DEPTH_NO_AA;
                }
                key if key == (K_FULL_DRAW_2 as i32) => {
                    draw_type = K_FULL_DRAW;
                }
                key if key == (K_WIREFRAME_2 as i32) => {
                    draw_type = K_WIREFRAME;
                }
                key if key == (K_DECAL as i32) => {
                    draw_type = K_DECAL_2;
                }
                _ => {
                    return;
                }
            }
        }
        ffi::update_shader_suffix(this, draw_type);
        {
            let range1: Ptr = preload_shaders;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_2(dst, range1);
            });
            while ffi::std_different_7(begin1, end1) {
                {
                    let preload_shader: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        if (*preload_shader.add(PAIR_SECOND_4).cast::<i32>() & (type_value as i32))
                            != 0i32
                        {
                            let k_shader_str_size: i32 = 1024i32;
                            let buf_storage = std::pin::pin!(Storage::<1024>::new(None));
                            let buf = buf_storage.zeroed();
                            ffi::format_string_7(
                                buf,
                                k_shader_str_size,
                                c_text(c"%s %s"),
                                view::characters(preload_shader.add(PAIR_FIRST_2)).first,
                                *ffi::global_global_shader_suffix().cast::<Ptr>(),
                            );
                            let mut optional: u32 = K_NONE;
                            if (*preload_shader.add(PAIR_SECOND_4).cast::<i32>()
                                & (K_OPTIONAL_GEOMETRY as i32))
                                != 0i32
                            {
                                optional = K_GEOMETRY;
                            } else {
                                if (*preload_shader.add(PAIR_SECOND_4).cast::<i32>()
                                    & (K_OPTIONAL_TESSELLATION as i32))
                                    != 0i32
                                {
                                    optional = K_TESSELATION;
                                }
                            }
                            {
                                let tmp = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_create_program(
                                    shaders,
                                    ffi::shaders_return_program_2(
                                        shaders,
                                        tmp.create(|dst| {
                                            ffi::init_basic_string_2(dst, buf);
                                        }),
                                        optional,
                                    ),
                                );
                            }
                            // Overgrowth Online (TAA): what moves also as it draws with its motion
                            if (((type_value as i32) == (K_FULL_DRAW_2 as i32))
                                && ffi::temporal_enabled())
                                && ((ffi::basic_string_find(
                                    preload_shader.add(PAIR_FIRST_2),
                                    c_text(c"#CHARACTER"),
                                ) != u64::MAX)
                                    || (ffi::basic_string_find(
                                        preload_shader.add(PAIR_FIRST_2),
                                        c_text(c"#ITEM"),
                                    ) != u64::MAX))
                            {
                                {
                                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::format_string_8(
                                        buf,
                                        k_shader_str_size,
                                        c_text(c"%s %s"),
                                        view::characters(preload_shader.add(PAIR_FIRST_2)).first,
                                        view::characters(tmp_2.create(|dst| {
                                            ffi::temporal_motion_suffix(
                                                dst,
                                                *ffi::global_global_shader_suffix().cast::<Ptr>(),
                                            );
                                        }))
                                        .first,
                                    );
                                }
                                {
                                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::shaders_create_program(
                                        shaders,
                                        ffi::shaders_return_program_2(
                                            shaders,
                                            tmp_3.create(|dst| {
                                                ffi::init_basic_string_2(dst, buf);
                                            }),
                                            optional,
                                        ),
                                    );
                                }
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
    }
}

// SceneGraph::PreloadShaders
pub(crate) unsafe extern "C" fn scene_graph_preload_shaders(this: Ptr) {
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"scene.cpp", 3018)
                .bytes(b"Preloading shaders...")
                .newline();
        }
        let _p3019 = crate::graphics::frame_timers::zone(c"Preload shaders");
        // There is no easy way to call DetailObjectSurface::GetShaderNames, so do it here for now
        let detail_object_names_storage = std::pin::pin!(Storage::<48>::new(None));
        let detail_object_names = detail_object_names_storage.create(|dst| {
            {
                zero_bytes(dst, 48);
                *dst.add(0).cast::<Ptr>() = c_text(c"envobject #DETAIL_OBJECT");
                *dst.add(8).cast::<Ptr>() = c_text(c"envobject #DETAIL_OBJECT #PLANT");
                *dst.add(16).cast::<Ptr>() =
                    c_text(c"envobject #DETAIL_OBJECT #PLANT #LESS_PLANT_MOVEMENT");
                *dst.add(24).cast::<Ptr>() = c_text(c"envobject #DETAIL_OBJECT #TERRAIN");
                *dst.add(32).cast::<Ptr>() = c_text(c"envobject #DETAIL_OBJECT #TERRAIN #PLANT");
                *dst.add(40).cast::<Ptr>() =
                    c_text(c"envobject #DETAIL_OBJECT #TERRAIN #PLANT #LESS_PLANT_MOVEMENT");
            };
        });
        {
            let range1: Ptr = detail_object_names;
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((6i64 as isize) * 8);
            while begin1 != end1 {
                {
                    let detail_object_name: Ptr = begin1;
                    {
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
                        ffi::format_string_9(
                            *shader_str.cast::<Ptr>(),
                            k_shader_str_size,
                            c_text(c"%s"),
                            *detail_object_name.cast::<Ptr>(),
                        );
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
                        {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *(ffi::map_at(
                                this.add(SCENE_GRAPH_PRELOAD_SHADERS),
                                tmp_2.create(|dst| {
                                    ffi::init_basic_string_2(dst, *shader_str.cast::<Ptr>());
                                }),
                            ))
                            .cast::<i32>() = (K_FULL_DRAW_2 as i32) | (K_DRAW_DEPTH_ONLY_2 as i32);
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 8);
            }
        }
        ffi::scene_graph_get_particle_shader_names(this, this.add(SCENE_GRAPH_PRELOAD_SHADERS));
        ffi::engine_get_shader_names(
            ffi::engine_instance(),
            this.add(SCENE_GRAPH_PRELOAD_SHADERS),
        );
        ffi::graphics_get_shader_names(
            ffi::graphics_instance(),
            this.add(SCENE_GRAPH_PRELOAD_SHADERS),
        );
        ffi::sky_get_shader_names(
            *this.add(SCENE_GRAPH_SKY).cast::<Ptr>(),
            this.add(SCENE_GRAPH_PRELOAD_SHADERS),
        );
        ffi::flares_get_shader_names(
            this.add(SCENE_GRAPH_FLARES),
            this.add(SCENE_GRAPH_PRELOAD_SHADERS),
        );
        let preload_types_storage = std::pin::pin!(Storage::<24>::new(None));
        let preload_types = preload_types_storage.create(|dst| {
            {
                zero_bytes(dst, 24);
                *dst.add(0).cast::<u32>() = K_DRAW_DEPTH_ONLY_2;
                *dst.add(4).cast::<u32>() = K_DRAW_ALL_SHADOW_CASCADES_2;
                *dst.add(8).cast::<u32>() = K_DRAW_DEPTH_NO_AA_2;
                *dst.add(12).cast::<u32>() = K_FULL_DRAW_2;
                *dst.add(16).cast::<u32>() = K_WIREFRAME_2;
                *dst.add(20).cast::<u32>() = K_DECAL;
            };
        });
        {
            let range1_2: Ptr = preload_types;
            let mut begin1_2: Ptr = range1_2;
            let end1_2: Ptr = range1_2.wrapping_offset((6i64 as isize) * 4);
            while begin1_2 != end1_2 {
                {
                    let preload_type: u32 = *begin1_2.cast::<u32>();
                    {
                        ffi::scene_graph_preload_for_draw_type(
                            this,
                            this.add(SCENE_GRAPH_PRELOAD_SHADERS),
                            preload_type,
                        );
                    }
                }
                begin1_2 = begin1_2.wrapping_offset((1i32 as isize) * 4);
            }
        }
        // Load everything that isn't any of the above types
        let shaders: Ptr = ffi::shaders_instance();
        {
            let range1_3: Ptr = this.add(SCENE_GRAPH_PRELOAD_SHADERS);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                ffi::map_begin(dst, range1_3);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                ffi::map_end_2(dst, range1_3);
            });
            while ffi::std_different_7(begin1_3, end1_3) {
                {
                    let preload_shader: Ptr = ffi::rb_tree_iterator_star(begin1_3);
                    {
                        if (*preload_shader.add(PAIR_SECOND_4).cast::<i32>()
                            & (K_PRELOAD_TYPE_ALL as i32))
                            == 0i32
                        {
                            let mut optional: u32 = K_NONE;
                            if (*preload_shader.add(PAIR_SECOND_4).cast::<i32>()
                                & (K_OPTIONAL_GEOMETRY as i32))
                                != 0i32
                            {
                                optional = K_GEOMETRY;
                            } else {
                                if (*preload_shader.add(PAIR_SECOND_4).cast::<i32>()
                                    & (K_OPTIONAL_TESSELLATION as i32))
                                    != 0i32
                                {
                                    optional = K_TESSELATION;
                                }
                            }
                            {
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_create_program(
                                    shaders,
                                    ffi::shaders_return_program_2(
                                        shaders,
                                        tmp_3.create(|dst| {
                                            ffi::init_basic_string_3(
                                                dst,
                                                preload_shader.add(PAIR_FIRST_2),
                                            );
                                        }),
                                        optional,
                                    ),
                                );
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1_3);
            }
        }
    }
}

// SceneGraph::LoadReflectionCaptureCubemaps
pub(crate) unsafe extern "C" fn scene_graph_load_reflection_capture_cubemaps(this: Ptr) {
    unsafe {
        let _p3067 = crate::graphics::frame_timers::zone(c"Load reflection capture cubemaps");
        {
            let range1: Ptr = this.add(SCENE_GRAPH_OBJECTS);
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
                    let obj: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        if (ffi::object_get_type(obj) as i32) == (REFLECTION_CAPTURE_OBJECT as i32)
                        {
                            let save_path_storage = std::pin::pin!(Storage::<2048>::new(None));
                            let save_path = save_path_storage.zeroed();
                            ffi::format_string_10(
                                save_path,
                                2048i32,
                                c_text(c"%s_refl_cap_%d.hdrcube"),
                                ffi::path_get_original_path(this.add(SCENE_GRAPH_LEVEL_PATH)),
                                ffi::object_get_id(obj),
                            );
                            let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
                            let abs_path = abs_path_storage.zeroed();
                            if ffi::find_file_path_2(
                                save_path,
                                abs_path,
                                2048i32,
                                K_ANY_PATH as i32,
                                false,
                            ) != 1i32.wrapping_neg()
                            {
                                let rco: Ptr = obj;
                                {
                                    let tmp = std::pin::pin!(Storage::<4>::new(Some(
                                        ffi::drop_texture_ref
                                    )));
                                    ffi::texture_ref_assign(
                                        rco.add(REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF),
                                        tmp.create(|dst| {
                                            ffi::textures_load_cube_map_mipmaps_hdr(dst, abs_path);
                                        }),
                                    );
                                }
                                if ffi::texture_ref_valid(
                                    rco.add(REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF),
                                ) {
                                    *rco.add(REFLECTION_CAPTURE_OBJECT_DIRTY).cast::<bool>() =
                                        false;
                                    if {
                                        let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::script_params_as_get_int(
                                            ffi::object_get_script_params(rco),
                                            tmp_2.create(|dst| {
                                                ffi::init_basic_string_2(dst, c_text(c"Global"));
                                            }),
                                        ) == 1i32
                                    } {
                                        {
                                            let tmp_3 = std::pin::pin!(Storage::<4>::new(Some(
                                                ffi::drop_texture_ref
                                            )));
                                            ffi::sky_set_specular_cube_map_texture(
                                                *this.add(SCENE_GRAPH_SKY).cast::<Ptr>(),
                                                tmp_3.create(|dst| {
                                                    ffi::init_texture_ref_2(
                                                        dst,
                                                        rco.add(
                                                            REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF,
                                                        ),
                                                    );
                                                }),
                                            );
                                        }
                                    }
                                } else {
                                    *rco.add(REFLECTION_CAPTURE_OBJECT_DIRTY).cast::<bool>() = true;
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        *this.add(SCENE_GRAPH_REFLECTION_DATA_LOADED).cast::<bool>() = true;
    }
}

// SceneGraph::UnloadReflectionCaptureCubemaps

// TODO: make a version that only clears the dynamic cubemaps.

/// Inspect the navigation mesh actually selected after any mod overrides,
/// write-directory cache hits, validation failures and rebuilds. Borrow each
/// tile only for the duration of its visit.
///
/// # Safety
/// The engine thread owns a fully loaded scene outside any navigation edit.
pub unsafe fn scene_navigation(
    visit: impl FnMut(u32, &[u8]) -> Result<(), &'static str>,
) -> Result<Option<[u8; 28]>, &'static str> {
    unsafe {
        let graph = super::engine::engine_get_scene_graph(ffi::engine_instance());
        if graph.is_null() {
            return Err("missing scene graph");
        }
        let nav = *graph.add(SCENE_GRAPH_NAV_MESH).cast::<Ptr>();
        let Some(mesh) = crate::ai::navmesh::loaded_tiles(nav) else {
            return Ok(None);
        };
        crate::ai::tilemesh::visit_tiles(mesh, visit).map(Some)
    }
}

/// Return, or replace, the exact first-to-last update order at a tick barrier.
/// Game objects can stop updating without being destroyed (e.g. a staged
/// Survival actor). Unlinking swaps in the tail, so sorting by ID would change
/// the order in which scripts observe one another after a rewind.
///
/// # Safety
/// The engine thread owns a fully loaded graph, outside object iteration.
pub unsafe fn scene_update_order(
    graph: *mut u8,
    restore: Option<&[i32]>,
) -> Result<Vec<i32>, &'static str> {
    const MAX: usize = 1024;
    unsafe {
        let count = graph.add(SCENE_GRAPH_NUM_UPDATE_OBJECTS).cast::<i32>();
        let slots = graph.add(SCENE_GRAPH_UPDATE_OBJECTS).cast::<Ptr>();
        if !(0..=MAX as i32).contains(&*count) {
            return Err("invalid scene update count");
        }
        let existing = std::slice::from_raw_parts_mut(slots, *count as usize);
        if let Some(ids) = restore {
            if ids.len() > MAX {
                return Err("too many update objects");
            }
            let objects = graph.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP);
            let mut sorted = ids.to_vec();
            sorted.sort_unstable();
            if sorted.windows(2).any(|p| p[0] == p[1]) {
                return Err("duplicate scene update object");
            }
            let mut ordered = Vec::with_capacity(ids.len());
            for &id in ids {
                let object = get_id_to_object_map_value(objects, id);
                if object.is_null() || ffi::object_get_id(object) != id {
                    return Err("stale scene update object");
                }
                ordered.push(object);
            }
            for &old in existing.iter() {
                old.add(OBJECT_UPDATE_LIST_ENTRY).cast::<i32>().write(-1);
            }
            for (i, object) in ordered.into_iter().enumerate() {
                slots.add(i).write(object);
                object
                    .add(OBJECT_UPDATE_LIST_ENTRY)
                    .cast::<i32>()
                    .write(i as i32);
            }
            count.write(ids.len() as i32);
            Ok(Vec::new())
        } else {
            Ok(existing
                .iter()
                .map(|&obj| ffi::object_get_id(obj))
                .collect())
        }
    }
}

pub(super) mod effects;
pub(crate) mod placements;
pub(crate) mod roster;
pub(crate) mod script_reference;
pub(crate) use placements::object as live_object;

/// MovementObject has Object as its primary base. Both diagnostics call the
/// virtual type accessor and show the stored file name without UTF-8 conversion.
pub(crate) unsafe fn log_object(out: &mut crate::logging::value::Message, object: Ptr) {
    unsafe {
        let id = ffi::object_get_id(object);
        let kind = crate::dispatch::object::get_type(object);
        out.bytes(b"Object(id:")
            .number(id)
            .bytes(b",type:")
            .number(kind)
            .bytes(b",file:")
            .text(object.add(OBJECT_OBJ_FILE))
            .bytes(b")");
    }
}
