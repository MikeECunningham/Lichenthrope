//! Objects/riggedobject from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: riggedobject.cpp
//      Developer: Wolfire Games LLC
//    Modified By: Overgrowth Online (crxhvrd)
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
#[path = "morph_packets.rs"]
pub(crate) mod morph_packets;
#[path = "bindings/riggedobject.rs"]
mod ffi;
use crate::movement::BoneTransform;
use crate::network_rig;
use crate::ragdoll::transition;
use crate::scripting::angelscript::callable::HostCall;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const ITEM_OBJECT_SCRIPT_READER_JUST_CREATED: usize = 88;
const RIGGED_OBJECT_SKELETON: usize = 2744;
const SKELETON_PHYSICS_BONES: usize = 112;
const SKELETON_PHYSICS_JOINTS: usize = 136;
const RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES: usize = 5904;
const RIGGED_OBJECT_POSE_OUTPUT: usize = 6776;
const ANIM_OUTPUT_PHYSICS_WEIGHTS: usize = 144;
const PHYSICS_BONE_BULLET_OBJECT: usize = 8;
const PHYSICS_JOINT_BT_BONE: usize = 32;
const SKELETON_FIXED_OBJ: usize = 304;
const VEC3_ENTRIES: usize = 0;
const PHYSICS_BONE_INITIAL_ROTATION: usize = 40;
const MAT4_ENTRIES: usize = 0;
const BONE_TRANSFORM_ORIGIN: usize = 16;
const SKELETON_BONES: usize = 184;
const BONE_MASS: usize = 8;
const BULLET_OBJECT_OLD_TRANSFORM: usize = 64;
const RIGGED_OBJECT_STUCK_ITEMS: usize = 2536;
const ATTACHED_ITEMS_ITEMS: usize = 0;
const ATTACHED_ITEM_ITEM: usize = 8;
const ATTACHED_ITEM_BONE_ID: usize = 152;
const RIGGED_OBJECT_ANIM_CLIENT: usize = 3104;
const RIGGED_OBJECT_ANIMATED: usize = 5896;
const RIGGED_OBJECT_FIRST_RAGDOLL_FRAME: usize = 2736;
const RIGGED_OBJECT_TIME_UNTIL_NEXT_ANIM_UPDATE: usize = 6200;
const RIGGED_OBJECT_CURR_ANIM_UPDATE_TIME: usize = 6204;
const RIGGED_OBJECT_PREV_ANIM_UPDATE_TIME: usize = 6208;
const RIGGED_OBJECT_MAX_TIME_UNTIL_NEXT_ANIM_UPDATE: usize = 6196;
const ANIM_OUTPUT_MATRICES: usize = 120;
const RIGGED_OBJECT_TOTAL_CENTER_OFFSET: usize = 6056;
const RIGGED_OBJECT_TOTAL_ROTATION: usize = 6068;
const ANIM_OUTPUT_DELTA_OFFSET: usize = 360;
const ANIM_OUTPUT_DELTA_ROTATION: usize = 372;
const RIGGED_OBJECT_MORPH_TARGETS: usize = 6096;
const MORPH_TARGET_NAME: usize = 0;
const ANIM_OUTPUT_SHAPE_KEYS: usize = 192;
const SHAPE_KEY_BLEND_LABEL: usize = 8;
const MORPH_TARGET_ANIM_WEIGHT: usize = 56;
const SHAPE_KEY_BLEND_WEIGHT: usize = 0;
const SHAPE_KEY_BLEND_WEIGHT_WEIGHT: usize = 4;
const RIGGED_OBJECT_ANIM_UPDATE_PERIOD: usize = 6192;
const RIGGED_OBJECT_VELOCITY: usize = 732;
const RIGGED_OBJECT_DISPLAY_BONE_MATRICES: usize = 2392;
const RIGGED_OBJECT_STATIC_CHAR: usize = 852;
const RIGGED_OBJECT_LAST_DRAW_TIME: usize = 856;
const RIGGED_OBJECT_UPDATE_CAMERA_POS: usize = 2292;
const RIGGED_OBJECT_PRIMARY_WEAPON_ID: usize = 2704;

pub(super) unsafe fn primary_item(rig: Ptr) -> i32 {
    if rig.is_null() {
        -1
    } else {
        unsafe { *rig.add(RIGGED_OBJECT_PRIMARY_WEAPON_ID).cast() }
    }
}
const RIGGED_OBJECT_CHARACTER_SCRIPT_GETTER: usize = 6216;
const RIGGED_OBJECT_AS_CONTEXT: usize = 6224;
const RIGGED_OBJECT_CHAR_ID: usize = 6504;
const RIGGED_OBJECT_LOD_LEVEL: usize = 6560;
const RIGGED_OBJECT_SHADOW_GROUP_ID: usize = 6564;
const RIGGED_OBJECT_CHAR_SCALE: usize = 7192;
const RIGGED_OBJECT_WATER_CUBE: usize = 7200;
const RIGGED_OBJECT_WATER_CUBE_EXPAND: usize = 7208;
const RIGGED_OBJECT_TRANSFORM_VEC_VBO0: usize = 1864;
const RIGGED_OBJECT_TRANSFORM_VEC_VBO1: usize = 1896;
const RIGGED_OBJECT_TRANSFORM_VEC_VBO2: usize = 1928;
const RIGGED_OBJECT_TEX_TRANSFORM_VBO: usize = 1960;
const RIGGED_OBJECT_NEED_VBO_UPDATE: usize = 1792;
const RIGGED_OBJECT_PALETTE_COLORS: usize = 6456;
const RIGGED_OBJECT_PALETTE_COLORS_SRGB: usize = 6480;
const RIGGED_OBJECT_MODEL_ID: usize = 1044;
const OBJECT_COLLIDABLE: usize = 224;
const RIGGED_OBJECT_STAB_TEXTURE: usize = 960;
const RIGGED_OBJECT_ATTACHED_ITEMS: usize = 2512;
const RIGGED_OBJECT_SIMD_BONE_MATS: usize = 2496;
const RIGGED_OBJECT_BLOOD_SURFACE: usize = 6568;
const PHYSICS_BONE_INITIAL_POSITION: usize = 28;
const RIGGED_OBJECT_OLD_ROOT_BONE: usize = 668;
const RIGGED_OBJECT_OLD_TIME: usize = 736;
const RIGGED_OBJECT_NETWORK_RIG: usize = 2336;
const RIGGED_OBJECT_NETWORK_RIG_SCALE: usize = 2384;
const RIGGED_OBJECT_MODEL_CHAR_SCALE: usize = 7196;
const BONE_POINTS: usize = 0;
const RIG_LINKS: usize = 0;
const RIG_ORDER: usize = 24;
const SKELETON_POINTS: usize = 160;
const RIGGED_OBJECT_NETWORK_PROXY: usize = 2328;
const RIGGED_OBJECT_AS_FUNCS: usize = 648;
const DISPLAY_MATRIX_UPDATE: usize = 4;
const RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS: usize = 2472;
const PHYSICS_BONE_DISPLAY_SCALE: usize = 24;
const RIGGED_OBJECT_TEXTURE_REF: usize = 976;
const RIGGED_OBJECT_CHILDREN: usize = 6120;
const ATTACHED_ENV_OBJECT_DIRECT_PTR: usize = 8;
const OBJECT_SCENEGRAPH: usize = 344;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const ATTACHED_ENV_OBJECT_BONE_CONNECTS: usize = 20;
const BONE_CONNECT_NUM_CONNECTIONS: usize = 4;
const RIGGED_OBJECT_NETWORK_BONES: usize = 744;
const RIGGED_OBJECT_NETWORK_BONES_HOST_WALLTIME: usize = 848;
const NETWORK_BONE_TRANSLATION0: usize = 4;
const NETWORK_BONE_MODEL_CHAR_SCALE: usize = 60;
const NETWORK_BONE_ROTATION0: usize = 28;
const NETWORK_BONE_ROTATION1: usize = 44;
const BULLET_OBJECT_TRANSFORM: usize = 0;
const NETWORK_BONE_TRANSLATION1: usize = 16;
const NETWORK_BONE_SCALE: usize = 0;
const RIGGED_OBJECT_NETWORK_MORPHS: usize = 768;
const MORPH_TARGET_STATE_STORAGE_NAME: usize = 16;
const MORPH_TARGET_DISP_WEIGHT: usize = 68;
const MORPH_TARGET_STATE_STORAGE_DISP_WEIGHT: usize = 0;
const MORPH_TARGET_STATE_STORAGE_DIRTY: usize = 8;
const MORPH_TARGET_MOD_WEIGHT: usize = 80;
const MORPH_TARGET_STATE_STORAGE_MOD_WEIGHT: usize = 4;
const RIGGED_OBJECT_NETWORK_DISPLAY_BONE_MATRICES: usize = 2304;
const TIMER_GAME_TIME: usize = 16;
const SKELETON_COL_BULLET_WORLD: usize = 80;
const SCENE_GRAPH_SKY: usize = 48;
const RIGGED_OBJECT_OFC: usize = 7160;
const OBJECT_FILE_SHADER_NAME: usize = 184;
const ALLOCATION_PTR: usize = 8;
const ALLOCATION_OFFSET: usize = 4;
const RIGGED_OBJECT_TAA_BONES_FRAME: usize = 2464;
const RIGGED_OBJECT_TAA_BONES: usize = 2416;
const MODEL_PATH: usize = 664;
const BLOOD_SURFACE_BLOOD_TEX_MIPMAP_DIRTY: usize = 0;
const BLOOD_SURFACE_BLOOD_TEX: usize = 4;
const CAMERA_BIAS_MATRIX: usize = 1168;
const GRAPHICS_CASCADE_SHADOW_MAT: usize = 652;
const GRAPHICS_SIMPLE_SHADOW_MAT: usize = 908;
const SCENE_GRAPH_PRIMARY_LIGHT: usize = 0;
const SCENE_LIGHT_POS: usize = 0;
const SCENE_LIGHT_COLOR: usize = 12;
const SCENE_LIGHT_INTENSITY: usize = 24;
const GRAPHICS_CONFIG: usize = 100;
const RIGGED_OBJECT_AMBIENT_CUBE_COLOR: usize = 860;
const SCENE_GRAPH_LIGHT_PROBE_COLLECTION: usize = 272;
const LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED: usize = 291;
const LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER: usize = 136;
const LIGHT_PROBE_COLLECTION_GRID_LOOKUP: usize = 224;
const GRID_LOOKUP_BOUNDS: usize = 0;
const GRID_LOOKUP_SUBDIVISIONS: usize = 24;
const SCENE_GRAPH_REF_CAP_MATRIX: usize = 616;
const SCENE_GRAPH_REF_CAP_MATRIX_INVERSE: usize = 640;
const SCENE_GRAPH_HAZE_MULT: usize = 704;
const SCENE_GRAPH_LIGHT_VOLUME_OBJECTS: usize = 13528;
const SCENE_GRAPH_CUBEMAPS: usize = 664;
const RIGGED_OBJECT_NORMAL_TEXTURE_REF: usize = 992;
const GRAPHICS_DRAWING_SHADOW: usize = 1004;
const GRAPHICS_STATIC_SHADOW_DEPTH_REF: usize = 300;
const GRAPHICS_CASCADE_SHADOW_DEPTH_REF: usize = 304;
const RIGGED_OBJECT_CUBE_MAP: usize = 1040;
const RIGGED_OBJECT_PALETTE_TEXTURE_REF: usize = 1008;
const LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED: usize = 292;
const LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX: usize = 4;
const GRAPHICS_SCREEN_COLOR_TEX: usize = 1404;
const GRAPHICS_SCREEN_DEPTH_TEX: usize = 1412;
const MODEL_VERTICES: usize = 8;
const RIGGED_OBJECT_FUR_MODEL: usize = 1088;
const MODEL_BONE_IDS: usize = 248;
const MODEL_BONE_WEIGHTS: usize = 224;
const MODEL_FACES: usize = 200;
const RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO0: usize = 1992;
const RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO1: usize = 2056;
const MODEL_MORPH_TRANSFORM_VEC: usize = 296;
const GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT: usize = 4;
const SKELETON_PARENTS: usize = 88;
const RIGGED_OBJECT_VEL_VBO: usize = 1800;
const MODEL_TEX_TRANSFORM_VEC: usize = 272;
const RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO2: usize = 2120;
const RIGGED_OBJECT_FUR_TEX_TRANSFORM_VBO: usize = 2184;
const PHYSICS_BONE_BONE: usize = 0;
const SKELETON_SKELETON_ASSET_REF: usize = 344;
const SKELETON_FILE_DATA_POINTS: usize = 0;
const SKELETON_HAS_VERTS_ASSIGNED: usize = 232;
const ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY: usize = 0;
const BONE_CONNECT_BONE_ID: usize = 0;
const BONE_CONNECT_RELATIVE: usize = 8;
const SKELETON_SIMPLE_IK_BONES: usize = 272;
const PAIR_SECOND_2: usize = 32;
const SIMPLE_IK_BONE_BONE_ID: usize = 0;
const SIMPLE_IK_BONE_CHAIN_LENGTH: usize = 4;
const PAIR_SECOND_3: usize = 4;
const BLOOD_SURFACE_SLEEP_TIME: usize = 12;
const RIGGED_OBJECT_TWIST_DONE: usize = 7152;
const RIGGED_OBJECT_CACHED_ANIMATION_FRAME_BONE_MATRICES: usize = 5928;
const RIGGED_OBJECT_WEAPON_OFFSET: usize = 2608;
const RIGGED_OBJECT_POSE_STEP: usize = 6768;
const RIGGED_OBJECT_POSE_COMPUTE: usize = 6769;
const RIGGED_OBJECT_POSE_DRAWN_RECENTLY: usize = 6770;
const RIGGED_OBJECT_WEAP_ANIM_INFO_MAP: usize = 2560;
const ANIM_OUTPUT_WEAP_ANIM_INFO_MAP: usize = 288;
const RIGGED_OBJECT_UNMODIFIED_TRANSFORMS: usize = 5952;
const ANIM_OUTPUT_UNMODIFIED_MATRICES: usize = 336;
const ANIM_OUTPUT_IK_BONES: usize = 168;
const BLENDED_BONE_PATH_TRANSFORM: usize = 60;
const PAIR_SECOND_4: usize = 4;
const WEAP_ANIM_INFO_BONE_TRANSFORM: usize = 12;
const WEAP_ANIM_INFO_RELATIVE_ID: usize = 0;
const WEAP_ANIM_INFO_MATRIX: usize = 40;
const RIGGED_OBJECT_STATUS_KEYS: usize = 6144;
const ANIM_OUTPUT_STATUS_KEYS: usize = 216;
const STATUS_KEY_BLEND_LABEL: usize = 8;
const STATUS_KEY_BLEND_WEIGHT: usize = 0;
const STATUS_KEY_BLEND_WEIGHT_WEIGHT: usize = 4;
const RIGGED_OBJECT_BLENDED_BONE_PATHS: usize = 6072;
const RIGGED_OBJECT_RAGDOLL_STRENGTH: usize = 2740;
const FINAL_ANIMATION_MATRIX_UPDATE: usize = 8;
const ANIMATION_CONFIG_K_DISABLE_PHYSICS_INTERPOLATION: usize = 7;
const FINAL_ATTACHED_ITEM_UPDATE: usize = 12;
const BONE_INFO_ID: usize = 0;
const BONE_INFO_WEIGHT: usize = 4;
const SIMPLIFY_MODEL_VERTICES: usize = 0;
const SIMPLIFY_MODEL_TEX_COORDS: usize = 24;
const PARENT_RECORD_WEIGHT: usize = 4;
const SIMPLIFY_MODEL_OLD_VERT_ID: usize = 96;
const PARENT_RECORD_ID: usize = 0;
const SIMPLIFY_MODEL_OLD_TEX_ID: usize = 120;
const MODEL_TEX_COORDS: usize = 128;
const SIMPLIFY_MODEL_VERT_INDICES: usize = 48;
const SIMPLIFY_MODEL_TEX_INDICES: usize = 72;
const SKELETON_FILE_DATA_BONE_PARENTS: usize = 96;
const OBJECT_FILE_MODEL_NAME: usize = 56;
const OBJECT_FILE_COLOR_MAP: usize = 88;
const OBJECT_FILE_NORMAL_MAP: usize = 120;
const OBJECT_FILE_PALETTE_MAP_PATH: usize = 376;
const OBJECT_FILE_PALETTE_LABEL: usize = 408;
const LABELED_COLOR_LABEL: usize = 0;
const LABELED_COLOR_CHANNEL: usize = 44;
const LABELED_COLOR_COLOR: usize = 32;
const ASSET_PATH: usize = 16;
const MODEL_MIN_COORDS: usize = 368;
const RIGGED_OBJECT_FLOOR_HEIGHT: usize = 6752;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const RIGGED_OBJECT_NETWORK_SKELETON_ID: usize = 2388;
const SKELETON_FILE_DATA_MODEL_BONE_WEIGHTS: usize = 248;
const SKELETON_FILE_DATA_MODEL_BONE_IDS: usize = 272;
const RIGGED_OBJECT_IK_OFFSET: usize = 6024;
const RIGGED_OBJECT_TOTAL_IK_OFFSET: usize = 6048;
const RIGGED_OBJECT_IK_ENABLED: usize = 6052;
const RIGGED_OBJECT_LIPSYNC_READER: usize = 6304;
const RIGGED_OBJECT_HEAD_CHAIN: usize = 5976;
const MORPH_INFO_LABEL: usize = 0;
const MORPH_INFO_NUM_STEPS: usize = 32;
const MORPH_TARGET_SCRIPT_WEIGHT_WEIGHT: usize = 64;
const MORPH_TARGET_SCRIPT_WEIGHT: usize = 60;
const SIMPLIFY_MODEL_INPUT_VERTICES: usize = 0;
const SIMPLIFY_MODEL_INPUT_OLD_VERT_ID: usize = 48;
const SIMPLIFY_MODEL_INPUT_TEX_COORDS: usize = 24;
const SIMPLIFY_MODEL_INPUT_OLD_TEX_ID: usize = 72;
const MORPH_MODEL_MODEL: usize = 0;
const MORPH_TARGET_MORPH_TARGETS: usize = 472;
const MORPH_TARGET_MODEL_ID: usize = 32;
const MORPH_TARGET_MODEL_COPY: usize = 48;
const RIGGED_OBJECT_FUR_TEX: usize = 1024;
const MODEL_OLD_CENTER: usize = 624;
const RIGGED_OBJECT_CACHED_SKELETON_INFO: usize = 936;
const CACHED_SKELETON_INFO_BIND_MATRICES: usize = 0;
const NOTIFY_ITEM_DETACH: usize = 16;
const RIGGED_OBJECT_CHAR_ANIM: usize = 6264;
const ANIM_OUTPUT_WEAPON_MATRICES: usize = 0;
const ANIM_OUTPUT_CENTER_OFFSET: usize = 272;
const SKELETON_FILE_DATA_SYMMETRY: usize = 296;
const ANIM_INPUT_MIRRORED: usize = 16;
const BONE_TRANSFORM_ROTATION: usize = 0;
const RIGGED_OBJECT_WEAPON_OFFSET_RETARGET: usize = 2656;
const ATTACHED_ITEM_REL_MAT: usize = 156;
const ATTACHMENT_ANIM: usize = 56;
const ATTACHMENT_IK_CHAIN_LABEL: usize = 88;
const ATTACHMENT_IK_CHAIN_BONE: usize = 120;
const RIGGED_OBJECT_INCOMING_NETWORK_MORPHS: usize = 792;
const PAIR_SECOND_5: usize = 32;
const MORPH_TARGET_WEIGHT: usize = 72;
const MORPH_TARGET_MODIFIED_TC: usize = 280;
const MORPH_TARGET_MODIFIED_VERTS: usize = 88;
const RIGGED_OBJECT_FUR_BASE_VERTEX_IDS: usize = 1064;
const MODEL_VBO_LOADED: usize = 404;
const SHADERS_BOUND_PROGRAM: usize = 48;
const MODEL_VBO_VERTICES: usize = 408;
const MODEL_VBO_TANGENTS: usize = 448;
const MODEL_VBO_BITANGENTS: usize = 468;
const MODEL_VBO_NORMALS: usize = 428;
const MODEL_VBO_TEX_COORDS: usize = 488;
const MODEL_VBO_FACES: usize = 548;
const GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE: usize = 1496;
const MODEL_VBO_TEX_COORDS2: usize = 508;
const TIMER_TIMESTEP: usize = 8;
const BLENDED_BONE_PATH_IK_BONE: usize = 0;
const IK_BONE_LABEL: usize = 24;
const BLENDED_BONE_PATH_WEIGHT: usize = 56;
const BLENDED_BONE_PATH_UNMODIFIED_TRANSFORM: usize = 88;
const IK_BONE_BONE_PATH: usize = 0;
const HANDLE_ANIMATION_EVENT: usize = 0;
const MORPH_TARGET_VERTS_MODIFIED: usize = 184;
const MORPH_TARGET_TC_MODIFIED: usize = 376;
const MORPH_TARGET_OLD_WEIGHT: usize = 76;
const MORPH_TARGET_CHECKSUM: usize = 84;
const BULLET_OBJECT_OWNER_OBJECT: usize = 208;
const ANIMATION_EVENT_WHICH_BONE: usize = 0;
const ANIMATION_EVENT_EVENT_STRING: usize = 8;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND_6: usize = 32;
const RIGGED_OBJECT_CHAR_ANIM_OVERRIDE: usize = 6232;
const RIGGED_OBJECT_CHAR_ANIM_FLAGS: usize = 6296;
const SCENE_GRAPH_PARTICLE_SYSTEM: usize = 256;
const WEAP_ANIM_INFO_WEIGHT: usize = 8;
const BLOOD_SURFACE_BLOOD_WORK_TEX: usize = 8;
const SCENE_GRAPH_DECAL_OBJECTS: usize = 13312;
const DECAL_OBJECT_DECAL_FILE_REF: usize = 704;
const DECAL_FILE_SPECIAL_TYPE: usize = 152;
const PHYSICS_BONE_COL_BULLET_OBJECT: usize = 16;
const BULLET_OBJECT_BODY: usize = 152;
const BULLET_OBJECT_SHAPE: usize = 160;
const MODEL_CHECKSUM: usize = 406;
const PAIR_SECOND_7: usize = 16;
const PAIR_FIRST_2: usize = 0;
const PAIR_SECOND_8: usize = 4;
const PAIR_FIRST_3: usize = 0;
const PAIR_SECOND_9: usize = 8;
const PAIR_SECOND_10: usize = 8;
const MODEL_TEX_COORDS2: usize = 152;
const PAIR_SECOND_11: usize = 4;
const PAIR_FIRST_4: usize = 0;
const MODEL_NORMALS: usize = 32;
const MODEL_TANGENTS: usize = 56;
const MODEL_BITANGENTS: usize = 80;
const ATTACHMENT_SLOT_POS: usize = 0;
const ATTACHMENT_SLOT_TYPE: usize = 12;
const ATTACHMENT_SLOT_MIRRORED: usize = 32;
const ATTACHMENT_SLOT_ATTACHMENT_REF: usize = 16;
const ATTACHMENT_MIRROR_ALLOWED: usize = 124;
const ITEM_OBJECT_SCRIPT_READER_CHAR_ID: usize = 92;
const ITEM_OBJECT_SCRIPT_READER_HOLDING: usize = 89;
const ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE: usize = 96;
const ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR: usize = 120;
const ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF: usize = 104;
const ITEM_OBJECT_SCRIPT_READER_STUCK: usize = 90;
const RIGGED_TRANSFORMED_VERTEX_GETTER_RIGGED_OBJECT: usize = 8;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_DYNAMIC: u32 = 8u32;
const K_FULL_DRAW: u32 = 4u32;
const K_VBO_STATIC: u32 = 4u32;
const DELETE_ON_DRAW: u32 = 0u32;
const DD_XRAY: u32 = 1u32;
const CONNECT: u32 = 6u32;
const DISCONNECT: u32 = 7u32;
const K_ACTIVE: u32 = 2u32;
const K_HOT: u32 = 1u32;
const K_POSE_NONE: u8 = 0u8;
const K_POSE_ANIMATED: u8 = 1u8;
const K_POSE_RAGDOLL: u8 = 2u8;
const MDL_USE_TANGENT: u32 = 8u32;
const MDL_CENTER: u32 = 1u32;
const PX_SRGB: u32 = 1u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const INFO: u32 = 4u32;
const ERROR: u32 = 16u32;
const K_SHEATHED: u32 = 1u32;
const AT_SHEATHE: u32 = 1u32;
const K_WIELDED: u32 = 0u32;
const AT_GRIP: u32 = 0u32;
const K_RA_COUNT: u32 = 14u32;
const K_RA_VERTEX: u32 = 0u32;
const K_RA_TANGENT: u32 = 1u32;
const K_RA_BITANGENT: u32 = 2u32;
const K_RA_NORMAL: u32 = 3u32;
const K_RA_TEX_COORD: u32 = 4u32;
const K_RA_BONE_IDS: u32 = 5u32;
const K_RA_BONE_WEIGHTS: u32 = 6u32;
const K_RA_MORPH_OFFSETS: u32 = 7u32;
const K_RA_MORPH_TEX_OFFSET: u32 = 11u32;
const K_RA_FUR_TEX_COORD: u32 = 12u32;
const K_RA_VEL: u32 = 13u32;
const K_NONE: u32 = 0u32;
const LIGHT: u32 = 1u32;
const BLOOD: u32 = 0u32;
const HEAVY: u32 = 0u32;
const K_VBO_ELEMENT: u32 = 1u32;
const CONVEX_HULL_SHAPE_PROXYTYPE: u32 = 4u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOCOUNT: u32 = 262144u32;
const K_ANY_PATH: u32 = 31u32;
const WARNING: u32 = 8u32;
const ITEM_OBJECT: u32 = 32u32;
const AT_ATTACHMENT: u32 = 2u32;
const K_PRELOAD_TYPE_ALL: u32 = 127u32;

mod dynamics;
mod items;
mod measure;
mod pose;

// RiggedObject::ApplyForceToRagdoll
pub(crate) unsafe extern "C" fn rigged_object_apply_force_to_ragdoll(
    this: Ptr,
    force: Ptr,
    position: Ptr,
) {
    unsafe {
        measure::force(this, force, position, NULL);
    }
}

// RiggedObject::ApplyForceLineToRagdoll
pub(crate) unsafe extern "C" fn rigged_object_apply_force_line_to_ragdoll(
    this: Ptr,
    force: Ptr,
    position: Ptr,
    line_dir: Ptr,
) {
    unsafe {
        measure::force(this, force, position, line_dir.add(VEC3_ENTRIES));
    }
}

// RiggedObject::GetAvgPosition
pub(crate) unsafe extern "C" fn rigged_object_get_avg_position(
    this: Ptr,
) -> crate::view::Components<3> {
    unsafe { measure::average_position(this).into() }
}

// RiggedObject::GetAvgVelocity
pub(crate) unsafe extern "C" fn rigged_object_get_avg_velocity(
    this: Ptr,
) -> crate::view::Components<3> {
    unsafe { measure::average_velocity::<false>(this).into() }
}

// RiggedObject::GetAvgAngularVelocity
pub(crate) unsafe extern "C" fn rigged_object_get_avg_angular_velocity(
    this: Ptr,
) -> crate::view::Components<3> {
    unsafe { measure::average_velocity::<true>(this).into() }
}

// RiggedObject::GetAvgRotation
pub(crate) unsafe extern "C" fn rigged_object_get_avg_rotation(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        output
            .cast::<crate::movement::Quaternion>()
            .write(measure::average_rotation(this));
        output
    }
}

// GetFrameCenterOfMass
pub(crate) unsafe extern "C" fn get_frame_center_of_mass(rig: Ptr) -> view::Components<3> {
    unsafe { measure::center(rig) }
}

unsafe fn pose_clock(r: Ptr) -> transition::Clock {
    unsafe {
        transition::Clock {
            until: *r
                .add(RIGGED_OBJECT_TIME_UNTIL_NEXT_ANIM_UPDATE)
                .cast::<i32>(),
            current: *r.add(RIGGED_OBJECT_CURR_ANIM_UPDATE_TIME).cast::<i32>(),
            previous: *r.add(RIGGED_OBJECT_PREV_ANIM_UPDATE_TIME).cast::<i32>(),
            period: *r
                .add(RIGGED_OBJECT_MAX_TIME_UNTIL_NEXT_ANIM_UPDATE)
                .cast::<i32>(),
        }
    }
}

unsafe fn set_pose_clock(r: Ptr, clock: transition::Clock) {
    unsafe {
        *r.add(RIGGED_OBJECT_TIME_UNTIL_NEXT_ANIM_UPDATE)
            .cast::<i32>() = clock.until;
        *r.add(RIGGED_OBJECT_CURR_ANIM_UPDATE_TIME).cast::<i32>() = clock.current;
        *r.add(RIGGED_OBJECT_PREV_ANIM_UPDATE_TIME).cast::<i32>() = clock.previous;
        *r.add(RIGGED_OBJECT_MAX_TIME_UNTIL_NEXT_ANIM_UPDATE)
            .cast::<i32>() = clock.period;
    }
}

unsafe fn apply_pose(r: Ptr, animated: bool) -> BoneTransform {
    unsafe {
        let sample = r.add(RIGGED_OBJECT_POSE_OUTPUT);
        let local = view::elements::<28>(sample.add(ANIM_OUTPUT_MATRICES));
        let out = view::elements::<28>(r.add(RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES));
        let motion = animated.then(|| {
            (
                *sample
                    .add(ANIM_OUTPUT_DELTA_OFFSET)
                    .cast::<crate::movement::Vec3>(),
                *sample.add(ANIM_OUTPUT_DELTA_ROTATION).cast::<f32>(),
            )
        });
        transition::apply(
            local.write_slice(),
            out.write_slice(),
            *r.add(RIGGED_OBJECT_MODEL_CHAR_SCALE).cast::<f32>(),
            &mut *r.add(RIGGED_OBJECT_TOTAL_CENTER_OFFSET).cast(),
            &mut *r.add(RIGGED_OBJECT_TOTAL_ROTATION).cast(),
            motion,
        )
    }
}

// RiggedObject::RefreshRagdoll
pub(crate) unsafe extern "C" fn rigged_object_refresh_ragdoll(this: Ptr) {
    unsafe { dynamics::activate(this, true) }
}

// RiggedObject::Ragdoll
pub(crate) unsafe extern "C" fn rigged_object_ragdoll(this: Ptr, _n: Ptr) {
    unsafe { dynamics::activate(this, false) }
}

// RiggedObject::SetDamping
pub(crate) unsafe extern "C" fn rigged_object_set_damping(this: Ptr, amount: f32) {
    unsafe { dynamics::damp(this, amount) }
}

// RiggedObject::UnRagdoll
pub(crate) unsafe extern "C" fn rigged_object_un_ragdoll(this: Ptr) {
    unsafe { dynamics::recover(this) }
}

// RiggedObject::GetViewBones
pub(crate) unsafe extern "C" fn rigged_object_get_view_bones(this: Ptr) -> Ptr {
    unsafe { this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES) }
}

// RiggedObject::RiggedObject
pub(crate) unsafe extern "C" fn initialize_rigged_object_rigged_object(this: Ptr) {
    unsafe {
        *this.add(RIGGED_OBJECT_STATIC_CHAR).cast::<bool>() = false;
        *this.add(RIGGED_OBJECT_LAST_DRAW_TIME).cast::<f32>() = 0.0f32;
        *this.add(RIGGED_OBJECT_UPDATE_CAMERA_POS).cast::<bool>() = true;
        *this.add(RIGGED_OBJECT_PRIMARY_WEAPON_ID).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(RIGGED_OBJECT_FIRST_RAGDOLL_FRAME).cast::<bool>() = false;
        *this.add(RIGGED_OBJECT_TOTAL_ROTATION).cast::<f32>() = 0.0f32;
        *this
            .add(RIGGED_OBJECT_CHARACTER_SCRIPT_GETTER)
            .cast::<Ptr>() = NULL;
        *this.add(RIGGED_OBJECT_AS_CONTEXT).cast::<Ptr>() = NULL;
        *this.add(RIGGED_OBJECT_CHAR_ID).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() = 0i32;
        *this.add(RIGGED_OBJECT_SHADOW_GROUP_ID).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(RIGGED_OBJECT_CHAR_SCALE).cast::<f32>() = 1.0f32;
        *this.add(RIGGED_OBJECT_WATER_CUBE).cast::<Ptr>() =
            c_text(c"character_accumulate #WATER_CUBE");
        *this.add(RIGGED_OBJECT_WATER_CUBE_EXPAND).cast::<Ptr>() =
            c_text(c"character_accumulate #EXPAND");
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    *(array_element::<8>(this.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO0), i as isize))
                        .cast::<Ptr>() = ffi::new_vbo_ring_container(
                        1024i32.wrapping_mul(1024i32) as u32,
                        ((K_VBO_FLOAT as i32) | (K_VBO_DYNAMIC as i32)) as i8,
                    );
                    *(array_element::<8>(this.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO1), i as isize))
                        .cast::<Ptr>() = ffi::new_vbo_ring_container(
                        1024i32.wrapping_mul(1024i32) as u32,
                        ((K_VBO_FLOAT as i32) | (K_VBO_DYNAMIC as i32)) as i8,
                    );
                    *(array_element::<8>(this.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO2), i as isize))
                        .cast::<Ptr>() = ffi::new_vbo_ring_container(
                        1024i32.wrapping_mul(1024i32) as u32,
                        ((K_VBO_FLOAT as i32) | (K_VBO_DYNAMIC as i32)) as i8,
                    );
                    *(array_element::<8>(this.add(RIGGED_OBJECT_TEX_TRANSFORM_VBO), i as isize))
                        .cast::<Ptr>() = ffi::new_vbo_ring_container(
                        1024i32.wrapping_mul(1024i32) as u32,
                        ((K_VBO_FLOAT as i32) | (K_VBO_DYNAMIC as i32)) as i8,
                    );
                    *(array_element::<1>(this.add(RIGGED_OBJECT_NEED_VBO_UPDATE), i as isize))
                        .cast::<bool>() = true;
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::vector_resize(
                this.add(RIGGED_OBJECT_PALETTE_COLORS),
                5i32 as u64,
                tmp.create(|dst| {
                    (view::Components::<3>::splat(1.0f32)).store(dst);
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            ffi::vector_resize(
                this.add(RIGGED_OBJECT_PALETTE_COLORS_SRGB),
                5i32 as u64,
                tmp_2.create(|dst| {
                    (view::Components::<3>::splat(1.0f32)).store(dst);
                }),
            );
        }
        {
            let range1: Ptr = this.add(RIGGED_OBJECT_MODEL_ID);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((4i64 as isize) * 4);
            while begin1 != end1 {
                {
                    let i_2: Ptr = begin1;
                    {
                        *i_2.cast::<i32>() = 1i32.wrapping_neg();
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 4);
            }
        }
        *this.add(RIGGED_OBJECT_ANIM_UPDATE_PERIOD).cast::<i32>() = 2i32;
        *this
            .add(RIGGED_OBJECT_MAX_TIME_UNTIL_NEXT_ANIM_UPDATE)
            .cast::<i32>() = *this.add(RIGGED_OBJECT_ANIM_UPDATE_PERIOD).cast::<i32>();
        *this
            .add(RIGGED_OBJECT_TIME_UNTIL_NEXT_ANIM_UPDATE)
            .cast::<i32>() = 0i32;
        *this.add(RIGGED_OBJECT_CURR_ANIM_UPDATE_TIME).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(RIGGED_OBJECT_PREV_ANIM_UPDATE_TIME).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(OBJECT_COLLIDABLE).cast::<bool>() = false;
        *this.add(RIGGED_OBJECT_ANIMATED).cast::<bool>() = false;
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(RIGGED_OBJECT_STAB_TEXTURE),
                tmp_4.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        tmp_3.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Data/Textures/stabdecal.tga"));
                        }),
                    );
                }),
            );
        }
    }
}

// RiggedObject::~RiggedObject
pub(crate) unsafe extern "C" fn destroy_rigged_object_rigged_object(this: Ptr) {
    unsafe {
        // Overgrowth Online: items' readers first, while this character's bones still exist. The
        // members are destroyed after this body in reverse order, the skeleton (its bodies) before
        // these lists, and a reader's detach removes its joint to a bone: a knife stuck in a
        // character that was deleted (a guest leaving the session) touched freed bodies
        ffi::list_clear(
            this.add(RIGGED_OBJECT_STUCK_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS),
        );
        ffi::list_clear(
            this.add(RIGGED_OBJECT_ATTACHED_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS),
        );
        ffi::free(*this.add(RIGGED_OBJECT_SIMD_BONE_MATS).cast::<Ptr>());
        {
            let range1: Ptr = this.add(RIGGED_OBJECT_MODEL_ID);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((4i64 as isize) * 4);
            while begin1 != end1 {
                {
                    let i: i32 = *begin1.cast::<i32>();
                    {
                        ffi::models_delete_model(ffi::models_instance(), i);
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 4);
            }
        }
        {
            let range1_2: Ptr = this.add(RIGGED_OBJECT_MORPH_TARGETS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<496>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<496>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let morph_target: Ptr = view::cursor(begin1_2);
                    {
                        ffi::morph_target_dispose(morph_target);
                    }
                }
                view::advance_cursor(begin1_2, 496);
            }
        }
        {
            let mut i_2: i32 = 0i32;
            while i_2 < 4i32 {
                {
                    ffi::delete_vbo_ring_container(
                        *(array_element::<8>(
                            this.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO0),
                            i_2 as isize,
                        ))
                        .cast::<Ptr>(),
                    );
                    ffi::delete_vbo_ring_container(
                        *(array_element::<8>(
                            this.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO1),
                            i_2 as isize,
                        ))
                        .cast::<Ptr>(),
                    );
                    ffi::delete_vbo_ring_container(
                        *(array_element::<8>(
                            this.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO2),
                            i_2 as isize,
                        ))
                        .cast::<Ptr>(),
                    );
                    ffi::delete_vbo_ring_container(
                        *(array_element::<8>(
                            this.add(RIGGED_OBJECT_TEX_TRANSFORM_VBO),
                            i_2 as isize,
                        ))
                        .cast::<Ptr>(),
                    );
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        ffi::blood_surface_dispose(this.add(RIGGED_OBJECT_BLOOD_SURFACE));
    }
}

// ASGetBindMatrix
pub(crate) unsafe extern "C" fn as_get_bind_matrix(
    output: Ptr,
    skeleton: Ptr,
    which_bone: i32,
) -> Ptr {
    unsafe {
        let mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let mat = mat_storage.create(|dst| {
            ffi::init_mat4_2(dst);
        });
        let p_bone: Ptr =
            view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES)).get(which_bone as u64);
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::mat4_set_translation_part(
                mat,
                tmp.create(|dst| {
                    ffi::star(dst, p_bone.add(PHYSICS_BONE_INITIAL_POSITION), -1.0f32);
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
            ffi::mat4_assign(
                mat,
                tmp_3.create(|dst| {
                    ffi::mat4_star(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::transpose(dst, p_bone.add(PHYSICS_BONE_INITIAL_ROTATION));
                        }),
                        mat,
                    );
                }),
            );
        }
        ffi::init_mat4(output, mat);
        output
    }
}

// RiggedObject::GetTimeBetweenLastTwoAnimUpdates
pub(crate) unsafe extern "C" fn rigged_object_get_time_between_last_two_anim_updates(
    this: Ptr,
) -> i32 {
    unsafe {
        *this
            .add(RIGGED_OBJECT_MAX_TIME_UNTIL_NEXT_ANIM_UPDATE)
            .cast::<i32>()
    }
}

// RiggedObject::GetTimeSinceLastAnimUpdate
pub(crate) unsafe extern "C" fn rigged_object_get_time_since_last_anim_update(this: Ptr) -> i32 {
    unsafe { (*this.add(RIGGED_OBJECT_CURR_ANIM_UPDATE_TIME).cast::<i32>()).wrapping_neg() }
}

// RiggedObject::CalcRootBoneVelocity
pub(crate) unsafe extern "C" fn rigged_object_calc_root_bone_velocity(this: Ptr) {
    unsafe {
        let pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let pos = pos_storage.create(|dst| {
            (view::Components::<3>::splat(0.0f32)).store(dst);
        });
        let old_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let old_pos = old_pos_storage.create(|dst| {
            (view::Components::<3>::splat(0.0f32)).store(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::mat4_star_2(
                    view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES))
                        .get(0i32 as u64),
                    pos,
                )
                .store(dst);
            }))
            .store(pos);
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_2.create(|dst| {
                ffi::mat4_star_2(this.add(RIGGED_OBJECT_OLD_ROOT_BONE), old_pos).store(dst);
            }))
            .store(old_pos);
        }
        ffi::mat4_assign(
            this.add(RIGGED_OBJECT_OLD_ROOT_BONE),
            view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES)).get(0i32 as u64),
        );
        {
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            *this.add(RIGGED_OBJECT_VELOCITY).cast::<f32>() =
                ffi::length(tmp_3.create(|dst| {
                    view::Components::<3>::load(pos)
                        .sub(view::Components::<3>::load(old_pos))
                        .store(dst);
                })) / (ffi::timer_get_wall_time(ffi::global_game_timer())
                    - *this.add(RIGGED_OBJECT_OLD_TIME).cast::<f32>());
        }
        *this.add(RIGGED_OBJECT_OLD_TIME).cast::<f32>() =
            ffi::timer_get_wall_time(ffi::global_game_timer());
    }
}

// RiggedObject::NetworkRig
pub(crate) unsafe extern "C" fn rigged_object_network_rig(this: Ptr) -> Ptr {
    unsafe {
        let skeleton = this.add(RIGGED_OBJECT_SKELETON);
        let physical = view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES));
        let count = physical.len();
        let rig = this.add(RIGGED_OBJECT_NETWORK_RIG);
        let links = rig.add(RIG_LINKS);
        let order = rig.add(RIG_ORDER);
        let cached_scale = this.add(RIGGED_OBJECT_NETWORK_RIG_SCALE).cast::<f32>();
        let scale = this
            .add(RIGGED_OBJECT_MODEL_CHAR_SCALE)
            .cast::<f32>()
            .read();
        if view::elements::<28>(links).len() == count
            && view::elements::<4>(order).len() == count
            && cached_scale.read() == scale
        {
            return rig;
        }

        let topology = view::elements::<24>(skeleton.add(SKELETON_BONES));
        let bones: Vec<_> = (0..count)
            .map(|index| {
                let bone = physical.get(index);
                network_rig::Bind {
                    ends: if index < topology.len() {
                        topology
                            .get(index)
                            .add(BONE_POINTS)
                            .cast::<[i32; 2]>()
                            .read()
                    } else {
                        [-1; 2]
                    },
                    origin: bone
                        .add(PHYSICS_BONE_INITIAL_POSITION)
                        .cast::<crate::movement::Vec3>()
                        .read(),
                    rotation: bone
                        .add(PHYSICS_BONE_INITIAL_ROTATION)
                        .cast::<[f32; 16]>()
                        .read(),
                    present: !bone
                        .add(PHYSICS_BONE_BULLET_OBJECT)
                        .cast::<Ptr>()
                        .read()
                        .is_null(),
                }
            })
            .collect();
        crate::snapshot::frame::LINKS.resize(links, count);
        view::records::WORD.resize(order, count);
        network_rig::build_links(
            &bones,
            view::elements::<12>(skeleton.add(SKELETON_POINTS)).read_slice(),
            scale,
            view::elements::<28>(links).write_slice(),
            view::elements::<4>(order).write_slice(),
        );
        cached_scale.write(scale);
        rig
    }
}

pub(super) unsafe fn network_matrix(
    rig: Ptr,
    bone: Ptr,
    rotation: &crate::movement::Quaternion,
    position: &crate::movement::Vec3,
    scale: f32,
    attachment: bool,
) -> [f32; 16] {
    unsafe {
        crate::network_rig::display(
            &*bone.add(PHYSICS_BONE_INITIAL_ROTATION).cast(),
            &*bone.add(PHYSICS_BONE_INITIAL_POSITION).cast(),
            rig.add(RIGGED_OBJECT_MODEL_CHAR_SCALE).cast::<f32>().read(),
            rotation,
            position,
            scale,
            attachment,
        )
    }
}

// RiggedObject::PreDrawFrame
pub(crate) unsafe extern "C" fn rigged_object_pre_draw_frame(this: Ptr, _curr_game_time: f32) {
    unsafe {
        let _online: Ptr = ffi::online_instance();
        if *ffi::global_g_debug_runtime_disable_rigged_object_pre_draw_frame().cast::<bool>() {
            return;
        }
        ffi::rigged_object_calc_root_bone_velocity(this);
        if !(*this.add(RIGGED_OBJECT_NETWORK_PROXY).cast::<bool>()) {
            let _p675 = crate::graphics::frame_timers::zone(c"RiggedObject::PreDrawFrame");
            {
                let _p677 = crate::graphics::frame_timers::zone(c"needs_matrix_update");
                display::pose(this);
            }
        }
        ffi::blood_surface_pre_draw_frame(
            this.add(RIGGED_OBJECT_BLOOD_SURFACE),
            (ffi::textures_get_width(
                ffi::textures_instance(),
                this.add(RIGGED_OBJECT_TEXTURE_REF),
            ))
            .wrapping_div(4i32),
            (ffi::textures_get_height(
                ffi::textures_instance(),
                this.add(RIGGED_OBJECT_TEXTURE_REF),
            ))
            .wrapping_div(4i32),
        );
        mounts::apply(this, None);
    }
}

mod display;
mod morphs;
mod mounts;
pub(crate) use mounts::{fit_mount, follow};

// RiggedObject::StoreNetworkBones
pub(crate) unsafe extern "C" fn rigged_object_store_network_bones(this: Ptr) {
    unsafe {
        let num_bones: i32 =
            view::elements::<112>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES))
                .len() as i32;
        {};
        ffi::vector_resize_4(this.add(RIGGED_OBJECT_NETWORK_BONES), num_bones as u64);
        *this
            .add(RIGGED_OBJECT_NETWORK_BONES_HOST_WALLTIME)
            .cast::<f32>() = ffi::timer_get_wall_time(ffi::global_game_timer());
        {
            let mut j: i32 = 0i32;
            while j < num_bones {
                'body_1: {
                    let p_bone: Ptr = view::elements::<112>(
                        this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
                    )
                    .get(j as u64);
                    let b_o: Ptr = *p_bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>();
                    if b_o.is_null() {
                        break 'body_1;
                    }
                    let network_bone_storage = std::pin::pin!(Storage::<64>::new(None));
                    let network_bone = network_bone_storage.create(|dst| {
                        ffi::init_network_bone(dst);
                    });
                    {
                        let tmp = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_2.create(|dst| {
                            ffi::div(
                                dst,
                                tmp.create(|dst| {
                                    ffi::star(
                                        dst,
                                        p_bone.add(PHYSICS_BONE_INITIAL_POSITION),
                                        -1.0f32,
                                    );
                                }),
                                *this.add(RIGGED_OBJECT_MODEL_CHAR_SCALE).cast::<f32>(),
                            );
                        }))
                        .store(network_bone.add(NETWORK_BONE_TRANSLATION0));
                    }
                    *network_bone
                        .add(NETWORK_BONE_MODEL_CHAR_SCALE)
                        .cast::<f32>() = *this.add(RIGGED_OBJECT_MODEL_CHAR_SCALE).cast::<f32>();
                    {
                        let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
                        let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::quaternion_assign(
                            network_bone.add(NETWORK_BONE_ROTATION0),
                            tmp_4.create(|dst| {
                                ffi::quaternion_from_mat4(
                                    dst,
                                    tmp_3.create(|dst| {
                                        ffi::transpose(
                                            dst,
                                            p_bone.add(PHYSICS_BONE_INITIAL_ROTATION),
                                        );
                                    }),
                                );
                            }),
                        );
                    }
                    {
                        let tmp_5 = std::pin::pin!(Storage::<64>::new(None));
                        let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::quaternion_assign(
                            network_bone.add(NETWORK_BONE_ROTATION1),
                            tmp_6.create(|dst| {
                                ffi::quaternion_from_mat4(
                                    dst,
                                    tmp_5.create(|dst| {
                                        ffi::mat4_get_rotation_part(
                                            dst,
                                            b_o.add(BULLET_OBJECT_TRANSFORM),
                                        );
                                    }),
                                );
                            }),
                        );
                    }
                    {
                        let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_7.create(|dst| {
                            ffi::mat4_get_translation_part(b_o.add(BULLET_OBJECT_TRANSFORM))
                                .store(dst);
                        }))
                        .store(network_bone.add(NETWORK_BONE_TRANSLATION1));
                    }
                    *network_bone.add(NETWORK_BONE_SCALE).cast::<f32>() =
                        *((view::elements::<112>(
                            this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
                        )
                        .get(j as u64))
                        .add(PHYSICS_BONE_DISPLAY_SCALE))
                        .cast::<f32>();
                    ffi::network_bone_assign(
                        view::elements::<64>(this.add(RIGGED_OBJECT_NETWORK_BONES)).get(j as u64),
                        network_bone,
                    );
                }
                j = j.wrapping_add(1i32);
            }
        }
    }
}

// RiggedObject::StoreNetworkMorphTargets
pub(crate) unsafe extern "C" fn rigged_object_store_network_morph_targets(this: Ptr) {
    unsafe {
        morph_packets::publish(this);
    }
}

// RiggedObject::PreDrawCamera
pub(crate) unsafe extern "C" fn rigged_object_pre_draw_camera(this: Ptr, _curr_game_time: f32) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        if *ffi::global_g_debug_runtime_disable_rigged_object_pre_draw_camera().cast::<bool>() {
            return;
        }
        let _p831 = crate::graphics::frame_timers::zone(c"RiggedObject::PreDraw");
        this.add(RIGGED_OBJECT_NEED_VBO_UPDATE).write_bytes(1, 4);
        crate::graphics::graphics::apply_state(
            ffi::graphics_instance(),
            crate::graphics::state::GlState::ACTOR,
        );
        *this.add(RIGGED_OBJECT_SHADOW_GROUP_ID).cast::<i32>() = 1i32.wrapping_neg();
        this.add(RIGGED_OBJECT_LOD_LEVEL)
            .cast::<i32>()
            .write(display::lod(this, online));
        {
            let _p843 = crate::graphics::frame_timers::zone(c"ApplyBoneMatricesToModel");
            ffi::rigged_object_apply_bone_matrices_to_model(
                this,
                false,
                *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>(),
            );
        }
    }
}

// ClosestPointsBetweenTwoLineSegments
pub(crate) unsafe extern "C" fn closest_points_between_two_line_segments(
    a: Ptr,
    b: Ptr,
    c: Ptr,
    d: Ptr,
    ab_closest: Ptr,
    cd_closest: Ptr,
) {
    unsafe {
        // Create two vectors perpendicular to AB
        let ab_len: f32 = ffi::distance(a, b);
        let ab_dir_storage = std::pin::pin!(Storage::<12>::new(None));
        let ab_dir = ab_dir_storage.create(|dst| {
            view::Components::<3>::load(b)
                .sub(view::Components::<3>::load(a))
                .store(dst);
        });
        if ab_len != 0.0f32 {
            {
                let target = ab_dir;
                view::Components::<3>::load(target)
                    .div(view::Components::<3>::splat(ab_len))
                    .store(target)
            };
        }
        let ab_perp_storage = std::pin::pin!(Storage::<24>::new(None));
        let ab_perp = ab_perp_storage.create(|dst| crate::math::values::clear::<6>(dst));
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>([
                    -(*(ab_dir.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()),
                    *(ab_dir.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>(),
                    0.0f32,
                ]))
                .store(dst);
            }))
            .store(ab_perp);
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_2.create(|dst| {
                view::Components::<3>::load(ab_dir)
                    .cross(view::Components::<3>::load(ab_perp))
                    .store(dst);
            }))
            .store(ab_perp.wrapping_add(12));
        }
        // Flatten start and end onto plane defined by AB
        let rel_c_storage = std::pin::pin!(Storage::<12>::new(None));
        let rel_c = rel_c_storage.create(|dst| {
            view::Components::<3>::load(c)
                .sub(view::Components::<3>::load(a))
                .store(dst);
        });
        let rel_d_storage = std::pin::pin!(Storage::<12>::new(None));
        let rel_d = rel_d_storage.create(|dst| {
            view::Components::<3>::load(d)
                .sub(view::Components::<3>::load(a))
                .store(dst);
        });
        let flat_c_storage = std::pin::pin!(Storage::<8>::new(None));
        let flat_c = flat_c_storage.create(|dst| {
            (view::Components::<2>([
                view::Components::<3>::load(ab_perp).dot(view::Components::<3>::load(rel_c)),
                view::Components::<3>::load(ab_perp.wrapping_add(12))
                    .dot(view::Components::<3>::load(rel_c)),
            ]))
            .store(dst);
        });
        let flat_d_storage = std::pin::pin!(Storage::<8>::new(None));
        let flat_d = flat_d_storage.create(|dst| {
            (view::Components::<2>([
                view::Components::<3>::load(ab_perp).dot(view::Components::<3>::load(rel_d)),
                view::Components::<3>::load(ab_perp.wrapping_add(12))
                    .dot(view::Components::<3>::load(rel_d)),
            ]))
            .store(dst);
        });
        // Find vector perpendicular to flat CD
        let flat_cd_dir_storage = std::pin::pin!(Storage::<8>::new(None));
        let flat_cd_dir = {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            flat_cd_dir_storage.create(|dst| {
                ffi::normalize(
                    dst,
                    tmp_3.create(|dst| {
                        ffi::vec2_sub(dst, flat_d, flat_c);
                    }),
                );
            })
        };
        let perp_dir_storage = std::pin::pin!(Storage::<8>::new(None));
        let perp_dir = perp_dir_storage.create(|dst| {
            (view::Components::<2>([
                -(*(flat_cd_dir.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()),
                *(flat_cd_dir.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>(),
            ]))
            .store(dst);
        });
        // Move flat line so it intersects origin
        let shift_storage = std::pin::pin!(Storage::<8>::new(None));
        let shift = shift_storage.create(|dst| {
            view::Components::<2>::load(perp_dir)
                .mul(view::Components::<2>::splat(
                    view::Components::<2>::load(flat_c).dot(view::Components::<2>::load(perp_dir)),
                ))
                .store(dst);
        });
        {
            let target = flat_c;
            view::Components::<2>::load(target)
                .sub(view::Components::<2>::load(shift))
                .store(target)
        };
        {
            let target = flat_d;
            view::Components::<2>::load(target)
                .sub(view::Components::<2>::load(shift))
                .store(target)
        };
        // Find intersection point with origin in the space of flat CD
        let mut t: f32 = 0.0f32;
        let flat_dir_storage = std::pin::pin!(Storage::<8>::new(None));
        let flat_dir = flat_dir_storage.create(|dst| {
            ffi::vec2_sub(dst, flat_d, flat_c);
        });
        if *(flat_dir.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>() != 0.0f32 {
            t = -(*(flat_c.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
                / *(flat_dir.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>();
        } else {
            if *(flat_dir.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>() != 0.0f32
            {
                t = -(*(flat_c.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>())
                    / *(flat_dir.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>();
            }
        }
        // Clamp point to bounds of line segment CD
        {
            t = crate::math::scalar::minimum::<f32>(
                1.0f32,
                crate::math::scalar::maximum::<f32>(0.0f32, t),
            );
        }
        // Find CD point in world space
        {
            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_8.create(|dst| {
                view::Components::<3>::load(c)
                    .add(view::Components::<3>::load(tmp_7.create(|dst| {
                        ffi::star(
                            dst,
                            tmp_6.create(|dst| {
                                view::Components::<3>::load(d)
                                    .sub(view::Components::<3>::load(c))
                                    .store(dst);
                            }),
                            t,
                        );
                    })))
                    .store(dst);
            }))
            .store(cd_closest);
        }
        // Find the point on AB nearest to the closest point on CD
        let mut t2: f32 = 0.0f32;
        if ab_len != 0.0f32 {
            {
                let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                t2 = view::Components::<3>::load(ab_dir).dot(view::Components::<3>::load(
                    tmp_9.create(|dst| {
                        view::Components::<3>::load(cd_closest)
                            .sub(view::Components::<3>::load(a))
                            .store(dst);
                    }),
                )) / ab_len;
            }
        }
        // Clamp point to bounds of line segment AB
        {
            t2 = crate::math::scalar::minimum::<f32>(
                1.0f32,
                crate::math::scalar::maximum::<f32>(0.0f32, t2),
            );
        }
        // Find AB point in world space
        {
            let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_14.create(|dst| {
                view::Components::<3>::load(a)
                    .add(view::Components::<3>::load(tmp_13.create(|dst| {
                        ffi::star(
                            dst,
                            tmp_12.create(|dst| {
                                view::Components::<3>::load(b)
                                    .sub(view::Components::<3>::load(a))
                                    .store(dst);
                            }),
                            t2,
                        );
                    })))
                    .store(dst);
            }))
            .store(ab_closest);
        }
    }
}

pub(super) unsafe fn invalidate_history(rig: Ptr) {
    if !rig.is_null() {
        unsafe {
            rig.add(RIGGED_OBJECT_TAA_BONES_FRAME)
                .cast::<u64>()
                .write(u64::MAX);
        }
    }
}

// RiggedObject::ClientBeforeDraw
pub(crate) unsafe extern "C" fn rigged_object_client_before_draw(this: Ptr) {
    unsafe {
        if *this.add(RIGGED_OBJECT_NETWORK_PROXY).cast::<bool>() {
            if view::elements::<64>(this.add(RIGGED_OBJECT_NETWORK_DISPLAY_BONE_MATRICES)).len()
                == view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES)).len()
            {
                // Replace this with a better routine in the future, where we just use the network bone matrices on a client when rendering.
                ffi::vector_assign(
                    this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES),
                    this.add(RIGGED_OBJECT_NETWORK_DISPLAY_BONE_MATRICES),
                );
            }
        }
    }
}

// The script method has no projection or pass arguments. Supply both
// exactly as MovementObject does when drawing the character in the scene.
unsafe extern "C" fn script_draw(this: Ptr) {
    use crate::graphics::camera::{active, camera_get_proj_matrix, camera_get_view_matrix};
    unsafe {
        let cam = active::current();
        if cam.is_null() {
            return;
        }
        let mut proj = [0f32; 16];
        let mut view = [0f32; 16];
        let mut pv = [0f32; 16];
        camera_get_proj_matrix(proj.as_mut_ptr().cast(), cam);
        camera_get_view_matrix(view.as_mut_ptr().cast(), cam);
        crate::math::mat4::mat4_star(
            pv.as_mut_ptr().cast(),
            proj.as_mut_ptr().cast(),
            view.as_mut_ptr().cast(),
        );
        rigged_object_draw_rigged_object(this, pv.as_mut_ptr().cast(), K_FULL_DRAW);
    }
}

// RiggedObject::DrawRiggedObject
pub(crate) unsafe extern "C" fn rigged_object_draw_rigged_object(
    this: Ptr,
    proj_view_matrix: Ptr,
    type_value: u32,
) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_rigged_object_draw().cast::<bool>() {
            return;
        }
        let _p944 = crate::graphics::frame_timers::gpu_zone(c"RiggedObject::DrawRiggedObject()");
        if (type_value as i32) == (K_FULL_DRAW as i32) {
            *this.add(RIGGED_OBJECT_LAST_DRAW_TIME).cast::<f32>() =
                *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>();
        }
        let draw_animation_bones_xray: bool = false;
        let graphics: Ptr = ffi::graphics_instance();
        let textures: Ptr = ffi::textures_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let cam: Ptr = ffi::active_cameras_get();
        if false && *this.add(RIGGED_OBJECT_ANIMATED).cast::<bool>() {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::bullet_world_draw(
                    ffi::unique_ptr_get(
                        this.add(RIGGED_OBJECT_SKELETON)
                            .add(SKELETON_COL_BULLET_WORLD),
                    ),
                    tmp.create(|dst| {
                        ffi::sky_get_specular_cube_map_texture(
                            dst,
                            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY))
                                .cast::<Ptr>(),
                        );
                    }),
                );
            }
            return;
        }
        if *this.add(RIGGED_OBJECT_MODEL_ID).cast::<i32>() == 1i32.wrapping_neg() {
            return;
        }
        crate::graphics::graphics::apply_state(graphics, crate::graphics::state::GlState::ACTOR);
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
        // Overgrowth Online (GL 4.6 stage 4a): skinned on the GPU, the only way now (named
        // as GetShaderNames preloads it: the define before the pass's suffix)
        // (Overgrowth Online TAA: the scene's full draw also writes the motion)
        let temporal_motion: bool =
            ((type_value as i32) == (K_FULL_DRAW as i32)) && ffi::temporal_in_scene();
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::format_string(
                *shader_str.cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s #GPU_SKINNING %s"),
                view::characters(
                    (ffi::asset_ref_get(this.add(RIGGED_OBJECT_OFC))).add(OBJECT_FILE_SHADER_NAME),
                )
                .first,
                if temporal_motion {
                    view::characters(tmp_2.create(|dst| {
                        ffi::temporal_motion_suffix(
                            dst,
                            *ffi::global_global_shader_suffix().cast::<Ptr>(),
                        );
                    }))
                    .first
                } else {
                    *ffi::global_global_shader_suffix().cast::<Ptr>()
                },
            );
        }
        let the_shader: i32 = {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_program(
                shaders,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, *shader_str.cast::<Ptr>());
                }),
            )
        };
        if the_shader != 1i32.wrapping_neg() {
            ffi::shaders_set_program(shaders, the_shader);
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4(
                    shaders,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"mvp"));
                    }),
                    ffi::mat4_as_const_float(proj_view_matrix),
                );
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4(
                    shaders,
                    tmp_5.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"projection_view_mat"));
                    }),
                    ffi::mat4_as_const_float(proj_view_matrix),
                );
            }
            // Draw-time overrides leave the saved outfit and its palette intact.
            let appearance_storage = std::pin::pin!(Storage::<16>::new(None));
            let appearance = appearance_storage.create(|dst| {
                (view::Components::<4>::splat(0.0f32)).store(dst);
            });
            if (*this.add(RIGGED_OBJECT_CHAR_ID).cast::<i32>() >= 0i32) && ffi::pv_p_rules_active()
            {
                let color: i32 = {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::pv_p_rules_trait(
                        *this.add(RIGGED_OBJECT_CHAR_ID).cast::<i32>(),
                        tmp_6.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"color"));
                        }),
                    )
                };
                let camo: i32 = {
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::pv_p_rules_trait(
                        *this.add(RIGGED_OBJECT_CHAR_ID).cast::<i32>(),
                        tmp_7.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"camo"));
                        }),
                    )
                };
                {
                    let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
                    view::Components::<4>::load(tmp_10.create(|dst| {
                        ({
                            let v = view::Components::<3>::load(if color > 0i32 {
                                tmp_8.create(|dst| {
                                    ffi::online_lobby_team_color(color).store(dst);
                                })
                            } else {
                                tmp_9.create(|dst| {
                                    (view::Components::<3>::splat(0.0f32)).store(dst);
                                })
                            })
                            .0;
                            view::Components::<4>([
                                v[0],
                                v[1],
                                v[2],
                                (if camo == 2i32 {
                                    0.78_f32
                                } else {
                                    if camo == 1i32 { 0.32_f32 } else { 0.0f32 }
                                }),
                            ])
                        })
                        .store(dst);
                    }))
                    .store(appearance);
                }
            }
            {
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_vec4(
                    shaders,
                    tmp_11.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"pvp_appearance"));
                    }),
                    appearance,
                );
            }
            // A character shown from another machine's stream: its pose in every pass (the
            // depth and shadow passes come before Draw's ClientBeforeDraw, and skinning per
            // pass, they'd show PreDrawFrame's own pose: black patches where they disagree)
            let bones: Ptr = if *this.add(RIGGED_OBJECT_NETWORK_PROXY).cast::<bool>()
                && (view::elements::<64>(this.add(RIGGED_OBJECT_NETWORK_DISPLAY_BONE_MATRICES))
                    .len()
                    == view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES)).len())
            {
                this.add(RIGGED_OBJECT_NETWORK_DISPLAY_BONE_MATRICES)
            } else {
                this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES)
            };
            if !(view::elements::<64>(bones).is_empty()) {
                // Overgrowth Online (GL 4.6 stage 4a): the bones in the frame ring, read by
                // the vertex shader as texels of a buffer texture (a uniform array indexed
                // per vertex is served from constant memory, which serializes)
                let bytes: u64 = (view::elements::<64>(bones).len()).wrapping_mul(64u64);
                let a_storage = std::pin::pin!(Storage::<16>::new(None));
                let a = a_storage.put(ffi::frame_ring_allocate(bytes, 16i32 as u64));
                ffi::memcpy(
                    *a.add(ALLOCATION_PTR).cast::<Ptr>(),
                    (view::elements::<64>(bones).get(0i32 as u64)).add(MAT4_ENTRIES),
                    bytes,
                );
                ffi::textures_bind_frame_ring_texels(textures, 20i32);
                {
                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_13 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_12.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"bone_base"));
                        }),
                        tmp_13.put(
                            (*a.add(ALLOCATION_OFFSET).cast::<u32>()).wrapping_div(16i32 as u32)
                                as i32,
                        ),
                    );
                }
                // Motion blur also needs the previous displayed pose when
                // temporal AA is disabled, e.g. in split screen.
                let proxy_blur = type_value == K_FULL_DRAW
                    && this.add(RIGGED_OBJECT_NETWORK_PROXY).cast::<bool>().read()
                    && display::motion_blur(graphics);
                if temporal_motion || proxy_blur {
                    display::remember(this, bones);
                }
                if temporal_motion {
                    let prev: Ptr = if view::elements::<64>(this.add(RIGGED_OBJECT_TAA_BONES)).len()
                        == view::elements::<64>(bones).len()
                    {
                        this.add(RIGGED_OBJECT_TAA_BONES)
                    } else {
                        bones
                    };
                    let p_storage = std::pin::pin!(Storage::<16>::new(None));
                    let p = p_storage.put(ffi::frame_ring_allocate(bytes, 16i32 as u64));
                    ffi::memcpy(
                        *p.add(ALLOCATION_PTR).cast::<Ptr>(),
                        (view::elements::<64>(prev).get(0i32 as u64)).add(MAT4_ENTRIES),
                        bytes,
                    );
                    {
                        let tmp_14 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_15 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::shaders_set_uniform_int(
                            shaders,
                            tmp_14.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"prev_bone_base"));
                            }),
                            tmp_15.put(
                                (*p.add(ALLOCATION_OFFSET).cast::<u32>()).wrapping_div(16i32 as u32)
                                    as i32,
                            ),
                        );
                    }
                    crate::graphics::temporal::bind_matrices(shaders);
                }
            }
        } else {
            ffi::shaders_no_program(shaders);
        }
        if *this.add(RIGGED_OBJECT_MODEL_ID).cast::<i32>() != 1i32.wrapping_neg() {
            let model: Ptr = ffi::models_get_model(
                ffi::models_instance(),
                *(array_element::<4>(
                    this.add(RIGGED_OBJECT_MODEL_ID),
                    *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() as isize,
                ))
                .cast::<i32>(),
            );
            ffi::graphics_debug_trace_print(
                graphics,
                view::characters(model.add(MODEL_PATH)).first,
            );
            ffi::textures_bind_blank_texture(textures, 7i32);
            if (type_value as i32) == (K_FULL_DRAW as i32) {
                let _p1052 = crate::graphics::frame_timers::gpu_zone(c"Set up full draw state");
                if *this
                    .add(RIGGED_OBJECT_BLOOD_SURFACE)
                    .add(BLOOD_SURFACE_BLOOD_TEX_MIPMAP_DIRTY)
                    .cast::<bool>()
                {
                    ffi::textures_generate_mipmap(
                        ffi::textures_instance(),
                        this.add(RIGGED_OBJECT_BLOOD_SURFACE)
                            .add(BLOOD_SURFACE_BLOOD_TEX),
                    );
                    *this
                        .add(RIGGED_OBJECT_BLOOD_SURFACE)
                        .add(BLOOD_SURFACE_BLOOD_TEX_MIPMAP_DIRTY)
                        .cast::<bool>() = false;
                }
                let shadow_matrix_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                let shadow_matrix = shadow_matrix_storage.create(|dst| {
                    ffi::init_vector_2(dst);
                });
                ffi::vector_resize_5(shadow_matrix, 4i32 as u64);
                {
                    let mut i: i32 = 0i32;
                    while i < 4i32 {
                        {
                            {
                                let tmp_18 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::mat4_assign(
                                    view::elements::<64>(shadow_matrix).get(i as u64),
                                    tmp_18.create(|dst| {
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
                        let tmp_19 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::mat4_assign(
                            view::elements::<64>(shadow_matrix).get(3i32 as u64),
                            tmp_19.create(|dst| {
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
                    let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_mat4_array(
                        shaders,
                        tmp_20.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"shadow_matrix"));
                        }),
                        shadow_matrix,
                    );
                }
                {
                    let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_22 = std::pin::pin!(Storage::<12>::new(None));
                    ffi::shaders_set_uniform_vec3(
                        shaders,
                        tmp_21.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"cam_pos"));
                        }),
                        tmp_22.create(|dst| {
                            ffi::camera_get_pos(ffi::active_cameras_get()).store(dst);
                        }),
                    );
                }
                {
                    let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_vec3(
                        shaders,
                        tmp_23.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"ws_light"));
                        }),
                        ((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_PRIMARY_LIGHT))
                        .add(SCENE_LIGHT_POS),
                    );
                }
                {
                    let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_25 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::shaders_set_uniform_vec4(
                        shaders,
                        tmp_24.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"primary_light_color"));
                        }),
                        tmp_25.create(|dst| {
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
                {
                    let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_27 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_float(
                        shaders,
                        tmp_26.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"time"));
                        }),
                        tmp_27.put(ffi::timer_get_render_time(ffi::global_game_timer())),
                    );
                }
                {
                    let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_29 = std::pin::pin!(Storage::<12>::new(None));
                    ffi::shaders_set_uniform_vec3(
                        shaders,
                        tmp_28.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"blood_tint"));
                        }),
                        tmp_29.create(|dst| {
                            (view::Components::<3>([
                                (1i32.wrapping_neg() as f32),
                                (1i32.wrapping_neg() as f32),
                                (1i32.wrapping_neg() as f32),
                            ]))
                            .store(dst);
                        }),
                    );
                }
                {
                    let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_vec3(
                        shaders,
                        tmp_30.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"blood_tint"));
                        }),
                        ffi::graphics_config_blood_color(
                            ffi::graphics_instance().add(GRAPHICS_CONFIG),
                        ),
                    );
                }
                let ambient_cube_color_vec_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                let ambient_cube_color_vec = ambient_cube_color_vec_storage.create(|dst| {
                    ffi::init_vector_3(dst);
                });
                ffi::vector_reserve(ambient_cube_color_vec, 6i32 as u64);
                {
                    let range3: Ptr = this.add(RIGGED_OBJECT_AMBIENT_CUBE_COLOR);
                    let mut begin3: Ptr = range3;
                    let end3: Ptr = range3.wrapping_offset((6i64 as isize) * 12);
                    while begin3 != end3 {
                        {
                            let i_2: Ptr = begin3;
                            {
                                ffi::vector_push_back_2(ambient_cube_color_vec, i_2);
                            }
                        }
                        begin3 = begin3.wrapping_offset((1i32 as isize) * 12);
                    }
                }
                {
                    let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_vec3_array(
                        shaders,
                        tmp_31.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"ambient_cube_color"));
                        }),
                        ambient_cube_color_vec,
                    );
                }
                {
                    let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_vec3_array(
                        shaders,
                        tmp_32.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"tint_palette"));
                        }),
                        this.add(RIGGED_OBJECT_PALETTE_COLORS_SRGB),
                    );
                }
                if *(((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                .add(LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED))
                .cast::<bool>()
                    && ffi::texture_ref_valid(
                        ((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                        .add(LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER),
                    )
                {
                    {
                        let tmp_33 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_34 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::shaders_set_uniform_int(
                            shaders,
                            tmp_33.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"num_tetrahedra"));
                            }),
                            tmp_34.put(ffi::light_probe_collection_shader_num_tetrahedra(
                                (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                            )),
                        );
                    }
                    {
                        let tmp_35 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_36 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::shaders_set_uniform_int(
                            shaders,
                            tmp_35.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"num_light_probes"));
                            }),
                            tmp_36.put(ffi::light_probe_collection_shader_num_light_probes(
                                (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                            )),
                        );
                    }
                    {
                        let tmp_37 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_vec3(
                            shaders,
                            tmp_37.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"grid_bounds_min"));
                            }),
                            (((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                            .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP))
                            .add(GRID_LOOKUP_BOUNDS),
                        );
                    }
                    {
                        let tmp_38 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_vec3(
                            shaders,
                            tmp_38.create(|dst| {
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
                        let tmp_39 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_int(
                            shaders,
                            tmp_39.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"subdivisions_x"));
                            }),
                            (((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                            .add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP))
                            .add(GRID_LOOKUP_SUBDIVISIONS),
                        );
                    }
                    {
                        let tmp_40 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_int(
                            shaders,
                            tmp_40.create(|dst| {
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
                        let tmp_41 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_int(
                            shaders,
                            tmp_41.create(|dst| {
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
                        let tmp_42 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::shaders_set_uniform_int_2(
                            shaders,
                            ffi::shaders_get_tex_uniform(shaders, 12i32),
                            tmp_42.put(12i32),
                        );
                    }
                    {
                        let tmp_43 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::shaders_set_uniform_int_2(
                            shaders,
                            ffi::shaders_get_tex_uniform(shaders, 11i32),
                            tmp_43.put(11i32),
                        );
                    }
                }
                {
                    let tmp_44 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_45 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_44.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"reflection_capture_num"));
                        }),
                        tmp_45.put(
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
                        let tmp_46 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_mat4_array(
                            shaders,
                            tmp_46.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"reflection_capture_matrix"));
                            }),
                            (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_REF_CAP_MATRIX),
                        );
                    }
                    {
                        let tmp_47 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_mat4_array(
                            shaders,
                            tmp_47.create(|dst| {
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
                {
                    let tmp_48 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_float(
                        shaders,
                        tmp_48.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"haze_mult"));
                        }),
                        (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_HAZE_MULT),
                    );
                }
                let light_volume_matrix_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                let light_volume_matrix = light_volume_matrix_storage.create(|dst| {
                    ffi::init_vector_2(dst);
                });
                let light_volume_matrix_inverse_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                let light_volume_matrix_inverse =
                    light_volume_matrix_inverse_storage.create(|dst| {
                        ffi::init_vector_2(dst);
                    });
                {
                    let range3_2: Ptr = (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_LIGHT_VOLUME_OBJECTS);
                    let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3_2 = begin3_2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3_2).first);
                    });
                    let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3_2 = end3_2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3_2).last);
                    });
                    while view::cursor(begin3_2) != view::cursor(end3_2) {
                        {
                            let obj: Ptr = *view::cursor(begin3_2).cast::<Ptr>();
                            {
                                let mat: Ptr = ffi::object_get_transform(obj);
                                ffi::vector_push_back_3(light_volume_matrix, mat);
                                {
                                    let tmp_49 = std::pin::pin!(Storage::<64>::new(None));
                                    ffi::vector_push_back_4(
                                        light_volume_matrix_inverse,
                                        tmp_49.create(|dst| {
                                            ffi::invert(dst, mat);
                                        }),
                                    );
                                }
                            }
                        }
                        view::advance_cursor(begin3_2, 8);
                    }
                }
                {
                    let tmp_50 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_51 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_50.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"light_volume_num"));
                        }),
                        tmp_51.put(view::elements::<64>(light_volume_matrix).len() as i32),
                    );
                }
                if !(view::elements::<64>(light_volume_matrix).is_empty()) {
                    {};
                    {
                        let tmp_52 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_mat4_array(
                            shaders,
                            tmp_52.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"light_volume_matrix"));
                            }),
                            light_volume_matrix,
                        );
                    }
                    {
                        let tmp_53 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_mat4_array(
                            shaders,
                            tmp_53.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"light_volume_matrix_inverse"));
                            }),
                            light_volume_matrix_inverse,
                        );
                    }
                }
                if (*ffi::global_g_no_reflection_capture().cast::<bool>() as i32) == (false as i32)
                {
                    ffi::textures_bind_texture(
                        textures,
                        (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_CUBEMAPS),
                        19i32,
                    );
                }
                if *ffi::global_g_character_decals_enabled().cast::<bool>() {
                    ffi::scene_graph_bind_decals(
                        *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                        the_shader,
                    );
                }
                ffi::scene_graph_bind_lights(
                    *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                    the_shader,
                );
                if ffi::asset_ref_valid(this.add(RIGGED_OBJECT_TEXTURE_REF)) {
                    ffi::textures_bind_texture_2(
                        textures,
                        this.add(RIGGED_OBJECT_TEXTURE_REF),
                        0i32,
                    );
                }
                if ffi::asset_ref_valid(this.add(RIGGED_OBJECT_NORMAL_TEXTURE_REF)) {
                    ffi::textures_bind_texture_2(
                        textures,
                        this.add(RIGGED_OBJECT_NORMAL_TEXTURE_REF),
                        1i32,
                    );
                }
                let catcher_ref_storage =
                    std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                let _catcher_ref = catcher_ref_storage.create(|dst| {
                    ffi::init_asset_ref(dst);
                });
                let caster_ref_storage =
                    std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                let _caster_ref = caster_ref_storage.create(|dst| {
                    ffi::init_asset_ref(dst);
                });
                if !(*graphics.add(GRAPHICS_DRAWING_SHADOW).cast::<bool>()) {
                    if *ffi::global_g_simple_shadows().cast::<bool>()
                        || !(*ffi::global_g_level_shadows().cast::<bool>())
                    {
                        ffi::textures_bind_texture(
                            textures,
                            graphics.add(GRAPHICS_STATIC_SHADOW_DEPTH_REF),
                            4i32,
                        );
                    } else {
                        ffi::textures_bind_texture(
                            textures,
                            graphics.add(GRAPHICS_CASCADE_SHADOW_DEPTH_REF),
                            4i32,
                        );
                    }
                    ffi::textures_bind_blank_texture(textures, 5i32);
                } else {
                    ffi::textures_bind_blank_texture(textures, 4i32);
                    ffi::textures_bind_blank_texture(textures, 5i32);
                }
                if ffi::texture_ref_valid(this.add(RIGGED_OBJECT_CUBE_MAP)) {
                    ffi::textures_bind_texture(textures, this.add(RIGGED_OBJECT_CUBE_MAP), 2i32);
                } else {
                    {
                        let tmp_54 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::textures_bind_texture(
                            textures,
                            tmp_54.create(|dst| {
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
                }
                let blood_tex_storage =
                    std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                let blood_tex = blood_tex_storage.create(|dst| {
                    ffi::init_texture_ref(
                        dst,
                        this.add(RIGGED_OBJECT_BLOOD_SURFACE)
                            .add(BLOOD_SURFACE_BLOOD_TEX),
                    );
                });
                if ffi::texture_ref_valid(blood_tex) {
                    ffi::textures_bind_texture(textures, blood_tex, 6i32);
                }
                if ffi::asset_ref_valid(this.add(RIGGED_OBJECT_PALETTE_TEXTURE_REF)) {
                    ffi::textures_bind_texture_2(
                        textures,
                        this.add(RIGGED_OBJECT_PALETTE_TEXTURE_REF),
                        8i32,
                    );
                } else {
                    ffi::textures_bind_blank_texture(textures, 8i32);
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
                    ffi::textures_bind_texture(
                        textures,
                        ((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                        .add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX),
                        16i32,
                    );
                }
                ffi::textures_bind_texture(
                    textures,
                    graphics.add(GRAPHICS_SCREEN_COLOR_TEX),
                    17i32,
                );
                ffi::textures_bind_texture(
                    textures,
                    graphics.add(GRAPHICS_SCREEN_DEPTH_TEX),
                    18i32,
                );
            }
            if *(array_element::<1>(
                this.add(RIGGED_OBJECT_NEED_VBO_UPDATE),
                *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() as isize,
            ))
            .cast::<bool>()
            {
                *(array_element::<1>(
                    this.add(RIGGED_OBJECT_NEED_VBO_UPDATE),
                    *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() as isize,
                ))
                .cast::<bool>() = false;
                let _p1163 = crate::graphics::frame_timers::gpu_zone(c"Fill dynamic vbos");
                let model_num_verts: i32 = (view::elements::<4>(model.add(MODEL_VERTICES)).len())
                    .wrapping_div(3i32 as u64) as i32;
                let fur_model_num_verts: i32 =
                    (view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES))
                        .len())
                    .wrapping_div(3i32 as u64) as i32;
                if !(ffi::vbo_ring_container_valid(
                    *(array_element::<8>(
                        this.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO0),
                        *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() as isize,
                    ))
                    .cast::<Ptr>(),
                )) {
                    ffi::vbo_ring_container_set_hint(
                        *(array_element::<8>(
                            this.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO0),
                            *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() as isize,
                        ))
                        .cast::<Ptr>(),
                        (model_num_verts.wrapping_mul(4i32) as u64).wrapping_mul(4u64) as u32,
                        K_VBO_STATIC as i8,
                    );
                    ffi::vbo_ring_container_fill(
                        *(array_element::<8>(
                            this.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO0),
                            *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() as isize,
                        ))
                        .cast::<Ptr>(),
                        (model_num_verts.wrapping_mul(4i32) as u64).wrapping_mul(4u64) as u32,
                        view::elements::<16>(model.add(MODEL_BONE_IDS)).get(0i32 as u64),
                    );
                    ffi::vbo_ring_container_set_hint(
                        *(array_element::<8>(
                            this.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO1),
                            *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() as isize,
                        ))
                        .cast::<Ptr>(),
                        (model_num_verts.wrapping_mul(4i32) as u64).wrapping_mul(4u64) as u32,
                        K_VBO_STATIC as i8,
                    );
                    ffi::vbo_ring_container_fill(
                        *(array_element::<8>(
                            this.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO1),
                            *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() as isize,
                        ))
                        .cast::<Ptr>(),
                        (model_num_verts.wrapping_mul(4i32) as u64).wrapping_mul(4u64) as u32,
                        view::elements::<16>(model.add(MODEL_BONE_WEIGHTS)).get(0i32 as u64),
                    );
                }
                if (view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES)).len()
                    > (0i32 as u64))
                    && !(ffi::vbo_ring_container_valid(
                        this.add(RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO0),
                    ))
                {
                    ffi::vbo_ring_container_set_hint(
                        this.add(RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO0),
                        (fur_model_num_verts.wrapping_mul(4i32) as u64).wrapping_mul(4u64) as u32,
                        K_VBO_STATIC as i8,
                    );
                    ffi::vbo_ring_container_fill(
                        this.add(RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO0),
                        (fur_model_num_verts.wrapping_mul(4i32) as u64).wrapping_mul(4u64) as u32,
                        view::elements::<16>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_BONE_IDS))
                            .get(0i32 as u64),
                    );
                    ffi::vbo_ring_container_set_hint(
                        this.add(RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO1),
                        (fur_model_num_verts.wrapping_mul(4i32) as u64).wrapping_mul(4u64) as u32,
                        K_VBO_STATIC as i8,
                    );
                    ffi::vbo_ring_container_fill(
                        this.add(RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO1),
                        (fur_model_num_verts.wrapping_mul(4i32) as u64).wrapping_mul(4u64) as u32,
                        view::elements::<16>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_BONE_WEIGHTS),
                        )
                        .get(0i32 as u64),
                    );
                }
                ffi::vbo_ring_container_set_hint(
                    *(array_element::<8>(
                        this.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO2),
                        *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() as isize,
                    ))
                    .cast::<Ptr>(),
                    (model_num_verts.wrapping_mul(3i32) as u64).wrapping_mul(4u64) as u32,
                    K_VBO_DYNAMIC as i8,
                );
                ffi::vbo_ring_container_fill(
                    *(array_element::<8>(
                        this.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO2),
                        *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() as isize,
                    ))
                    .cast::<Ptr>(),
                    (model_num_verts.wrapping_mul(3i32) as u64).wrapping_mul(4u64) as u32,
                    view::elements::<12>(model.add(MODEL_MORPH_TRANSFORM_VEC)).get(0i32 as u64),
                );
                display::velocity(this, model, model_num_verts, graphics);
                if (*this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() == 0i32)
                    || !(ffi::vbo_ring_container_valid(
                        *(array_element::<8>(
                            this.add(RIGGED_OBJECT_TEX_TRANSFORM_VBO),
                            *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() as isize,
                        ))
                        .cast::<Ptr>(),
                    ))
                {
                    let _p1203 = crate::graphics::frame_timers::zone(c"tex_transform_vbo");
                    if *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() == 0i32 {
                        ffi::vbo_ring_container_set_hint(
                            *(array_element::<8>(
                                this.add(RIGGED_OBJECT_TEX_TRANSFORM_VBO),
                                *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() as isize,
                            ))
                            .cast::<Ptr>(),
                            (model_num_verts.wrapping_mul(2i32) as u64).wrapping_mul(4u64) as u32,
                            K_VBO_DYNAMIC as i8,
                        );
                        ffi::vbo_ring_container_fill(
                            *(array_element::<8>(
                                this.add(RIGGED_OBJECT_TEX_TRANSFORM_VBO),
                                *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() as isize,
                            ))
                            .cast::<Ptr>(),
                            (model_num_verts.wrapping_mul(2i32) as u64).wrapping_mul(4u64) as u32,
                            view::elements::<8>(model.add(MODEL_TEX_TRANSFORM_VEC))
                                .get(0i32 as u64),
                        );
                    } else {
                        // Was static
                        ffi::vbo_ring_container_set_hint(
                            *(array_element::<8>(
                                this.add(RIGGED_OBJECT_TEX_TRANSFORM_VBO),
                                *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() as isize,
                            ))
                            .cast::<Ptr>(),
                            (model_num_verts.wrapping_mul(2i32) as u64).wrapping_mul(4u64) as u32,
                            K_VBO_STATIC as i8,
                        );
                        ffi::vbo_ring_container_fill(
                            *(array_element::<8>(
                                this.add(RIGGED_OBJECT_TEX_TRANSFORM_VBO),
                                *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() as isize,
                            ))
                            .cast::<Ptr>(),
                            (model_num_verts.wrapping_mul(2i32) as u64).wrapping_mul(4u64) as u32,
                            view::elements::<8>(model.add(MODEL_TEX_TRANSFORM_VEC))
                                .get(0i32 as u64),
                        );
                    }
                }
                if (*this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() == 0i32)
                    && (view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES))
                        .len()
                        != (0i32 as u64))
                {
                    let _p1214 = crate::graphics::frame_timers::zone(c"fur_transform_vec_vbo");
                    ffi::vbo_ring_container_set_hint(
                        this.add(RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO2),
                        (fur_model_num_verts.wrapping_mul(3i32) as u64).wrapping_mul(4u64) as u32,
                        K_VBO_DYNAMIC as i8,
                    );
                    ffi::vbo_ring_container_fill(
                        this.add(RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO2),
                        (fur_model_num_verts.wrapping_mul(3i32) as u64).wrapping_mul(4u64) as u32,
                        view::elements::<12>(
                            this.add(RIGGED_OBJECT_FUR_MODEL)
                                .add(MODEL_MORPH_TRANSFORM_VEC),
                        )
                        .get(0i32 as u64),
                    );
                    if !(ffi::vbo_ring_container_valid(
                        this.add(RIGGED_OBJECT_FUR_TEX_TRANSFORM_VBO),
                    )) {
                        ffi::vbo_ring_container_set_hint(
                            this.add(RIGGED_OBJECT_FUR_TEX_TRANSFORM_VBO),
                            (fur_model_num_verts.wrapping_mul(2i32) as u64).wrapping_mul(4u64)
                                as u32,
                            K_VBO_STATIC as i8,
                        );
                        ffi::vbo_ring_container_fill(
                            this.add(RIGGED_OBJECT_FUR_TEX_TRANSFORM_VBO),
                            (fur_model_num_verts.wrapping_mul(2i32) as u64).wrapping_mul(4u64)
                                as u32,
                            view::elements::<8>(
                                this.add(RIGGED_OBJECT_FUR_MODEL)
                                    .add(MODEL_TEX_TRANSFORM_VEC),
                            )
                            .get(0i32 as u64),
                        );
                    }
                }
            }
            ffi::rigged_object_draw_model(
                this,
                model,
                *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>(),
            );
        }
        if draw_animation_bones_xray {
            let mut closest_dist: f32 = 0.0f32;
            let mut closest_bone: i32 = 1i32.wrapping_neg();
            {
                let mut i_3: u32 = 0i32 as u32;
                while (i_3 as u64)
                    < view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES)).len()
                {
                    {
                        let start_storage = std::pin::pin!(Storage::<12>::new(None));
                        let start = start_storage.create(|dst| {
                            ffi::mat4_star_2(
                                view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES))
                                    .get(i_3 as u64),
                                view::elements::<12>(
                                    this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_POINTS),
                                )
                                .get(
                                    *((view::elements::<24>(
                                        this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_BONES),
                                    )
                                    .get(
                                        *((view::elements::<112>(
                                            this.add(RIGGED_OBJECT_SKELETON)
                                                .add(SKELETON_PHYSICS_BONES),
                                        )
                                        .get(i_3 as u64))
                                        .add(PHYSICS_BONE_BONE))
                                        .cast::<i32>()
                                            as u64,
                                    ))
                                    .add(BONE_POINTS))
                                    .cast::<i32>() as u64,
                                ),
                            )
                            .store(dst);
                        });
                        let end_storage = std::pin::pin!(Storage::<12>::new(None));
                        let end = end_storage.create(|dst| {
                            ffi::mat4_star_2(
                                view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES))
                                    .get(i_3 as u64),
                                view::elements::<12>(
                                    this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_POINTS),
                                )
                                .get(
                                    *(((view::elements::<24>(
                                        this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_BONES),
                                    )
                                    .get(
                                        *((view::elements::<112>(
                                            this.add(RIGGED_OBJECT_SKELETON)
                                                .add(SKELETON_PHYSICS_BONES),
                                        )
                                        .get(i_3 as u64))
                                        .add(PHYSICS_BONE_BONE))
                                        .cast::<i32>()
                                            as u64,
                                    ))
                                    .add(BONE_POINTS))
                                    .wrapping_add(4))
                                    .cast::<i32>() as u64,
                                ),
                            )
                            .store(dst);
                        });
                        let closest_point_storage = std::pin::pin!(Storage::<12>::new(None));
                        let closest_point = closest_point_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        let closest_point_mouseray_storage =
                            std::pin::pin!(Storage::<12>::new(None));
                        let closest_point_mouseray = closest_point_mouseray_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        {
                            let tmp_61 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_62 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_63 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_64 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::closest_points_between_two_line_segments(
                                tmp_61.create(|dst| {
                                    ffi::camera_get_pos(ffi::active_cameras_get()).store(dst);
                                }),
                                tmp_64.create(|dst| {
                                    view::Components::<3>::load(tmp_62.create(|dst| {
                                        ffi::camera_get_pos(ffi::active_cameras_get()).store(dst);
                                    }))
                                    .add(view::Components::<3>::load(tmp_63.create(|dst| {
                                        ffi::star(
                                            dst,
                                            ffi::camera_get_mouse_ray(ffi::active_cameras_get()),
                                            200.0f32,
                                        );
                                    })))
                                    .store(dst);
                                }),
                                start,
                                end,
                                closest_point_mouseray,
                                closest_point,
                            );
                        }
                        let dist: f32 = view::Components::<3>::load(closest_point)
                            .sub(view::Components::<3>::load(closest_point_mouseray))
                            .length_squared();
                        if (closest_bone == 1i32.wrapping_neg()) || (dist < closest_dist) {
                            closest_dist = dist;
                            closest_bone = i_3 as i32;
                        }
                    }
                    i_3 = i_3.wrapping_add(1u32);
                }
            }
            let k_dist_threshold: f32 = 0.01_f32;
            {
                let mut i_4: u32 = 0i32 as u32;
                while (i_4 as u64)
                    < view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES)).len()
                {
                    {
                        let start_2_storage = std::pin::pin!(Storage::<12>::new(None));
                        let start_2 = start_2_storage.create(|dst| {
                            ffi::mat4_star_2(
                                view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES))
                                    .get(i_4 as u64),
                                view::elements::<12>(
                                    this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_POINTS),
                                )
                                .get(
                                    *((view::elements::<24>(
                                        this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_BONES),
                                    )
                                    .get(
                                        *((view::elements::<112>(
                                            this.add(RIGGED_OBJECT_SKELETON)
                                                .add(SKELETON_PHYSICS_BONES),
                                        )
                                        .get(i_4 as u64))
                                        .add(PHYSICS_BONE_BONE))
                                        .cast::<i32>()
                                            as u64,
                                    ))
                                    .add(BONE_POINTS))
                                    .cast::<i32>() as u64,
                                ),
                            )
                            .store(dst);
                        });
                        let end_2_storage = std::pin::pin!(Storage::<12>::new(None));
                        let end_2 = end_2_storage.create(|dst| {
                            ffi::mat4_star_2(
                                view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES))
                                    .get(i_4 as u64),
                                view::elements::<12>(
                                    this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_POINTS),
                                )
                                .get(
                                    *(((view::elements::<24>(
                                        this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_BONES),
                                    )
                                    .get(
                                        *((view::elements::<112>(
                                            this.add(RIGGED_OBJECT_SKELETON)
                                                .add(SKELETON_PHYSICS_BONES),
                                        )
                                        .get(i_4 as u64))
                                        .add(PHYSICS_BONE_BONE))
                                        .cast::<i32>()
                                            as u64,
                                    ))
                                    .add(BONE_POINTS))
                                    .wrapping_add(4))
                                    .cast::<i32>() as u64,
                                ),
                            )
                            .store(dst);
                        });
                        let color_2_storage = std::pin::pin!(Storage::<16>::new(None));
                        let color_2 = color_2_storage.create(|dst| {
                            (view::Components::<4>::splat(1.0f32)).store(dst);
                        });
                        if (closest_bone == (i_4 as i32)) && (closest_dist < k_dist_threshold) {
                            {
                                let tmp_65 = std::pin::pin!(Storage::<16>::new(None));
                                view::Components::<4>::load(tmp_65.create(|dst| {
                                    (view::Components::<4>([1.0f32, 0.0f32, 0.0f32, 1.0f32]))
                                        .store(dst);
                                }))
                                .store(color_2);
                            }
                        }
                        {
                            let tmp_66 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::debug_draw_add_line(
                                ffi::debug_draw_instance(),
                                start_2,
                                end_2,
                                color_2,
                                DELETE_ON_DRAW,
                                tmp_66.put(DD_XRAY),
                            );
                        }
                    }
                    i_4 = i_4.wrapping_add(1u32);
                }
            }
        }
    }
}

// RiggedObject::DrawBoneConnectUI
pub(crate) unsafe extern "C" fn rigged_object_draw_bone_connect_ui(
    this: Ptr,
    objects: Ptr,
    num_obj_ids: i32,
    imui_context: Ptr,
    tool: u32,
    id: i32,
) -> bool {
    unsafe {
        let online: Ptr = ffi::online_instance();
        let mut did_something: bool = false;
        let mut closest_dist: f32 = 0.0f32;
        let mut closest_bone: i32 = 1i32.wrapping_neg();
        let k_dist_threshold: f32 = 0.01_f32;
        let points: Ptr = (ffi::skeleton_asset_get_data(ffi::asset_ref_get_2(
            this.add(RIGGED_OBJECT_SKELETON)
                .add(SKELETON_SKELETON_ASSET_REF),
        )))
        .add(SKELETON_FILE_DATA_POINTS);
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64)
                < view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES)).len()
            {
                'body_1: {
                    if {
                        let tmp = std::pin::pin!(Storage::<16>::new(None));
                        !(ffi::bit_reference_as_bool(tmp.create(|dst| {
                            ffi::vector_at(
                                dst,
                                this.add(RIGGED_OBJECT_SKELETON)
                                    .add(SKELETON_HAS_VERTS_ASSIGNED),
                                *((view::elements::<112>(
                                    this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
                                )
                                .get(i as u64))
                                .add(PHYSICS_BONE_BONE))
                                .cast::<i32>() as u64,
                            );
                        })))
                    } {
                        break 'body_1;
                    }
                    let start_storage = std::pin::pin!(Storage::<12>::new(None));
                    let start = start_storage.create(|dst| {
                        ffi::mat4_star_2(
                            view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES))
                                .get(i as u64),
                            view::elements::<12>(points).get(
                                *((view::elements::<24>(
                                    this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_BONES),
                                )
                                .get(
                                    *((view::elements::<112>(
                                        this.add(RIGGED_OBJECT_SKELETON)
                                            .add(SKELETON_PHYSICS_BONES),
                                    )
                                    .get(i as u64))
                                    .add(PHYSICS_BONE_BONE))
                                    .cast::<i32>() as u64,
                                ))
                                .add(BONE_POINTS))
                                .cast::<i32>() as u64,
                            ),
                        )
                        .store(dst);
                    });
                    let end_storage = std::pin::pin!(Storage::<12>::new(None));
                    let end = end_storage.create(|dst| {
                        ffi::mat4_star_2(
                            view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES))
                                .get(i as u64),
                            view::elements::<12>(points).get(
                                *(((view::elements::<24>(
                                    this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_BONES),
                                )
                                .get(
                                    *((view::elements::<112>(
                                        this.add(RIGGED_OBJECT_SKELETON)
                                            .add(SKELETON_PHYSICS_BONES),
                                    )
                                    .get(i as u64))
                                    .add(PHYSICS_BONE_BONE))
                                    .cast::<i32>() as u64,
                                ))
                                .add(BONE_POINTS))
                                .wrapping_add(4))
                                .cast::<i32>() as u64,
                            ),
                        )
                        .store(dst);
                    });
                    let closest_point_storage = std::pin::pin!(Storage::<12>::new(None));
                    let closest_point = closest_point_storage.create(|dst| {
                        (view::Components::<3>::splat(0.0)).store(dst);
                    });
                    let closest_point_mouseray_storage = std::pin::pin!(Storage::<12>::new(None));
                    let closest_point_mouseray = closest_point_mouseray_storage.create(|dst| {
                        (view::Components::<3>::splat(0.0)).store(dst);
                    });
                    {
                        let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                        ffi::closest_points_between_two_line_segments(
                            tmp_2.create(|dst| {
                                ffi::camera_get_pos(ffi::active_cameras_get()).store(dst);
                            }),
                            tmp_5.create(|dst| {
                                view::Components::<3>::load(tmp_3.create(|dst| {
                                    ffi::camera_get_pos(ffi::active_cameras_get()).store(dst);
                                }))
                                .add(view::Components::<3>::load(tmp_4.create(|dst| {
                                    ffi::star(
                                        dst,
                                        ffi::camera_get_mouse_ray(ffi::active_cameras_get()),
                                        200.0f32,
                                    );
                                })))
                                .store(dst);
                            }),
                            start,
                            end,
                            closest_point_mouseray,
                            closest_point,
                        );
                    }
                    let dist: f32 = view::Components::<3>::load(closest_point)
                        .sub(view::Components::<3>::load(closest_point_mouseray))
                        .length_squared();
                    if (dist < k_dist_threshold)
                        && ((closest_bone == 1i32.wrapping_neg()) || (dist < closest_dist))
                    {
                        closest_dist = dist;
                        closest_bone = i as i32;
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        {
            let mut i_2: u32 = 0i32 as u32;
            while (i_2 as u64)
                < view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES)).len()
            {
                'body_2: {
                    if {
                        let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                        !(ffi::bit_reference_as_bool(tmp_6.create(|dst| {
                            ffi::vector_at(
                                dst,
                                this.add(RIGGED_OBJECT_SKELETON)
                                    .add(SKELETON_HAS_VERTS_ASSIGNED),
                                *((view::elements::<112>(
                                    this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
                                )
                                .get(i_2 as u64))
                                .add(PHYSICS_BONE_BONE))
                                .cast::<i32>() as u64,
                            );
                        })))
                    } {
                        break 'body_2;
                    }
                    let mut ui_state: u32 = 0u32;
                    if ffi::imui_context_do_button_mouse_over(
                        imui_context,
                        i_2.wrapping_add(id.wrapping_mul(100i32) as u32) as i32,
                        closest_bone == (i_2 as i32),
                        (&raw mut ui_state).cast::<u8>(),
                    ) {
                        did_something = true;
                        if (tool as i32) == (CONNECT as i32) {
                            {
                                let mut obj_id_iter: i32 = 0i32;
                                while obj_id_iter < num_obj_ids {
                                    {
                                        let obj: Ptr =
                                            *(array_element::<8>(objects, obj_id_iter as isize))
                                                .cast::<Ptr>();
                                        // Check if we already have a connection between this object and this character
                                        let mut already_attached: bool = false;
                                        {
                                            let range5: Ptr = this.add(RIGGED_OBJECT_CHILDREN);
                                            let begin5_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let begin5 = begin5_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<312>(range5).first,
                                                );
                                            });
                                            let end5_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let end5 = end5_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<312>(range5).last,
                                                );
                                            });
                                            while view::cursor(begin5) != view::cursor(end5) {
                                                {
                                                    let attached_env_object: Ptr =
                                                        view::cursor(begin5);
                                                    {
                                                        if *attached_env_object
                                                            .add(ATTACHED_ENV_OBJECT_DIRECT_PTR)
                                                            .cast::<Ptr>()
                                                            == obj
                                                        {
                                                            // If this object is already attached to the selected bone, increment the number of connections
                                                            *attached_env_object.add(ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY).cast::<bool>() = true;
                                                            already_attached = true;
                                                            let mut already_attached_to_bone: bool =
                                                                false;
                                                            {
                                                                let range7:Ptr=attached_env_object.add(ATTACHED_ENV_OBJECT_BONE_CONNECTS);
                                                                let mut begin7: Ptr = range7;
                                                                let end7: Ptr = range7
                                                                    .wrapping_offset(
                                                                        (4i64 as isize) * 72,
                                                                    );
                                                                'cycle_5: while begin7 != end7 {
                                                                    {
                                                                        let bone_connect: Ptr =
                                                                            begin7;
                                                                        {
                                                                            if *bone_connect.add(BONE_CONNECT_BONE_ID).cast::<i32>() == (i_2 as i32) {
                                                                                {
                                                                                    let place=bone_connect.add(BONE_CONNECT_NUM_CONNECTIONS);
                                                                                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                                                                                };
                                                                                already_attached_to_bone = true;
                                                                                break 'cycle_5;
                                                                            }
                                                                        }
                                                                    }
                                                                    begin7 = begin7
                                                                        .wrapping_offset(
                                                                            (1i32 as isize) * 72,
                                                                        );
                                                                }
                                                            }
                                                            // If this object is not already attached to the bone, try to attach it with a spare slot
                                                            if !already_attached_to_bone {
                                                                {
                                                                    let range8:Ptr=attached_env_object.add(ATTACHED_ENV_OBJECT_BONE_CONNECTS);
                                                                    let mut begin8: Ptr = range8;
                                                                    let end8: Ptr = range8
                                                                        .wrapping_offset(
                                                                            (4i64 as isize) * 72,
                                                                        );
                                                                    'cycle_6: while begin8 != end8 {
                                                                        {
                                                                            let bone_connect_2:Ptr=begin8;
                                                                            {
                                                                                if *bone_connect_2.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>() == 0i32 {
                                                                                    *bone_connect_2.add(BONE_CONNECT_BONE_ID).cast::<i32>() = i_2 as i32;
                                                                                    *bone_connect_2.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>() = 1i32;
                                                                                    break 'cycle_6;
                                                                                }
                                                                            }
                                                                        }
                                                                        begin8 = begin8
                                                                            .wrapping_offset(
                                                                                (1i32 as isize)
                                                                                    * 72,
                                                                            );
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                view::advance_cursor(begin5, 312);
                                            }
                                        }
                                        // If object is not attached to character, then we need a new attachment
                                        if !already_attached {
                                            // sync_attach_1 här sker själa ändringen, detta bör syncas
                                            // Vi vill översätta detta till obj id's och replikeras hos clienten
                                            // set parent och skapa ett attachedenvobj
                                            ffi::vector_resize_7(
                                                this.add(RIGGED_OBJECT_CHILDREN),
                                                (view::elements::<312>(
                                                    this.add(RIGGED_OBJECT_CHILDREN),
                                                )
                                                .len())
                                                .wrapping_add(1i32 as u64),
                                            );
                                            let attached_env_object_2: Ptr = view::elements::<312>(
                                                this.add(RIGGED_OBJECT_CHILDREN),
                                            )
                                            .back();
                                            *attached_env_object_2
                                                .add(ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY)
                                                .cast::<bool>() = true;
                                            *attached_env_object_2
                                                .add(ATTACHED_ENV_OBJECT_DIRECT_PTR)
                                                .cast::<Ptr>() = obj;
                                            *attached_env_object_2
                                                .add(ATTACHED_ENV_OBJECT_BONE_CONNECTS)
                                                .add(BONE_CONNECT_BONE_ID)
                                                .cast::<i32>() = i_2 as i32;
                                            *attached_env_object_2
                                                .add(ATTACHED_ENV_OBJECT_BONE_CONNECTS)
                                                .add(BONE_CONNECT_NUM_CONNECTIONS)
                                                .cast::<i32>() = 1i32;
                                            let obj_2: Ptr = *attached_env_object_2
                                                .add(ATTACHED_ENV_OBJECT_DIRECT_PTR)
                                                .cast::<Ptr>();
                                            ffi::object_set_parent(
                                                obj_2,
                                                ffi::scene_graph_get_object_from_id(
                                                    *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                                                    *this.add(RIGGED_OBJECT_CHAR_ID).cast::<i32>(),
                                                ),
                                            );
                                            if ffi::online_is_active(ffi::online_instance()) {
                                                ffi::online_send(
                                                    online,
                                                    *this.add(RIGGED_OBJECT_CHAR_ID).cast::<i32>(),
                                                    ffi::object_get_id(obj_2),
                                                    i_2,
                                                    true,
                                                    false,
                                                );
                                            }
                                            {
                                                let mut j: u32 = 1i32 as u32;
                                                while j < 4u32 {
                                                    {
                                                        let bone_connect_3: Ptr = array_element::<72>(
                                                            attached_env_object_2.add(
                                                                ATTACHED_ENV_OBJECT_BONE_CONNECTS,
                                                            ),
                                                            j as isize,
                                                        );
                                                        *bone_connect_3
                                                            .add(BONE_CONNECT_BONE_ID)
                                                            .cast::<i32>() = 1i32.wrapping_neg();
                                                        *bone_connect_3
                                                            .add(BONE_CONNECT_NUM_CONNECTIONS)
                                                            .cast::<i32>() = 0i32;
                                                    }
                                                    j = j.wrapping_add(1u32);
                                                }
                                            }
                                        }
                                    }
                                    obj_id_iter = obj_id_iter.wrapping_add(1i32);
                                }
                            }
                        } else {
                            if (tool as i32) == (DISCONNECT as i32) {
                                {
                                    let mut obj_id_iter_2: i32 = 0i32;
                                    while obj_id_iter_2 < num_obj_ids {
                                        {
                                            let obj_3: Ptr = *(array_element::<8>(
                                                objects,
                                                obj_id_iter_2 as isize,
                                            ))
                                            .cast::<Ptr>();
                                            {
                                                let mut j_2: i32 = (view::elements::<312>(
                                                    this.add(RIGGED_OBJECT_CHILDREN),
                                                )
                                                .len())
                                                .wrapping_sub(1i32 as u64)
                                                    as i32;
                                                'cycle_9: while j_2 >= 0i32 {
                                                    {
                                                        let attached_obj: Ptr =
                                                            view::elements::<312>(
                                                                this.add(RIGGED_OBJECT_CHILDREN),
                                                            )
                                                            .get(j_2 as u64);
                                                        if *attached_obj
                                                            .add(ATTACHED_ENV_OBJECT_DIRECT_PTR)
                                                            .cast::<Ptr>()
                                                            == obj_3
                                                        {
                                                            let mut total_connections: i32 = 0i32;
                                                            {
                                                                let range8_2:Ptr=attached_obj.add(ATTACHED_ENV_OBJECT_BONE_CONNECTS);
                                                                let mut begin8_2: Ptr = range8_2;
                                                                let end8_2: Ptr = range8_2
                                                                    .wrapping_offset(
                                                                        (4i64 as isize) * 72,
                                                                    );
                                                                while begin8_2 != end8_2 {
                                                                    {
                                                                        let bone_connect_4: Ptr =
                                                                            begin8_2;
                                                                        {
                                                                            if (*bone_connect_4.add(BONE_CONNECT_BONE_ID).cast::<i32>() == (i_2 as i32)) && (*bone_connect_4.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>() > 0i32) {
                                                                                {
                                                                                    let place=bone_connect_4.add(BONE_CONNECT_NUM_CONNECTIONS);
                                                                                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
                                                                                };
                                                                            }
                                                                            total_connections = total_connections.wrapping_add(*bone_connect_4.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>());
                                                                        }
                                                                    }
                                                                    begin8_2 = begin8_2
                                                                        .wrapping_offset(
                                                                            (1i32 as isize) * 72,
                                                                        );
                                                                }
                                                            }
                                                            if total_connections == 0i32 {
                                                                let obj_4:Ptr=*attached_obj.add(ATTACHED_ENV_OBJECT_DIRECT_PTR).cast::<Ptr>();
                                                                ffi::object_set_parent(obj_4, NULL);
                                                                break 'cycle_9;
                                                            }
                                                        }
                                                    }
                                                    j_2 = j_2.wrapping_sub(1i32);
                                                }
                                            }
                                        }
                                        obj_id_iter_2 = obj_id_iter_2.wrapping_add(1i32);
                                    }
                                }
                            }
                        }
                    }
                    let bone_color_storage = std::pin::pin!(Storage::<16>::new(None));
                    let bone_color = bone_color_storage.create(|dst| {
                        (view::Components::<4>::splat(1.0f32)).store(dst);
                    });
                    if (ui_state as i32) == (K_ACTIVE as i32) {
                        {
                            let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                            view::Components::<4>::load(tmp_7.create(|dst| {
                                (view::Components::<4>([1.0f32, 0.0f32, 0.0f32, 1.0f32]))
                                    .store(dst);
                            }))
                            .store(bone_color);
                        }
                    }
                    if (ui_state as i32) == (K_HOT as i32) {
                        {
                            let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                            view::Components::<4>::load(tmp_8.create(|dst| {
                                (view::Components::<4>([1.0f32, 0.5f32, 0.5f32, 1.0f32]))
                                    .store(dst);
                            }))
                            .store(bone_color);
                        }
                    }
                    let start_2_storage = std::pin::pin!(Storage::<12>::new(None));
                    let start_2 = start_2_storage.create(|dst| {
                        ffi::mat4_star_2(
                            view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES))
                                .get(i_2 as u64),
                            view::elements::<12>(points).get(
                                *((view::elements::<24>(
                                    this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_BONES),
                                )
                                .get(
                                    *((view::elements::<112>(
                                        this.add(RIGGED_OBJECT_SKELETON)
                                            .add(SKELETON_PHYSICS_BONES),
                                    )
                                    .get(i_2 as u64))
                                    .add(PHYSICS_BONE_BONE))
                                    .cast::<i32>() as u64,
                                ))
                                .add(BONE_POINTS))
                                .cast::<i32>() as u64,
                            ),
                        )
                        .store(dst);
                    });
                    let end_2_storage = std::pin::pin!(Storage::<12>::new(None));
                    let end_2 = end_2_storage.create(|dst| {
                        ffi::mat4_star_2(
                            view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES))
                                .get(i_2 as u64),
                            view::elements::<12>(points).get(
                                *(((view::elements::<24>(
                                    this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_BONES),
                                )
                                .get(
                                    *((view::elements::<112>(
                                        this.add(RIGGED_OBJECT_SKELETON)
                                            .add(SKELETON_PHYSICS_BONES),
                                    )
                                    .get(i_2 as u64))
                                    .add(PHYSICS_BONE_BONE))
                                    .cast::<i32>() as u64,
                                ))
                                .add(BONE_POINTS))
                                .wrapping_add(4))
                                .cast::<i32>() as u64,
                            ),
                        )
                        .store(dst);
                    });
                    ffi::debug_draw_add_line_2(
                        ffi::debug_draw_instance(),
                        start_2,
                        end_2,
                        bone_color,
                        DELETE_ON_DRAW,
                    );
                    {
                        let place = bone_color.wrapping_offset((3i32 as isize).wrapping_mul(4));
                        *place.cast::<f32>() = *place.cast::<f32>() * 0.3_f32;
                    };
                    {
                        let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::debug_draw_add_line(
                            ffi::debug_draw_instance(),
                            start_2,
                            end_2,
                            bone_color,
                            DELETE_ON_DRAW,
                            tmp_9.put(DD_XRAY),
                        );
                    }
                }
                i_2 = i_2.wrapping_add(1u32);
            }
        }
        {
            let range1: Ptr = this.add(RIGGED_OBJECT_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<312>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<312>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let i_3: Ptr = view::cursor(begin1);
                    {
                        let attached_env_object_3: Ptr = i_3;
                        let obj_5: Ptr = *i_3.add(ATTACHED_ENV_OBJECT_DIRECT_PTR).cast::<Ptr>();
                        if !obj_5.is_null() && (ffi::object_selected(obj_5) != 0u32) {
                            {
                                let range3: Ptr =
                                    attached_env_object_3.add(ATTACHED_ENV_OBJECT_BONE_CONNECTS);
                                let mut begin3: Ptr = range3;
                                let end3: Ptr = range3.wrapping_offset((4i64 as isize) * 72);
                                while begin3 != end3 {
                                    {
                                        let bone_connect_5: Ptr = begin3;
                                        {
                                            if *bone_connect_5
                                                .add(BONE_CONNECT_NUM_CONNECTIONS)
                                                .cast::<i32>()
                                                > 0i32
                                            {
                                                let bone_id: i32 = *bone_connect_5
                                                    .add(BONE_CONNECT_BONE_ID)
                                                    .cast::<i32>();
                                                let bone: Ptr = view::elements::<24>(
                                                    this.add(RIGGED_OBJECT_SKELETON)
                                                        .add(SKELETON_BONES),
                                                )
                                                .get(
                                                    *((view::elements::<112>(
                                                        this.add(RIGGED_OBJECT_SKELETON)
                                                            .add(SKELETON_PHYSICS_BONES),
                                                    )
                                                    .get(bone_id as u64))
                                                    .add(PHYSICS_BONE_BONE))
                                                    .cast::<i32>()
                                                        as u64,
                                                );
                                                let start_3_storage =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let start_3 = start_3_storage.create(|dst| {
                                                    copy_bytes(
                                                        ffi::object_get_translation(obj_5),
                                                        dst,
                                                        12,
                                                    );
                                                });
                                                let a_storage =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let a = a_storage.create(|dst| {
                                                    ffi::mat4_star_2(
                                                        view::elements::<64>(this.add(
                                                            RIGGED_OBJECT_DISPLAY_BONE_MATRICES,
                                                        ))
                                                        .get(bone_id as u64),
                                                        view::elements::<12>(
                                                            this.add(RIGGED_OBJECT_SKELETON)
                                                                .add(SKELETON_POINTS),
                                                        )
                                                        .get(*bone.add(BONE_POINTS).cast::<i32>()
                                                            as u64),
                                                    )
                                                    .store(dst);
                                                });
                                                let b_storage =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let b = b_storage.create(|dst| {
                                                    ffi::mat4_star_2(
                                                        view::elements::<64>(this.add(
                                                            RIGGED_OBJECT_DISPLAY_BONE_MATRICES,
                                                        ))
                                                        .get(bone_id as u64),
                                                        view::elements::<12>(
                                                            this.add(RIGGED_OBJECT_SKELETON)
                                                                .add(SKELETON_POINTS),
                                                        )
                                                        .get(
                                                            *bone
                                                                .add(BONE_POINTS)
                                                                .wrapping_add(4)
                                                                .cast::<i32>()
                                                                as u64,
                                                        ),
                                                    )
                                                    .store(dst);
                                                });
                                                let a_b_storage =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let a_b = {
                                                    let tmp_10 =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    a_b_storage.create(|dst| {
                                                        ffi::normalize_2(
                                                            dst,
                                                            tmp_10.create(|dst| {
                                                                view::Components::<3>::load(b)
                                                                    .sub(
                                                                        view::Components::<3>::load(
                                                                            a,
                                                                        ),
                                                                    )
                                                                    .store(dst);
                                                            }),
                                                        );
                                                    })
                                                };
                                                let end_3_storage =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let end_3 = {
                                                    let tmp_11 =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    let tmp_12 =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    end_3_storage.create(|dst|{
                                                        ffi::mat4_star_2(view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES)).get(bone_id as u64), tmp_12.create(|dst|{
                                                                ffi::star(
                                                                    dst,
                                                                     tmp_11.create(|dst|{
                                                                        view::Components::<3>::load(
                                                                            view::elements::<12>(points).get(*bone.add(BONE_POINTS).cast::<i32>() as u64)
                                                                        ).add(view::Components::<3>::load(
                                                                            view::elements::<12>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_POINTS)).get(*bone.add(BONE_POINTS).wrapping_add(4).cast::<i32>() as u64)
                                                                        )).store(dst);
                                                                    }),
                                                                     0.5f32
                                                                );
                                                            })).store(dst);
                                                    })
                                                };
                                                {
                                                    let mut k: i32 = 0i32;
                                                    while k < *bone_connect_5
                                                        .add(BONE_CONNECT_NUM_CONNECTIONS)
                                                        .cast::<i32>()
                                                    {
                                                        {
                                                            let offset:f32=((k as f32) - ((*bone_connect_5.add(BONE_CONNECT_NUM_CONNECTIONS).cast::<i32>() as f32) / 2.0f32)) * 0.03_f32;
                                                            {
                                                                let tmp_13 = std::pin::pin!(
                                                                    Storage::<12>::new(None)
                                                                );
                                                                let tmp_14 = std::pin::pin!(
                                                                    Storage::<12>::new(None)
                                                                );
                                                                let tmp_15 = std::pin::pin!(
                                                                    Storage::<12>::new(None)
                                                                );
                                                                let tmp_16 = std::pin::pin!(
                                                                    Storage::<12>::new(None)
                                                                );
                                                                let tmp_17 = std::pin::pin!(
                                                                    Storage::<16>::new(None)
                                                                );
                                                                ffi::debug_draw_add_line_2(
                                                                    ffi::debug_draw_instance(),
                                                                     tmp_14.create(|dst|{
                                                                        view::Components::<3>::load(start_3).add(view::Components::<3>::load(tmp_13.create(|dst|{ffi::star(dst, a_b, offset);}))).store(dst);
                                                                    }),
                                                                     tmp_16.create(|dst|{
                                                                        view::Components::<3>::load(end_3).add(view::Components::<3>::load(tmp_15.create(|dst|{ffi::star(dst, a_b, offset);}))).store(dst);
                                                                    }),
                                                                     tmp_17.create(|dst|{
                                                                        (view::Components::<4>([0.0f32, 1.0f32, 0.0f32, 0.8_f32])).store(dst);
                                                                    }),
                                                                     DELETE_ON_DRAW
                                                                );
                                                            }
                                                            {
                                                                let tmp_18 = std::pin::pin!(
                                                                    Storage::<12>::new(None)
                                                                );
                                                                let tmp_19 = std::pin::pin!(
                                                                    Storage::<12>::new(None)
                                                                );
                                                                let tmp_20 = std::pin::pin!(
                                                                    Storage::<12>::new(None)
                                                                );
                                                                let tmp_21 = std::pin::pin!(
                                                                    Storage::<12>::new(None)
                                                                );
                                                                let tmp_22 = std::pin::pin!(
                                                                    Storage::<16>::new(None)
                                                                );
                                                                let tmp_23 = std::pin::pin!(
                                                                    Storage::<4>::new(None)
                                                                );
                                                                ffi::debug_draw_add_line(
                                                                    ffi::debug_draw_instance(),
                                                                     tmp_19.create(|dst|{
                                                                        view::Components::<3>::load(start_3).add(view::Components::<3>::load(tmp_18.create(|dst|{ffi::star(dst, a_b, offset);}))).store(dst);
                                                                    }),
                                                                     tmp_21.create(|dst|{
                                                                        view::Components::<3>::load(end_3).add(view::Components::<3>::load(tmp_20.create(|dst|{ffi::star(dst, a_b, offset);}))).store(dst);
                                                                    }),
                                                                     tmp_22.create(|dst|{
                                                                        (view::Components::<4>([0.0f32, 1.0f32, 0.0f32, 0.3_f32])).store(dst);
                                                                    }),
                                                                     DELETE_ON_DRAW,
                                                                     tmp_23.put(DD_XRAY)
                                                                );
                                                            }
                                                        }
                                                        k = k.wrapping_add(1i32);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    begin3 = begin3.wrapping_offset((1i32 as isize) * 72);
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 312);
            }
        }
        did_something
    }
}

// RiggedObject::Initialize
pub(crate) unsafe extern "C" fn rigged_object_initialize(_this: Ptr) -> bool {
    true
}

// RiggedObject::GetTransformedVertex
pub(crate) unsafe extern "C" fn rigged_object_get_transformed_vertex(
    this: Ptr,
    vert_id: i32,
) -> crate::view::Components<3> {
    unsafe { display::vertex(this, vert_id).into() }
}

// RiggedObject::GetTransformedTri
pub(crate) unsafe extern "C" fn rigged_object_get_transformed_tri(this: Ptr, id: i32, points: Ptr) {
    unsafe {
        let model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(RIGGED_OBJECT_MODEL_ID).cast::<i32>(),
        );
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::rigged_object_get_transformed_vertex(
                    this,
                    *(view::elements::<4>(model.add(MODEL_FACES))
                        .get(id.wrapping_mul(3i32).wrapping_add(0i32) as u64))
                    .cast::<u32>() as i32,
                )
                .store(dst);
            }))
            .store(points);
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_2.create(|dst| {
                ffi::rigged_object_get_transformed_vertex(
                    this,
                    *(view::elements::<4>(model.add(MODEL_FACES))
                        .get(id.wrapping_mul(3i32).wrapping_add(1i32) as u64))
                    .cast::<u32>() as i32,
                )
                .store(dst);
            }))
            .store(points.wrapping_add(12));
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_3.create(|dst| {
                ffi::rigged_object_get_transformed_vertex(
                    this,
                    *(view::elements::<4>(model.add(MODEL_FACES))
                        .get(id.wrapping_mul(3i32).wrapping_add(2i32) as u64))
                    .cast::<u32>() as i32,
                )
                .store(dst);
            }))
            .store(points.wrapping_add(24));
        }
    }
}

mod limbs;

// GetIKAttachBone
pub(crate) unsafe extern "C" fn get_ik_attach_bone(rig: Ptr, name: Ptr) -> i32 {
    unsafe {
        let name = view::tree::lookup::bytes(name);
        let i = limbs::member(rig, name, 0);
        if i == -1 && name == b"hip" {
            limbs::member(rig, b"torso", 2)
        } else {
            i
        }
    }
}

// RiggedObject::GetAvgIKChainTransform
pub(crate) unsafe extern "C" fn rigged_object_get_avg_ik_chain_transform(
    output: Ptr,
    this: Ptr,
    target: Ptr,
) -> Ptr {
    unsafe {
        output
            .cast::<[f32; 16]>()
            .write(limbs::matrix(this, target, None));
        output
    }
}

// RiggedObject::GetAvgIKChainPos
pub(crate) unsafe extern "C" fn rigged_object_get_avg_ik_chain_pos(
    this: Ptr,
    target: Ptr,
) -> crate::view::Components<3> {
    unsafe { limbs::point(this, target, None).into() }
}

// RiggedObject::GetIKChainTransform
pub(crate) unsafe extern "C" fn rigged_object_get_ik_chain_transform(
    output: Ptr,
    this: Ptr,
    target: Ptr,
    which: i32,
) -> Ptr {
    unsafe {
        output
            .cast::<[f32; 16]>()
            .write(limbs::matrix(this, target, Some(which)));
        output
    }
}

// RiggedObject::GetIKChainPos
pub(crate) unsafe extern "C" fn rigged_object_get_ik_chain_pos(
    this: Ptr,
    target: Ptr,
    which: i32,
) -> crate::view::Components<3> {
    unsafe { limbs::point(this, target, Some(which)).into() }
}

// RotateBoneToMatchVec
pub(crate) unsafe extern "C" fn rotate_bone_to_match_vec(rig: Ptr, a: Ptr, b: Ptr, id: i32) {
    unsafe { limbs::rotate(rig, a, b, id, -1, 0.0) }
}

// RotateBonesToMatchVec
pub(crate) unsafe extern "C" fn rotate_bones_to_match_vec(
    rig: Ptr,
    a: Ptr,
    c: Ptr,
    id: i32,
    next: i32,
    weight: f32,
) {
    unsafe { limbs::rotate(rig, a, c, id, next, weight) }
}

// TransformAllFrameMats
pub(crate) unsafe extern "C" fn transform_all_frame_mats(rig: Ptr, transform: Ptr) {
    unsafe { limbs::transform(rig, transform) }
}

// UpdateAttachedItemRagdoll
pub(crate) unsafe extern "C" fn update_attached_item_ragdoll(
    stuck_item: Ptr,
    skeleton: Ptr,
    weapon_offset: Ptr,
) {
    unsafe { items::held(stuck_item, skeleton, weapon_offset, None) }
}

// RiggedObject::Update
pub(crate) unsafe extern "C" fn rigged_object_update(this: Ptr, timestep: f32) {
    unsafe {
        let _p1524 = crate::graphics::frame_timers::zone(c"RiggedObject Update()");
        ffi::rigged_object_update_before_pose(this, timestep);
        ffi::rigged_object_compute_pose(this);
        ffi::rigged_object_update_after_pose(this, timestep);
    }
}

// RiggedObject::UpdateBeforePose
pub(crate) unsafe extern "C" fn rigged_object_update_before_pose(this: Ptr, timestep: f32) {
    unsafe { pose::prepare(this, timestep) }
}

// RiggedObject::UpdateRagdollTwistAhead

// character's own, positioned from its other bones)
pub(crate) unsafe extern "C" fn rigged_object_update_ragdoll_twist_ahead(this: Ptr) {
    unsafe {
        if !(*this.add(RIGGED_OBJECT_ANIMATED).cast::<bool>())
            && !(*this.add(RIGGED_OBJECT_FIRST_RAGDOLL_FRAME).cast::<bool>())
        {
            ffi::skeleton_update_twist_bones(this.add(RIGGED_OBJECT_SKELETON), true);
            *this.add(RIGGED_OBJECT_TWIST_DONE).cast::<bool>() = true;
        }
    }
}

// RiggedObject::ComputePose

// the animation assets it reads are const)
pub(crate) unsafe extern "C" fn rigged_object_compute_pose(this: Ptr) {
    unsafe { pose::sample(this) }
}

// RiggedObject::UpdateAfterPose
pub(crate) unsafe extern "C" fn rigged_object_update_after_pose(this: Ptr, _timestep: f32) {
    unsafe { pose::commit(this) }
}

// (anonymous namespace)::BoneInfoIDSort
pub(crate) unsafe extern "C" fn anonymous_namespace_bone_info_id_sort(a: Ptr, b: Ptr) -> bool {
    unsafe { *a.add(BONE_INFO_ID).cast::<i32>() < *b.add(BONE_INFO_ID).cast::<i32>() }
}

// (anonymous namespace)::BoneInfoWeightSort
pub(crate) unsafe extern "C" fn anonymous_namespace_bone_info_weight_sort(a: Ptr, b: Ptr) -> bool {
    unsafe { *a.add(BONE_INFO_WEIGHT).cast::<f32>() > *b.add(BONE_INFO_WEIGHT).cast::<f32>() }
}

// (anonymous namespace)::ApplyNewEdgeCollapseToModel
pub(crate) unsafe extern "C" fn anonymous_namespace_apply_new_edge_collapse_to_model(
    base_model: Ptr,
    model: Ptr,
    sm: Ptr,
    vert_parent: Ptr,
    tex_parent: Ptr,
) {
    unsafe {
        let sm_vertices_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let sm_vertices = sm_vertices_storage.create(|dst| {
            ffi::init_vector_5(
                dst,
                view::elements::<4>(sm.add(SIMPLIFY_MODEL_VERTICES)).len(),
            );
        });
        let sm_tex_coords_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let sm_tex_coords = sm_tex_coords_storage.create(|dst| {
            ffi::init_vector_5(
                dst,
                view::elements::<4>(sm.add(SIMPLIFY_MODEL_TEX_COORDS)).len(),
            );
        });
        {
            let range1: Ptr = vert_parent;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<24>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<24>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let parents_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_list)));
                    let parents = parents_storage.create(|dst| {
                        ffi::init_list(dst, view::cursor(begin1));
                    });
                    {
                        let total_storage = std::pin::pin!(Storage::<12>::new(None));
                        let total = total_storage.zeroed();
                        {
                            let range2: Ptr = total;
                            let mut begin2: Ptr = range2;
                            let end2: Ptr = range2.wrapping_offset((3i64 as isize) * 4);
                            while begin2 != end2 {
                                {
                                    let j: Ptr = begin2;
                                    {
                                        *j.cast::<f32>() = 0.0f32;
                                    }
                                }
                                begin2 = begin2.wrapping_offset((1i32 as isize) * 4);
                            }
                        }
                        {
                            let range2_2: Ptr = parents;
                            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_2 = begin2_2_storage.create(|dst| {
                                ffi::list_begin_2(dst, range2_2);
                            });
                            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_2 = end2_2_storage.create(|dst| {
                                ffi::list_end_2(dst, range2_2);
                            });
                            while ffi::std_different_4(begin2_2, end2_2) {
                                {
                                    let parent: Ptr = ffi::list_iterator_star_2(begin2_2);
                                    {
                                        let pr_storage = std::pin::pin!(Storage::<8>::new(None));
                                        let pr = pr_storage.create(|dst| {
                                            copy_bytes(parent, dst, 8);
                                        });
                                        if *pr.add(PARENT_RECORD_WEIGHT).cast::<f32>() > 0.0f32 {
                                            let parent_vert: i32 = *(view::elements::<4>(
                                                sm.add(SIMPLIFY_MODEL_OLD_VERT_ID),
                                            )
                                            .get(*pr.add(PARENT_RECORD_ID).cast::<i32>() as u64))
                                            .cast::<i32>();
                                            let parent_vert_index: i32 =
                                                parent_vert.wrapping_mul(3i32);
                                            {
                                                let mut j_2: i32 = 0i32;
                                                while j_2 < 3i32 {
                                                    {
                                                        {
                                                            let place = array_element::<4>(
                                                                total,
                                                                j_2 as isize,
                                                            );
                                                            *place.cast::<f32>() = *place
                                                                .cast::<f32>()
                                                                + (*(view::elements::<4>(
                                                                    base_model.add(MODEL_VERTICES),
                                                                )
                                                                .get(
                                                                    parent_vert_index
                                                                        .wrapping_add(j_2)
                                                                        as u64,
                                                                ))
                                                                .cast::<f32>()
                                                                    * *pr
                                                                        .add(PARENT_RECORD_WEIGHT)
                                                                        .cast::<f32>());
                                                        };
                                                    }
                                                    j_2 = j_2.wrapping_add(1i32);
                                                }
                                            }
                                        }
                                    }
                                }
                                ffi::list_iterator_next_2(begin2_2);
                            }
                        }
                        {
                            let range2_3: Ptr = parents;
                            let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_3 = begin2_3_storage.create(|dst| {
                                ffi::list_begin_2(dst, range2_3);
                            });
                            let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_3 = end2_3_storage.create(|dst| {
                                ffi::list_end_2(dst, range2_3);
                            });
                            while ffi::std_different_4(begin2_3, end2_3) {
                                {
                                    let parent_2: Ptr = ffi::list_iterator_star_2(begin2_3);
                                    {
                                        let pr_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                        let pr_2 = pr_2_storage.create(|dst| {
                                            copy_bytes(parent_2, dst, 8);
                                        });
                                        let parent_vert_index_2: i32 =
                                            (*pr_2.add(PARENT_RECORD_ID).cast::<i32>())
                                                .wrapping_mul(3i32);
                                        {
                                            let mut j_3: i32 = 0i32;
                                            while j_3 < 3i32 {
                                                {
                                                    *(view::elements::<4>(sm_vertices).get(
                                                        parent_vert_index_2.wrapping_add(j_3)
                                                            as u64,
                                                    ))
                                                    .cast::<f32>() =
                                                        *(array_element::<4>(total, j_3 as isize))
                                                            .cast::<f32>();
                                                }
                                                j_3 = j_3.wrapping_add(1i32);
                                            }
                                        }
                                    }
                                }
                                ffi::list_iterator_next_2(begin2_3);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 24);
            }
        }
        {
            let range1_2: Ptr = tex_parent;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<24>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<24>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let parents_2_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_list)));
                    let parents_2 = parents_2_storage.create(|dst| {
                        ffi::init_list(dst, view::cursor(begin1_2));
                    });
                    {
                        let total_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let total_2 = total_2_storage.zeroed();
                        {
                            let range2_4: Ptr = total_2;
                            let mut begin2_4: Ptr = range2_4;
                            let end2_4: Ptr = range2_4.wrapping_offset((2i64 as isize) * 4);
                            while begin2_4 != end2_4 {
                                {
                                    let j_4: Ptr = begin2_4;
                                    {
                                        *j_4.cast::<f32>() = 0.0f32;
                                    }
                                }
                                begin2_4 = begin2_4.wrapping_offset((1i32 as isize) * 4);
                            }
                        }
                        {
                            let range2_5: Ptr = parents_2;
                            let begin2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_5 = begin2_5_storage.create(|dst| {
                                ffi::list_begin_2(dst, range2_5);
                            });
                            let end2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_5 = end2_5_storage.create(|dst| {
                                ffi::list_end_2(dst, range2_5);
                            });
                            while ffi::std_different_4(begin2_5, end2_5) {
                                {
                                    let parent_3: Ptr = ffi::list_iterator_star_2(begin2_5);
                                    {
                                        let pr_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                        let pr_3 = pr_3_storage.create(|dst| {
                                            copy_bytes(parent_3, dst, 8);
                                        });
                                        let parent_tex_index: i32 = (*(view::elements::<4>(
                                            sm.add(SIMPLIFY_MODEL_OLD_TEX_ID),
                                        )
                                        .get(*pr_3.add(PARENT_RECORD_ID).cast::<i32>() as u64))
                                        .cast::<i32>())
                                        .wrapping_mul(2i32);
                                        {
                                            let mut j_5: i32 = 0i32;
                                            while j_5 < 2i32 {
                                                {
                                                    {
                                                        let place = array_element::<4>(
                                                            total_2,
                                                            j_5 as isize,
                                                        );
                                                        *place.cast::<f32>() = *place.cast::<f32>()
                                                            + (*(view::elements::<4>(
                                                                base_model.add(MODEL_TEX_COORDS),
                                                            )
                                                            .get(parent_tex_index.wrapping_add(j_5)
                                                                as u64))
                                                            .cast::<f32>()
                                                                * *pr_3
                                                                    .add(PARENT_RECORD_WEIGHT)
                                                                    .cast::<f32>());
                                                    };
                                                }
                                                j_5 = j_5.wrapping_add(1i32);
                                            }
                                        }
                                    }
                                }
                                ffi::list_iterator_next_2(begin2_5);
                            }
                        }
                        {
                            let range2_6: Ptr = parents_2;
                            let begin2_6_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_6 = begin2_6_storage.create(|dst| {
                                ffi::list_begin_2(dst, range2_6);
                            });
                            let end2_6_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_6 = end2_6_storage.create(|dst| {
                                ffi::list_end_2(dst, range2_6);
                            });
                            while ffi::std_different_4(begin2_6, end2_6) {
                                {
                                    let parent_4: Ptr = ffi::list_iterator_star_2(begin2_6);
                                    {
                                        let pr_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                        let pr_4 = pr_4_storage.create(|dst| {
                                            copy_bytes(parent_4, dst, 8);
                                        });
                                        let parent_tex_index_2: i32 =
                                            (*pr_4.add(PARENT_RECORD_ID).cast::<i32>())
                                                .wrapping_mul(2i32);
                                        {
                                            let mut j_6: i32 = 0i32;
                                            while j_6 < 2i32 {
                                                {
                                                    *(view::elements::<4>(sm_tex_coords).get(
                                                        parent_tex_index_2.wrapping_add(j_6) as u64,
                                                    ))
                                                    .cast::<f32>() = *(array_element::<4>(
                                                        total_2,
                                                        j_6 as isize,
                                                    ))
                                                    .cast::<f32>();
                                                }
                                                j_6 = j_6.wrapping_add(1i32);
                                            }
                                        }
                                    }
                                }
                                ffi::list_iterator_next_2(begin2_6);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_2, 24);
            }
        }
        let num_indices: i32 =
            view::elements::<4>(sm.add(SIMPLIFY_MODEL_VERT_INDICES)).len() as i32;
        {
            let mut i: i32 = 0i32;
            while i < num_indices {
                {
                    let vert_index: i32 =
                        (*(view::elements::<4>(sm.add(SIMPLIFY_MODEL_VERT_INDICES)).get(i as u64))
                            .cast::<i32>())
                        .wrapping_mul(3i32);
                    {
                        let mut j_7: i32 = 0i32;
                        while j_7 < 3i32 {
                            {
                                ffi::vector_push_back_5(
                                    model.add(MODEL_VERTICES),
                                    view::elements::<4>(sm_vertices)
                                        .get(vert_index.wrapping_add(j_7) as u64),
                                );
                            }
                            j_7 = j_7.wrapping_add(1i32);
                        }
                    }
                    let tex_index: i32 =
                        (*(view::elements::<4>(sm.add(SIMPLIFY_MODEL_TEX_INDICES)).get(i as u64))
                            .cast::<i32>())
                        .wrapping_mul(2i32);
                    {
                        let mut j_8: i32 = 0i32;
                        while j_8 < 2i32 {
                            {
                                ffi::vector_push_back_5(
                                    model.add(MODEL_TEX_COORDS),
                                    view::elements::<4>(sm_tex_coords)
                                        .get(tex_index.wrapping_add(j_8) as u64),
                                );
                            }
                            j_8 = j_8.wrapping_add(1i32);
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// RiggedObject::Load
pub(crate) unsafe extern "C" fn rigged_object_load(
    this: Ptr,
    character_path: Ptr,
    mut pos: crate::view::Components<3>,
    scenegraph_ptr: Ptr,
    palette: Ptr,
    outfit: Ptr,
) {
    let pos = (&raw mut pos).cast::<u8>();
    unsafe {
        let assets: Ptr = ffi::engine_get_asset_manager(ffi::engine_instance());
        let body_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
        let body = body_storage.create(|dst| {
            ffi::asset_manager_load_sync_2(dst, assets, character_path);
        });
        let char_ref_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
        let char_ref = char_ref_storage.create(|dst| {
            ffi::init_asset_ref_2(dst, body);
        });
        let physics_rig_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
        let physics_rig = physics_rig_storage.create(|dst| {
            ffi::init_asset_ref_3(dst);
        });
        if !view::characters(outfit).is_empty() && ffi::std_different_5(outfit, character_path) {
            let look_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
            let look = look_storage.create(|dst| {
                ffi::asset_manager_load_sync_2(dst, assets, outfit);
            });
            if {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::asset_ref_valid_2(look)
                    && ffi::std_equal(
                        ffi::character_get_tag(
                            ffi::asset_ref_get_3(look),
                            tmp.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"species"));
                            }),
                        ),
                        ffi::character_get_tag(
                            ffi::asset_ref_get_3(body),
                            tmp_2.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"species"));
                            }),
                        ),
                    )
            } {
                let visual_rig_storage =
                    std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
                let visual_rig = visual_rig_storage.create(|dst| {
                    ffi::asset_manager_load_sync_3(
                        dst,
                        assets,
                        ffi::character_get_skeleton_path(ffi::asset_ref_get_3(look)),
                    );
                });
                {
                    let tmp_3 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
                    ffi::asset_ref_assign_2(
                        physics_rig,
                        tmp_3.create(|dst| {
                            ffi::asset_manager_load_sync_3(
                                dst,
                                assets,
                                ffi::character_get_skeleton_path(ffi::asset_ref_get_3(body)),
                            );
                        }),
                    );
                }
                if ffi::asset_ref_valid_3(visual_rig) && ffi::asset_ref_valid_3(physics_rig) {
                    let anatomy: Ptr =
                        (ffi::skeleton_asset_get_data(ffi::asset_ref_get_2(physics_rig)))
                            .add(SKELETON_FILE_DATA_BONE_PARENTS);
                    let binding: Ptr =
                        (ffi::skeleton_asset_get_data(ffi::asset_ref_get_2(visual_rig)))
                            .add(SKELETON_FILE_DATA_BONE_PARENTS);
                    let parents = view::elements::<4>(anatomy).read_slice::<i32>();
                    let rig = view::elements::<4>(binding).read_slice::<i32>();
                    let common = parents.len().min(rig.len());
                    // Additional tail bones are allowed. The shared prefix
                    // must describe exactly the same parent hierarchy.
                    if common != 0 && parents[..common] == rig[..common] {
                        ffi::asset_ref_assign_3(char_ref, look);
                    }
                }
            }
        }
        *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>() = scenegraph_ptr;
        {
            let tmp_10 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_4)));
            ffi::asset_ref_assign_4(
                this.add(RIGGED_OBJECT_OFC),
                tmp_10.create(|dst| {
                    ffi::asset_manager_load_sync_4(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        ffi::character_get_obj_path(ffi::asset_ref_get_3(char_ref)),
                    );
                }),
            );
        }
        if view::characters(
            (ffi::asset_ref_get(this.add(RIGGED_OBJECT_OFC))).add(OBJECT_FILE_SHADER_NAME),
        )
        .is_empty()
            || ffi::std_equal_2(
                (ffi::asset_ref_get(this.add(RIGGED_OBJECT_OFC))).add(OBJECT_FILE_SHADER_NAME),
                c_text(c"cubemapobjchar"),
            )
        {
            ffi::basic_string_assign_2(
                (ffi::asset_ref_get(this.add(RIGGED_OBJECT_OFC))).add(OBJECT_FILE_SHADER_NAME),
                c_text(c"envobject #CHARACTER"),
            );
        }
        let mut use_tangent: bool = false;
        if ffi::basic_string_find(
            (ffi::asset_ref_get(this.add(RIGGED_OBJECT_OFC))).add(OBJECT_FILE_SHADER_NAME),
            c_text(c"#TANGENT"),
        ) != u64::MAX
        {
            use_tangent = true;
        }
        let mut flags: i8 = 0i32 as i8;
        if use_tangent {
            flags = ((flags as i32) | (MDL_USE_TANGENT as i32)) as i8;
        }
        flags = ((flags as i32) | (MDL_CENTER as i32)) as i8;
        let mi: Ptr = ffi::models_instance();
        let the_model_id: i32 = ffi::models_load_model(
            mi,
            (ffi::asset_ref_get(this.add(RIGGED_OBJECT_OFC))).add(OBJECT_FILE_MODEL_NAME),
            flags,
        );
        *this.add(RIGGED_OBJECT_MODEL_ID).cast::<i32>() = the_model_id;
        let _ti: Ptr = ffi::textures_instance();
        {
            let tmp_11 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(RIGGED_OBJECT_TEXTURE_REF),
                tmp_11.create(|dst| {
                    ffi::asset_manager_load_sync_5(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        (ffi::asset_ref_get(this.add(RIGGED_OBJECT_OFC)))
                            .add(OBJECT_FILE_COLOR_MAP),
                        PX_SRGB,
                        0i32 as u32,
                    );
                }),
            );
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(RIGGED_OBJECT_NORMAL_TEXTURE_REF),
                tmp_12.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        (ffi::asset_ref_get(this.add(RIGGED_OBJECT_OFC)))
                            .add(OBJECT_FILE_NORMAL_MAP),
                    );
                }),
            );
        }
        if !(view::characters(
            (ffi::asset_ref_get(this.add(RIGGED_OBJECT_OFC))).add(OBJECT_FILE_PALETTE_MAP_PATH),
        )
        .is_empty())
        {
            {
                let tmp_13 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_ref_assign(
                    this.add(RIGGED_OBJECT_PALETTE_TEXTURE_REF),
                    tmp_13.create(|dst| {
                        ffi::asset_manager_load_sync(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            (ffi::asset_ref_get(this.add(RIGGED_OBJECT_OFC)))
                                .add(OBJECT_FILE_PALETTE_MAP_PATH),
                        );
                    }),
                );
            }
            {
                let mut i: i32 = 0i32;
                while i < 5i32 {
                    {
                        if !(view::characters(array_element::<32>(
                            (ffi::asset_ref_get(this.add(RIGGED_OBJECT_OFC)))
                                .add(OBJECT_FILE_PALETTE_LABEL),
                            i as isize,
                        ))
                        .is_empty())
                        {
                            let lc_storage =
                                std::pin::pin!(Storage::<48>::new(Some(ffi::drop_labeled_color)));
                            let lc = lc_storage.create(|dst| {
                                ffi::init_labeled_color(dst);
                            });
                            ffi::basic_string_assign(
                                lc.add(LABELED_COLOR_LABEL),
                                array_element::<32>(
                                    (ffi::asset_ref_get(this.add(RIGGED_OBJECT_OFC)))
                                        .add(OBJECT_FILE_PALETTE_LABEL),
                                    i as isize,
                                ),
                            );
                            *lc.add(LABELED_COLOR_CHANNEL).cast::<i8>() = i as i8;
                            {
                                let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_14.create(|dst| {
                                    (view::Components::<3>::splat(1.0f32)).store(dst);
                                }))
                                .store(lc.add(LABELED_COLOR_COLOR));
                            }
                            ffi::vector_push_back_6(palette, lc);
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
        *this.add(RIGGED_OBJECT_MODEL_ID).cast::<i32>() =
            ffi::models_copy_model(ffi::models_instance(), the_model_id);
        let model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(RIGGED_OBJECT_MODEL_ID).cast::<i32>(),
        );
        let physics_object_storage =
            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_4)));
        let physics_object = physics_object_storage.create(|dst| {
            (if ffi::std_equal(
                ffi::asset_ref_get_3(char_ref).add(ASSET_PATH),
                ffi::asset_ref_get_3(body).add(ASSET_PATH),
            ) {
                ffi::init_asset_ref_4(dst, this.add(RIGGED_OBJECT_OFC))
            } else {
                ffi::asset_manager_load_sync_4(
                    dst,
                    assets,
                    ffi::character_get_obj_path(ffi::asset_ref_get_3(body)),
                )
            });
        });
        let physics_model: i32 = if ffi::std_equal(
            ffi::asset_ref_get(physics_object).add(OBJECT_FILE_MODEL_NAME),
            (ffi::asset_ref_get(this.add(RIGGED_OBJECT_OFC))).add(OBJECT_FILE_MODEL_NAME),
        ) {
            the_model_id
        } else {
            ffi::models_load_model(
                mi,
                ffi::asset_ref_get(physics_object).add(OBJECT_FILE_MODEL_NAME),
                MDL_CENTER as i8,
            )
        };
        *this.add(RIGGED_OBJECT_FLOOR_HEIGHT).cast::<f32>() =
            *(ffi::models_get_model(mi, physics_model)
                .add(MODEL_MIN_COORDS)
                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
            .cast::<f32>();
        ffi::object_set_translation(this, pos);
        ffi::skeleton_set_bullet_world(
            this.add(RIGGED_OBJECT_SKELETON),
            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                .cast::<Ptr>(),
        );
        let skeleton_path: Ptr = ffi::character_get_skeleton_path(ffi::asset_ref_get_3(body));
        // Overgrowth Online: streamed poses name their skeleton (FNV-1a of its
        // file), so another machine never shows one body's pose on another
        *this.add(RIGGED_OBJECT_NETWORK_SKELETON_ID).cast::<u32>() = 2166136261u32;
        {
            let range1: Ptr = skeleton_path;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::characters(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::characters(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let c: u8 = *view::cursor(begin1).cast::<i8>() as u8;
                    {
                        *this.add(RIGGED_OBJECT_NETWORK_SKELETON_ID).cast::<u32>() =
                            (*this.add(RIGGED_OBJECT_NETWORK_SKELETON_ID).cast::<u32>()
                                ^ (c as u32))
                                .wrapping_mul(16777619u32);
                    }
                }
                view::advance_cursor(begin1, 1);
            }
        }
        if *this.add(RIGGED_OBJECT_NETWORK_SKELETON_ID).cast::<u32>() == (0i32 as u32) {
            *this.add(RIGGED_OBJECT_NETWORK_SKELETON_ID).cast::<u32>() = 1i32 as u32;
        }
        let fzx_ref_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_5)));
        let fzx_ref = fzx_ref_storage.create(|dst| {
            ffi::init_asset_ref_5(dst);
        });
        let fzx_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let fzx_path = {
            let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            fzx_path_storage.create(|dst| {
                ffi::std_add(
                    dst,
                    tmp_15.create(|dst| {
                        ffi::basic_string_substr(
                            dst,
                            ffi::asset_ref_get(physics_object).add(OBJECT_FILE_MODEL_NAME),
                            0i32 as u64,
                            (view::characters(
                                ffi::asset_ref_get(physics_object).add(OBJECT_FILE_MODEL_NAME),
                            )
                            .len())
                            .wrapping_sub(3i32 as u64),
                        );
                    }),
                    c_text(c"fzx"),
                );
            })
        };
        if ffi::file_exists(
            view::characters(fzx_path).first,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        ) {
            {
                let tmp_16 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_5)));
                ffi::asset_ref_assign_5(
                    fzx_ref,
                    tmp_16.create(|dst| {
                        ffi::asset_manager_load_sync_6(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            fzx_path,
                        );
                    }),
                );
            }
        }
        ffi::skeleton_read(
            this.add(RIGGED_OBJECT_SKELETON),
            skeleton_path,
            *this.add(RIGGED_OBJECT_MODEL_CHAR_SCALE).cast::<f32>(),
            *this.add(RIGGED_OBJECT_CHAR_SCALE).cast::<f32>(),
            fzx_ref,
        );
        let num_verts: i32 =
            (view::elements::<4>(model.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64) as i32;
        ffi::vector_resize_8(model.add(MODEL_TEX_TRANSFORM_VEC), num_verts as u64);
        ffi::vector_resize_6(model.add(MODEL_MORPH_TRANSFORM_VEC), num_verts as u64);
        let skeleton_asset_ref_storage =
            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
        let skeleton_asset_ref = skeleton_asset_ref_storage.create(|dst| {
            ffi::asset_manager_load_sync_3(
                dst,
                assets,
                ffi::character_get_skeleton_path(ffi::asset_ref_get_3(char_ref)),
            );
        });
        let data: Ptr = ffi::skeleton_asset_get_data(ffi::asset_ref_get_2(skeleton_asset_ref));
        ffi::vector_assign_4(
            model.add(MODEL_BONE_WEIGHTS),
            data.add(SKELETON_FILE_DATA_MODEL_BONE_WEIGHTS),
        );
        ffi::vector_assign_4(
            model.add(MODEL_BONE_IDS),
            data.add(SKELETON_FILE_DATA_MODEL_BONE_IDS),
        );
        ffi::skeleton_set_gravity(this.add(RIGGED_OBJECT_SKELETON), true);
        ffi::skeleton_reduce_rom(this.add(RIGGED_OBJECT_SKELETON), 0.5f32);
        ffi::skeleton_unlink_from_bullet_world(this.add(RIGGED_OBJECT_SKELETON));
        {
            let tmp_17 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
            ffi::animation_client_set_bone_masses(
                this.add(RIGGED_OBJECT_ANIM_CLIENT),
                tmp_17.create(|dst| {
                    ffi::skeleton_get_bone_masses(dst, this.add(RIGGED_OBJECT_SKELETON));
                }),
            );
        }
        ffi::animation_client_set_skeleton(
            this.add(RIGGED_OBJECT_ANIM_CLIENT),
            this.add(RIGGED_OBJECT_SKELETON),
        );
        ffi::animation_client_set_retargeting(this.add(RIGGED_OBJECT_ANIM_CLIENT), skeleton_path);
        let transform: Ptr = ffi::object_get_transform(this);
        {
            let range1_2: Ptr = this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                'body_3: {
                    let physics_bone: Ptr = view::cursor(begin1_2);
                    {
                        if (*physics_bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>()).is_null() {
                            break 'body_3;
                        }
                        ffi::bullet_object_apply_transform(
                            *physics_bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>(),
                            transform,
                        );
                    }
                }
                view::advance_cursor(begin1_2, 112);
            }
        }
        ffi::vector_resize_9(
            this.add(RIGGED_OBJECT_IK_OFFSET),
            view::elements::<112>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES))
                .len(),
        );
        *this.add(RIGGED_OBJECT_TOTAL_IK_OFFSET).cast::<f32>() = 0.0f32;
        *this.add(RIGGED_OBJECT_IK_ENABLED).cast::<bool>() = true;
        *this.add(RIGGED_OBJECT_RAGDOLL_STRENGTH).cast::<f32>() = 1.0f32;
        ffi::lip_sync_file_reader_set_viseme_morphs(
            this.add(RIGGED_OBJECT_LIPSYNC_READER),
            ffi::character_get_viseme_morphs(ffi::asset_ref_get_3(char_ref)),
        );
        if {
            let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ska_detailv3_different(
                tmp_19.create(|dst| {
                    ffi::sherwood_v3_table_find(
                        dst,
                        this.add(RIGGED_OBJECT_SKELETON)
                            .add(SKELETON_SIMPLE_IK_BONES),
                        tmp_18.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"head"));
                        }),
                    );
                }),
                tmp_20.create(|dst| {
                    ffi::sherwood_v3_table_end(
                        dst,
                        this.add(RIGGED_OBJECT_SKELETON)
                            .add(SKELETON_SIMPLE_IK_BONES),
                    );
                }),
            )
        } {
            let parents: Ptr = this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS);
            let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let head_sib: Ptr = ffi::flat_hash_map_at(
                this.add(RIGGED_OBJECT_SKELETON)
                    .add(SKELETON_SIMPLE_IK_BONES),
                tmp_21.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"head"));
                }),
            );
            let mut the_bone: i32 = *head_sib.add(SIMPLE_IK_BONE_BONE_ID).cast::<i32>();
            {
                let mut i_2: i32 = 0i32;
                while i_2 < *head_sib.add(SIMPLE_IK_BONE_CHAIN_LENGTH).cast::<i32>() {
                    {
                        if the_bone != 1i32.wrapping_neg() {
                            {
                                let tmp_22 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_22.create(|dst| {
                                    ffi::set_insert(
                                        dst,
                                        this.add(RIGGED_OBJECT_HEAD_CHAIN),
                                        (view::elements::<112>(
                                            this.add(RIGGED_OBJECT_SKELETON)
                                                .add(SKELETON_PHYSICS_BONES),
                                        )
                                        .get(the_bone as u64))
                                        .add(PHYSICS_BONE_BULLET_OBJECT),
                                    );
                                });
                            }
                            the_bone =
                                *(view::elements::<4>(parents).get(the_bone as u64)).cast::<i32>();
                        }
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
        }
        let morphs: Ptr = ffi::character_get_morphs(ffi::asset_ref_get_3(char_ref));
        {
            let range1_3: Ptr = morphs;
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let morph: Ptr = view::cursor(begin1_3);
                    {
                        let mt_storage =
                            std::pin::pin!(Storage::<496>::new(Some(ffi::drop_morph_target)));
                        let mt = mt_storage.create(|dst| {
                            ffi::init_morph_target(dst);
                        });
                        ffi::morph_target_load(
                            mt,
                            (ffi::asset_ref_get(this.add(RIGGED_OBJECT_OFC)))
                                .add(OBJECT_FILE_MODEL_NAME),
                            the_model_id,
                            morph.add(MORPH_INFO_LABEL),
                            *morph.add(MORPH_INFO_NUM_STEPS).cast::<i32>(),
                        );
                        ffi::vector_push_back_7(this.add(RIGGED_OBJECT_MORPH_TARGETS), mt);
                    }
                }
                view::advance_cursor(begin1_3, 40);
            }
        }
        let morph_path: Ptr =
            ffi::character_get_permanent_morph_path(ffi::asset_ref_get_3(char_ref));
        if !view::characters(morph_path).is_empty()
            && ffi::file_exists(
                view::characters(morph_path).first,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            )
        {
            let mt_2_storage = std::pin::pin!(Storage::<496>::new(Some(ffi::drop_morph_target)));
            let mt_2 = mt_2_storage.create(|dst| {
                ffi::init_morph_target(dst);
            });
            ffi::morph_target_load_2(
                mt_2,
                (ffi::asset_ref_get(this.add(RIGGED_OBJECT_OFC))).add(OBJECT_FILE_MODEL_NAME),
                the_model_id,
                morph_path,
                1i32,
                true,
            );
            ffi::basic_string_assign_2(mt_2.add(MORPH_TARGET_NAME), c_text(c"permanent"));
            *mt_2.add(MORPH_TARGET_SCRIPT_WEIGHT_WEIGHT).cast::<f32>() = 1.0f32;
            *mt_2.add(MORPH_TARGET_SCRIPT_WEIGHT).cast::<f32>() = 1.0f32;
            ffi::vector_push_back_7(this.add(RIGGED_OBJECT_MORPH_TARGETS), mt_2);
        }
        if !(ffi::rigged_object_load_simplification_cache(
            this,
            ffi::asset_ref_get_3(char_ref).add(ASSET_PATH),
            ffi::skeleton_asset_checksum(ffi::asset_ref_get_2(skeleton_asset_ref)),
        )) {
            let base_model: Ptr = ffi::models_get_model(
                ffi::models_instance(),
                *this.add(RIGGED_OBJECT_MODEL_ID).cast::<i32>(),
            );
            let smi_storage =
                std::pin::pin!(Storage::<96>::new(Some(ffi::drop_simplify_model_input)));
            let smi = smi_storage.create(|dst| {
                ffi::init_simplify_model_input(dst);
            });
            // Prepare model to pass to simplify algorithm
            {
                let mut i_3: i32 = 0i32;
                let len: i32 = view::elements::<4>(base_model.add(MODEL_FACES)).len() as i32;
                while i_3 < len {
                    {
                        let vert_index: i32 =
                            (*(view::elements::<4>(base_model.add(MODEL_FACES)).get(i_3 as u64))
                                .cast::<u32>())
                            .wrapping_mul(3i32 as u32) as i32;
                        {
                            let mut j: i32 = 0i32;
                            while j < 3i32 {
                                {
                                    ffi::vector_push_back_5(
                                        smi.add(SIMPLIFY_MODEL_INPUT_VERTICES),
                                        view::elements::<4>(base_model.add(MODEL_VERTICES))
                                            .get(vert_index.wrapping_add(j) as u64),
                                    );
                                }
                                j = j.wrapping_add(1i32);
                            }
                        }
                        {
                            let tmp_23 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::vector_push_back_8(
                                smi.add(SIMPLIFY_MODEL_INPUT_OLD_VERT_ID),
                                tmp_23.put(
                                    *(view::elements::<4>(base_model.add(MODEL_FACES))
                                        .get(i_3 as u64))
                                    .cast::<u32>() as i32,
                                ),
                            );
                        }
                        let tex_index: i32 =
                            (*(view::elements::<4>(base_model.add(MODEL_FACES)).get(i_3 as u64))
                                .cast::<u32>())
                            .wrapping_mul(2i32 as u32) as i32;
                        {
                            let mut j_2: i32 = 0i32;
                            while j_2 < 2i32 {
                                {
                                    ffi::vector_push_back_5(
                                        smi.add(SIMPLIFY_MODEL_INPUT_TEX_COORDS),
                                        view::elements::<4>(base_model.add(MODEL_TEX_COORDS))
                                            .get(tex_index.wrapping_add(j_2) as u64),
                                    );
                                }
                                j_2 = j_2.wrapping_add(1i32);
                            }
                        }
                        {
                            let tmp_24 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::vector_push_back_8(
                                smi.add(SIMPLIFY_MODEL_INPUT_OLD_TEX_ID),
                                tmp_24.put(
                                    *(view::elements::<4>(base_model.add(MODEL_FACES))
                                        .get(i_3 as u64))
                                    .cast::<u32>() as i32,
                                ),
                            );
                        }
                    }
                    i_3 = i_3.wrapping_add(1i32);
                }
            }
            let lod_levels: i32 = 5i32;
            let lod_storage = std::pin::pin!(Storage::<960>::new({
                unsafe extern "C" fn destroy_values(base: Ptr) {
                    for i in (0..5).rev() {
                        unsafe { ffi::drop_morph_model(base.add(i * 192)) }
                    }
                }
                Some(destroy_values)
            }));
            let lod = lod_storage.create(|dst| ffi::init_array_morph_model(dst));
            let vert_parents_storage = std::pin::pin!(Storage::<120>::new({
                unsafe extern "C" fn destroy_values(base: Ptr) {
                    for i in (0..5).rev() {
                        unsafe { ffi::drop_vector_6(base.add(i * 24)) }
                    }
                }
                Some(destroy_values)
            }));
            let vert_parents = vert_parents_storage.create(|dst| ffi::init_array_vector(dst));
            let tex_parents_storage = std::pin::pin!(Storage::<120>::new({
                unsafe extern "C" fn destroy_values(base: Ptr) {
                    for i in (0..5).rev() {
                        unsafe { ffi::drop_vector_6(base.add(i * 24)) }
                    }
                }
                Some(destroy_values)
            }));
            let tex_parents = tex_parents_storage.create(|dst| ffi::init_array_vector(dst));
            if ffi::wolfire_simplify_simplify_morph_lod(
                smi,
                lod,
                vert_parents,
                tex_parents,
                lod_levels,
            ) {
                let bone_info_accumulate_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
                let bone_info_accumulate = bone_info_accumulate_storage.create(|dst| {
                    ffi::init_vector_6(dst);
                });
                let bone_id_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
                let bone_id = bone_id_storage.create(|dst| {
                    ffi::init_vector_7(dst);
                });
                let bone_weight_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
                let bone_weight = bone_weight_storage.create(|dst| {
                    ffi::init_vector_7(dst);
                });
                {
                    let mut lod_index: i32 = 1i32;
                    while lod_index < 4i32 {
                        {
                            *(array_element::<4>(
                                this.add(RIGGED_OBJECT_MODEL_ID),
                                lod_index as isize,
                            ))
                            .cast::<i32>() = ffi::models_add_model(ffi::models_instance());
                            let model_2: Ptr = ffi::models_get_model(
                                ffi::models_instance(),
                                *(array_element::<4>(
                                    this.add(RIGGED_OBJECT_MODEL_ID),
                                    lod_index as isize,
                                ))
                                .cast::<i32>(),
                            );
                            let sm_storage =
                                std::pin::pin!(Storage::<144>::new(Some(ffi::drop_simplify_model)));
                            let sm = sm_storage.create(|dst| {
                                ffi::init_simplify_model(
                                    dst,
                                    (array_element::<192>(lod, lod_index as isize))
                                        .add(MORPH_MODEL_MODEL),
                                );
                            });
                            let vert_parent_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
                            let vert_parent = vert_parent_storage.create(|dst| {
                                ffi::init_vector_8(
                                    dst,
                                    array_element::<24>(
                                        vert_parents,
                                        lod_index.wrapping_sub(1i32) as isize,
                                    ),
                                );
                            });
                            let tex_parent_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
                            let tex_parent = tex_parent_storage.create(|dst| {
                                ffi::init_vector_8(
                                    dst,
                                    array_element::<24>(
                                        tex_parents,
                                        lod_index.wrapping_sub(1i32) as isize,
                                    ),
                                );
                            });
                            ffi::vector_clear_2(bone_id);
                            ffi::vector_clear_2(bone_weight);
                            {
                                let tmp_25 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::vector_resize_10(
                                    bone_id,
                                    (view::elements::<4>(sm.add(SIMPLIFY_MODEL_VERTICES)).len())
                                        .wrapping_div(3i32 as u64),
                                    tmp_25.create(|dst| {
                                        (view::Components::<4>::splat(0.0f32)).store(dst);
                                    }),
                                );
                            }
                            {
                                let tmp_26 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::vector_resize_10(
                                    bone_weight,
                                    (view::elements::<4>(sm.add(SIMPLIFY_MODEL_VERTICES)).len())
                                        .wrapping_div(3i32 as u64),
                                    tmp_26.create(|dst| {
                                        (view::Components::<4>::splat(0.0f32)).store(dst);
                                    }),
                                );
                            }
                            {
                                let range4: Ptr = vert_parent;
                                let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin4 = begin4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<24>(range4).first);
                                });
                                let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end4 = end4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<24>(range4).last);
                                });
                                while view::cursor(begin4) != view::cursor(end4) {
                                    {
                                        let parents_2_storage = std::pin::pin!(Storage::<24>::new(
                                            Some(ffi::drop_list)
                                        ));
                                        let parents_2 = parents_2_storage.create(|dst| {
                                            ffi::init_list(dst, view::cursor(begin4));
                                        });
                                        {
                                            let total_storage =
                                                std::pin::pin!(Storage::<12>::new(None));
                                            let total = total_storage.zeroed();
                                            ffi::vector_clear_3(bone_info_accumulate);
                                            {
                                                let range5: Ptr = total;
                                                let mut begin5: Ptr = range5;
                                                let end5: Ptr =
                                                    range5.wrapping_offset((3i64 as isize) * 4);
                                                while begin5 != end5 {
                                                    {
                                                        let j_3: Ptr = begin5;
                                                        {
                                                            *j_3.cast::<f32>() = 0.0f32;
                                                        }
                                                    }
                                                    begin5 =
                                                        begin5.wrapping_offset((1i32 as isize) * 4);
                                                }
                                            }
                                            {
                                                let range5_2: Ptr = parents_2;
                                                let begin5_2_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin5_2 = begin5_2_storage.create(|dst| {
                                                    ffi::list_begin_2(dst, range5_2);
                                                });
                                                let end5_2_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end5_2 = end5_2_storage.create(|dst| {
                                                    ffi::list_end_2(dst, range5_2);
                                                });
                                                while ffi::std_different_4(begin5_2, end5_2) {
                                                    {
                                                        let parent: Ptr =
                                                            ffi::list_iterator_star_2(begin5_2);
                                                        {
                                                            let pr_storage = std::pin::pin!(
                                                                Storage::<8>::new(None)
                                                            );
                                                            let pr = pr_storage.create(|dst| {
                                                                copy_bytes(parent, dst, 8);
                                                            });
                                                            if *pr
                                                                .add(PARENT_RECORD_WEIGHT)
                                                                .cast::<f32>()
                                                                > 0.0f32
                                                            {
                                                                let parent_vert: i32 =
                                                                    *(view::elements::<4>(sm.add(
                                                                        SIMPLIFY_MODEL_OLD_VERT_ID,
                                                                    ))
                                                                    .get(
                                                                        *pr.add(PARENT_RECORD_ID)
                                                                            .cast::<i32>()
                                                                            as u64,
                                                                    ))
                                                                    .cast::<i32>();
                                                                let parent_vert_index: i32 =
                                                                    parent_vert.wrapping_mul(3i32);
                                                                {
                                                                    let mut j_4: i32 = 0i32;
                                                                    while j_4 < 3i32 {
                                                                        {
                                                                            {
                                                                                let place=array_element::<4>(total, j_4 as isize);
                                                                                *place.cast::<f32>() = *place.cast::<f32>() + (*(view::elements::<4>(base_model.add(MODEL_VERTICES)).get(parent_vert_index.wrapping_add(j_4) as u64)).cast::<f32>() * *pr.add(PARENT_RECORD_WEIGHT).cast::<f32>());
                                                                            };
                                                                        }
                                                                        j_4 =
                                                                            j_4.wrapping_add(1i32);
                                                                    }
                                                                }
                                                                {
                                                                    let mut j_5: i32 = 0i32;
                                                                    while j_5 < 4i32 {
                                                                        {
                                                                            let bi_storage = std::pin::pin!(
                                                                                Storage::<8>::new(
                                                                                    None,
                                                                                )
                                                                            );
                                                                            let bi = bi_storage
                                                                                .create(|dst| {
                                                                                    zero_bytes(
                                                                                        dst, 8,
                                                                                    );
                                                                                });
                                                                            *bi.add(BONE_INFO_ID).cast::<i32>() = *((view::elements::<16>(base_model.add(MODEL_BONE_IDS)).get(parent_vert as u64)).wrapping_offset((j_5 as isize).wrapping_mul(4))).cast::<f32>() as i32;
                                                                            *bi.add(BONE_INFO_WEIGHT).cast::<f32>() = *((view::elements::<16>(base_model.add(MODEL_BONE_WEIGHTS)).get(parent_vert as u64)).wrapping_offset((j_5 as isize).wrapping_mul(4))).cast::<f32>() * *pr.add(PARENT_RECORD_WEIGHT).cast::<f32>();
                                                                            if *bi.add(BONE_INFO_WEIGHT).cast::<f32>() > 0.0f32 {ffi::vector_push_back_9(bone_info_accumulate, bi);}
                                                                        }
                                                                        j_5 =
                                                                            j_5.wrapping_add(1i32);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    ffi::list_iterator_next_2(begin5_2);
                                                }
                                            }
                                            // Merge duplicates
                                            {
                                                let tmp_27 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_28 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                ffi::std_sort(
                                                    tmp_27.create(|dst|{
                                                        view::set_pointer(dst,view::elements::<8>(bone_info_accumulate).first);
                                                    }),
                                                     tmp_28.create(|dst|{
                                                        view::set_pointer(dst,view::elements::<8>(bone_info_accumulate).last);
                                                    }),
                                                     crate::objects::riggedobject::anonymous_namespace_bone_info_id_sort as *const () as Ptr
                                                );
                                            }
                                            if !(view::elements::<8>(bone_info_accumulate)
                                                .is_empty())
                                            {
                                                let mut last_unique: i32 = 0i32;
                                                {
                                                    let mut i_4: i32 = 1i32;
                                                    let len_2: i32 =
                                                        view::elements::<8>(bone_info_accumulate)
                                                            .len()
                                                            as i32;
                                                    while i_4 < len_2 {
                                                        {
                                                            let bi_2: Ptr = view::elements::<8>(
                                                                bone_info_accumulate,
                                                            )
                                                            .get(i_4 as u64);
                                                            let unique_bi: Ptr =
                                                                view::elements::<8>(
                                                                    bone_info_accumulate,
                                                                )
                                                                .get(last_unique as u64);
                                                            if *bi_2.add(BONE_INFO_ID).cast::<i32>()
                                                                == *unique_bi
                                                                    .add(BONE_INFO_ID)
                                                                    .cast::<i32>()
                                                            {
                                                                {
                                                                    let place = unique_bi
                                                                        .add(BONE_INFO_WEIGHT);
                                                                    *place.cast::<f32>() = *place
                                                                        .cast::<f32>(
                                                                    )
                                                                        + *bi_2
                                                                            .add(BONE_INFO_WEIGHT)
                                                                            .cast::<f32>();
                                                                };
                                                            } else {
                                                                last_unique =
                                                                    last_unique.wrapping_add(1i32);
                                                                ffi::bone_info_assign(
                                                                    view::elements::<8>(
                                                                        bone_info_accumulate,
                                                                    )
                                                                    .get(last_unique as u64),
                                                                    bi_2,
                                                                );
                                                            }
                                                        }
                                                        i_4 = i_4.wrapping_add(1i32);
                                                    }
                                                }
                                                ffi::vector_resize_11(
                                                    bone_info_accumulate,
                                                    last_unique.wrapping_add(1i32) as u64,
                                                );
                                            }
                                            // Only use most-weighted 4 bones
                                            {
                                                let tmp_29 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_30 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                ffi::std_sort(
                                                    tmp_29.create(|dst|{
                                                        view::set_pointer(dst,view::elements::<8>(bone_info_accumulate).first);
                                                    }),
                                                     tmp_30.create(|dst|{
                                                        view::set_pointer(dst,view::elements::<8>(bone_info_accumulate).last);
                                                    }),
                                                     crate::objects::riggedobject::anonymous_namespace_bone_info_weight_sort as *const () as Ptr
                                                );
                                            }
                                            if view::elements::<8>(bone_info_accumulate).len()
                                                > (4i32 as u64)
                                            {
                                                ffi::vector_resize_11(
                                                    bone_info_accumulate,
                                                    4i32 as u64,
                                                );
                                            }
                                            // Normalize weights to add up to 1.0
                                            let mut total_weight: f32 = 0.0f32;
                                            {
                                                let range5_3: Ptr = bone_info_accumulate;
                                                let begin5_3_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin5_3 = begin5_3_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<8>(range5_3).first,
                                                    );
                                                });
                                                let end5_3_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end5_3 = end5_3_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<8>(range5_3).last,
                                                    );
                                                });
                                                while view::cursor(begin5_3) != view::cursor(end5_3)
                                                {
                                                    {
                                                        let bi_3: Ptr = view::cursor(begin5_3);
                                                        {
                                                            total_weight = total_weight
                                                                + *bi_3
                                                                    .add(BONE_INFO_WEIGHT)
                                                                    .cast::<f32>();
                                                        }
                                                    }
                                                    view::advance_cursor(begin5_3, 8);
                                                }
                                            }
                                            if total_weight != 0.0f32 {
                                                {
                                                    let range6: Ptr = bone_info_accumulate;
                                                    let begin6_storage =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let begin6 = begin6_storage.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<8>(range6).first,
                                                        );
                                                    });
                                                    let end6_storage =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let end6 = end6_storage.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<8>(range6).last,
                                                        );
                                                    });
                                                    while view::cursor(begin6) != view::cursor(end6)
                                                    {
                                                        {
                                                            let bi_4: Ptr = view::cursor(begin6);
                                                            {
                                                                {
                                                                    let place =
                                                                        bi_4.add(BONE_INFO_WEIGHT);
                                                                    *place.cast::<f32>() =
                                                                        *place.cast::<f32>()
                                                                            / total_weight;
                                                                };
                                                            }
                                                        }
                                                        view::advance_cursor(begin6, 8);
                                                    }
                                                }
                                            }
                                            {
                                                let range5_4: Ptr = parents_2;
                                                let begin5_4_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin5_4 = begin5_4_storage.create(|dst| {
                                                    ffi::list_begin_2(dst, range5_4);
                                                });
                                                let end5_4_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end5_4 = end5_4_storage.create(|dst| {
                                                    ffi::list_end_2(dst, range5_4);
                                                });
                                                while ffi::std_different_4(begin5_4, end5_4) {
                                                    {
                                                        let parent_2: Ptr =
                                                            ffi::list_iterator_star_2(begin5_4);
                                                        {
                                                            let pr_2_storage = std::pin::pin!(
                                                                Storage::<8>::new(None)
                                                            );
                                                            let pr_2 = pr_2_storage.create(|dst| {
                                                                copy_bytes(parent_2, dst, 8);
                                                            });
                                                            let parent_vert_index_2: i32 = (*pr_2
                                                                .add(PARENT_RECORD_ID)
                                                                .cast::<i32>())
                                                            .wrapping_mul(3i32);
                                                            {
                                                                let mut j_6: i32 = 0i32;
                                                                while j_6 < 3i32 {
                                                                    {
                                                                        *(view::elements::<4>(sm.add(SIMPLIFY_MODEL_VERTICES)).get(parent_vert_index_2.wrapping_add(j_6) as u64)).cast::<f32>() = *(array_element::<4>(total, j_6 as isize)).cast::<f32>();
                                                                    }
                                                                    j_6 = j_6.wrapping_add(1i32);
                                                                }
                                                            }
                                                            {
                                                                let mut j_7: i32 = 0i32;
                                                                let len_3: i32 =
                                                                    view::elements::<8>(
                                                                        bone_info_accumulate,
                                                                    )
                                                                    .len()
                                                                        as i32;
                                                                while j_7 < len_3 {
                                                                    {
                                                                        *((view::elements::<16>(bone_id).get(*pr_2.add(PARENT_RECORD_ID).cast::<i32>() as u64)).wrapping_offset((j_7 as isize).wrapping_mul(4))).cast::<f32>() = *((view::elements::<8>(bone_info_accumulate).get(j_7 as u64)).add(BONE_INFO_ID)).cast::<i32>() as f32;
                                                                        *((view::elements::<16>(bone_weight).get(*pr_2.add(PARENT_RECORD_ID).cast::<i32>() as u64)).wrapping_offset((j_7 as isize).wrapping_mul(4))).cast::<f32>() = *((view::elements::<8>(bone_info_accumulate).get(j_7 as u64)).add(BONE_INFO_WEIGHT)).cast::<f32>();
                                                                    }
                                                                    j_7 = j_7.wrapping_add(1i32);
                                                                }
                                                            }
                                                        }
                                                    }
                                                    ffi::list_iterator_next_2(begin5_4);
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin4, 24);
                                }
                            }
                            {
                                let range4_2: Ptr = tex_parent;
                                let begin4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin4_2 = begin4_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<24>(range4_2).first);
                                });
                                let end4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end4_2 = end4_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<24>(range4_2).last);
                                });
                                while view::cursor(begin4_2) != view::cursor(end4_2) {
                                    {
                                        let parents_3_storage = std::pin::pin!(Storage::<24>::new(
                                            Some(ffi::drop_list)
                                        ));
                                        let parents_3 = parents_3_storage.create(|dst| {
                                            ffi::init_list(dst, view::cursor(begin4_2));
                                        });
                                        {
                                            let total_2_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let total_2 = total_2_storage.zeroed();
                                            {
                                                let range5_5: Ptr = total_2;
                                                let mut begin5_5: Ptr = range5_5;
                                                let end5_5: Ptr =
                                                    range5_5.wrapping_offset((2i64 as isize) * 4);
                                                while begin5_5 != end5_5 {
                                                    {
                                                        let j_8: Ptr = begin5_5;
                                                        {
                                                            *j_8.cast::<f32>() = 0.0f32;
                                                        }
                                                    }
                                                    begin5_5 = begin5_5
                                                        .wrapping_offset((1i32 as isize) * 4);
                                                }
                                            }
                                            {
                                                let range5_6: Ptr = parents_3;
                                                let begin5_6_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin5_6 = begin5_6_storage.create(|dst| {
                                                    ffi::list_begin_2(dst, range5_6);
                                                });
                                                let end5_6_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end5_6 = end5_6_storage.create(|dst| {
                                                    ffi::list_end_2(dst, range5_6);
                                                });
                                                while ffi::std_different_4(begin5_6, end5_6) {
                                                    {
                                                        let parent_3: Ptr =
                                                            ffi::list_iterator_star_2(begin5_6);
                                                        {
                                                            let pr_3_storage = std::pin::pin!(
                                                                Storage::<8>::new(None)
                                                            );
                                                            let pr_3 = pr_3_storage.create(|dst| {
                                                                copy_bytes(parent_3, dst, 8);
                                                            });
                                                            let parent_tex_index: i32 =
                                                                (*(view::elements::<4>(sm.add(
                                                                    SIMPLIFY_MODEL_OLD_TEX_ID,
                                                                ))
                                                                .get(
                                                                    *pr_3
                                                                        .add(PARENT_RECORD_ID)
                                                                        .cast::<i32>()
                                                                        as u64,
                                                                ))
                                                                .cast::<i32>())
                                                                .wrapping_mul(2i32);
                                                            {
                                                                let mut j_9: i32 = 0i32;
                                                                while j_9 < 2i32 {
                                                                    {
                                                                        {
                                                                            let place =
                                                                                array_element::<4>(
                                                                                    total_2,
                                                                                    j_9 as isize,
                                                                                );
                                                                            *place.cast::<f32>() = *place.cast::<f32>() + (*(view::elements::<4>(base_model.add(MODEL_TEX_COORDS)).get(parent_tex_index.wrapping_add(j_9) as u64)).cast::<f32>() * *pr_3.add(PARENT_RECORD_WEIGHT).cast::<f32>());
                                                                        };
                                                                    }
                                                                    j_9 = j_9.wrapping_add(1i32);
                                                                }
                                                            }
                                                        }
                                                    }
                                                    ffi::list_iterator_next_2(begin5_6);
                                                }
                                            }
                                            {
                                                let range5_7: Ptr = parents_3;
                                                let begin5_7_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin5_7 = begin5_7_storage.create(|dst| {
                                                    ffi::list_begin_2(dst, range5_7);
                                                });
                                                let end5_7_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end5_7 = end5_7_storage.create(|dst| {
                                                    ffi::list_end_2(dst, range5_7);
                                                });
                                                while ffi::std_different_4(begin5_7, end5_7) {
                                                    {
                                                        let parent_4: Ptr =
                                                            ffi::list_iterator_star_2(begin5_7);
                                                        {
                                                            let pr_4_storage = std::pin::pin!(
                                                                Storage::<8>::new(None)
                                                            );
                                                            let pr_4 = pr_4_storage.create(|dst| {
                                                                copy_bytes(parent_4, dst, 8);
                                                            });
                                                            let parent_tex_index_2: i32 = (*pr_4
                                                                .add(PARENT_RECORD_ID)
                                                                .cast::<i32>())
                                                            .wrapping_mul(2i32);
                                                            {
                                                                let mut j_10: i32 = 0i32;
                                                                while j_10 < 2i32 {
                                                                    {
                                                                        *(view::elements::<4>(sm.add(SIMPLIFY_MODEL_TEX_COORDS)).get(parent_tex_index_2.wrapping_add(j_10) as u64)).cast::<f32>() = *(array_element::<4>(total_2, j_10 as isize)).cast::<f32>();
                                                                    }
                                                                    j_10 = j_10.wrapping_add(1i32);
                                                                }
                                                            }
                                                        }
                                                    }
                                                    ffi::list_iterator_next_2(begin5_7);
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin4_2, 24);
                                }
                            }
                            let num_indices: i32 =
                                view::elements::<4>(sm.add(SIMPLIFY_MODEL_VERT_INDICES)).len()
                                    as i32;
                            {
                                let mut i_5: i32 = 0i32;
                                while i_5 < num_indices {
                                    {
                                        let vert_index_2: i32 = (*(view::elements::<4>(
                                            sm.add(SIMPLIFY_MODEL_VERT_INDICES),
                                        )
                                        .get(i_5 as u64))
                                        .cast::<i32>())
                                        .wrapping_mul(3i32);
                                        {
                                            let mut j_11: i32 = 0i32;
                                            while j_11 < 3i32 {
                                                {
                                                    ffi::vector_push_back_5(
                                                        model_2.add(MODEL_VERTICES),
                                                        view::elements::<4>(
                                                            sm.add(SIMPLIFY_MODEL_VERTICES),
                                                        )
                                                        .get(
                                                            vert_index_2.wrapping_add(j_11)
                                                                as u64,
                                                        ),
                                                    );
                                                }
                                                j_11 = j_11.wrapping_add(1i32);
                                            }
                                        }
                                        ffi::vector_push_back_10(
                                            model_2.add(MODEL_BONE_IDS),
                                            view::elements::<16>(bone_id).get(
                                                *(view::elements::<4>(
                                                    sm.add(SIMPLIFY_MODEL_VERT_INDICES),
                                                )
                                                .get(i_5 as u64))
                                                .cast::<i32>()
                                                    as u64,
                                            ),
                                        );
                                        ffi::vector_push_back_10(
                                            model_2.add(MODEL_BONE_WEIGHTS),
                                            view::elements::<16>(bone_weight).get(
                                                *(view::elements::<4>(
                                                    sm.add(SIMPLIFY_MODEL_VERT_INDICES),
                                                )
                                                .get(i_5 as u64))
                                                .cast::<i32>()
                                                    as u64,
                                            ),
                                        );
                                        let tex_index_2: i32 = (*(view::elements::<4>(
                                            sm.add(SIMPLIFY_MODEL_TEX_INDICES),
                                        )
                                        .get(i_5 as u64))
                                        .cast::<i32>())
                                        .wrapping_mul(2i32);
                                        {
                                            let mut j_12: i32 = 0i32;
                                            while j_12 < 2i32 {
                                                {
                                                    ffi::vector_push_back_5(
                                                        model_2.add(MODEL_TEX_COORDS),
                                                        view::elements::<4>(
                                                            sm.add(SIMPLIFY_MODEL_TEX_COORDS),
                                                        )
                                                        .get(tex_index_2.wrapping_add(j_12) as u64),
                                                    );
                                                }
                                                j_12 = j_12.wrapping_add(1i32);
                                            }
                                        }
                                        {
                                            let tmp_31 = std::pin::pin!(Storage::<4>::new(None));
                                            ffi::vector_push_back_11(
                                                model_2.add(MODEL_FACES),
                                                tmp_31.put(i_5 as u32),
                                            );
                                        }
                                    }
                                    i_5 = i_5.wrapping_add(1i32);
                                }
                            }
                            ffi::model_remove_duplicated_verts(model_2);
                            ffi::model_remove_degenerate_triangles(model_2);
                            ffi::model_optimize_triangle_order(model_2);
                            ffi::model_optimize_vertex_order(model_2);
                            let model_num_verts: i32 =
                                (view::elements::<4>(model_2.add(MODEL_VERTICES)).len())
                                    .wrapping_div(3i32 as u64)
                                    as i32;
                            ffi::vector_resize_8(
                                model_2.add(MODEL_TEX_TRANSFORM_VEC),
                                model_num_verts as u64,
                            );
                            ffi::vector_resize_6(
                                model_2.add(MODEL_MORPH_TRANSFORM_VEC),
                                model_num_verts as u64,
                            );
                            let queue_storage =
                                std::pin::pin!(Storage::<80>::new(Some(ffi::drop_queue)));
                            let queue = queue_storage.create(|dst| {
                                ffi::init_queue(dst);
                            });
                            {
                                let range4_3: Ptr = this.add(RIGGED_OBJECT_MORPH_TARGETS);
                                let begin4_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin4_3 = begin4_3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<496>(range4_3).first);
                                });
                                let end4_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end4_3 = end4_3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<496>(range4_3).last);
                                });
                                while view::cursor(begin4_3) != view::cursor(end4_3) {
                                    {
                                        let morph_target: Ptr = view::cursor(begin4_3);
                                        {
                                            {
                                                let tmp_32 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                ffi::queue_push(queue, tmp_32.put(morph_target));
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin4_3, 496);
                                }
                            }
                            while !ffi::queue_empty(queue) {
                                let morph_2: Ptr = *ffi::queue_front(queue).cast::<Ptr>();
                                ffi::queue_pop(queue);
                                {
                                    let range5_8: Ptr = morph_2.add(MORPH_TARGET_MORPH_TARGETS);
                                    let begin5_8_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin5_8 = begin5_8_storage.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<496>(range5_8).first,
                                        );
                                    });
                                    let end5_8_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end5_8 = end5_8_storage.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<496>(range5_8).last,
                                        );
                                    });
                                    while view::cursor(begin5_8) != view::cursor(end5_8) {
                                        {
                                            let morph_target_2: Ptr = view::cursor(begin5_8);
                                            {
                                                {
                                                    let tmp_33 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    ffi::queue_push(
                                                        queue,
                                                        tmp_33.put(morph_target_2),
                                                    );
                                                }
                                            }
                                        }
                                        view::advance_cursor(begin5_8, 496);
                                    }
                                }
                                if *morph_2.add(MORPH_TARGET_MODEL_ID).cast::<i32>()
                                    != 1i32.wrapping_neg()
                                {
                                    *(array_element::<4>(
                                        morph_2.add(MORPH_TARGET_MODEL_ID),
                                        lod_index as isize,
                                    ))
                                    .cast::<i32>() = ffi::models_add_model(ffi::models_instance());
                                    *(array_element::<1>(
                                        morph_2.add(MORPH_TARGET_MODEL_COPY),
                                        lod_index as isize,
                                    ))
                                    .cast::<bool>() = true;
                                    let morph_model: Ptr = ffi::models_get_model(
                                        ffi::models_instance(),
                                        *(array_element::<4>(
                                            morph_2.add(MORPH_TARGET_MODEL_ID),
                                            lod_index as isize,
                                        ))
                                        .cast::<i32>(),
                                    );
                                    let base_morph_model: Ptr = ffi::models_get_model(
                                        ffi::models_instance(),
                                        *morph_2.add(MORPH_TARGET_MODEL_ID).cast::<i32>(),
                                    );
                                    ffi::anonymous_namespace_apply_new_edge_collapse_to_model(
                                        base_morph_model,
                                        morph_model,
                                        sm,
                                        vert_parent,
                                        tex_parent,
                                    );
                                    ffi::model_copy_vert_collapse(morph_model, model_2);
                                }
                            }
                            {
                                let range4_4: Ptr = this.add(RIGGED_OBJECT_MORPH_TARGETS);
                                let begin4_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin4_4 = begin4_4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<496>(range4_4).first);
                                });
                                let end4_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end4_4 = end4_4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<496>(range4_4).last);
                                });
                                while view::cursor(begin4_4) != view::cursor(end4_4) {
                                    {
                                        let morph_target_3: Ptr = view::cursor(begin4_4);
                                        {
                                            ffi::morph_target_calc_verts_modified(
                                                morph_target_3,
                                                *(array_element::<4>(
                                                    this.add(RIGGED_OBJECT_MODEL_ID),
                                                    lod_index as isize,
                                                ))
                                                .cast::<i32>(),
                                                lod_index,
                                            );
                                        }
                                    }
                                    view::advance_cursor(begin4_4, 496);
                                }
                            }
                        }
                        lod_index = lod_index.wrapping_add(1i32);
                    }
                }
                ffi::rigged_object_save_simplification_cache(
                    this,
                    ffi::asset_ref_get_3(char_ref).add(ASSET_PATH),
                    ffi::skeleton_asset_checksum(ffi::asset_ref_get_2(skeleton_asset_ref)),
                );
            } else {
                {
                    crate::logging::Line::new(INFO, b"__", b"ragdoll.cpp", 2078)
                        .bytes(b"Simplification failed!")
                        .newline();
                }
            }
        }
        // Some outfits add cosmetic tail bones. Bind those vertices to the closest
        // ancestor on the gameplay skeleton, after loading the outfit's LOD cache.
        let body_bones: u64 = if ffi::asset_ref_valid_3(physics_rig) {
            view::elements::<4>(
                (ffi::skeleton_asset_get_data(ffi::asset_ref_get_2(physics_rig)))
                    .add(SKELETON_FILE_DATA_BONE_PARENTS),
            )
            .len()
        } else {
            view::elements::<4>(data.add(SKELETON_FILE_DATA_BONE_PARENTS)).len()
        };
        if ffi::std_different_5(
            ffi::asset_ref_get_3(char_ref).add(ASSET_PATH),
            ffi::asset_ref_get_3(body).add(ASSET_PATH),
        ) && (view::elements::<4>(data.add(SKELETON_FILE_DATA_BONE_PARENTS)).len() > body_bones)
        {
            {
                let range2: Ptr = this.add(RIGGED_OBJECT_MODEL_ID);
                let mut begin2: Ptr = range2;
                let end2: Ptr = range2.wrapping_offset((4i64 as isize) * 4);
                while begin2 != end2 {
                    {
                        let id: i32 = *begin2.cast::<i32>();
                        {
                            if id >= 0i32 {
                                {
                                    let range4_5: Ptr =
                                        ffi::models_get_model(mi, id).add(MODEL_BONE_IDS);
                                    let begin4_5_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin4_5 = begin4_5_storage.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<16>(range4_5).first,
                                        );
                                    });
                                    let end4_5_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end4_5 = end4_5_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<16>(range4_5).last);
                                    });
                                    while view::cursor(begin4_5) != view::cursor(end4_5) {
                                        {
                                            let indices: Ptr = view::cursor(begin4_5);
                                            {
                                                {
                                                    let mut k: i32 = 0i32;
                                                    while k < 4i32 {
                                                        {
                                                            let mut bone: i32 = *(indices
                                                                .wrapping_offset(
                                                                    (k as isize).wrapping_mul(4),
                                                                ))
                                                            .cast::<f32>()
                                                                as i32;
                                                            while (bone >= (body_bones as i32)) && (bone < (view::elements::<4>(data.add(SKELETON_FILE_DATA_BONE_PARENTS)).len() as i32)) {
                                                                bone = *(view::elements::<4>(data.add(SKELETON_FILE_DATA_BONE_PARENTS)).get(bone as u64)).cast::<i32>();
                                                            }
                                                            {
                                                                let tmp_35 = std::pin::pin!(
                                                                    Storage::<4>::new(None)
                                                                );
                                                                *(indices.wrapping_offset(
                                                                    (k as isize).wrapping_mul(4),
                                                                ))
                                                                .cast::<f32>() = *(ffi::std_max_2(
                                                                    tmp_35.put(0i32),
                                                                    (&raw mut bone).cast::<u8>(),
                                                                ))
                                                                .cast::<i32>()
                                                                    as f32;
                                                            }
                                                        }
                                                        k = k.wrapping_add(1i32);
                                                    }
                                                }
                                            }
                                        }
                                        view::advance_cursor(begin4_5, 16);
                                    }
                                }
                            }
                        }
                    }
                    begin2 = begin2.wrapping_offset((1i32 as isize) * 4);
                }
            }
        }
        let attach_model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(RIGGED_OBJECT_MODEL_ID).cast::<i32>(),
        );
        ffi::blood_surface_attach_to_model(this.add(RIGGED_OBJECT_BLOOD_SURFACE), attach_model);
        *this
            .add(RIGGED_OBJECT_BLOOD_SURFACE)
            .add(BLOOD_SURFACE_SLEEP_TIME)
            .cast::<f32>() = *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>();
        if !(*ffi::global_blood_inited().cast::<bool>()) && ffi::is_main_thread() {
            ffi::blood_surface_pre_draw_frame(
                this.add(RIGGED_OBJECT_BLOOD_SURFACE),
                (ffi::textures_get_width(
                    ffi::textures_instance(),
                    this.add(RIGGED_OBJECT_TEXTURE_REF),
                ))
                .wrapping_div(4i32),
                (ffi::textures_get_height(
                    ffi::textures_instance(),
                    this.add(RIGGED_OBJECT_TEXTURE_REF),
                ))
                .wrapping_div(4i32),
            );
            ffi::blood_surface_update_2(
                this.add(RIGGED_OBJECT_BLOOD_SURFACE),
                *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                0.001_f32,
                true,
            );
            *ffi::global_blood_inited().cast::<bool>() = true;
        }
        let fur_path: Ptr = ffi::character_get_fur_path(ffi::asset_ref_get_3(char_ref));
        let mut fur_model_id: i32 = 1i32.wrapping_neg();
        if !view::characters(fur_path).is_empty()
            && ffi::file_exists(
                view::characters(fur_path).first,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            )
        {
            {
                let tmp_36 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                fur_model_id = ffi::models_load_model(
                    mi,
                    tmp_36.create(|dst| {
                        ffi::init_basic_string(dst, view::characters(fur_path).first);
                    }),
                    (if use_tangent {
                        MDL_USE_TANGENT as i32
                    } else {
                        0i32
                    }) as i8,
                );
            }
            ffi::rigged_object_create_fur_model(
                this,
                *this.add(RIGGED_OBJECT_MODEL_ID).cast::<i32>(),
                fur_model_id,
            );
        }
        ffi::textures_set_wrap(ffi::textures_instance(), 10497i32 as u32, 33071i32 as u32);
        {
            let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_38 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(RIGGED_OBJECT_FUR_TEX),
                tmp_38.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        tmp_37.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Data/Textures/fur_fin.tga"));
                        }),
                    );
                }),
            );
        }
        ffi::textures_set_wrap(ffi::textures_instance(), 10497i32 as u32, 10497i32 as u32);
        ffi::skeleton_alternate_hull(
            this.add(RIGGED_OBJECT_SKELETON),
            ffi::asset_ref_get(physics_object).add(OBJECT_FILE_MODEL_NAME),
            ffi::models_get_model(mi, physics_model).add(MODEL_OLD_CENTER),
            *this.add(RIGGED_OBJECT_MODEL_CHAR_SCALE).cast::<f32>(),
        );
        ffi::vector_resize_5(
            this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES),
            view::elements::<112>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES))
                .len(),
        );
        ffi::vector_resize_12(
            this.add(RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS),
            view::elements::<112>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES))
                .len(),
        );
        ffi::vector_resize_12(
            this.add(RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES),
            view::elements::<112>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES))
                .len(),
        );
        let bytes_needed: i32 =
            (view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES)).len())
                .wrapping_mul(64u64) as i32;
        *this.add(RIGGED_OBJECT_SIMD_BONE_MATS).cast::<Ptr>() = {
            // The Windows x64 CRT malloc already provides 16-byte
            // alignment and pairs with the ordinary free in teardown.
            #[cfg(windows)]
            let ptr = lichenthrope_storage::allocate(bytes_needed as usize);
            #[cfg(unix)]
            let ptr = ffi::memalign(16i32 as u64, bytes_needed as u64);
            ptr
        };
        ffi::vector_resize_12(
            this.add(RIGGED_OBJECT_CACHED_SKELETON_INFO)
                .add(CACHED_SKELETON_INFO_BIND_MATRICES),
            view::elements::<112>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES))
                .len(),
        );
        {
            let mut i_6: i32 = 0i32;
            let len_4: i32 =
                view::elements::<112>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES))
                    .len() as i32;
            while i_6 < len_4 {
                {
                    {
                        let tmp_39 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::bone_transform_assign(
                            view::elements::<28>(
                                this.add(RIGGED_OBJECT_CACHED_SKELETON_INFO)
                                    .add(CACHED_SKELETON_INFO_BIND_MATRICES),
                            )
                            .get(i_6 as u64),
                            tmp_39.create(|dst| {
                                ffi::as_get_bind_matrix(dst, this.add(RIGGED_OBJECT_SKELETON), i_6);
                            }),
                        );
                    }
                }
                i_6 = i_6.wrapping_add(1i32);
            }
        }
    }
}

// RiggedObject::InHeadChain
pub(crate) unsafe extern "C" fn rigged_object_in_head_chain(this: Ptr, mut obj: Ptr) -> bool {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_6(
                tmp.create(|dst| {
                    ffi::set_find(
                        dst,
                        this.add(RIGGED_OBJECT_HEAD_CHAIN),
                        (&raw mut obj).cast::<u8>(),
                    );
                }),
                tmp_2.create(|dst| {
                    ffi::set_end(dst, this.add(RIGGED_OBJECT_HEAD_CHAIN));
                }),
            )
        } {
            return true;
        }
        false
    }
}

// RiggedObject::InvalidatedItem
pub(crate) unsafe extern "C" fn rigged_object_invalidated_item(this: Ptr, invalidated: Ptr) {
    unsafe {
        let mut weap_id: i32 = 1i32.wrapping_neg();
        {
            let range1: Ptr = this
                .add(RIGGED_OBJECT_ATTACHED_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::list_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::list_end(dst, range1);
            });
            'cycle_1: while ffi::std_different(begin1, end1) {
                {
                    let item: Ptr = ffi::list_iterator_star(begin1);
                    {
                        if item.add(ATTACHED_ITEM_ITEM) == invalidated {
                            weap_id = ffi::object_get_id(ffi::item_object_script_reader_get(
                                item.add(ATTACHED_ITEM_ITEM),
                            ));
                            break 'cycle_1;
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        ffi::attached_items_invalidated_item(this.add(RIGGED_OBJECT_ATTACHED_ITEMS), invalidated);
        if !(*this.add(RIGGED_OBJECT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
            let args = args_storage.create(|dst| {
                ffi::init_as_arglist(dst);
            });
            ffi::as_arglist_add(args, (&raw mut weap_id).cast::<u8>());
            ffi::as_context_call_script_function_2(
                *this.add(RIGGED_OBJECT_AS_CONTEXT).cast::<Ptr>(),
                *this
                    .add(RIGGED_OBJECT_AS_FUNCS)
                    .add(NOTIFY_ITEM_DETACH)
                    .cast::<i32>(),
                args,
            );
        }
        ffi::basic_string_clear(this.add(RIGGED_OBJECT_CHAR_ANIM));
    }
}

// LoadAttachPose
pub(crate) unsafe extern "C" fn load_attach_pose(
    output: Ptr,
    anim_path: Ptr,
    ik_attach: Ptr,
    skeleton: Ptr,
    bone_id_ptr: Ptr,
    mirror: bool,
    blade_orient: bool,
    chain_depth: i32,
) -> Ptr {
    unsafe {
        let bone_id: Ptr = bone_id_ptr;
        *bone_id.cast::<i32>() = 1i32.wrapping_neg();
        let anim_ref_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_6)));
        let anim_ref = anim_ref_storage.create(|dst| {
            ffi::asset_manager_load_sync_7(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                anim_path,
            );
        });
        if ffi::asset_ref_valid_4(anim_ref) {
            let anim_output_storage =
                std::pin::pin!(Storage::<376>::new(Some(ffi::drop_anim_output)));
            let anim_output = anim_output_storage.create(|dst| {
                ffi::init_anim_output(dst);
            });
            let blend_map_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_2)));
            let blend_map = blend_map_storage.create(|dst| {
                ffi::init_map_2(dst);
            });
            let anim_input_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_anim_input)));
            let anim_input = anim_input_storage.create(|dst| {
                ffi::init_anim_input(dst, blend_map, NULL);
            });
            ffi::animation_get_matrices(
                ffi::asset_ref_get_4(anim_ref),
                0.0f32,
                anim_output,
                anim_input,
            );
            if view::elements::<28>(anim_output.add(ANIM_OUTPUT_WEAPON_MATRICES)).is_empty() {
                ffi::init_mat4_3(output, 1.0f32);
                return output;
            }
            let weapon_bt_storage = std::pin::pin!(Storage::<28>::new(None));
            let weapon_bt = weapon_bt_storage.create(|dst| {
                ffi::init_bone_transform_3(
                    dst,
                    view::elements::<28>(anim_output.add(ANIM_OUTPUT_WEAPON_MATRICES))
                        .get(0i32 as u64),
                );
            });
            {
                let target = weapon_bt.add(BONE_TRANSFORM_ORIGIN);
                view::Components::<3>::load(target)
                    .add(view::Components::<3>::load(
                        anim_output.add(ANIM_OUTPUT_CENTER_OFFSET),
                    ))
                    .store(target)
            };
            *bone_id.cast::<i32>() = ffi::get_ik_attach_bone(skeleton, ik_attach);
            {
                let mut i: i32 = 0i32;
                while i < chain_depth {
                    {
                        *bone_id.cast::<i32>() =
                            *(view::elements::<4>(skeleton.add(SKELETON_PARENTS))
                                .get(*bone_id.cast::<i32>() as u64))
                            .cast::<i32>();
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            if mirror {
                *bone_id.cast::<i32>() = *(view::elements::<4>(
                    (ffi::skeleton_asset_get_data(ffi::asset_ref_get_2(
                        skeleton.add(SKELETON_SKELETON_ASSET_REF),
                    )))
                    .add(SKELETON_FILE_DATA_SYMMETRY),
                )
                .get(*bone_id.cast::<i32>() as u64))
                .cast::<i32>();
                *anim_input.add(ANIM_INPUT_MIRRORED).cast::<bool>() = mirror;
                ffi::animation_get_matrices(
                    ffi::asset_ref_get_4(anim_ref),
                    0.0f32,
                    anim_output,
                    anim_input,
                );
            }
            if ((*bone_id.cast::<i32>() as u32) as u64)
                >= view::elements::<28>(anim_output.add(ANIM_OUTPUT_MATRICES)).len()
            {
                *bone_id.cast::<i32>() = 1i32.wrapping_neg();
                ffi::init_mat4_3(output, 1.0f32);
                return output;
            }
            let hand_bt_storage = std::pin::pin!(Storage::<28>::new(None));
            let hand_bt = hand_bt_storage.create(|dst| {
                ffi::init_bone_transform_3(
                    dst,
                    view::elements::<28>(anim_output.add(ANIM_OUTPUT_MATRICES))
                        .get(*bone_id.cast::<i32>() as u64),
                );
            });
            {
                let target = hand_bt.add(BONE_TRANSFORM_ORIGIN);
                view::Components::<3>::load(target)
                    .add(view::Components::<3>::load(
                        anim_output.add(ANIM_OUTPUT_CENTER_OFFSET),
                    ))
                    .store(target)
            };
            if mirror {
                {
                    let place = weapon_bt
                        .add(BONE_TRANSFORM_ORIGIN)
                        .wrapping_offset((0i32 as isize).wrapping_mul(4));
                    *place.cast::<f32>() = *place.cast::<f32>() * -1.0f32;
                };
                {
                    let old_rotation_storage = std::pin::pin!(Storage::<16>::new(None));
                    let old_rotation = old_rotation_storage.create(|dst| {
                        ffi::init_quaternion_2(dst, weapon_bt.add(BONE_TRANSFORM_ROTATION));
                    });
                    let aa_storage = std::pin::pin!(Storage::<16>::new(None));
                    let aa = {
                        let tmp = std::pin::pin!(Storage::<16>::new(None));
                        aa_storage.create(|dst| {
                            ffi::quat_2_aa(
                                dst,
                                tmp.create(|dst| {
                                    ffi::init_quaternion_2(dst, old_rotation);
                                }),
                            );
                        })
                    };
                    {
                        let place = aa.wrapping_offset((0i32 as isize).wrapping_mul(4));
                        *place.cast::<f32>() = *place.cast::<f32>() * -1.0f32;
                    };
                    {
                        let place = aa.wrapping_offset((3i32 as isize).wrapping_mul(4));
                        *place.cast::<f32>() = *place.cast::<f32>() * -1.0f32;
                    };
                    {
                        let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::quaternion_assign(
                            weapon_bt.add(BONE_TRANSFORM_ROTATION),
                            tmp_3.create(|dst| {
                                ffi::init_quaternion_3(
                                    dst,
                                    tmp_2.create(|dst| {
                                        copy_bytes(aa, dst, 16);
                                    }),
                                );
                            }),
                        );
                    }
                    if blade_orient {
                        let new_rotation_storage = std::pin::pin!(Storage::<16>::new(None));
                        let new_rotation = new_rotation_storage.create(|dst| {
                            ffi::init_quaternion_2(dst, weapon_bt.add(BONE_TRANSFORM_ROTATION));
                        });
                        let tip_dir_storage = std::pin::pin!(Storage::<12>::new(None));
                        let tip_dir = tip_dir_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        let blade_dir_storage = std::pin::pin!(Storage::<12>::new(None));
                        let blade_dir = blade_dir_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        if ffi::std_equal_2(ik_attach, c_text(c"hip")) {
                            {
                                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_5.create(|dst| {
                                    ffi::normalize_2(
                                        dst,
                                        tmp_4.create(|dst| {
                                            (view::Components::<3>([0.0f32, -0.5f32, 1.0f32]))
                                                .store(dst);
                                        }),
                                    );
                                }))
                                .store(tip_dir);
                            }
                            {
                                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_6.create(|dst| {
                                    (view::Components::<3>([0.0f32, -1.0f32, 0.0f32])).store(dst);
                                }))
                                .store(blade_dir);
                            }
                        } else {
                            {
                                let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_7.create(|dst| {
                                    (view::Components::<3>([0.0f32, 0.0f32, -1.0f32])).store(dst);
                                }))
                                .store(tip_dir);
                            }
                            {
                                let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_9.create(|dst| {
                                    ffi::normalize_2(
                                        dst,
                                        tmp_8.create(|dst| {
                                            (view::Components::<3>([-0.25f32, -0.165_f32, 0.0f32]))
                                                .store(dst);
                                        }),
                                    );
                                }))
                                .store(blade_dir);
                            }
                        }
                        let new_blade_dir_storage = std::pin::pin!(Storage::<12>::new(None));
                        let new_blade_dir = {
                            let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
                            new_blade_dir_storage.create(|dst| {
                                ffi::star_3(
                                    dst,
                                    tmp_11.create(|dst| {
                                        ffi::star_2(
                                            dst,
                                            new_rotation,
                                            tmp_10.create(|dst| {
                                                ffi::invert_2(dst, old_rotation);
                                            }),
                                        );
                                    }),
                                    blade_dir,
                                );
                            })
                        };
                        let targ_blade_dir_storage = std::pin::pin!(Storage::<12>::new(None));
                        let targ_blade_dir = targ_blade_dir_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        if ffi::std_equal_2(ik_attach, c_text(c"hip")) {
                            {
                                let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_12.create(|dst| {
                                    (view::Components::<3>([0.0f32, -1.0f32, 0.0f32])).store(dst);
                                }))
                                .store(targ_blade_dir);
                            }
                        } else {
                            {
                                let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_13.create(|dst| {
                                    (view::Components::<3>([0.25f32, -0.165_f32, 0.0f32]))
                                        .store(dst);
                                }))
                                .store(targ_blade_dir);
                            }
                        }
                        if view::Components::<3>::load(new_blade_dir)
                            .dot(view::Components::<3>::load(targ_blade_dir))
                            < 0.0f32
                        {
                            let axis_candidate_storage = std::pin::pin!(Storage::<36>::new(None));
                            let axis_candidate = axis_candidate_storage
                                .create(|dst| crate::math::values::clear::<9>(dst));
                            {
                                let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_15.create(|dst| {
                                    ffi::star_3(
                                        dst,
                                        new_rotation,
                                        tmp_14.create(|dst| {
                                            (view::Components::<3>([1.0f32, 0.0f32, 0.0f32]))
                                                .store(dst);
                                        }),
                                    );
                                }))
                                .store(axis_candidate);
                            }
                            {
                                let tmp_16 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_17 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_17.create(|dst| {
                                    ffi::star_3(
                                        dst,
                                        new_rotation,
                                        tmp_16.create(|dst| {
                                            (view::Components::<3>([0.0f32, 1.0f32, 0.0f32]))
                                                .store(dst);
                                        }),
                                    );
                                }))
                                .store(axis_candidate.wrapping_add(12));
                            }
                            {
                                let tmp_18 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_19 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_19.create(|dst| {
                                    ffi::star_3(
                                        dst,
                                        new_rotation,
                                        tmp_18.create(|dst| {
                                            (view::Components::<3>([0.0f32, 0.0f32, 1.0f32]))
                                                .store(dst);
                                        }),
                                    );
                                }))
                                .store(axis_candidate.wrapping_add(24));
                            }
                            let mut which: i32 = 0i32;
                            if (ffi::std_fabs(
                                *(axis_candidate
                                    .wrapping_add(12)
                                    .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                .cast::<f32>(),
                            ) > ffi::std_fabs(
                                *(axis_candidate.wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>(),
                            )) && (ffi::std_fabs(
                                *(axis_candidate
                                    .wrapping_add(12)
                                    .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                .cast::<f32>(),
                            ) > ffi::std_fabs(
                                *(axis_candidate
                                    .wrapping_add(24)
                                    .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                .cast::<f32>(),
                            )) {
                                which = 1i32;
                            } else {
                                if ffi::std_fabs(
                                    *(axis_candidate
                                        .wrapping_add(24)
                                        .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>(),
                                ) > ffi::std_fabs(
                                    *(axis_candidate
                                        .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>(),
                                ) {
                                    which = 2i32;
                                }
                            }
                            let quat_storage = std::pin::pin!(Storage::<16>::new(None));
                            let quat = {
                                let tmp_20 = std::pin::pin!(Storage::<16>::new(None));
                                quat_storage.create(|dst| {
                                    ffi::init_quaternion_3(
                                        dst,
                                        tmp_20.create(|dst| {
                                            ({
                                                let v = view::Components::<3>::load(
                                                    array_element::<12>(
                                                        axis_candidate,
                                                        which as isize,
                                                    ),
                                                )
                                                .0;
                                                view::Components::<4>([v[0], v[1], v[2], 3.1415f32])
                                            })
                                            .store(dst);
                                        }),
                                    );
                                })
                            };
                            {
                                let tmp_21 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::quaternion_assign(
                                    weapon_bt.add(BONE_TRANSFORM_ROTATION),
                                    tmp_21.create(|dst| {
                                        ffi::star_2(
                                            dst,
                                            quat,
                                            weapon_bt.add(BONE_TRANSFORM_ROTATION),
                                        );
                                    }),
                                );
                            }
                        }
                    }
                }
            }
            let hand_mat_storage = std::pin::pin!(Storage::<64>::new(None));
            let hand_mat = hand_mat_storage.create(|dst| {
                ffi::bone_transform_get_mat4(dst, hand_bt);
            });
            let weapon_mat_storage = std::pin::pin!(Storage::<64>::new(None));
            let weapon_mat = weapon_mat_storage.create(|dst| {
                ffi::bone_transform_get_mat4(dst, weapon_bt);
            });
            {
                let tmp_22 = std::pin::pin!(Storage::<64>::new(None));
                ffi::mat4_star(
                    output,
                    tmp_22.create(|dst| {
                        ffi::invert(dst, hand_mat);
                    }),
                    weapon_mat,
                );
                output
            }
        } else {
            ffi::init_mat4_3(output, 1.0f32);
            output
        }
    }
}

// RiggedObject::SetWeaponOffset
pub(crate) unsafe extern "C" fn rigged_object_set_weapon_offset(
    this: Ptr,
    stuck_item: Ptr,
    type_value: u32,
    mirror: bool,
) {
    unsafe {
        let item: Ptr = stuck_item.add(ATTACHED_ITEM_ITEM);
        let tmp = std::pin::pin!(Storage::<4>::new(None));
        let wo: Ptr = ffi::map_at_3(
            this.add(RIGGED_OBJECT_WEAPON_OFFSET),
            tmp.put(ffi::object_get_id(ffi::item_object_script_reader_get(item))),
        );
        let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
        let wor: Ptr = ffi::map_at_3(
            this.add(RIGGED_OBJECT_WEAPON_OFFSET_RETARGET),
            tmp_2.put(ffi::object_get_id(ffi::item_object_script_reader_get(item))),
        );
        let mut bone_id: i32 = 1i32.wrapping_neg();
        let ir: Ptr = ffi::item_object_item_ref(ffi::item_object_script_reader_get_attached(item));
        let ir_attachanimpath_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let ir_attachanimpath = ir_attachanimpath_storage.create(|dst| {
            ffi::init_basic_string_2(
                dst,
                ffi::item_get_attach_anim_path(ffi::asset_ref_get_5(ir), type_value),
            );
        });
        if (view::characters(ir_attachanimpath).is_empty() as i32) == (false as i32) {
            {
                let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
                ffi::mat4_assign(
                    wo,
                    tmp_3.create(|dst| {
                        ffi::load_attach_pose(
                            dst,
                            ir_attachanimpath,
                            ffi::item_get_ik_attach(ffi::asset_ref_get_5(ir), type_value),
                            this.add(RIGGED_OBJECT_SKELETON),
                            (&raw mut bone_id).cast::<u8>(),
                            mirror,
                            true,
                            0i32,
                        );
                    }),
                );
            }
            if !(view::characters(ffi::item_get_attach_anim_base_path(
                ffi::asset_ref_get_5(ir),
                type_value,
            ))
            .is_empty())
            {
                {
                    let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::mat4_assign(
                        wor,
                        tmp_4.create(|dst| {
                            ffi::load_attach_pose(
                                dst,
                                ffi::item_get_attach_anim_base_path(
                                    ffi::asset_ref_get_5(ir),
                                    type_value,
                                ),
                                ffi::item_get_ik_attach(ffi::asset_ref_get_5(ir), type_value),
                                this.add(RIGGED_OBJECT_SKELETON),
                                (&raw mut bone_id).cast::<u8>(),
                                mirror,
                                true,
                                0i32,
                            );
                        }),
                    );
                }
                {
                    let tmp_5 = std::pin::pin!(Storage::<64>::new(None));
                    let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::mat4_assign(
                        wor,
                        tmp_6.create(|dst| {
                            ffi::mat4_star(
                                dst,
                                tmp_5.create(|dst| {
                                    ffi::invert(dst, wor);
                                }),
                                wo,
                            );
                        }),
                    );
                }
            } else {
                ffi::mat4_load_identity(wor);
            }
        } else {
            {
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                crate::logging::Line::new(ERROR, b"__", b"ragdoll.cpp", 2268)
                    .bytes(b"No AttachAnimPath for type ")
                    .number((type_value) as i32)
                    .bytes(b" in ")
                    .text(tmp_8.create(|dst| {
                        ffi::object_get_name(dst, this);
                    }))
                    .newline();
            }
        }
        ffi::mat4_assign(stuck_item.add(ATTACHED_ITEM_REL_MAT), wo);
        *stuck_item.add(ATTACHED_ITEM_BONE_ID).cast::<i32>() = bone_id;
    }
}

// RiggedObject::SetItemAttachment
pub(crate) unsafe extern "C" fn rigged_object_set_item_attachment(
    this: Ptr,
    stuck_item: Ptr,
    attachment_ref: Ptr,
    mirror: bool,
) {
    unsafe {
        let item: Ptr = stuck_item.add(ATTACHED_ITEM_ITEM);
        let tmp = std::pin::pin!(Storage::<4>::new(None));
        let wo: Ptr = ffi::map_at_3(
            this.add(RIGGED_OBJECT_WEAPON_OFFSET),
            tmp.put(ffi::object_get_id(ffi::item_object_script_reader_get(item))),
        );
        let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
        let wor: Ptr = ffi::map_at_3(
            this.add(RIGGED_OBJECT_WEAPON_OFFSET_RETARGET),
            tmp_2.put(ffi::object_get_id(ffi::item_object_script_reader_get(item))),
        );
        let mut bone_id: i32 = 0i32;
        {
            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
            ffi::mat4_assign(
                wo,
                tmp_3.create(|dst| {
                    ffi::load_attach_pose(
                        dst,
                        ffi::asset_ref_get_6(attachment_ref).add(ATTACHMENT_ANIM),
                        ffi::asset_ref_get_6(attachment_ref).add(ATTACHMENT_IK_CHAIN_LABEL),
                        this.add(RIGGED_OBJECT_SKELETON),
                        (&raw mut bone_id).cast::<u8>(),
                        mirror,
                        false,
                        *ffi::asset_ref_get_6(attachment_ref)
                            .add(ATTACHMENT_IK_CHAIN_BONE)
                            .cast::<i32>(),
                    );
                }),
            );
        }
        ffi::mat4_load_identity(wor);
        ffi::mat4_assign(stuck_item.add(ATTACHED_ITEM_REL_MAT), wo);
        *stuck_item.add(ATTACHED_ITEM_BONE_ID).cast::<i32>() = bone_id;
    }
}

// RiggedObject::SheatheItem
pub(crate) unsafe extern "C" fn rigged_object_sheathe_item(this: Ptr, id: i32, on_right: bool) {
    unsafe {
        let mut item_ptr: Ptr = NULL;
        {
            let range1: Ptr = this
                .add(RIGGED_OBJECT_ATTACHED_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS);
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
                    let iter: Ptr = ffi::list_iterator_star(begin1);
                    {
                        let item: Ptr = iter.add(ATTACHED_ITEM_ITEM);
                        if ffi::object_get_id(ffi::item_object_script_reader_get(item)) == id {
                            item_ptr = iter;
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        if item_ptr.is_null() {
            return;
        }
        let item_2: Ptr = item_ptr.add(ATTACHED_ITEM_ITEM);
        ffi::item_object_set_state(ffi::item_object_script_reader_get(item_2), K_SHEATHED);
        let mirror: bool = on_right;
        ffi::rigged_object_set_weapon_offset(this, item_ptr, AT_SHEATHE, mirror);
        ffi::basic_string_clear(this.add(RIGGED_OBJECT_CHAR_ANIM));
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_9)));
            ffi::character_script_getter_items_changed(
                *this
                    .add(RIGGED_OBJECT_CHARACTER_SCRIPT_GETTER)
                    .cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::rigged_object_get_wielded_item_refs(dst, this);
                }),
            );
        }
    }
}

// RiggedObject::UnSheatheItem
pub(crate) unsafe extern "C" fn rigged_object_un_sheathe_item(
    this: Ptr,
    id: i32,
    right_hand: bool,
) {
    unsafe {
        let mut item_ptr: Ptr = NULL;
        {
            let range1: Ptr = this
                .add(RIGGED_OBJECT_ATTACHED_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS);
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
                    let iter: Ptr = ffi::list_iterator_star(begin1);
                    {
                        let item: Ptr = iter.add(ATTACHED_ITEM_ITEM);
                        if ffi::object_get_id(ffi::item_object_script_reader_get(item)) == id {
                            item_ptr = iter;
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        if item_ptr.is_null() {
            return;
        }
        let item_2: Ptr = item_ptr.add(ATTACHED_ITEM_ITEM);
        ffi::item_object_set_state(ffi::item_object_script_reader_get(item_2), K_WIELDED);
        let mirror: bool = !right_hand;
        ffi::rigged_object_set_weapon_offset(this, item_ptr, AT_GRIP, mirror);
        ffi::basic_string_clear(this.add(RIGGED_OBJECT_CHAR_ANIM));
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_9)));
            ffi::character_script_getter_items_changed(
                *this
                    .add(RIGGED_OBJECT_CHARACTER_SCRIPT_GETTER)
                    .cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::rigged_object_get_wielded_item_refs(dst, this);
                }),
            );
        }
    }
}

// RiggedObject::DetachItem
pub(crate) unsafe extern "C" fn rigged_object_detach_item(this: Ptr, item_object: Ptr) {
    unsafe {
        let item_id: i32 = ffi::object_get_id(item_object);
        ffi::attached_items_remove(this.add(RIGGED_OBJECT_ATTACHED_ITEMS), item_id);
        ffi::basic_string_clear(this.add(RIGGED_OBJECT_CHAR_ANIM));
    }
}

// RiggedObject::DetachAllItems
pub(crate) unsafe extern "C" fn rigged_object_detach_all_items(this: Ptr) {
    unsafe {
        ffi::attached_items_remove_all(this.add(RIGGED_OBJECT_ATTACHED_ITEMS));
        ffi::basic_string_clear(this.add(RIGGED_OBJECT_CHAR_ANIM));
        {
            let range1: Ptr = this
                .add(RIGGED_OBJECT_STUCK_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS);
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
                    let item: Ptr = ffi::list_iterator_star(begin1);
                    {
                        ffi::item_object_activate_physics(ffi::item_object_script_reader_get(
                            item.add(ATTACHED_ITEM_ITEM),
                        ));
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        ffi::list_clear(
            this.add(RIGGED_OBJECT_STUCK_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS),
        );
    }
}

// RiggedObject::InvalidatedItemCallback
pub(crate) unsafe extern "C" fn rigged_object_invalidated_item_callback(
    invalidated: Ptr,
    this_ptr: Ptr,
) {
    unsafe {
        ffi::rigged_object_invalidated_item(this_ptr, invalidated);
    }
}

// RiggedObject::ApplyBoneMatricesToModel
pub(crate) unsafe extern "C" fn rigged_object_apply_bone_matrices_to_model(
    this: Ptr,
    _old: bool,
    lod_level: i32,
) {
    unsafe {
        morphs::apply(this, lod_level as usize);
        if ffi::online_is_hosting(ffi::online_instance()) {
            rigged_object_store_network_morph_targets(this);
        }
    }
}

// MorphTarget::SetScriptWeight
pub(crate) unsafe extern "C" fn morph_target_set_script_weight(
    this: Ptr,
    weight: f32,
    weight_weight: f32,
) {
    unsafe {
        *this.add(MORPH_TARGET_SCRIPT_WEIGHT).cast::<f32>() = weight;
        *this.add(MORPH_TARGET_SCRIPT_WEIGHT_WEIGHT).cast::<f32>() = weight_weight;
    }
}

// RiggedObject::SetMTTargetWeight
pub(crate) unsafe extern "C" fn rigged_object_set_mt_target_weight(
    this: Ptr,
    target_name: Ptr,
    weight: f32,
    weight_weight: f32,
) {
    unsafe {
        {
            let range1: Ptr = this.add(RIGGED_OBJECT_MORPH_TARGETS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<496>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<496>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let morph_target: Ptr = view::cursor(begin1);
                    {
                        if ffi::std_equal(morph_target.add(MORPH_TARGET_NAME), target_name) {
                            ffi::morph_target_set_script_weight(
                                morph_target,
                                weight,
                                weight_weight,
                            );
                            return;
                        }
                    }
                }
                view::advance_cursor(begin1, 496);
            }
        }
    }
}

// RiggedObject::FetchCenterOffset
pub(crate) unsafe extern "C" fn rigged_object_fetch_center_offset(
    this: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        let offset_storage = std::pin::pin!(Storage::<12>::new(None));
        let offset = offset_storage.create(|dst| {
            copy_bytes(this.add(RIGGED_OBJECT_TOTAL_CENTER_OFFSET), dst, 12);
        });
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(0.0f32)).store(dst);
            }))
            .store(this.add(RIGGED_OBJECT_TOTAL_CENTER_OFFSET));
        }
        crate::view::Components::<3>::load(offset)
    }
}

// RiggedObject::FetchRotation
pub(crate) unsafe extern "C" fn rigged_object_fetch_rotation(this: Ptr) -> f32 {
    unsafe {
        let rot: f32 = *this.add(RIGGED_OBJECT_TOTAL_ROTATION).cast::<f32>();
        *this.add(RIGGED_OBJECT_TOTAL_ROTATION).cast::<f32>() = 0.0f32;
        rot
    }
}

// RiggedLayout
pub(crate) unsafe extern "C" fn rigged_layout() -> Ptr {
    unsafe {
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            let names_storage = std::pin::pin!(Storage::<112>::new(None));
            let names = names_storage.create(|dst| {
                {
                    zero_bytes(dst, 112);
                    *dst.add(0).cast::<Ptr>() = c_text(c"vertex_attrib");
                    *dst.add(8).cast::<Ptr>() = c_text(c"tangent_attrib");
                    *dst.add(16).cast::<Ptr>() = c_text(c"bitangent_attrib");
                    *dst.add(24).cast::<Ptr>() = c_text(c"normal_attrib");
                    *dst.add(32).cast::<Ptr>() = c_text(c"tex_coord_attrib");
                    *dst.add(40).cast::<Ptr>() = c_text(c"bone_ids");
                    *dst.add(48).cast::<Ptr>() = c_text(c"bone_weights");
                    *dst.add(56).cast::<Ptr>() = c_text(c"morph_offsets");
                    *dst.add(64).cast::<Ptr>() = c_text(c"transform_mat_column_a");
                    *dst.add(72).cast::<Ptr>() = c_text(c"transform_mat_column_b");
                    *dst.add(80).cast::<Ptr>() = c_text(c"transform_mat_column_c");
                    *dst.add(88).cast::<Ptr>() = c_text(c"morph_tex_offset_attrib");
                    *dst.add(96).cast::<Ptr>() = c_text(c"fur_tex_coord_attrib");
                    *dst.add(104).cast::<Ptr>() = c_text(c"vel_attrib");
                };
            });
            {
                let mut i: i32 = 0i32;
                while i < (K_RA_COUNT as i32) {
                    {
                        ffi::vertex_layout_add(
                            layout,
                            *(array_element::<8>(names, i as isize)).cast::<Ptr>(),
                            i as u32,
                            *(array_element::<4>(ffi::global_k_ra_sizes(), i as isize))
                                .cast::<i32>(),
                        );
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
        layout
    }
}

// RiggedObject::DrawModel
pub(crate) unsafe extern "C" fn rigged_object_draw_model(this: Ptr, model: Ptr, lod_level: i32) {
    unsafe {
        let _p2515 = crate::graphics::frame_timers::zone(c"RiggedObject::DrawModel()");
        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        if !(*model.add(MODEL_VBO_LOADED).cast::<bool>()) {
            ffi::model_create_vbo(model);
        }
        // Overgrowth Online (GL 4.6 stage 2.4): the character layout (RiggedLayout):
        // what the shader takes of it reads these buffers
        let shader: i32 = *shaders.add(SHADERS_BOUND_PROGRAM).cast::<i32>();
        let buffers_storage = std::pin::pin!(Storage::<56>::new(None));
        let buffers = buffers_storage.create(|dst| {
            {
                zero_bytes(dst, 56);
                *dst.add(0).cast::<u32>() = 0i32 as u32;
            };
        });
        let offsets_storage = std::pin::pin!(Storage::<112>::new(None));
        let offsets = offsets_storage.create(|dst| {
            {
                zero_bytes(dst, 112);
                *dst.add(0).cast::<i64>() = 0i32 as i64;
            };
        });
        let strides_storage = std::pin::pin!(Storage::<56>::new(None));
        let strides = strides_storage.zeroed();
        {
            let mut i: i32 = 0i32;
            while i < (K_RA_COUNT as i32) {
                {
                    *(array_element::<4>(strides, i as isize)).cast::<i32>() =
                        (*(array_element::<4>(ffi::global_k_ra_sizes(), i as isize)).cast::<i32>()
                            as u64)
                            .wrapping_mul(4u64) as i32;
                }
                i = i.wrapping_add(1i32);
            }
        }
        let mut enabled: u32 = 0i32 as u32;
        let use_vbo_storage = std::pin::pin!(Storage::<24>::new(None));
        let use_vbo = use_vbo_storage.create(|dst| {
            {
                zero_bytes(dst, 24);
                *dst.add(0).cast::<Ptr>() = buffers;
                *dst.add(8).cast::<Ptr>() = offsets;
                *dst.add(16).cast::<Ptr>() = (&raw mut enabled).cast::<u8>();
            };
        });
        let use_ring_storage = std::pin::pin!(Storage::<24>::new(None));
        let use_ring = use_ring_storage.create(|dst| {
            {
                zero_bytes(dst, 24);
                *dst.add(0).cast::<Ptr>() = buffers;
                *dst.add(8).cast::<Ptr>() = offsets;
                *dst.add(16).cast::<Ptr>() = (&raw mut enabled).cast::<u8>();
            };
        });
        rigged_object_draw_model_use_vbo(
            use_vbo,
            K_RA_VERTEX as i32,
            model.add(MODEL_VBO_VERTICES),
        );
        rigged_object_draw_model_use_vbo(
            use_vbo,
            K_RA_TANGENT as i32,
            model.add(MODEL_VBO_TANGENTS),
        );
        rigged_object_draw_model_use_vbo(
            use_vbo,
            K_RA_BITANGENT as i32,
            model.add(MODEL_VBO_BITANGENTS),
        );
        rigged_object_draw_model_use_vbo(use_vbo, K_RA_NORMAL as i32, model.add(MODEL_VBO_NORMALS));
        rigged_object_draw_model_use_vbo(
            use_vbo,
            K_RA_TEX_COORD as i32,
            model.add(MODEL_VBO_TEX_COORDS),
        );
        rigged_object_draw_model_use_ring(
            use_ring,
            K_RA_BONE_IDS as i32,
            *(array_element::<8>(
                this.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO0),
                lod_level as isize,
            ))
            .cast::<Ptr>(),
        );
        rigged_object_draw_model_use_ring(
            use_ring,
            K_RA_BONE_WEIGHTS as i32,
            *(array_element::<8>(
                this.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO1),
                lod_level as isize,
            ))
            .cast::<Ptr>(),
        );
        rigged_object_draw_model_use_ring(
            use_ring,
            K_RA_MORPH_OFFSETS as i32,
            *(array_element::<8>(
                this.add(RIGGED_OBJECT_TRANSFORM_VEC_VBO2),
                lod_level as isize,
            ))
            .cast::<Ptr>(),
        );
        rigged_object_draw_model_use_ring(
            use_ring,
            K_RA_MORPH_TEX_OFFSET as i32,
            *(array_element::<8>(
                this.add(RIGGED_OBJECT_TEX_TRANSFORM_VBO),
                lod_level as isize,
            ))
            .cast::<Ptr>(),
        );
        rigged_object_draw_model_use_vbo(
            use_vbo,
            K_RA_FUR_TEX_COORD as i32,
            model.add(MODEL_VBO_TEX_COORDS),
        );
        rigged_object_draw_model_use_ring(
            use_ring,
            K_RA_VEL as i32,
            this.add(RIGGED_OBJECT_VEL_VBO),
        );
        ffi::graphics_begin_vertex_layout(
            graphics,
            ffi::rigged_layout(),
            shader,
            enabled,
            buffers,
            offsets,
            strides,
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
        if ((lod_level == 0i32)
            && !(view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES))
                .is_empty()))
            && !(*graphics.add(GRAPHICS_DRAWING_SHADOW).cast::<bool>())
        {
            let _p2576 = crate::graphics::frame_timers::gpu_zone(c"Draw fur");
            ffi::textures_bind_texture_2(
                ffi::textures_instance(),
                this.add(RIGGED_OBJECT_FUR_TEX),
                7i32,
            );
            ffi::graphics_set_cull_face(graphics, false);
            ffi::graphics_set_blend_func(graphics, 1i32, 0i32, 1i32, 1i32);
            ffi::graphics_set_blend(graphics, true);
            if *graphics
                .add(GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE)
                .cast::<bool>()
            {
                ffi::graphics_set_alpha_to_coverage(graphics, true);
            }
            if !(*this
                .add(RIGGED_OBJECT_FUR_MODEL)
                .add(MODEL_VBO_LOADED)
                .cast::<bool>())
            {
                ffi::model_create_vbo(this.add(RIGGED_OBJECT_FUR_MODEL));
            }
            // The fur's own buffers; the velocity stays the body's, as it always read
            rigged_object_draw_model_use_vbo(
                use_vbo,
                K_RA_VERTEX as i32,
                this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VBO_VERTICES),
            );
            rigged_object_draw_model_use_vbo(
                use_vbo,
                K_RA_TANGENT as i32,
                this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VBO_TANGENTS),
            );
            rigged_object_draw_model_use_vbo(
                use_vbo,
                K_RA_BITANGENT as i32,
                this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VBO_BITANGENTS),
            );
            rigged_object_draw_model_use_vbo(
                use_vbo,
                K_RA_NORMAL as i32,
                this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VBO_NORMALS),
            );
            rigged_object_draw_model_use_vbo(
                use_vbo,
                K_RA_TEX_COORD as i32,
                this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VBO_TEX_COORDS),
            );
            rigged_object_draw_model_use_ring(
                use_ring,
                K_RA_BONE_IDS as i32,
                this.add(RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO0),
            );
            rigged_object_draw_model_use_ring(
                use_ring,
                K_RA_BONE_WEIGHTS as i32,
                this.add(RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO1),
            );
            rigged_object_draw_model_use_ring(
                use_ring,
                K_RA_MORPH_OFFSETS as i32,
                this.add(RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO2),
            );
            rigged_object_draw_model_use_ring(
                use_ring,
                K_RA_MORPH_TEX_OFFSET as i32,
                this.add(RIGGED_OBJECT_FUR_TEX_TRANSFORM_VBO),
            );
            rigged_object_draw_model_use_vbo(
                use_vbo,
                K_RA_FUR_TEX_COORD as i32,
                this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VBO_TEX_COORDS2),
            );
            ffi::graphics_begin_vertex_layout(
                graphics,
                ffi::rigged_layout(),
                shader,
                enabled,
                buffers,
                offsets,
                strides,
                ffi::vbo_container_id(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VBO_FACES)),
            );
            ffi::graphics_draw_elements(
                graphics,
                4i32 as u32,
                view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES)).len()
                    as u32,
                5125i32 as u32,
                NULL,
            );
            ffi::graphics_end_vertex_layout(graphics);
            ffi::graphics_set_cull_face(graphics, true);
            if *graphics
                .add(GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE)
                .cast::<bool>()
            {
                ffi::graphics_set_alpha_to_coverage(graphics, false);
            }
        }
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
    }
}
pub(crate) unsafe extern "C" fn rigged_object_draw_model_use_vbo(
    environment: Ptr,
    i: i32,
    vbo: Ptr,
) {
    unsafe {
        let buffers = *environment.add(0).cast::<Ptr>();
        let offsets = *environment.add(8).cast::<Ptr>();
        let enabled = *environment.add(16).cast::<Ptr>();
        {
            if ffi::vbo_container_valid(vbo) {
                *(array_element::<4>(buffers, i as isize)).cast::<u32>() =
                    ffi::vbo_container_id(vbo);
                *(array_element::<8>(offsets, i as isize)).cast::<i64>() = 0i32 as i64;
                *enabled.cast::<u32>() = *enabled.cast::<u32>() | 1u32.wrapping_shl(i as u32);
            } else {
                *enabled.cast::<u32>() = *enabled.cast::<u32>() & !1u32.wrapping_shl(i as u32);
            }
        }
    }
}
pub(crate) unsafe extern "C" fn rigged_object_draw_model_use_ring(
    environment: Ptr,
    i: i32,
    vbo: Ptr,
) {
    unsafe {
        let buffers = *environment.add(0).cast::<Ptr>();
        let offsets = *environment.add(8).cast::<Ptr>();
        let enabled = *environment.add(16).cast::<Ptr>();
        {
            if ffi::vbo_ring_container_valid(vbo) {
                *(array_element::<4>(buffers, i as isize)).cast::<u32>() =
                    ffi::vbo_ring_container_id(vbo);
                *(array_element::<8>(offsets, i as isize)).cast::<i64>() =
                    ffi::vbo_ring_container_offset(vbo) as i64;
                *enabled.cast::<u32>() = *enabled.cast::<u32>() | 1u32.wrapping_shl(i as u32);
            } else {
                *enabled.cast::<u32>() = *enabled.cast::<u32>() & !1u32.wrapping_shl(i as u32);
            }
        }
    }
}

// RiggedObject::FixDiscontinuity
pub(crate) unsafe extern "C" fn rigged_object_fix_discontinuity(this: Ptr) {
    unsafe {
        *this
            .add(RIGGED_OBJECT_TIME_UNTIL_NEXT_ANIM_UPDATE)
            .cast::<i32>() = 0i32;
        ffi::rigged_object_update(
            this,
            *ffi::global_game_timer().add(TIMER_TIMESTEP).cast::<f32>(),
        );
        *this
            .add(RIGGED_OBJECT_TIME_UNTIL_NEXT_ANIM_UPDATE)
            .cast::<i32>() = 0i32;
        ffi::rigged_object_update(
            this,
            *ffi::global_game_timer().add(TIMER_TIMESTEP).cast::<f32>(),
        );
        {
            let range1: Ptr = this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let physics_bone: Ptr = view::cursor(begin1);
                    {
                        if !(*physics_bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>()).is_null()
                        {
                            ffi::bullet_object_fix_discontinuity(
                                *physics_bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>(),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 112);
            }
        }
    }
}

// RiggedObject::GetIKTargetPosition
pub(crate) unsafe extern "C" fn rigged_object_get_ik_target_position(
    this: Ptr,
    target_name: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        if view::elements::<28>(this.add(RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES)).is_empty() {
            return view::Components::<3>::splat(0.0f32);
        }
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::init_templated_iterator(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::templated_iterator_assign(
                iter,
                tmp.create(|dst| {
                    ffi::sherwood_v3_table_find(
                        dst,
                        this.add(RIGGED_OBJECT_SKELETON)
                            .add(SKELETON_SIMPLE_IK_BONES),
                        target_name,
                    );
                }),
            );
        }
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ska_detailv3_different(
                iter,
                tmp_2.create(|dst| {
                    ffi::sherwood_v3_table_end(
                        dst,
                        this.add(RIGGED_OBJECT_SKELETON)
                            .add(SKELETON_SIMPLE_IK_BONES),
                    );
                }),
            )
        } {
            return crate::view::Components::<3>::load(
                (view::elements::<28>(this.add(RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES)).get(
                    *ffi::templated_iterator_get(iter)
                        .add(PAIR_SECOND_2)
                        .add(SIMPLE_IK_BONE_BONE_ID)
                        .cast::<i32>() as u64,
                ))
                .add(BONE_TRANSFORM_ORIGIN),
            );
        }
        view::Components::<3>::splat(0.0f32)
    }
}

// RiggedObject::GetIKWeight
pub(crate) unsafe extern "C" fn rigged_object_get_ik_weight(this: Ptr, target_name: Ptr) -> f32 {
    unsafe {
        {
            let range1: Ptr = this.add(RIGGED_OBJECT_BLENDED_BONE_PATHS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<120>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<120>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let blended_bone_path: Ptr = view::cursor(begin1);
                    {
                        if ffi::std_equal(
                            blended_bone_path
                                .add(BLENDED_BONE_PATH_IK_BONE)
                                .add(IK_BONE_LABEL),
                            target_name,
                        ) {
                            return *blended_bone_path
                                .add(BLENDED_BONE_PATH_WEIGHT)
                                .cast::<f32>();
                        }
                    }
                }
                view::advance_cursor(begin1, 120);
            }
        }
        0.0f32
    }
}

// GetIKTransform
pub(crate) unsafe extern "C" fn get_ik_transform(
    output: Ptr,
    rigged_object: Ptr,
    target_name: Ptr,
) -> Ptr {
    unsafe {
        {
            let range1: Ptr = rigged_object.add(RIGGED_OBJECT_BLENDED_BONE_PATHS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<120>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<120>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let blended_bone_path: Ptr = view::cursor(begin1);
                    {
                        if ffi::std_equal(
                            blended_bone_path
                                .add(BLENDED_BONE_PATH_IK_BONE)
                                .add(IK_BONE_LABEL),
                            target_name,
                        ) {
                            ffi::init_bone_transform_3(
                                output,
                                blended_bone_path.add(BLENDED_BONE_PATH_TRANSFORM),
                            );
                            return output;
                        }
                    }
                }
                view::advance_cursor(begin1, 120);
            }
        }
        let identity_storage = std::pin::pin!(Storage::<28>::new(None));
        let identity = identity_storage.create(|dst| {
            ffi::init_bone_transform(dst);
        });
        ffi::init_bone_transform_2(output, identity);
        output
    }
}

// GetUnmodifiedIKTransform
pub(crate) unsafe extern "C" fn get_unmodified_ik_transform(
    output: Ptr,
    rigged_object: Ptr,
    target_name: Ptr,
) -> Ptr {
    unsafe {
        {
            let range1: Ptr = rigged_object.add(RIGGED_OBJECT_BLENDED_BONE_PATHS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<120>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<120>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let blended_bone_path: Ptr = view::cursor(begin1);
                    {
                        if ffi::std_equal(
                            blended_bone_path
                                .add(BLENDED_BONE_PATH_IK_BONE)
                                .add(IK_BONE_LABEL),
                            target_name,
                        ) {
                            ffi::bone_transform_get_mat4(
                                output,
                                blended_bone_path.add(BLENDED_BONE_PATH_UNMODIFIED_TRANSFORM),
                            );
                            return output;
                        }
                    }
                }
                view::advance_cursor(begin1, 120);
            }
        }
        let identity_storage = std::pin::pin!(Storage::<64>::new(None));
        let identity = identity_storage.create(|dst| {
            ffi::init_mat4_2(dst);
        });
        ffi::init_mat4(output, identity);
        output
    }
}

// RiggedObject::GetIKTargetAnimPosition
pub(crate) unsafe extern "C" fn rigged_object_get_ik_target_anim_position(
    this: Ptr,
    target_name: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        {
            let range1: Ptr = this.add(RIGGED_OBJECT_BLENDED_BONE_PATHS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<120>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<120>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let blended_bone_path: Ptr = view::cursor(begin1);
                    {
                        if ffi::std_equal(
                            blended_bone_path
                                .add(BLENDED_BONE_PATH_IK_BONE)
                                .add(IK_BONE_LABEL),
                            target_name,
                        ) {
                            let target_bone: i32 = *(view::elements::<4>(
                                blended_bone_path
                                    .add(BLENDED_BONE_PATH_IK_BONE)
                                    .add(IK_BONE_BONE_PATH),
                            )
                            .back())
                            .cast::<i32>();
                            return crate::view::Components::<3>::load(
                                (view::elements::<28>(
                                    this.add(RIGGED_OBJECT_UNMODIFIED_TRANSFORMS),
                                )
                                .get(target_bone as u64))
                                .add(BONE_TRANSFORM_ORIGIN),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 120);
            }
        }
        view::Components::<3>::splat(0.0f32)
    }
}

// RiggedObject::SetASContext
pub(crate) unsafe extern "C" fn rigged_object_set_as_context(this: Ptr, as_context: Ptr) {
    unsafe {
        *this.add(RIGGED_OBJECT_AS_CONTEXT).cast::<Ptr>() = as_context;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(RIGGED_OBJECT_AS_FUNCS)
                .add(HANDLE_ANIMATION_EVENT)
                .cast::<i32>() = ffi::as_context_register_expected_function(
                *this.add(RIGGED_OBJECT_AS_CONTEXT).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"void HandleAnimationEvent(string,vec3)"));
                }),
                true,
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(RIGGED_OBJECT_AS_FUNCS)
                .add(DISPLAY_MATRIX_UPDATE)
                .cast::<i32>() = ffi::as_context_register_expected_function(
                *this.add(RIGGED_OBJECT_AS_CONTEXT).cast::<Ptr>(),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"void DisplayMatrixUpdate()"));
                }),
                true,
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(RIGGED_OBJECT_AS_FUNCS)
                .add(FINAL_ANIMATION_MATRIX_UPDATE)
                .cast::<i32>() = ffi::as_context_register_expected_function(
                *this.add(RIGGED_OBJECT_AS_CONTEXT).cast::<Ptr>(),
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"void FinalAnimationMatrixUpdate(int)"));
                }),
                true,
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(RIGGED_OBJECT_AS_FUNCS)
                .add(FINAL_ATTACHED_ITEM_UPDATE)
                .cast::<i32>() = ffi::as_context_register_expected_function(
                *this.add(RIGGED_OBJECT_AS_CONTEXT).cast::<Ptr>(),
                tmp_4.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"void FinalAttachedItemUpdate(int)"));
                }),
                true,
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(RIGGED_OBJECT_AS_FUNCS)
                .add(NOTIFY_ITEM_DETACH)
                .cast::<i32>() = ffi::as_context_register_expected_function(
                *this.add(RIGGED_OBJECT_AS_CONTEXT).cast::<Ptr>(),
                tmp_5.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"void NotifyItemDetach(int)"));
                }),
                true,
            );
        }
        ffi::as_context_load_expected_functions(*this.add(RIGGED_OBJECT_AS_CONTEXT).cast::<Ptr>());
        ffi::animation_client_set_as_context(this.add(RIGGED_OBJECT_ANIM_CLIENT), as_context);
    }
}

// MorphTarget::CalcVertsModified
pub(crate) unsafe extern "C" fn morph_target_calc_verts_modified(
    this: Ptr,
    base_model_id: i32,
    lod_level: i32,
) {
    unsafe {
        let model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *(array_element::<4>(this.add(MORPH_TARGET_MODEL_ID), lod_level as isize))
                .cast::<i32>(),
        );
        let model_num_verts: i32 =
            (view::elements::<4>(model.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64) as i32;
        if view::elements::<496>(this.add(MORPH_TARGET_MORPH_TARGETS)).is_empty() {
            {
                let tmp = std::pin::pin!(Storage::<1>::new(None));
                ffi::vector_resize_13(
                    array_element::<24>(this.add(MORPH_TARGET_VERTS_MODIFIED), lod_level as isize),
                    model_num_verts as u64,
                    tmp.put(false as i8),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<1>::new(None));
                ffi::vector_resize_13(
                    array_element::<24>(this.add(MORPH_TARGET_TC_MODIFIED), lod_level as isize),
                    model_num_verts as u64,
                    tmp_2.put(false as i8),
                );
            }
            {
                let mut i: i32 = 0i32;
                while i < model_num_verts {
                    {
                        if ((f32::abs(
                            *(view::elements::<4>(model.add(MODEL_VERTICES))
                                .get(i.wrapping_mul(3i32).wrapping_add(0i32) as u64))
                            .cast::<f32>(),
                        ) > crate::math::scalar::EPSILON)
                            || (f32::abs(
                                *(view::elements::<4>(model.add(MODEL_VERTICES))
                                    .get(i.wrapping_mul(3i32).wrapping_add(1i32) as u64))
                                .cast::<f32>(),
                            ) > crate::math::scalar::EPSILON))
                            || (f32::abs(
                                *(view::elements::<4>(model.add(MODEL_VERTICES))
                                    .get(i.wrapping_mul(3i32).wrapping_add(2i32) as u64))
                                .cast::<f32>(),
                            ) > crate::math::scalar::EPSILON)
                        {
                            ffi::vector_push_back_14(
                                array_element::<24>(
                                    this.add(MORPH_TARGET_MODIFIED_VERTS),
                                    lod_level as isize,
                                ),
                                (&raw mut i).cast::<u8>(),
                            );
                            *(view::elements::<1>(array_element::<24>(
                                this.add(MORPH_TARGET_VERTS_MODIFIED),
                                lod_level as isize,
                            ))
                            .get(i as u64))
                            .cast::<i8>() = true as i8;
                        }
                        if (f32::abs(
                            *(view::elements::<4>(model.add(MODEL_TEX_COORDS))
                                .get(i.wrapping_mul(2i32).wrapping_add(0i32) as u64))
                            .cast::<f32>(),
                        ) > crate::math::scalar::EPSILON)
                            || (f32::abs(
                                *(view::elements::<4>(model.add(MODEL_TEX_COORDS))
                                    .get(i.wrapping_mul(2i32).wrapping_add(1i32) as u64))
                                .cast::<f32>(),
                            ) > crate::math::scalar::EPSILON)
                        {
                            ffi::vector_push_back_14(
                                array_element::<24>(
                                    this.add(MORPH_TARGET_MODIFIED_TC),
                                    lod_level as isize,
                                ),
                                (&raw mut i).cast::<u8>(),
                            );
                            *(view::elements::<1>(array_element::<24>(
                                this.add(MORPH_TARGET_TC_MODIFIED),
                                lod_level as isize,
                            ))
                            .get(i as u64))
                            .cast::<i8>() = true as i8;
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        } else {
            {
                let tmp_3 = std::pin::pin!(Storage::<1>::new(None));
                ffi::vector_resize_13(
                    array_element::<24>(this.add(MORPH_TARGET_VERTS_MODIFIED), lod_level as isize),
                    model_num_verts as u64,
                    tmp_3.put(false as i8),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<1>::new(None));
                ffi::vector_resize_13(
                    array_element::<24>(this.add(MORPH_TARGET_TC_MODIFIED), lod_level as isize),
                    model_num_verts as u64,
                    tmp_4.put(false as i8),
                );
            }
            {
                let range2: Ptr = this.add(MORPH_TARGET_MORPH_TARGETS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<496>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<496>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let mt: Ptr = view::cursor(begin2);
                        {
                            ffi::morph_target_calc_verts_modified(mt, base_model_id, lod_level);
                            {
                                let mut j: i32 = 0i32;
                                while j < model_num_verts {
                                    {
                                        if *(view::elements::<1>(array_element::<24>(
                                            mt.add(MORPH_TARGET_VERTS_MODIFIED),
                                            lod_level as isize,
                                        ))
                                        .get(j as u64))
                                        .cast::<i8>()
                                            != 0i8
                                        {
                                            *(view::elements::<1>(array_element::<24>(
                                                this.add(MORPH_TARGET_VERTS_MODIFIED),
                                                lod_level as isize,
                                            ))
                                            .get(j as u64))
                                            .cast::<i8>() = true as i8;
                                        }
                                        if *(view::elements::<1>(array_element::<24>(
                                            mt.add(MORPH_TARGET_TC_MODIFIED),
                                            lod_level as isize,
                                        ))
                                        .get(j as u64))
                                        .cast::<i8>()
                                            != 0i8
                                        {
                                            *(view::elements::<1>(array_element::<24>(
                                                this.add(MORPH_TARGET_TC_MODIFIED),
                                                lod_level as isize,
                                            ))
                                            .get(j as u64))
                                            .cast::<i8>() = true as i8;
                                        }
                                    }
                                    j = j.wrapping_add(1i32);
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 496);
                }
            }
            {
                let mut i_2: i32 = 0i32;
                while i_2 < model_num_verts {
                    {
                        if *(view::elements::<1>(array_element::<24>(
                            this.add(MORPH_TARGET_VERTS_MODIFIED),
                            lod_level as isize,
                        ))
                        .get(i_2 as u64))
                        .cast::<i8>()
                            != 0i8
                        {
                            ffi::vector_push_back_14(
                                array_element::<24>(
                                    this.add(MORPH_TARGET_MODIFIED_VERTS),
                                    lod_level as isize,
                                ),
                                (&raw mut i_2).cast::<u8>(),
                            );
                        }
                        if *(view::elements::<1>(array_element::<24>(
                            this.add(MORPH_TARGET_TC_MODIFIED),
                            lod_level as isize,
                        ))
                        .get(i_2 as u64))
                        .cast::<i8>()
                            != 0i8
                        {
                            ffi::vector_push_back_14(
                                array_element::<24>(
                                    this.add(MORPH_TARGET_MODIFIED_TC),
                                    lod_level as isize,
                                ),
                                (&raw mut i_2).cast::<u8>(),
                            );
                        }
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
        }
    }
}

// MorphTarget::Load
pub(crate) unsafe extern "C" fn morph_target_load(
    this: Ptr,
    base_model_name: Ptr,
    base_model_id: i32,
    name: Ptr,
    parts: i32,
    absolute_path: bool,
) {
    unsafe {
        static mut k_buf_size: i32 = 256i32;
        let buf_storage = std::pin::pin!(Storage::<256>::new(None));
        let buf = buf_storage.zeroed();
        ffi::format_string_2(
            buf,
            k_buf_size,
            c_text(c"Loading morph target: %s"),
            view::characters(name).first,
        );
        let _p2754 = crate::graphics::frame_timers::label_zone(buf);
        ffi::basic_string_assign(this.add(MORPH_TARGET_NAME), name);
        *this.add(MORPH_TARGET_OLD_WEIGHT).cast::<f32>() = 0.0f32;
        *this.add(MORPH_TARGET_WEIGHT).cast::<f32>() = 0.0f32;
        *this.add(MORPH_TARGET_ANIM_WEIGHT).cast::<f32>() = 0.0f32;
        *this.add(MORPH_TARGET_SCRIPT_WEIGHT).cast::<f32>() = 0.0f32;
        *this.add(MORPH_TARGET_SCRIPT_WEIGHT_WEIGHT).cast::<f32>() = 0.0f32;
        *this.add(MORPH_TARGET_CHECKSUM).cast::<u16>() = 0i32 as u16;
        {
            let range1: Ptr = this.add(MORPH_TARGET_MODEL_ID);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((4i64 as isize) * 4);
            while begin1 != end1 {
                {
                    let i: Ptr = begin1;
                    {
                        *i.cast::<i32>() = 1i32.wrapping_neg();
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 4);
            }
        }
        if parts == 1i32 {
            let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let path = path_storage.create(|dst| {
                ffi::init_basic_string_3(dst);
            });
            if absolute_path {
                ffi::basic_string_assign(path, name);
            } else {
                {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign_3(
                        path,
                        tmp.create(|dst| {
                            ffi::get_morph_path(dst, base_model_name, name);
                        }),
                    );
                }
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(MORPH_TARGET_MODEL_ID).cast::<i32>() = ffi::models_load_model_as_morph(
                    ffi::models_instance(),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, view::characters(path).first);
                    }),
                    base_model_id,
                    base_model_name,
                );
            }
            let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
            let abs_path = abs_path_storage.zeroed();
            if ffi::find_file_path(
                view::characters(path).first,
                abs_path,
                2048i32,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            ) == 1i32.wrapping_neg()
            {
                ffi::fatal_error(
                    c_text(c"Error"),
                    c_text(c"Could not find %s"),
                    view::characters(path).first,
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(MORPH_TARGET_CHECKSUM).cast::<u16>() =
                    ffi::checksum(tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, abs_path);
                    }));
            }
            *this.add(MORPH_TARGET_MODEL_COPY).cast::<bool>() = false;
            if *this.add(MORPH_TARGET_MODEL_ID).cast::<i32>() == 1i32.wrapping_neg() {
                return;
            }
        } else {
            *this.add(MORPH_TARGET_MODEL_ID).cast::<i32>() =
                ffi::models_copy_model(ffi::models_instance(), base_model_id);
            let model: Ptr = ffi::models_get_model(
                ffi::models_instance(),
                *this.add(MORPH_TARGET_MODEL_ID).cast::<i32>(),
            );
            {
                let range2: Ptr = model.add(MODEL_VERTICES);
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
                        let vertex: Ptr = view::cursor(begin2);
                        {
                            *vertex.cast::<f32>() = 0.0f32;
                        }
                    }
                    view::advance_cursor(begin2, 4);
                }
            }
            {
                let range2_2: Ptr = model.add(MODEL_TEX_COORDS);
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
                        let tex_coord: Ptr = view::cursor(begin2_2);
                        {
                            *tex_coord.cast::<f32>() = 0.0f32;
                        }
                    }
                    view::advance_cursor(begin2_2, 4);
                }
            }
            *this.add(MORPH_TARGET_MODEL_COPY).cast::<bool>() = true;
            {
                let mut i_2: i32 = 0i32;
                while i_2 < parts {
                    {
                        let mt_storage =
                            std::pin::pin!(Storage::<496>::new(Some(ffi::drop_morph_target)));
                        let mt = mt_storage.create(|dst| {
                            ffi::init_morph_target(dst);
                        });
                        let oss_storage =
                            std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
                        let oss = oss_storage.create(|dst| {
                            ffi::init_basic_stringstream(dst);
                        });
                        ffi::basic_ostream_append(ffi::std_append(oss.add(16), name), i_2);
                        {
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::morph_target_load_3(
                                mt,
                                base_model_name,
                                base_model_id,
                                tmp_4.create(|dst| {
                                    ffi::basic_stringstream_str(dst, oss);
                                }),
                            );
                        }
                        {
                            let place = this.add(MORPH_TARGET_CHECKSUM);
                            *place.cast::<u16>() = (*place.cast::<u16>() as i32)
                                .wrapping_add(*mt.add(MORPH_TARGET_CHECKSUM).cast::<u16>() as i32)
                                as u16;
                        };
                        ffi::vector_push_back_7(this.add(MORPH_TARGET_MORPH_TARGETS), mt);
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
        }
        ffi::morph_target_calc_verts_modified(this, base_model_id, 0i32);
    }
}

// MorphTarget::UpdateForInterpolation
pub(crate) unsafe extern "C" fn morph_target_update_for_interpolation(this: Ptr) {
    unsafe {
        *this.add(MORPH_TARGET_OLD_WEIGHT).cast::<f32>() =
            *this.add(MORPH_TARGET_WEIGHT).cast::<f32>();
        *this.add(MORPH_TARGET_WEIGHT).cast::<f32>() = crate::rig::morph::mix(
            *this.add(MORPH_TARGET_ANIM_WEIGHT).cast::<f32>(),
            *this.add(MORPH_TARGET_SCRIPT_WEIGHT).cast::<f32>(),
            *this.add(MORPH_TARGET_SCRIPT_WEIGHT_WEIGHT).cast::<f32>(),
            true,
        );
    }
}

// MorphTarget::Dispose
pub(crate) unsafe extern "C" fn morph_target_dispose(this: Ptr) {
    unsafe {
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    if *(array_element::<1>(this.add(MORPH_TARGET_MODEL_COPY), i as isize))
                        .cast::<bool>()
                    {
                        ffi::models_delete_model(
                            ffi::models_instance(),
                            *(array_element::<4>(this.add(MORPH_TARGET_MODEL_ID), i as isize))
                                .cast::<i32>(),
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let range1: Ptr = this.add(MORPH_TARGET_MORPH_TARGETS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<496>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<496>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let morph_target: Ptr = view::cursor(begin1);
                    {
                        ffi::morph_target_dispose(morph_target);
                    }
                }
                view::advance_cursor(begin1, 496);
            }
        }
    }
}

// RiggedObject::GetStatusKeyValue
pub(crate) unsafe extern "C" fn rigged_object_get_status_key_value(this: Ptr, label: Ptr) -> f32 {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_7(
                tmp.create(|dst| {
                    ffi::map_find_3(dst, this.add(RIGGED_OBJECT_STATUS_KEYS), label);
                }),
                tmp_2.create(|dst| {
                    ffi::map_end_4(dst, this.add(RIGGED_OBJECT_STATUS_KEYS));
                }),
            )
        } {
            *(ffi::map_at_2(this.add(RIGGED_OBJECT_STATUS_KEYS), label)).cast::<f32>()
        } else {
            0.0f32
        }
    }
}

// RiggedObject::ApplyForceToBone
pub(crate) unsafe extern "C" fn rigged_object_apply_force_to_bone(
    this: Ptr,
    force: Ptr,
    bone: Ptr,
) {
    unsafe {
        let bo: Ptr = *((view::elements::<112>(
            this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
        )
        .get(*bone.cast::<i32>() as u64))
        .add(PHYSICS_BONE_BULLET_OBJECT))
        .cast::<Ptr>();
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::bullet_object_apply_force_at_world_point(
                bo,
                tmp.create(|dst| {
                    ffi::bullet_object_get_position(bo).store(dst);
                }),
                force,
            );
        }
    }
}

// RiggedObject::GetDisplayBonePosition
pub(crate) unsafe extern "C" fn rigged_object_get_display_bone_position(
    this: Ptr,
    bone: i32,
) -> crate::view::Components<3> {
    unsafe {
        ffi::mat4_get_translation_part(
            view::elements::<64>(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES)).get(bone as u64),
        )
    }
}

// RiggedObject::GetBonePosition
pub(crate) unsafe extern "C" fn rigged_object_get_bone_position(
    this: Ptr,
    bone: i32,
) -> crate::view::Components<3> {
    unsafe {
        ffi::bullet_object_get_position(
            *((view::elements::<112>(
                this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
            )
            .get(bone as u64))
            .add(PHYSICS_BONE_BULLET_OBJECT))
            .cast::<Ptr>(),
        )
    }
}

// RiggedObject::GetBoneLinearVel
pub(crate) unsafe extern "C" fn rigged_object_get_bone_linear_vel(
    this: Ptr,
    bone: i32,
) -> crate::view::Components<3> {
    unsafe {
        ffi::bullet_object_get_linear_velocity(
            *((view::elements::<112>(
                this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
            )
            .get(bone as u64))
            .add(PHYSICS_BONE_BULLET_OBJECT))
            .cast::<Ptr>(),
        )
    }
}

// RiggedObject::SetSkeletonOwner
pub(crate) unsafe extern "C" fn rigged_object_set_skeleton_owner(this: Ptr, owner: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let physics_bone: Ptr = view::cursor(begin1);
                    {
                        if (*physics_bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>()).is_null() {
                            break 'body_1;
                        }
                        *((*physics_bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>())
                            .add(BULLET_OBJECT_OWNER_OBJECT))
                        .cast::<Ptr>() = owner;
                    }
                }
                view::advance_cursor(begin1, 112);
            }
        }
    }
}

// RiggedObject::SetAnimUpdatePeriod
pub(crate) unsafe extern "C" fn rigged_object_set_anim_update_period(
    this: Ptr,
    anim_update_period: i32,
) {
    unsafe {
        *this.add(RIGGED_OBJECT_ANIM_UPDATE_PERIOD).cast::<i32>() = anim_update_period;
    }
}

// RiggedObject::GetIKTargetTransform
pub(crate) unsafe extern "C" fn rigged_object_get_ik_target_transform(
    output: Ptr,
    this: Ptr,
    target_name: Ptr,
) -> Ptr {
    unsafe {
        ffi::rigged_object_get_ik_chain_transform(output, this, target_name, 0i32);
        output
    }
}

// RiggedObject::HandleAnimationEvents
pub(crate) unsafe extern "C" fn rigged_object_handle_animation_events(this: Ptr, anim_client: Ptr) {
    unsafe {
        // Loop through animation events and send them to Angelscript to handle
        let active_events_storage = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_queue_2)));
        let active_events = active_events_storage.create(|dst| {
            ffi::animation_client_get_active_events(dst, anim_client);
        });
        while !ffi::queue_empty_2(active_events) {
            let the_event: Ptr = ffi::queue_front_2(active_events);
            let position_storage = std::pin::pin!(Storage::<12>::new(None));
            let position = position_storage.create(|dst| {
                ffi::bullet_object_get_position(
                    *((view::elements::<112>(
                        this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
                    )
                    .get(*the_event.add(ANIMATION_EVENT_WHICH_BONE).cast::<i32>() as u64))
                    .add(PHYSICS_BONE_BULLET_OBJECT))
                    .cast::<Ptr>(),
                )
                .store(dst);
            });
            let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
            let args = args_storage.create(|dst| {
                ffi::init_as_arglist(dst);
            });
            ffi::as_arglist_add_object(args, the_event.add(ANIMATION_EVENT_EVENT_STRING));
            ffi::as_arglist_add_object(args, position);
            ffi::as_context_call_script_function_2(
                *this.add(RIGGED_OBJECT_AS_CONTEXT).cast::<Ptr>(),
                *this
                    .add(RIGGED_OBJECT_AS_FUNCS)
                    .add(HANDLE_ANIMATION_EVENT)
                    .cast::<i32>(),
                args,
            );
            ffi::queue_pop_2(active_events);
        }
    }
}

// RiggedObject::SetRagdollStrength
pub(crate) unsafe extern "C" fn rigged_object_set_ragdoll_strength(this: Ptr, amount: f32) {
    unsafe {
        *this.add(RIGGED_OBJECT_RAGDOLL_STRENGTH).cast::<f32>() = amount;
    }
}

// RiggedObject::EnableSleep
pub(crate) unsafe extern "C" fn rigged_object_enable_sleep(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let physics_bone: Ptr = view::cursor(begin1);
                    {
                        if !(*physics_bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>()).is_null()
                        {
                            ffi::bullet_object_can_sleep(
                                *physics_bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>(),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 112);
            }
        }
    }
}

// RiggedObject::DisableSleep
pub(crate) unsafe extern "C" fn rigged_object_disable_sleep(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let physics_bone: Ptr = view::cursor(begin1);
                    {
                        if !(*physics_bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>()).is_null()
                        {
                            ffi::bullet_object_no_sleep(
                                *physics_bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>(),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 112);
            }
        }
    }
}

// RiggedObject::HandleLipSyncMorphTargets
pub(crate) unsafe extern "C" fn rigged_object_handle_lip_sync_morph_targets(
    this: Ptr,
    timestep: f32,
) {
    unsafe {
        if ffi::lip_sync_file_reader_valid(this.add(RIGGED_OBJECT_LIPSYNC_READER)) {
            ffi::lip_sync_file_reader_update_weights(this.add(RIGGED_OBJECT_LIPSYNC_READER));
            let mw: Ptr =
                ffi::lip_sync_file_reader_get_morph_weights(this.add(RIGGED_OBJECT_LIPSYNC_READER));
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = iter_storage.create(|dst| {
                ffi::init_rb_tree_const_iterator(dst);
            });
            {
                {
                    let tmp = std::pin::pin!(Storage::<8>::new(None));
                    ffi::rb_tree_const_iterator_assign(
                        iter,
                        tmp.create(|dst| {
                            ffi::map_begin_2(dst, mw);
                        }),
                    );
                }
                while {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_different_8(
                        iter,
                        tmp_2.create(|dst| {
                            ffi::map_end_5(dst, mw);
                        }),
                    )
                } {
                    {
                        {
                            let range3: Ptr = this.add(RIGGED_OBJECT_MORPH_TARGETS);
                            let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3 = begin3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<496>(range3).first);
                            });
                            let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3 = end3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<496>(range3).last);
                            });
                            'cycle_2: while view::cursor(begin3) != view::cursor(end3) {
                                {
                                    let morph_target: Ptr = view::cursor(begin3);
                                    {
                                        if ffi::std_equal(
                                            morph_target.add(MORPH_TARGET_NAME),
                                            ffi::rb_tree_const_iterator_get_2(iter).add(PAIR_FIRST),
                                        ) {
                                            *morph_target
                                                .add(MORPH_TARGET_SCRIPT_WEIGHT)
                                                .cast::<f32>() = ffi::mix(
                                                *morph_target
                                                    .add(MORPH_TARGET_SCRIPT_WEIGHT)
                                                    .cast::<f32>(),
                                                *ffi::rb_tree_const_iterator_get_2(iter)
                                                    .add(PAIR_SECOND_6)
                                                    .cast::<f32>(),
                                                0.5f32,
                                            );
                                            *morph_target
                                                .add(MORPH_TARGET_SCRIPT_WEIGHT_WEIGHT)
                                                .cast::<f32>() = 1.0f32;
                                            break 'cycle_2;
                                        }
                                    }
                                }
                                view::advance_cursor(begin3, 496);
                            }
                        }
                    }
                    ffi::rb_tree_const_iterator_next(iter);
                }
            }
            ffi::lip_sync_file_reader_update(this.add(RIGGED_OBJECT_LIPSYNC_READER), timestep);
            if !(ffi::lip_sync_file_reader_valid(this.add(RIGGED_OBJECT_LIPSYNC_READER))) {
                {
                    {
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_const_iterator_assign(
                            iter,
                            tmp_3.create(|dst| {
                                ffi::map_begin_2(dst, mw);
                            }),
                        );
                    }
                    while {
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different_8(
                            iter,
                            tmp_4.create(|dst| {
                                ffi::map_end_5(dst, mw);
                            }),
                        )
                    } {
                        {
                            {
                                let range4: Ptr = this.add(RIGGED_OBJECT_MORPH_TARGETS);
                                let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin4 = begin4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<496>(range4).first);
                                });
                                let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end4 = end4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<496>(range4).last);
                                });
                                'cycle_4: while view::cursor(begin4) != view::cursor(end4) {
                                    {
                                        let morph_target_2: Ptr = view::cursor(begin4);
                                        {
                                            if ffi::std_equal(
                                                morph_target_2.add(MORPH_TARGET_NAME),
                                                ffi::rb_tree_const_iterator_get_2(iter)
                                                    .add(PAIR_FIRST),
                                            ) {
                                                *morph_target_2
                                                    .add(MORPH_TARGET_SCRIPT_WEIGHT_WEIGHT)
                                                    .cast::<f32>() = 0.0f32;
                                                break 'cycle_4;
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin4, 496);
                                }
                            }
                        }
                        ffi::rb_tree_const_iterator_next(iter);
                    }
                }
            }
        }
    }
}

// RiggedObject::CreateBloodDrip
pub(crate) unsafe extern "C" fn rigged_object_create_blood_drip(
    this: Ptr,
    ik_name: Ptr,
    ik_link: i32,
    direction: Ptr,
) {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::sherwood_v3_table_find(
                dst,
                this.add(RIGGED_OBJECT_SKELETON)
                    .add(SKELETON_SIMPLE_IK_BONES),
                ik_name,
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::ska_detailv3_equal(
                iter,
                tmp.create(|dst| {
                    ffi::sherwood_v3_table_end(
                        dst,
                        this.add(RIGGED_OBJECT_SKELETON)
                            .add(SKELETON_SIMPLE_IK_BONES),
                    );
                }),
            )
        } {
            return;
        }
        let sib: Ptr = ffi::templated_iterator_get(iter).add(PAIR_SECOND_2);
        let mut look_link: i32 = ik_link;
        let mut bone_id: i32 = *sib.add(SIMPLE_IK_BONE_BONE_ID).cast::<i32>();
        while look_link > 0i32 {
            bone_id =
                *(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS))
                    .get(bone_id as u64))
                .cast::<i32>();
            look_link = look_link.wrapping_sub(1i32);
        }
        let bone_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let bone_pos = bone_pos_storage.create(|dst| {
            copy_bytes(
                (view::elements::<112>(
                    this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
                )
                .get(bone_id as u64))
                .add(PHYSICS_BONE_INITIAL_POSITION),
                dst,
                12,
            );
        });
        ffi::blood_surface_create_blood_drip_nearest_point_direction(
            this.add(RIGGED_OBJECT_BLOOD_SURFACE),
            bone_pos,
            direction,
            1.0f32,
            true,
        );
        *this
            .add(RIGGED_OBJECT_BLOOD_SURFACE)
            .add(BLOOD_SURFACE_SLEEP_TIME)
            .cast::<f32>() = *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>() + 5.0f32;
    }
}

// RiggedObject::CreateBloodDripAtBone
pub(crate) unsafe extern "C" fn rigged_object_create_blood_drip_at_bone(
    this: Ptr,
    bone_id: i32,
    _ik_link: i32,
    direction: Ptr,
) {
    unsafe {
        let mut bo: Ptr = *((view::elements::<112>(
            this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
        )
        .get(bone_id as u64))
        .add(PHYSICS_BONE_BULLET_OBJECT))
        .cast::<Ptr>();
        if {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::bit_reference_as_bool(tmp.create(|dst| {
                ffi::vector_at(
                    dst,
                    this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_FIXED_OBJ),
                    bone_id as u64,
                );
            }))
        } {
            bo = *((view::elements::<112>(
                this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
            )
            .get(
                *(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS))
                    .get(bone_id as u64))
                .cast::<i32>() as u64,
            ))
            .add(PHYSICS_BONE_BULLET_OBJECT))
            .cast::<Ptr>();
        }
        if {
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            ffi::bit_reference_as_bool(tmp_2.create(|dst| {
                ffi::vector_at(
                    dst,
                    this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_FIXED_OBJ),
                    *(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS))
                        .get(bone_id as u64))
                    .cast::<i32>() as u64,
                );
            }))
        } {
            bo = *((view::elements::<112>(
                this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
            )
            .get(
                *(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS)).get(
                    *(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS))
                        .get(bone_id as u64))
                    .cast::<i32>() as u64,
                ))
                .cast::<i32>() as u64,
            ))
            .add(PHYSICS_BONE_BULLET_OBJECT))
            .cast::<Ptr>();
        }
        let curr_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let curr_pos = curr_pos_storage.create(|dst| {
            ffi::bullet_object_get_position(bo).store(dst);
        });
        ffi::blood_surface_create_blood_drip_nearest_point_direction(
            this.add(RIGGED_OBJECT_BLOOD_SURFACE),
            curr_pos,
            direction,
            1.0f32,
            true,
        );
        *this
            .add(RIGGED_OBJECT_BLOOD_SURFACE)
            .add(BLOOD_SURFACE_SLEEP_TIME)
            .cast::<f32>() = *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>() + 5.0f32;
    }
}

// RiggedObject::CleanBlood
pub(crate) unsafe extern "C" fn rigged_object_clean_blood(this: Ptr) {
    unsafe {
        ffi::blood_surface_clean_blood(this.add(RIGGED_OBJECT_BLOOD_SURFACE));
    }
}

// RiggedObject::SetCharAnim
pub(crate) unsafe extern "C" fn rigged_object_set_char_anim(
    this: Ptr,
    path: Ptr,
    flags: i8,
    override_value: Ptr,
) {
    unsafe {
        if ffi::std_equal(this.add(RIGGED_OBJECT_CHAR_ANIM), path)
            && ffi::std_equal(override_value, this.add(RIGGED_OBJECT_CHAR_ANIM_OVERRIDE))
        {
            return;
        }
        ffi::basic_string_assign(this.add(RIGGED_OBJECT_CHAR_ANIM_OVERRIDE), override_value);
        ffi::basic_string_assign(this.add(RIGGED_OBJECT_CHAR_ANIM), path);
        *this.add(RIGGED_OBJECT_CHAR_ANIM_FLAGS).cast::<i8>() = flags;
        ffi::rigged_object_check_item_anim_blends(this, this.add(RIGGED_OBJECT_CHAR_ANIM), flags);
    }
}

// RiggedObject::CheckItemAnimBlends
pub(crate) unsafe extern "C" fn rigged_object_check_item_anim_blends(
    this: Ptr,
    path: Ptr,
    _flags: i8,
) {
    unsafe {
        ffi::animation_client_clear_blend_animation(this.add(RIGGED_OBJECT_ANIM_CLIENT));
        {
            let range1: Ptr = this
                .add(RIGGED_OBJECT_ATTACHED_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS);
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
                    let iter: Ptr = ffi::list_iterator_star(begin1);
                    {
                        let item: Ptr = iter.add(ATTACHED_ITEM_ITEM);
                        if ffi::item_has_anim_blend(
                            ffi::asset_ref_get_5(ffi::item_object_item_ref(
                                ffi::item_object_script_reader_get(item),
                            )),
                            path,
                        ) && ((ffi::item_object_state(ffi::item_object_script_reader_get(item))
                            as i32)
                            == (K_WIELDED as i32))
                        {
                            let a_path: Ptr = ffi::item_get_anim_blend(
                                ffi::asset_ref_get_5(ffi::item_object_item_ref(
                                    ffi::item_object_script_reader_get(item),
                                )),
                                path,
                            );
                            ffi::animation_client_set_blend_animation(
                                this.add(RIGGED_OBJECT_ANIM_CLIENT),
                                a_path,
                            );
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
    }
}

// RiggedObject::MPCutPlane
pub(crate) unsafe extern "C" fn rigged_object_mp_cut_plane(
    this: Ptr,
    normal: Ptr,
    pos: Ptr,
    dir: Ptr,
    type_value: i32,
    depth: i32,
    mp_hit_list: Ptr,
    mp_points: Ptr,
) {
    unsafe {
        if ffi::graphics_config_blood(ffi::graphics_instance().add(GRAPHICS_CONFIG))
            == (K_NONE as i32)
        {
            return;
        }
        let model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(RIGGED_OBJECT_MODEL_ID).cast::<i32>(),
        );
        let points_storage = std::pin::pin!(Storage::<36>::new(None));
        let points = points_storage.create(|dst| crate::math::values::clear::<9>(dst));
        // Overgrowth Online: the host's triangle numbers: ones this model has
        let num_tris: i32 =
            (view::elements::<4>(model.add(MODEL_FACES)).len()).wrapping_div(3i32 as u64) as i32;
        if view::elements::<4>(mp_hit_list).len() > (4096i32 as u64) {
            return;
        }
        {
            let range1: Ptr = mp_hit_list;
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
                    let i: i32 = *view::cursor(begin1).cast::<i32>();
                    {
                        if (i < 0i32) || (i >= num_tris) {
                            return;
                        }
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        {
            let mut i_2: i32 = 0i32;
            while i_2 < 3i32 {
                {
                    view::Components::<3>::load(array_element::<12>(mp_points, i_2 as isize))
                        .store(array_element::<12>(points, i_2 as isize));
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        let num_pos_side: i32 = 0i32;
        let num_neg_side: i32 = 0i32;
        let mut num_hit: i32 = 0i32;
        let hit_list_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
        let hit_list = hit_list_storage.create(|dst| {
            ffi::init_vector_11(dst);
        });
        ffi::vector_assign_5(hit_list, mp_hit_list);
        num_hit = view::elements::<4>(mp_hit_list).len() as i32;
        if (num_hit < 10i32) && (depth < 4i32) {
            if num_neg_side > num_pos_side {
                {
                    let tmp = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
                    ffi::rigged_object_mp_cut_plane(
                        this,
                        normal,
                        tmp_2.create(|dst| {
                            view::Components::<3>::load(pos)
                                .sub(view::Components::<3>::load(tmp.create(|dst| {
                                    ffi::star(dst, normal, 0.1_f32);
                                })))
                                .store(dst);
                        }),
                        dir,
                        type_value,
                        depth.wrapping_add(1i32),
                        tmp_3.create(|dst| {
                            ffi::init_vector_12(dst, mp_hit_list);
                        }),
                        mp_points,
                    );
                }
            } else {
                {
                    let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
                    ffi::rigged_object_mp_cut_plane(
                        this,
                        normal,
                        tmp_5.create(|dst| {
                            view::Components::<3>::load(pos)
                                .add(view::Components::<3>::load(tmp_4.create(|dst| {
                                    ffi::star(dst, normal, 0.1_f32);
                                })))
                                .store(dst);
                        }),
                        dir,
                        type_value,
                        depth.wrapping_add(1i32),
                        tmp_6.create(|dst| {
                            ffi::init_vector_12(dst, mp_hit_list);
                        }),
                        mp_points,
                    );
                }
            }
        } else {
            {
                let range2: Ptr = hit_list;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    'body_3: {
                        let i_3: i32 = *view::cursor(begin2).cast::<i32>();
                        {
                            ffi::rigged_object_get_transformed_tri(this, i_3, mp_points);
                            if {
                                let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_9.create(|dst| {
                                    view::Components::<3>::load(tmp_7.create(|dst| {
                                        view::Components::<3>::load(mp_points.wrapping_add(12))
                                            .sub(view::Components::<3>::load(mp_points))
                                            .store(dst);
                                    }))
                                    .cross(view::Components::<3>::load(tmp_8.create(|dst| {
                                        view::Components::<3>::load(mp_points.wrapping_add(24))
                                            .sub(view::Components::<3>::load(mp_points))
                                            .store(dst);
                                    })))
                                    .store(dst);
                                }))
                                .dot(view::Components::<3>::load(dir))
                                    > 0.0f32
                            } {
                                break 'body_3;
                            }
                            let time_storage = std::pin::pin!(Storage::<12>::new(None));
                            let time = time_storage.zeroed();
                            {
                                let mut j: u32 = 0i32 as u32;
                                while j < (3i32 as u32) {
                                    {
                                        let d_storage = std::pin::pin!(Storage::<12>::new(None));
                                        let d = d_storage.create(|dst| {
                                            view::Components::<3>::load(array_element::<12>(
                                                mp_points,
                                                (j.wrapping_add(1i32 as u32))
                                                    .wrapping_rem(3i32 as u32)
                                                    as isize,
                                            ))
                                            .sub(view::Components::<3>::load(array_element::<12>(
                                                mp_points, j as isize,
                                            )))
                                            .store(dst);
                                        });
                                        let o_storage = std::pin::pin!(Storage::<12>::new(None));
                                        let o = o_storage.create(|dst| {
                                            view::Components::<3>::load(array_element::<12>(
                                                mp_points, j as isize,
                                            ))
                                            .sub(view::Components::<3>::load(pos))
                                            .store(dst);
                                        });
                                        let n: Ptr = normal;
                                        *(array_element::<4>(time, j as isize)).cast::<f32>() =
                                            (((-(*(o.wrapping_offset(
                                                (0i32 as isize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>())
                                                * *(n.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>())
                                                - (*(o.wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * *(n.wrapping_offset(
                                                        (1i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>()))
                                                - (*(o.wrapping_offset(
                                                    (2i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * *(n.wrapping_offset(
                                                        (2i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>()))
                                                / (((*(d.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * *(n.wrapping_offset(
                                                        (0i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>())
                                                    + (*(d.wrapping_offset(
                                                        (1i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>()
                                                        * *(n.wrapping_offset(
                                                            (1i32 as isize).wrapping_mul(4),
                                                        ))
                                                        .cast::<f32>()))
                                                    + (*(d.wrapping_offset(
                                                        (2i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>()
                                                        * *(n.wrapping_offset(
                                                            (2i32 as isize).wrapping_mul(4),
                                                        ))
                                                        .cast::<f32>()));
                                    }
                                    j = j.wrapping_add(1u32);
                                }
                            }
                            let tex_points_storage = std::pin::pin!(Storage::<24>::new(None));
                            let tex_points = tex_points_storage
                                .create(|dst| crate::math::values::clear::<6>(dst));
                            {
                                let mut j_2: u32 = 0i32 as u32;
                                while j_2 < (3i32 as u32) {
                                    {
                                        *((array_element::<8>(tex_points, j_2 as isize))
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>() =
                                            *(view::elements::<4>(model.add(MODEL_TEX_COORDS))
                                                .get(
                                                    ((*(view::elements::<4>(
                                                        model.add(MODEL_FACES),
                                                    )
                                                    .get(
                                                        (i_3.wrapping_mul(3i32) as u32)
                                                            .wrapping_add(j_2)
                                                            as u64,
                                                    ))
                                                    .cast::<u32>())
                                                    .wrapping_mul(2i32 as u32))
                                                    .wrapping_add(0i32 as u32)
                                                        as u64,
                                                ))
                                            .cast::<f32>();
                                        *((array_element::<8>(tex_points, j_2 as isize))
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>() =
                                            *(view::elements::<4>(model.add(MODEL_TEX_COORDS))
                                                .get(
                                                    ((*(view::elements::<4>(
                                                        model.add(MODEL_FACES),
                                                    )
                                                    .get(
                                                        (i_3.wrapping_mul(3i32) as u32)
                                                            .wrapping_add(j_2)
                                                            as u64,
                                                    ))
                                                    .cast::<u32>())
                                                    .wrapping_mul(2i32 as u32))
                                                    .wrapping_add(1i32 as u32)
                                                        as u64,
                                                ))
                                            .cast::<f32>();
                                    }
                                    j_2 = j_2.wrapping_add(1u32);
                                }
                            }
                            let tex_intersect_points_storage =
                                std::pin::pin!(Storage::<16>::new(None));
                            let tex_intersect_points = tex_intersect_points_storage
                                .create(|dst| crate::math::values::clear::<4>(dst));
                            let intersect_points_storage = std::pin::pin!(Storage::<24>::new(None));
                            let intersect_points = intersect_points_storage
                                .create(|dst| crate::math::values::clear::<6>(dst));
                            let mut which_point: i32 = 0i32;
                            {
                                let mut j_3: u32 = 0i32 as u32;
                                'cycle_6: while j_3 < (3i32 as u32) {
                                    {
                                        if (*(array_element::<4>(time, j_3 as isize)).cast::<f32>()
                                            >= 0.0f32)
                                            && (*(array_element::<4>(time, j_3 as isize))
                                                .cast::<f32>()
                                                <= 1.0f32)
                                        {
                                            {
                                                let tmp_10 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_11 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_12 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                view::Components::<2>::load(tmp_12.create(|dst| {
                                                    ffi::mix_2(
                                                        dst,
                                                        tmp_10.create(|dst| {
                                                            copy_bytes(
                                                                array_element::<8>(
                                                                    tex_points,
                                                                    j_3 as isize,
                                                                ),
                                                                dst,
                                                                8,
                                                            );
                                                        }),
                                                        tmp_11.create(|dst| {
                                                            copy_bytes(
                                                                array_element::<8>(
                                                                    tex_points,
                                                                    (j_3.wrapping_add(1i32 as u32))
                                                                        .wrapping_rem(3i32 as u32)
                                                                        as isize,
                                                                ),
                                                                dst,
                                                                8,
                                                            );
                                                        }),
                                                        *(array_element::<4>(time, j_3 as isize))
                                                            .cast::<f32>(),
                                                    );
                                                }))
                                                .store(array_element::<8>(
                                                    tex_intersect_points,
                                                    which_point as isize,
                                                ));
                                            }
                                            {
                                                let tmp_13 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let tmp_14 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let tmp_15 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                view::Components::<3>::load(tmp_15.create(|dst| {
                                                    ffi::mix_3(
                                                        dst,
                                                        tmp_13.create(|dst| {
                                                            copy_bytes(
                                                                array_element::<12>(
                                                                    points,
                                                                    j_3 as isize,
                                                                ),
                                                                dst,
                                                                12,
                                                            );
                                                        }),
                                                        tmp_14.create(|dst| {
                                                            copy_bytes(
                                                                array_element::<12>(
                                                                    mp_points,
                                                                    (j_3.wrapping_add(1i32 as u32))
                                                                        .wrapping_rem(3i32 as u32)
                                                                        as isize,
                                                                ),
                                                                dst,
                                                                12,
                                                            );
                                                        }),
                                                        *(array_element::<4>(time, j_3 as isize))
                                                            .cast::<f32>(),
                                                    );
                                                }))
                                                .store(array_element::<12>(
                                                    intersect_points,
                                                    which_point as isize,
                                                ));
                                            }
                                            which_point = which_point.wrapping_add(1i32);
                                            if which_point > 1i32 {
                                                break 'cycle_6;
                                            }
                                        }
                                    }
                                    j_3 = j_3.wrapping_add(1u32);
                                }
                            }
                            ffi::blood_surface_add_blood_line(
                                this.add(RIGGED_OBJECT_BLOOD_SURFACE),
                                tex_intersect_points,
                                tex_intersect_points.wrapping_add(8),
                            );
                            if (type_value == (LIGHT as i32))
                                || (ffi::ranged_random_float(0.0f32, 1.0f32) < 0.6_f32)
                            {
                                let bleed_point_storage = std::pin::pin!(Storage::<8>::new(None));
                                let bleed_point = {
                                    let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                                    bleed_point_storage.create(|dst| {
                                        ffi::mix_2(
                                            dst,
                                            tmp_16.create(|dst| {
                                                copy_bytes(tex_intersect_points, dst, 8);
                                            }),
                                            tmp_17.create(|dst| {
                                                copy_bytes(
                                                    tex_intersect_points.wrapping_add(8),
                                                    dst,
                                                    8,
                                                );
                                            }),
                                            0.5f32,
                                        );
                                    })
                                };
                                let coords_storage = std::pin::pin!(Storage::<12>::new(None));
                                let coords = coords_storage.create(|dst| {
                                    ffi::bary_coords(
                                        bleed_point,
                                        tex_points,
                                        tex_points.wrapping_add(8),
                                        tex_points.wrapping_add(16),
                                    )
                                    .store(dst);
                                });
                                ffi::blood_surface_create_drip_in_tri(
                                    this.add(RIGGED_OBJECT_BLOOD_SURFACE),
                                    i_3,
                                    coords,
                                    ffi::ranged_random_float(0.1_f32, 1.0f32),
                                    ffi::ranged_random_float(0.0f32, 1.0f32),
                                    true,
                                    BLOOD,
                                );
                            }
                            if (type_value == (HEAVY as i32))
                                || (ffi::ranged_random_float(0.0f32, 1.0f32) < 0.2_f32)
                            {
                                let bleed_point_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let bleed_point_2 = {
                                    let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                                    bleed_point_2_storage.create(|dst| {
                                        ffi::mix_2(
                                            dst,
                                            tmp_18.create(|dst| {
                                                copy_bytes(tex_intersect_points, dst, 8);
                                            }),
                                            tmp_19.create(|dst| {
                                                copy_bytes(
                                                    tex_intersect_points.wrapping_add(8),
                                                    dst,
                                                    8,
                                                );
                                            }),
                                            0.5f32,
                                        );
                                    })
                                };
                                let coords_2_storage = std::pin::pin!(Storage::<12>::new(None));
                                let coords_2 = coords_2_storage.create(|dst| {
                                    ffi::bary_coords(
                                        bleed_point_2,
                                        tex_points,
                                        tex_points.wrapping_add(8),
                                        tex_points.wrapping_add(16),
                                    )
                                    .store(dst);
                                });
                                ffi::blood_surface_create_drip_in_tri(
                                    this.add(RIGGED_OBJECT_BLOOD_SURFACE),
                                    i_3,
                                    coords_2,
                                    ffi::ranged_random_float(0.1_f32, 0.5f32),
                                    ffi::ranged_random_float(0.0f32, 10.0f32),
                                    true,
                                    BLOOD,
                                );
                            }
                            let add_blood_cloud: bool =
                                crate::random::draw().wrapping_rem(10i32) == 0i32;
                            let add_blood_splat: bool = (type_value == (LIGHT as i32))
                                && (crate::random::draw().wrapping_rem(40i32) == 0i32);
                            if add_blood_cloud || add_blood_splat {
                                let pos_2_storage = std::pin::pin!(Storage::<12>::new(None));
                                let pos_2 = {
                                    let tmp_20 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_21 = std::pin::pin!(Storage::<12>::new(None));
                                    pos_2_storage.create(|dst| {
                                        ffi::div(
                                            dst,
                                            tmp_21.create(|dst| {
                                                view::Components::<3>::load(tmp_20.create(|dst| {
                                                    view::Components::<3>::load(points)
                                                        .add(view::Components::<3>::load(
                                                            points.wrapping_add(12),
                                                        ))
                                                        .store(dst);
                                                }))
                                                .add(view::Components::<3>::load(
                                                    points.wrapping_add(24),
                                                ))
                                                .store(dst);
                                            }),
                                            3.0f32,
                                        );
                                    })
                                };
                                if add_blood_cloud {
                                    {
                                        let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_23 = std::pin::pin!(Storage::<12>::new(None));
                                        ffi::particle_system_make_particle(
                                            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                                .add(SCENE_GRAPH_PARTICLE_SYSTEM))
                                            .cast::<Ptr>(),
                                            *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                                            tmp_22.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"Data/Particles/bloodcloud.xml"),
                                                );
                                            }),
                                            pos_2,
                                            tmp_23.create(|dst| {
                                                (view::Components::<3>([
                                                    ffi::ranged_random_float(-1.0f32, 1.0f32),
                                                    ffi::ranged_random_float(-1.0f32, 1.0f32),
                                                    ffi::ranged_random_float(-1.0f32, 1.0f32),
                                                ]))
                                                .store(dst);
                                            }),
                                            ffi::graphics_config_blood_color(
                                                ffi::graphics_instance().add(GRAPHICS_CONFIG),
                                            ),
                                        );
                                    }
                                }
                                if add_blood_splat {
                                    {
                                        let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_25 = std::pin::pin!(Storage::<12>::new(None));
                                        ffi::particle_system_make_particle(
                                            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                                .add(SCENE_GRAPH_PARTICLE_SYSTEM))
                                            .cast::<Ptr>(),
                                            *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                                            tmp_24.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"Data/Particles/bloodsplat.xml"),
                                                );
                                            }),
                                            pos_2,
                                            tmp_25.create(|dst| {
                                                (view::Components::<3>([
                                                    ffi::ranged_random_float(-2.0f32, 2.0f32),
                                                    ffi::ranged_random_float(-2.0f32, 2.0f32),
                                                    ffi::ranged_random_float(-2.0f32, 2.0f32),
                                                ]))
                                                .store(dst);
                                            }),
                                            ffi::graphics_config_blood_color(
                                                ffi::graphics_instance().add(GRAPHICS_CONFIG),
                                            ),
                                        );
                                    }
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 4);
                }
            }
        }
        *this
            .add(RIGGED_OBJECT_BLOOD_SURFACE)
            .add(BLOOD_SURFACE_SLEEP_TIME)
            .cast::<f32>() = *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>() + 5.0f32;
    }
}

// UpdateAttachedItem
pub(crate) unsafe extern "C" fn update_attached_item(
    attached_item: Ptr,
    skeleton: Ptr,
    char_scale: f32,
    weapon_offset: Ptr,
    weap_anim_info_map: Ptr,
    weapon_offset_retarget: Ptr,
) {
    unsafe {
        items::held(
            attached_item,
            skeleton,
            weapon_offset,
            Some(items::Animation {
                scale: char_scale,
                tracks: weap_anim_info_map,
                retarget: weapon_offset_retarget,
            }),
        )
    }
}

// UpdateStuckItem
pub(crate) unsafe extern "C" fn update_stuck_item(stuck_item: Ptr, skeleton: Ptr, animated: bool) {
    unsafe { items::embedded(stuck_item, skeleton, animated) }
}

// RiggedObject::UpdateAttachedItems
pub(crate) unsafe extern "C" fn rigged_object_update_attached_items(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this
                .add(RIGGED_OBJECT_ATTACHED_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS);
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
                    let item: Ptr = ffi::list_iterator_star(begin1);
                    {
                        {
                            ffi::update_attached_item(
                                item,
                                this.add(RIGGED_OBJECT_SKELETON),
                                *this.add(RIGGED_OBJECT_MODEL_CHAR_SCALE).cast::<f32>(),
                                this.add(RIGGED_OBJECT_WEAPON_OFFSET),
                                this.add(RIGGED_OBJECT_WEAP_ANIM_INFO_MAP),
                                this.add(RIGGED_OBJECT_WEAPON_OFFSET_RETARGET),
                            );
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        {
            let range1_2: Ptr = this
                .add(RIGGED_OBJECT_STUCK_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::list_begin(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::list_end(dst, range1_2);
            });
            while ffi::std_different(begin1_2, end1_2) {
                {
                    let item_2: Ptr = ffi::list_iterator_star(begin1_2);
                    {
                        ffi::update_stuck_item(
                            item_2,
                            this.add(RIGGED_OBJECT_SKELETON),
                            *this.add(RIGGED_OBJECT_ANIMATED).cast::<bool>(),
                        );
                    }
                }
                ffi::list_iterator_next(begin1_2);
            }
        }
    }
}

// RiggedObject::CutPlane
pub(crate) unsafe extern "C" fn rigged_object_cut_plane(
    this: Ptr,
    normal: Ptr,
    pos: Ptr,
    dir: Ptr,
    type_value: i32,
    depth: i32,
) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        if ffi::graphics_config_blood(ffi::graphics_instance().add(GRAPHICS_CONFIG))
            == (K_NONE as i32)
        {
            return;
        }
        let model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(RIGGED_OBJECT_MODEL_ID).cast::<i32>(),
        );
        let points_storage = std::pin::pin!(Storage::<36>::new(None));
        let points = points_storage.create(|dst| crate::math::values::clear::<9>(dst));
        let mut pos_side: bool = false;
        let mut neg_side: bool = false;
        let mut num_pos_side: i32 = 0i32;
        let mut num_neg_side: i32 = 0i32;
        let mut num_hit: i32 = 0i32;
        let hit_list_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
        let hit_list = hit_list_storage.create(|dst| {
            ffi::init_vector_11(dst);
        });
        if !ffi::online_is_client(online) {
            {
                let mut i: i32 = 0i32;
                let len: i32 = (view::elements::<4>(model.add(MODEL_FACES)).len())
                    .wrapping_div(3i32 as u64) as i32;
                while i < len {
                    {
                        ffi::rigged_object_get_transformed_tri(this, i, points);
                        pos_side = false;
                        neg_side = false;
                        {
                            let range3: Ptr = points;
                            let mut begin3: Ptr = range3;
                            let end3: Ptr = range3.wrapping_offset((3i64 as isize) * 12);
                            while begin3 != end3 {
                                {
                                    let point: Ptr = begin3;
                                    {
                                        if {
                                            let tmp = std::pin::pin!(Storage::<12>::new(None));
                                            view::Components::<3>::load(tmp.create(|dst| {
                                                view::Components::<3>::load(point)
                                                    .sub(view::Components::<3>::load(pos))
                                                    .store(dst);
                                            }))
                                            .dot(view::Components::<3>::load(normal))
                                                < 0.0f32
                                        } {
                                            neg_side = true;
                                        } else {
                                            pos_side = true;
                                        }
                                    }
                                }
                                begin3 = begin3.wrapping_offset((1i32 as isize) * 12);
                            }
                        }
                        if neg_side && pos_side {
                            ffi::vector_push_back_14(hit_list, (&raw mut i).cast::<u8>());
                            num_hit = num_hit.wrapping_add(1i32);
                        } else {
                            if neg_side {
                                num_neg_side = num_neg_side.wrapping_add(1i32);
                            } else {
                                num_pos_side = num_pos_side.wrapping_add(1i32);
                            }
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
        if (num_hit < 10i32) && (depth < 4i32) {
            if num_neg_side > num_pos_side {
                {
                    let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                    ffi::rigged_object_cut_plane(
                        this,
                        normal,
                        tmp_3.create(|dst| {
                            view::Components::<3>::load(pos)
                                .sub(view::Components::<3>::load(tmp_2.create(|dst| {
                                    ffi::star(dst, normal, 0.1_f32);
                                })))
                                .store(dst);
                        }),
                        dir,
                        type_value,
                        depth.wrapping_add(1i32),
                    );
                }
            } else {
                {
                    let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                    ffi::rigged_object_cut_plane(
                        this,
                        normal,
                        tmp_5.create(|dst| {
                            view::Components::<3>::load(pos)
                                .add(view::Components::<3>::load(tmp_4.create(|dst| {
                                    ffi::star(dst, normal, 0.1_f32);
                                })))
                                .store(dst);
                        }),
                        dir,
                        type_value,
                        depth.wrapping_add(1i32),
                    );
                }
            }
        } else {
            {
                let range2: Ptr = hit_list;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    'body_3: {
                        let i_2: i32 = *view::cursor(begin2).cast::<i32>();
                        {
                            ffi::rigged_object_get_transformed_tri(this, i_2, points);
                            if {
                                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_8.create(|dst| {
                                    view::Components::<3>::load(tmp_6.create(|dst| {
                                        view::Components::<3>::load(points.wrapping_add(12))
                                            .sub(view::Components::<3>::load(points))
                                            .store(dst);
                                    }))
                                    .cross(view::Components::<3>::load(tmp_7.create(|dst| {
                                        view::Components::<3>::load(points.wrapping_add(24))
                                            .sub(view::Components::<3>::load(points))
                                            .store(dst);
                                    })))
                                    .store(dst);
                                }))
                                .dot(view::Components::<3>::load(dir))
                                    > 0.0f32
                            } {
                                break 'body_3;
                            }
                            let time_storage = std::pin::pin!(Storage::<12>::new(None));
                            let time = time_storage.zeroed();
                            {
                                let mut j: u32 = 0i32 as u32;
                                while j < (3i32 as u32) {
                                    {
                                        let d_storage = std::pin::pin!(Storage::<12>::new(None));
                                        let d = d_storage.create(|dst| {
                                            view::Components::<3>::load(array_element::<12>(
                                                points,
                                                (j.wrapping_add(1i32 as u32))
                                                    .wrapping_rem(3i32 as u32)
                                                    as isize,
                                            ))
                                            .sub(view::Components::<3>::load(array_element::<12>(
                                                points, j as isize,
                                            )))
                                            .store(dst);
                                        });
                                        let o_storage = std::pin::pin!(Storage::<12>::new(None));
                                        let o = o_storage.create(|dst| {
                                            view::Components::<3>::load(array_element::<12>(
                                                points, j as isize,
                                            ))
                                            .sub(view::Components::<3>::load(pos))
                                            .store(dst);
                                        });
                                        let n: Ptr = normal;
                                        *(array_element::<4>(time, j as isize)).cast::<f32>() =
                                            (((-(*(o.wrapping_offset(
                                                (0i32 as isize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>())
                                                * *(n.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>())
                                                - (*(o.wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * *(n.wrapping_offset(
                                                        (1i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>()))
                                                - (*(o.wrapping_offset(
                                                    (2i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * *(n.wrapping_offset(
                                                        (2i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>()))
                                                / (((*(d.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * *(n.wrapping_offset(
                                                        (0i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>())
                                                    + (*(d.wrapping_offset(
                                                        (1i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>()
                                                        * *(n.wrapping_offset(
                                                            (1i32 as isize).wrapping_mul(4),
                                                        ))
                                                        .cast::<f32>()))
                                                    + (*(d.wrapping_offset(
                                                        (2i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>()
                                                        * *(n.wrapping_offset(
                                                            (2i32 as isize).wrapping_mul(4),
                                                        ))
                                                        .cast::<f32>()));
                                    }
                                    j = j.wrapping_add(1u32);
                                }
                            }
                            let tex_points_storage = std::pin::pin!(Storage::<24>::new(None));
                            let tex_points = tex_points_storage
                                .create(|dst| crate::math::values::clear::<6>(dst));
                            {
                                let mut j_2: u32 = 0i32 as u32;
                                while j_2 < (3i32 as u32) {
                                    {
                                        *((array_element::<8>(tex_points, j_2 as isize))
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>() =
                                            *(view::elements::<4>(model.add(MODEL_TEX_COORDS))
                                                .get(
                                                    ((*(view::elements::<4>(
                                                        model.add(MODEL_FACES),
                                                    )
                                                    .get(
                                                        (i_2.wrapping_mul(3i32) as u32)
                                                            .wrapping_add(j_2)
                                                            as u64,
                                                    ))
                                                    .cast::<u32>())
                                                    .wrapping_mul(2i32 as u32))
                                                    .wrapping_add(0i32 as u32)
                                                        as u64,
                                                ))
                                            .cast::<f32>();
                                        *((array_element::<8>(tex_points, j_2 as isize))
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>() =
                                            *(view::elements::<4>(model.add(MODEL_TEX_COORDS))
                                                .get(
                                                    ((*(view::elements::<4>(
                                                        model.add(MODEL_FACES),
                                                    )
                                                    .get(
                                                        (i_2.wrapping_mul(3i32) as u32)
                                                            .wrapping_add(j_2)
                                                            as u64,
                                                    ))
                                                    .cast::<u32>())
                                                    .wrapping_mul(2i32 as u32))
                                                    .wrapping_add(1i32 as u32)
                                                        as u64,
                                                ))
                                            .cast::<f32>();
                                    }
                                    j_2 = j_2.wrapping_add(1u32);
                                }
                            }
                            let tex_intersect_points_storage =
                                std::pin::pin!(Storage::<16>::new(None));
                            let tex_intersect_points = tex_intersect_points_storage
                                .create(|dst| crate::math::values::clear::<4>(dst));
                            let intersect_points_storage = std::pin::pin!(Storage::<24>::new(None));
                            let intersect_points = intersect_points_storage
                                .create(|dst| crate::math::values::clear::<6>(dst));
                            let mut which_point: i32 = 0i32;
                            {
                                let mut j_3: u32 = 0i32 as u32;
                                'cycle_6: while j_3 < (3i32 as u32) {
                                    {
                                        if (*(array_element::<4>(time, j_3 as isize)).cast::<f32>()
                                            >= 0.0f32)
                                            && (*(array_element::<4>(time, j_3 as isize))
                                                .cast::<f32>()
                                                <= 1.0f32)
                                        {
                                            {
                                                let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_10 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_11 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                view::Components::<2>::load(tmp_11.create(|dst| {
                                                    ffi::mix_2(
                                                        dst,
                                                        tmp_9.create(|dst| {
                                                            copy_bytes(
                                                                array_element::<8>(
                                                                    tex_points,
                                                                    j_3 as isize,
                                                                ),
                                                                dst,
                                                                8,
                                                            );
                                                        }),
                                                        tmp_10.create(|dst| {
                                                            copy_bytes(
                                                                array_element::<8>(
                                                                    tex_points,
                                                                    (j_3.wrapping_add(1i32 as u32))
                                                                        .wrapping_rem(3i32 as u32)
                                                                        as isize,
                                                                ),
                                                                dst,
                                                                8,
                                                            );
                                                        }),
                                                        *(array_element::<4>(time, j_3 as isize))
                                                            .cast::<f32>(),
                                                    );
                                                }))
                                                .store(array_element::<8>(
                                                    tex_intersect_points,
                                                    which_point as isize,
                                                ));
                                            }
                                            {
                                                let tmp_12 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let tmp_13 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let tmp_14 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                view::Components::<3>::load(tmp_14.create(|dst| {
                                                    ffi::mix_3(
                                                        dst,
                                                        tmp_12.create(|dst| {
                                                            copy_bytes(
                                                                array_element::<12>(
                                                                    points,
                                                                    j_3 as isize,
                                                                ),
                                                                dst,
                                                                12,
                                                            );
                                                        }),
                                                        tmp_13.create(|dst| {
                                                            copy_bytes(
                                                                array_element::<12>(
                                                                    points,
                                                                    (j_3.wrapping_add(1i32 as u32))
                                                                        .wrapping_rem(3i32 as u32)
                                                                        as isize,
                                                                ),
                                                                dst,
                                                                12,
                                                            );
                                                        }),
                                                        *(array_element::<4>(time, j_3 as isize))
                                                            .cast::<f32>(),
                                                    );
                                                }))
                                                .store(array_element::<12>(
                                                    intersect_points,
                                                    which_point as isize,
                                                ));
                                            }
                                            which_point = which_point.wrapping_add(1i32);
                                            if which_point > 1i32 {
                                                break 'cycle_6;
                                            }
                                        }
                                    }
                                    j_3 = j_3.wrapping_add(1u32);
                                }
                            }
                            ffi::blood_surface_add_blood_line(
                                this.add(RIGGED_OBJECT_BLOOD_SURFACE),
                                tex_intersect_points,
                                tex_intersect_points.wrapping_add(8),
                            );
                            if (type_value == (LIGHT as i32))
                                || (ffi::ranged_random_float(0.0f32, 1.0f32) < 0.6_f32)
                            {
                                let bleed_point_storage = std::pin::pin!(Storage::<8>::new(None));
                                let bleed_point = {
                                    let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                                    bleed_point_storage.create(|dst| {
                                        ffi::mix_2(
                                            dst,
                                            tmp_15.create(|dst| {
                                                copy_bytes(tex_intersect_points, dst, 8);
                                            }),
                                            tmp_16.create(|dst| {
                                                copy_bytes(
                                                    tex_intersect_points.wrapping_add(8),
                                                    dst,
                                                    8,
                                                );
                                            }),
                                            0.5f32,
                                        );
                                    })
                                };
                                let coords_storage = std::pin::pin!(Storage::<12>::new(None));
                                let coords = coords_storage.create(|dst| {
                                    ffi::bary_coords(
                                        bleed_point,
                                        tex_points,
                                        tex_points.wrapping_add(8),
                                        tex_points.wrapping_add(16),
                                    )
                                    .store(dst);
                                });
                                ffi::blood_surface_create_drip_in_tri(
                                    this.add(RIGGED_OBJECT_BLOOD_SURFACE),
                                    i_2,
                                    coords,
                                    ffi::ranged_random_float(0.1_f32, 1.0f32),
                                    ffi::ranged_random_float(0.0f32, 1.0f32),
                                    true,
                                    BLOOD,
                                );
                            }
                            if (type_value == (HEAVY as i32))
                                || (ffi::ranged_random_float(0.0f32, 1.0f32) < 0.2_f32)
                            {
                                let bleed_point_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let bleed_point_2 = {
                                    let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                                    bleed_point_2_storage.create(|dst| {
                                        ffi::mix_2(
                                            dst,
                                            tmp_17.create(|dst| {
                                                copy_bytes(tex_intersect_points, dst, 8);
                                            }),
                                            tmp_18.create(|dst| {
                                                copy_bytes(
                                                    tex_intersect_points.wrapping_add(8),
                                                    dst,
                                                    8,
                                                );
                                            }),
                                            0.5f32,
                                        );
                                    })
                                };
                                let coords_2_storage = std::pin::pin!(Storage::<12>::new(None));
                                let coords_2 = coords_2_storage.create(|dst| {
                                    ffi::bary_coords(
                                        bleed_point_2,
                                        tex_points,
                                        tex_points.wrapping_add(8),
                                        tex_points.wrapping_add(16),
                                    )
                                    .store(dst);
                                });
                                ffi::blood_surface_create_drip_in_tri(
                                    this.add(RIGGED_OBJECT_BLOOD_SURFACE),
                                    i_2,
                                    coords_2,
                                    ffi::ranged_random_float(0.1_f32, 0.5f32),
                                    ffi::ranged_random_float(0.0f32, 10.0f32),
                                    true,
                                    BLOOD,
                                );
                            }
                            let add_blood_cloud: bool =
                                crate::random::draw().wrapping_rem(10i32) == 0i32;
                            let add_blood_splat: bool = (type_value == (LIGHT as i32))
                                && (crate::random::draw().wrapping_rem(40i32) == 0i32);
                            if add_blood_cloud || add_blood_splat {
                                let pos_2_storage = std::pin::pin!(Storage::<12>::new(None));
                                let pos_2 = {
                                    let tmp_19 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_20 = std::pin::pin!(Storage::<12>::new(None));
                                    pos_2_storage.create(|dst| {
                                        ffi::div(
                                            dst,
                                            tmp_20.create(|dst| {
                                                view::Components::<3>::load(tmp_19.create(|dst| {
                                                    view::Components::<3>::load(points)
                                                        .add(view::Components::<3>::load(
                                                            points.wrapping_add(12),
                                                        ))
                                                        .store(dst);
                                                }))
                                                .add(view::Components::<3>::load(
                                                    points.wrapping_add(24),
                                                ))
                                                .store(dst);
                                            }),
                                            3.0f32,
                                        );
                                    })
                                };
                                if add_blood_cloud {
                                    {
                                        let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_22 = std::pin::pin!(Storage::<12>::new(None));
                                        ffi::particle_system_make_particle(
                                            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                                .add(SCENE_GRAPH_PARTICLE_SYSTEM))
                                            .cast::<Ptr>(),
                                            *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                                            tmp_21.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"Data/Particles/bloodcloud.xml"),
                                                );
                                            }),
                                            pos_2,
                                            tmp_22.create(|dst| {
                                                (view::Components::<3>([
                                                    ffi::ranged_random_float(-1.0f32, 1.0f32),
                                                    ffi::ranged_random_float(-1.0f32, 1.0f32),
                                                    ffi::ranged_random_float(-1.0f32, 1.0f32),
                                                ]))
                                                .store(dst);
                                            }),
                                            ffi::graphics_config_blood_color(
                                                ffi::graphics_instance().add(GRAPHICS_CONFIG),
                                            ),
                                        );
                                    }
                                }
                                if add_blood_splat {
                                    {
                                        let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_24 = std::pin::pin!(Storage::<12>::new(None));
                                        ffi::particle_system_make_particle(
                                            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                                .add(SCENE_GRAPH_PARTICLE_SYSTEM))
                                            .cast::<Ptr>(),
                                            *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                                            tmp_23.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"Data/Particles/bloodsplat.xml"),
                                                );
                                            }),
                                            pos_2,
                                            tmp_24.create(|dst| {
                                                (view::Components::<3>([
                                                    ffi::ranged_random_float(-2.0f32, 2.0f32),
                                                    ffi::ranged_random_float(-2.0f32, 2.0f32),
                                                    ffi::ranged_random_float(-2.0f32, 2.0f32),
                                                ]))
                                                .store(dst);
                                            }),
                                            ffi::graphics_config_blood_color(
                                                ffi::graphics_instance().add(GRAPHICS_CONFIG),
                                            ),
                                        );
                                    }
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 4);
                }
            }
        }
        if ffi::online_is_hosting(online) {
            {
                let tmp_25 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_26 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_27 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_28 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
                ffi::online_send_2(
                    online,
                    *this.add(RIGGED_OBJECT_CHAR_ID).cast::<i32>(),
                    points,
                    tmp_25.create(|dst| {
                        copy_bytes(pos, dst, 12);
                    }),
                    tmp_26.create(|dst| {
                        copy_bytes(normal, dst, 12);
                    }),
                    tmp_27.create(|dst| {
                        copy_bytes(dir, dst, 12);
                    }),
                    type_value,
                    depth,
                    num_hit,
                    tmp_28.create(|dst| {
                        ffi::init_vector_12(dst, hit_list);
                    }),
                );
            }
        }
        *this
            .add(RIGGED_OBJECT_BLOOD_SURFACE)
            .add(BLOOD_SURFACE_SLEEP_TIME)
            .cast::<f32>() = *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>() + 5.0f32;
    }
}

// RiggedObject::Stab
pub(crate) unsafe extern "C" fn rigged_object_stab(
    this: Ptr,
    pos: Ptr,
    dir: Ptr,
    type_value: i32,
    depth: i32,
) {
    unsafe {
        let stab_threshold: f32 =
            ffi::std_pow(0.001_f32, 1.0f32 / (((depth as f32) * 0.3_f32) + 1_f32));
        let model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *this.add(RIGGED_OBJECT_MODEL_ID).cast::<i32>(),
        );
        let points_storage = std::pin::pin!(Storage::<36>::new(None));
        let points = points_storage.create(|dst| crate::math::values::clear::<9>(dst));
        let mut close_enough: bool = false;
        let hit_list_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
        let hit_list = hit_list_storage.create(|dst| {
            ffi::init_vector_11(dst);
        });
        {
            let mut i: i32 = 0i32;
            let len: i32 = (view::elements::<4>(model.add(MODEL_FACES)).len())
                .wrapping_div(3i32 as u64) as i32;
            while i < len {
                {
                    close_enough = false;
                    ffi::rigged_object_get_transformed_tri(this, i, points);
                    {
                        let range2: Ptr = points;
                        let mut begin2: Ptr = range2;
                        let end2: Ptr = range2.wrapping_offset((3i64 as isize) * 12);
                        while begin2 != end2 {
                            {
                                let point: Ptr = begin2;
                                {
                                    {
                                        let tmp = std::pin::pin!(Storage::<12>::new(None));
                                        let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                                        {
                                            let target = point;
                                            view::Components::<3>::load(target)
                                                .sub(view::Components::<3>::load(tmp_2.create(
                                                    |dst| {
                                                        ffi::star(
                                                            dst,
                                                            dir,
                                                            view::Components::<3>::load(dir).dot(
                                                                view::Components::<3>::load(
                                                                    tmp.create(|dst| {
                                                                        view::Components::<3>::load(
                                                                        point,
                                                                    )
                                                                    .sub(
                                                                        view::Components::<3>::load(
                                                                            pos,
                                                                        ),
                                                                    )
                                                                    .store(dst);
                                                                    }),
                                                                ),
                                                            ),
                                                        );
                                                    },
                                                )))
                                                .store(target)
                                        };
                                    }
                                    if view::Components::<3>::load(point)
                                        .sub(view::Components::<3>::load(pos))
                                        .length_squared()
                                        < stab_threshold
                                    {
                                        close_enough = true;
                                    }
                                }
                            }
                            begin2 = begin2.wrapping_offset((1i32 as isize) * 12);
                        }
                    }
                    if close_enough {
                        ffi::vector_push_back_14(hit_list, (&raw mut i).cast::<u8>());
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if (view::elements::<4>(hit_list).len() < (5i32 as u64)) && (depth < 12i32) {
            ffi::rigged_object_stab(this, pos, dir, type_value, depth.wrapping_add(1i32));
            return;
        }
        if ffi::graphics_config_blood(ffi::graphics_instance().add(GRAPHICS_CONFIG))
            == (K_NONE as i32)
        {
            return;
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            ffi::blood_surface_add_decal_to_triangles(
                this.add(RIGGED_OBJECT_BLOOD_SURFACE),
                hit_list,
                crate::view::Components::<3>::load(tmp_3.create(|dst| {
                    copy_bytes(pos, dst, 12);
                })),
                crate::view::Components::<3>::load(tmp_4.create(|dst| {
                    copy_bytes(dir, dst, 12);
                })),
                (depth.wrapping_add(1i32) as f32) * 0.1_f32,
                this.add(RIGGED_OBJECT_STAB_TEXTURE),
            );
        }
        let start_storage = std::pin::pin!(Storage::<12>::new(None));
        let start = {
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            start_storage.create(|dst| {
                view::Components::<3>::load(pos)
                    .sub(view::Components::<3>::load(tmp_5.create(|dst| {
                        ffi::star(dst, dir, 1000.0f32);
                    })))
                    .store(dst);
            })
        };
        let end_storage = std::pin::pin!(Storage::<12>::new(None));
        let end = {
            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
            end_storage.create(|dst| {
                view::Components::<3>::load(pos)
                    .add(view::Components::<3>::load(tmp_6.create(|dst| {
                        ffi::star(dst, dir, 1000.0f32);
                    })))
                    .store(dst);
            })
        };
        let intersect_storage = std::pin::pin!(Storage::<12>::new(None));
        let intersect = intersect_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            let range1: Ptr = hit_list;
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
                    let i_2: i32 = *view::cursor(begin1).cast::<i32>();
                    {
                        ffi::rigged_object_get_transformed_tri(this, i_2, points);
                        if ffi::line_facet(
                            start,
                            end,
                            points,
                            points.wrapping_add(12),
                            points.wrapping_add(24),
                            intersect,
                        ) != 0i32
                        {
                            {
                                let mut j: u32 = 0i32 as u32;
                                while j < (10i32 as u32) {
                                    {
                                        {
                                            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                                            ffi::blood_surface_create_drip_in_tri(
                                                this.add(RIGGED_OBJECT_BLOOD_SURFACE),
                                                i_2,
                                                tmp_7.create(|dst| {
                                                    (view::Components::<3>([
                                                        0.333_f32, 0.333_f32, 0.333_f32,
                                                    ]))
                                                    .store(dst);
                                                }),
                                                ffi::ranged_random_float(0.1_f32, 1.0f32),
                                                ffi::ranged_random_float(0.0f32, 10.0f32),
                                                true,
                                                BLOOD,
                                            );
                                        }
                                    }
                                    j = j.wrapping_add(1u32);
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        {
            let mut i_3: u32 = 0i32 as u32;
            while (i_3 as u64) < view::elements::<4>(hit_list).len() {
                {
                    ffi::rigged_object_get_transformed_tri(
                        this,
                        *(view::elements::<4>(hit_list).get(i_3 as u64)).cast::<i32>(),
                        points,
                    );
                    let pos_2_storage = std::pin::pin!(Storage::<12>::new(None));
                    let pos_2 = {
                        let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                        pos_2_storage.create(|dst| {
                            ffi::div(
                                dst,
                                tmp_9.create(|dst| {
                                    view::Components::<3>::load(tmp_8.create(|dst| {
                                        view::Components::<3>::load(points)
                                            .add(view::Components::<3>::load(
                                                points.wrapping_add(12),
                                            ))
                                            .store(dst);
                                    }))
                                    .add(view::Components::<3>::load(points.wrapping_add(24)))
                                    .store(dst);
                                }),
                                3.0f32,
                            );
                        })
                    };
                    if (crate::random::draw() as u64)
                        .wrapping_rem(view::elements::<4>(hit_list).len())
                        == (0i32 as u64)
                    {
                        {
                            let tmp_10 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::particle_system_make_particle(
                                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_PARTICLE_SYSTEM))
                                .cast::<Ptr>(),
                                *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                                tmp_10.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"Data/Particles/bloodcloud.xml"),
                                    );
                                }),
                                pos_2,
                                tmp_12.create(|dst| {
                                    view::Components::<3>::load(tmp_11.create(|dst| {
                                        (view::Components::<3>([
                                            ffi::ranged_random_float(-1.0f32, 1.0f32),
                                            ffi::ranged_random_float(-1.0f32, 1.0f32),
                                            ffi::ranged_random_float(-1.0f32, 1.0f32),
                                        ]))
                                        .store(dst);
                                    }))
                                    .add(view::Components::<3>::load(dir))
                                    .store(dst);
                                }),
                                ffi::graphics_config_blood_color(
                                    ffi::graphics_instance().add(GRAPHICS_CONFIG),
                                ),
                            );
                        }
                        {
                            let tmp_13 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::particle_system_make_particle(
                                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_PARTICLE_SYSTEM))
                                .cast::<Ptr>(),
                                *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                                tmp_13.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"Data/Particles/bloodcloud.xml"),
                                    );
                                }),
                                pos_2,
                                tmp_15.create(|dst| {
                                    view::Components::<3>::load(tmp_14.create(|dst| {
                                        (view::Components::<3>([
                                            ffi::ranged_random_float(-1.0f32, 1.0f32),
                                            ffi::ranged_random_float(-1.0f32, 1.0f32),
                                            ffi::ranged_random_float(-1.0f32, 1.0f32),
                                        ]))
                                        .store(dst);
                                    }))
                                    .sub(view::Components::<3>::load(dir))
                                    .store(dst);
                                }),
                                ffi::graphics_config_blood_color(
                                    ffi::graphics_instance().add(GRAPHICS_CONFIG),
                                ),
                            );
                        }
                    }
                    if (type_value == (LIGHT as i32))
                        && (crate::random::draw().wrapping_rem(40i32) == 0i32)
                    {
                        {
                            let tmp_16 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_17 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::particle_system_make_particle(
                                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_PARTICLE_SYSTEM))
                                .cast::<Ptr>(),
                                *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                                tmp_16.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"Data/Particles/bloodsplat.xml"),
                                    );
                                }),
                                pos_2,
                                tmp_17.create(|dst| {
                                    (view::Components::<3>([
                                        ffi::ranged_random_float(-2.0f32, 2.0f32),
                                        ffi::ranged_random_float(-2.0f32, 2.0f32),
                                        ffi::ranged_random_float(-2.0f32, 2.0f32),
                                    ]))
                                    .store(dst);
                                }),
                                ffi::graphics_config_blood_color(
                                    ffi::graphics_instance().add(GRAPHICS_CONFIG),
                                ),
                            );
                        }
                    }
                }
                i_3 = i_3.wrapping_add(1u32);
            }
        }
        *this
            .add(RIGGED_OBJECT_BLOOD_SURFACE)
            .add(BLOOD_SURFACE_SLEEP_TIME)
            .cast::<f32>() = *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>() + 5.0f32;
    }
}

// RiggedObject::AddWaterCube
pub(crate) unsafe extern "C" fn rigged_object_add_water_cube(this: Ptr, transform: Ptr) {
    unsafe {
        if ffi::texture_ref_valid(
            this.add(RIGGED_OBJECT_BLOOD_SURFACE)
                .add(BLOOD_SURFACE_BLOOD_TEX),
        ) {
            let _p3409 = crate::graphics::frame_timers::gpu_zone(c"RiggedObject::AddWaterCube");
            ffi::std_swap(
                this.add(RIGGED_OBJECT_BLOOD_SURFACE)
                    .add(BLOOD_SURFACE_BLOOD_TEX),
                this.add(RIGGED_OBJECT_BLOOD_SURFACE)
                    .add(BLOOD_SURFACE_BLOOD_WORK_TEX),
            );
            ffi::blood_surface_start_drawing_to_blood_texture(
                this.add(RIGGED_OBJECT_BLOOD_SURFACE),
            );
            ffi::graphics_set_blend(ffi::graphics_instance(), false);
            {
                let tmp = std::pin::pin!(Storage::<16>::new(None));
                ffi::graphics_set_clear_color(
                    ffi::graphics_instance(),
                    tmp.create(|dst| {
                        (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 0.0f32])).store(dst);
                    }),
                );
            }
            ffi::graphics_clear(ffi::graphics_instance(), true);
            let shaders: Ptr = ffi::shaders_instance();
            let the_shader: i32 = {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_return_program(
                    shaders,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            *this.add(RIGGED_OBJECT_WATER_CUBE).cast::<Ptr>(),
                        );
                    }),
                )
            };
            if the_shader != 1i32.wrapping_neg() {
                ffi::shaders_set_program(shaders, the_shader);
                let fire_decal_matrix_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                let fire_decal_matrix = fire_decal_matrix_storage.create(|dst| {
                    ffi::init_vector_2(dst);
                });
                let water_decal_matrix_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                let water_decal_matrix = water_decal_matrix_storage.create(|dst| {
                    ffi::init_vector_2(dst);
                });
                {
                    let range3: Ptr =
                        (*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_DECAL_OBJECTS);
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
                            let decal_object: Ptr = view::cursor(begin3);
                            {
                                let obj: Ptr = *decal_object.cast::<Ptr>();
                                if *((ffi::asset_ref_get_7(obj.add(DECAL_OBJECT_DECAL_FILE_REF)))
                                    .add(DECAL_FILE_SPECIAL_TYPE))
                                .cast::<i32>()
                                    == 3i32
                                {
                                    ffi::vector_push_back_3(
                                        fire_decal_matrix,
                                        ffi::object_get_transform(obj),
                                    );
                                }
                                if *((ffi::asset_ref_get_7(obj.add(DECAL_OBJECT_DECAL_FILE_REF)))
                                    .add(DECAL_FILE_SPECIAL_TYPE))
                                .cast::<i32>()
                                    == 5i32
                                {
                                    ffi::vector_push_back_3(
                                        water_decal_matrix,
                                        ffi::object_get_transform(obj),
                                    );
                                }
                            }
                        }
                        view::advance_cursor(begin3, 8);
                    }
                }
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_3.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"fire_decal_num"));
                        }),
                        tmp_4.put(view::elements::<64>(fire_decal_matrix).len() as i32),
                    );
                }
                if !(view::elements::<64>(fire_decal_matrix).is_empty()) {
                    {
                        let tmp_5 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_mat4_array(
                            shaders,
                            tmp_5.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"fire_decal_matrix"));
                            }),
                            fire_decal_matrix,
                        );
                    }
                }
                {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_int(
                        shaders,
                        tmp_6.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"water_decal_num"));
                        }),
                        tmp_7.put(view::elements::<64>(water_decal_matrix).len() as i32),
                    );
                }
                if !(view::elements::<64>(water_decal_matrix).is_empty()) {
                    {
                        let tmp_8 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_mat4_array(
                            shaders,
                            tmp_8.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"water_decal_matrix"));
                            }),
                            water_decal_matrix,
                        );
                    }
                }
                {
                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_mat4(
                        shaders,
                        tmp_9.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"transform"));
                        }),
                        ffi::mat4_as_const_float(transform),
                    );
                }
                {
                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_11 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_float(
                        shaders,
                        tmp_10.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"time"));
                        }),
                        tmp_11.put(ffi::timer_get_render_time(ffi::global_game_timer())),
                    );
                }
                ffi::textures_bind_texture_3(
                    ffi::textures_instance(),
                    this.add(RIGGED_OBJECT_BLOOD_SURFACE)
                        .add(BLOOD_SURFACE_BLOOD_WORK_TEX),
                );
                let mut model: Ptr = NULL;
                model = ffi::models_get_model(
                    ffi::models_instance(),
                    *(array_element::<4>(
                        this.add(RIGGED_OBJECT_MODEL_ID),
                        *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>() as isize,
                    ))
                    .cast::<i32>(),
                );
                ffi::rigged_object_draw_model(
                    this,
                    model,
                    *this.add(RIGGED_OBJECT_LOD_LEVEL).cast::<i32>(),
                );
            }
            ffi::blood_surface_end_drawing_to_blood_texture(this.add(RIGGED_OBJECT_BLOOD_SURFACE));
            // Expand blood texels by one pixel to fill in seams
            ffi::std_swap(
                this.add(RIGGED_OBJECT_BLOOD_SURFACE)
                    .add(BLOOD_SURFACE_BLOOD_TEX),
                this.add(RIGGED_OBJECT_BLOOD_SURFACE)
                    .add(BLOOD_SURFACE_BLOOD_WORK_TEX),
            );
            ffi::blood_surface_start_drawing_to_blood_texture(
                this.add(RIGGED_OBJECT_BLOOD_SURFACE),
            );
            ffi::graphics_set_blend(ffi::graphics_instance(), false);
            ffi::graphics_set_blend_func_2(ffi::graphics_instance(), 770i32, 771i32);
            let shader_id: i32 = {
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_return_program(
                    ffi::shaders_instance(),
                    tmp_12.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            *this.add(RIGGED_OBJECT_WATER_CUBE_EXPAND).cast::<Ptr>(),
                        );
                    }),
                )
            };
            ffi::shaders_set_program(ffi::shaders_instance(), shader_id);
            ffi::textures_bind_texture_3(
                ffi::textures_instance(),
                this.add(RIGGED_OBJECT_BLOOD_SURFACE)
                    .add(BLOOD_SURFACE_BLOOD_WORK_TEX),
            );
            {
                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_14 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int(
                    ffi::shaders_instance(),
                    tmp_13.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"tex_width"));
                    }),
                    tmp_14.put(ffi::textures_get_width_2(
                        ffi::textures_instance(),
                        this.add(RIGGED_OBJECT_BLOOD_SURFACE)
                            .add(BLOOD_SURFACE_BLOOD_WORK_TEX),
                    )),
                );
            }
            {
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_16 = std::pin::pin!(Storage::<4>::new(None));
                ffi::shaders_set_uniform_int(
                    ffi::shaders_instance(),
                    tmp_15.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"tex_height"));
                    }),
                    tmp_16.put(ffi::textures_get_height_2(
                        ffi::textures_instance(),
                        this.add(RIGGED_OBJECT_BLOOD_SURFACE)
                            .add(BLOOD_SURFACE_BLOOD_WORK_TEX),
                    )),
                );
            }
            static ONCE_DATA: OnceValue<32> = OnceValue::new(None);
            let data = ONCE_DATA.get(|dst| {
                {
                    zero_bytes(dst, 32);
                    *dst.add(0).cast::<f32>() = 0i32 as f32;
                    *dst.add(4).cast::<f32>() = 0i32 as f32;
                    *dst.add(8).cast::<f32>() = 1_f32;
                    *dst.add(12).cast::<f32>() = 0i32 as f32;
                    *dst.add(16).cast::<f32>() = 1_f32;
                    *dst.add(20).cast::<f32>() = 1_f32;
                    *dst.add(24).cast::<f32>() = 0i32 as f32;
                    *dst.add(28).cast::<f32>() = 1_f32;
                };
            });
            static ONCE_INDEX: OnceValue<24> = OnceValue::new(None);
            let index = ONCE_INDEX.get(|dst| {
                {
                    zero_bytes(dst, 24);
                    *dst.add(0).cast::<u32>() = 0i32 as u32;
                    *dst.add(4).cast::<u32>() = 1i32 as u32;
                    *dst.add(8).cast::<u32>() = 2i32 as u32;
                    *dst.add(12).cast::<u32>() = 0i32 as u32;
                    *dst.add(16).cast::<u32>() = 2i32 as u32;
                    *dst.add(20).cast::<u32>() = 3i32 as u32;
                };
            });
            static ONCE_SQUARE_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
            let square_vbo = ONCE_SQUARE_VBO.get(|dst| {
                ffi::init_vbo_container(dst);
            });
            static ONCE_INDEX_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
            let index_vbo = ONCE_INDEX_VBO.get(|dst| {
                ffi::init_vbo_container(dst);
            });
            if !ffi::vbo_container_valid(square_vbo) {
                ffi::vbo_container_fill(
                    square_vbo,
                    ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                    32u64 as u32,
                    data,
                );
                ffi::vbo_container_fill(
                    index_vbo,
                    ((K_VBO_ELEMENT as i32) | (K_VBO_STATIC as i32)) as i8,
                    24u64 as u32,
                    index,
                );
            }
            // Overgrowth Online (stage 5.0): the square through a VertexLayout (vert_coord
            // only), as BloodSurface's square passes
            static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
            let layout = ONCE_LAYOUT.get(|dst| {
                ffi::init_vertex_layout(dst);
            });
            if ffi::vertex_layout_count(layout) == 0i32 {
                ffi::vertex_layout_add(layout, c_text(c"vert_coord"), 0i32 as u32, 2i32);
            }
            let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
            let vbos = vbos_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<Ptr>() = square_vbo;
                };
            });
            ffi::graphics_begin_vertex_layout_2(
                ffi::graphics_instance(),
                layout,
                shader_id,
                vbos,
                ffi::vbo_container_id(index_vbo),
            );
            ffi::graphics_draw_elements(
                ffi::graphics_instance(),
                4i32 as u32,
                6i32 as u32,
                5125i32 as u32,
                NULL,
            );
            ffi::graphics_end_vertex_layout(ffi::graphics_instance());
            ffi::graphics_reset_vertex_attrib_arrays(ffi::graphics_instance());
            ffi::blood_surface_end_drawing_to_blood_texture(this.add(RIGGED_OBJECT_BLOOD_SURFACE));
            ffi::textures_generate_mipmap(
                ffi::textures_instance(),
                this.add(RIGGED_OBJECT_BLOOD_SURFACE)
                    .add(BLOOD_SURFACE_BLOOD_TEX),
            );
        }
    }
}

// RiggedObject::UpdateCollisionObjects
pub(crate) unsafe extern "C" fn rigged_object_update_collision_objects(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let physics_bone: Ptr = view::cursor(begin1);
                    {
                        let cbo: Ptr = *physics_bone
                            .add(PHYSICS_BONE_COL_BULLET_OBJECT)
                            .cast::<Ptr>();
                        if cbo.is_null() {
                            break 'body_1;
                        }
                        {
                            let tmp = std::pin::pin!(Storage::<64>::new(None));
                            ffi::bullet_object_set_transform(
                                cbo,
                                tmp.create(|dst| {
                                    ffi::bullet_object_get_transform(
                                        dst,
                                        *physics_bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>(),
                                    );
                                }),
                            );
                        }
                        // (Overgrowth Online, perf B4: the "previous" pose too. These are bodies with mass in a
                        // world that never steps, and Bullet grows a moving body's box to take in that pose,
                        // which stayed at the map's origin: every bone's box ran from there to the bone, so
                        // every ray, sweep and contact query against characters tested them all)
                        ffi::bt_collision_object_set_interpolation_world_transform(
                            *cbo.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
                            ffi::bt_collision_object_get_world_transform(
                                *cbo.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
                            ),
                        );
                        ffi::bullet_object_update_transform(cbo);
                    }
                }
                view::advance_cursor(begin1, 112);
            }
        }
        ffi::skeleton_update_collision_world_aabb(this.add(RIGGED_OBJECT_SKELETON));
    }
}

// RiggedObject::AddBloodAtPoint
pub(crate) unsafe extern "C" fn rigged_object_add_blood_at_point(this: Ptr, point: Ptr) {
    unsafe {
        ffi::blood_surface_create_blood_drip_nearest_point_transformed(
            this.add(RIGGED_OBJECT_BLOOD_SURFACE),
            point,
            0.1_f32,
            false,
        );
        *this
            .add(RIGGED_OBJECT_BLOOD_SURFACE)
            .add(BLOOD_SURFACE_SLEEP_TIME)
            .cast::<f32>() = *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>() + 5.0f32;
    }
}

// ASSetBoneInflate
pub(crate) unsafe extern "C" fn as_set_bone_inflate(skeleton: Ptr, which: i32, val: f32) {
    unsafe {
        *((view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES)).get(which as u64))
            .add(PHYSICS_BONE_DISPLAY_SCALE))
        .cast::<f32>() = val;
    }
}

// ASGetParent
pub(crate) unsafe extern "C" fn as_get_parent(skeleton: Ptr, which: i32) -> i32 {
    unsafe {
        *(view::elements::<4>(skeleton.add(SKELETON_PARENTS)).get(which as u64)).cast::<i32>()
    }
}

// ASIKBoneExists
pub(crate) unsafe extern "C" fn asik_bone_exists(skeleton: Ptr, name: Ptr) -> bool {
    unsafe {
        crate::graphics::skeleton::find_chain(skeleton, view::tree::lookup::bytes(name)).is_some()
    }
}

// ASIKBoneStart
pub(crate) unsafe extern "C" fn asik_bone_start(skeleton: Ptr, name: Ptr) -> i32 {
    unsafe {
        *((ffi::flat_hash_map_at_2(skeleton.add(SKELETON_SIMPLE_IK_BONES), name))
            .add(SIMPLE_IK_BONE_BONE_ID))
        .cast::<i32>()
    }
}

// ASIKBoneLength
pub(crate) unsafe extern "C" fn asik_bone_length(skeleton: Ptr, name: Ptr) -> i32 {
    unsafe {
        *((ffi::flat_hash_map_at_2(skeleton.add(SKELETON_SIMPLE_IK_BONES), name))
            .add(SIMPLE_IK_BONE_CHAIN_LENGTH))
        .cast::<i32>()
    }
}

// ASNumBones
pub(crate) unsafe extern "C" fn as_num_bones(skeleton: Ptr) -> i32 {
    unsafe { view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES)).len() as i32 }
}

// ASGetBoneLinearVelocity
pub(crate) unsafe extern "C" fn as_get_bone_linear_velocity(
    skeleton: Ptr,
    which: i32,
) -> view::Components<3> {
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        if (*((view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES)).get(which as u64))
            .add(PHYSICS_BONE_BULLET_OBJECT))
        .cast::<Ptr>())
        .is_null()
        {
            view::Components::<3>::splat(0.)
        } else {
            ffi::bullet_object_get_linear_velocity(
                *((view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES)).get(which as u64))
                    .add(PHYSICS_BONE_BULLET_OBJECT))
                .cast::<Ptr>(),
            )
            .store(output);
            script_result
        }
    }
}

// ASGetBoneTransform
pub(crate) unsafe extern "C" fn as_get_bone_transform(
    output: Ptr,
    skeleton: Ptr,
    which: i32,
) -> Ptr {
    unsafe {
        let return_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let return_mat = return_mat_storage.create(|dst| {
            ffi::bullet_object_get_rotation(
                dst,
                *((view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES)).get(which as u64))
                    .add(PHYSICS_BONE_BULLET_OBJECT))
                .cast::<Ptr>(),
            );
        });
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::mat4_set_translation_part(
                return_mat,
                tmp.create(|dst| {
                    ffi::bullet_object_get_position(
                        *((view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES))
                            .get(which as u64))
                        .add(PHYSICS_BONE_BULLET_OBJECT))
                        .cast::<Ptr>(),
                    )
                    .store(dst);
                }),
            );
        }
        ffi::init_mat4(output, return_mat);
        output
    }
}

// ASSetBoneTransform
pub(crate) unsafe extern "C" fn as_set_bone_transform(skeleton: Ptr, which: i32, transform: Ptr) {
    unsafe {
        ffi::bullet_object_set_transform(
            *((view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES)).get(which as u64))
                .add(PHYSICS_BONE_BULLET_OBJECT))
            .cast::<Ptr>(),
            transform,
        );
    }
}

// ASGetFrameMatrix
pub(crate) unsafe extern "C" fn as_get_frame_matrix(
    output: Ptr,
    rigged_object: Ptr,
    which: i32,
) -> Ptr {
    unsafe {
        ffi::init_bone_transform_3(
            output,
            view::elements::<28>(rigged_object.add(RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES))
                .get(which as u64),
        );
        output
    }
}

// ASSetFrameMatrix
pub(crate) unsafe extern "C" fn as_set_frame_matrix(
    rigged_object: Ptr,
    which: i32,
    transform: Ptr,
) {
    unsafe {
        ffi::bone_transform_assign_2(
            view::elements::<28>(rigged_object.add(RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES))
                .get(which as u64),
            transform,
        );
    }
}

// ASGetPointPos
pub(crate) unsafe extern "C" fn as_get_point_pos(skeleton: Ptr, which: i32) -> view::Components<3> {
    unsafe {
        view::Components::load(
            view::elements::<12>(skeleton.add(SKELETON_POINTS)).get(which as u64),
        )
    }
}

// ASGetBonePoint
pub(crate) unsafe extern "C" fn as_get_bone_point(
    skeleton: Ptr,
    which_bone: i32,
    which_point: i32,
) -> i32 {
    unsafe {
        *(array_element::<4>(
            (view::elements::<24>(skeleton.add(SKELETON_BONES)).get(which_bone as u64))
                .add(BONE_POINTS),
            which_point as isize,
        ))
        .cast::<i32>()
    }
}

// ASAddVelocity
pub(crate) unsafe extern "C" fn as_add_velocity(skeleton: Ptr, vel: Ptr) {
    unsafe {
        {
            let range1: Ptr = skeleton.add(SKELETON_PHYSICS_BONES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let physics_bone: Ptr = view::cursor(begin1);
                    {
                        let bullet_object: Ptr =
                            *physics_bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>();
                        if !bullet_object.is_null() {
                            ffi::bullet_object_add_linear_velocity(bullet_object, vel);
                        }
                    }
                }
                view::advance_cursor(begin1, 112);
            }
        }
    }
}

// GetTransformedBonePoint
pub(crate) unsafe fn get_transformed_bone_point(
    output: Ptr,
    rigged_object: Ptr,
    bone: i32,
    point: i32,
) -> Ptr {
    unsafe {
        let skeleton: Ptr = rigged_object.add(RIGGED_OBJECT_SKELETON);
        let transform_storage = std::pin::pin!(Storage::<28>::new(None));
        let transform = transform_storage.create(|dst| {
            ffi::star_4(
                dst,
                view::elements::<28>(
                    rigged_object.add(RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES),
                )
                .get(bone as u64),
                view::elements::<28>(
                    rigged_object
                        .add(RIGGED_OBJECT_CACHED_SKELETON_INFO)
                        .add(CACHED_SKELETON_INFO_BIND_MATRICES),
                )
                .get(bone as u64),
            );
        });
        let bone_point: Ptr = view::elements::<12>(skeleton.add(SKELETON_POINTS)).get(
            *(array_element::<4>(
                (view::elements::<24>(skeleton.add(SKELETON_BONES)).get(bone as u64))
                    .add(BONE_POINTS),
                point as isize,
            ))
            .cast::<i32>() as u64,
        );
        ffi::star_5(output, transform, bone_point);
        output
    }
}

pub(crate) unsafe extern "C" fn get_transformed_bone_point_script(
    rigged_object: Ptr,
    bone: i32,
    point: i32,
) -> view::Components<3> {
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        get_transformed_bone_point(output, rigged_object, bone, point);
        script_result
    }
}

// ASGetBoneMass
pub(crate) unsafe extern "C" fn as_get_bone_mass(skeleton: Ptr, which_bone: i32) -> f32 {
    unsafe {
        *((view::elements::<24>(skeleton.add(SKELETON_BONES)).get(which_bone as u64))
            .add(BONE_MASS))
        .cast::<f32>()
    }
}

// ASGetModelCenter
pub(crate) unsafe fn as_get_model_center(output: Ptr, rigged_object: Ptr) -> Ptr {
    unsafe {
        let model: Ptr = ffi::models_get_model(
            ffi::models_instance(),
            *rigged_object.add(RIGGED_OBJECT_MODEL_ID).cast::<i32>(),
        );
        copy_bytes(model.add(MODEL_OLD_CENTER), output, 12);
        output
    }
}

pub(crate) unsafe extern "C" fn as_get_model_center_script(
    rigged_object: Ptr,
) -> view::Components<3> {
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        as_get_model_center(output, rigged_object);
        script_result
    }
}

// GetDisplayBoneMatrix
pub(crate) unsafe extern "C" fn get_display_bone_matrix(
    output: Ptr,
    rigged_object: Ptr,
    bone: i32,
) -> Ptr {
    unsafe {
        ffi::init_mat4(
            output,
            view::elements::<64>(rigged_object.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES))
                .get(bone as u64),
        );
        output
    }
}

// SetDisplayBoneMatrix
pub(crate) unsafe extern "C" fn set_display_bone_matrix(
    rigged_object: Ptr,
    bone: i32,
    matrix: Ptr,
) {
    unsafe {
        ffi::mat4_assign(
            view::elements::<64>(rigged_object.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES))
                .get(bone as u64),
            matrix,
        );
    }
}

// ASHasPhysics
pub(crate) unsafe extern "C" fn as_has_physics(skeleton: Ptr, which: i32) -> bool {
    unsafe {
        *((view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES)).get(which as u64))
            .add(PHYSICS_BONE_BULLET_OBJECT))
        .cast::<Ptr>()
            != NULL
    }
}

// ASGetConvexHullPoints
pub(crate) unsafe extern "C" fn as_get_convex_hull_points(skeleton: Ptr, bone: i32) -> Ptr {
    unsafe {
        let points_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let points = points_storage.create(|dst| {
            ffi::init_vector_13(dst);
        });
        let bullet_obj: Ptr = *((view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES))
            .get(bone as u64))
        .add(PHYSICS_BONE_COL_BULLET_OBJECT))
        .cast::<Ptr>();
        if !bullet_obj.is_null() {
            let shape: Ptr = ffi::shared_ptr_get(bullet_obj.add(BULLET_OBJECT_SHAPE));
            if ffi::bt_collision_shape_get_shape_type(shape) == (CONVEX_HULL_SHAPE_PROXYTYPE as i32)
            {
                let convex_hull_shape: Ptr = shape;
                let num_verts: i32 = ffi::bt_convex_hull_shape_get_num_vertices(convex_hull_shape);
                ffi::vector_reserve_3(points, num_verts.wrapping_mul(3i32) as u64);
                {
                    let mut i: i32 = 0i32;
                    while i < num_verts {
                        {
                            let vert_storage = std::pin::pin!(Storage::<16>::new(None));
                            let vert = vert_storage.create(|dst| {
                                ffi::init_bt_vector3(dst);
                            });
                            ffi::bt_convex_hull_shape_get_vertex(convex_hull_shape, i, vert);
                            ffi::vector_push_back_5(points, ffi::bt_vector3_as_float(vert));
                            ffi::vector_push_back_5(
                                points,
                                ffi::bt_vector3_as_float(vert).wrapping_add(4),
                            );
                            ffi::vector_push_back_5(
                                points,
                                ffi::bt_vector3_as_float(vert).wrapping_add(8),
                            );
                        }
                        i = i.wrapping_add(1i32);
                    }
                }
            }
        }
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<float>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        ffi::c_script_array_reserve(array, view::elements::<4>(points).len() as u32);
        {
            let range1: Ptr = points;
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
                    let point: Ptr = view::cursor(begin1);
                    {
                        ffi::c_script_array_insert_last(array, point);
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        array
    }
}

// ASApplyParentRotations
pub(crate) unsafe extern "C" fn as_apply_parent_rotations(
    output: Ptr,
    skeleton: Ptr,
    matrices: Ptr,
    id: i32,
) -> Ptr {
    unsafe {
        let parent_id: i32 =
            *(view::elements::<4>(skeleton.add(SKELETON_PARENTS)).get(id as u64)).cast::<i32>();
        if parent_id == 1i32.wrapping_neg() {
            ffi::init_bone_transform_3(output, ffi::c_script_array_at(matrices, id as u32));
            output
        } else {
            {
                let tmp = std::pin::pin!(Storage::<28>::new(None));
                ffi::star_4(
                    output,
                    tmp.create(|dst| {
                        as_apply_parent_rotations(dst, skeleton, matrices, parent_id);
                    }),
                    ffi::c_script_array_at(matrices, id as u32),
                );
                output
            }
        }
    }
}

// ASRemoveAllLayers
pub(crate) unsafe extern "C" fn as_remove_all_layers(animation_client: Ptr) {
    unsafe {
        ffi::animation_client_remove_all_layers(animation_client);
    }
}

// ASSetFire
pub(crate) unsafe extern "C" fn as_set_fire(rigged_object: Ptr, fire: f32) {
    unsafe {
        ffi::blood_surface_set_fire(rigged_object.add(RIGGED_OBJECT_BLOOD_SURFACE), fire);
    }
}

// ASIgnite
pub(crate) unsafe extern "C" fn as_ignite(rigged_object: Ptr) {
    unsafe {
        ffi::blood_surface_ignite(rigged_object.add(RIGGED_OBJECT_BLOOD_SURFACE));
        *rigged_object
            .add(RIGGED_OBJECT_BLOOD_SURFACE)
            .add(BLOOD_SURFACE_SLEEP_TIME)
            .cast::<f32>() = *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>() + 5.0f32;
    }
}

// ASExtinguish
pub(crate) unsafe extern "C" fn as_extinguish(rigged_object: Ptr) {
    unsafe {
        ffi::blood_surface_extinguish(rigged_object.add(RIGGED_OBJECT_BLOOD_SURFACE));
    }
}

// ASSetWet
pub(crate) unsafe extern "C" fn as_set_wet(rigged_object: Ptr, wet: f32) {
    unsafe {
        ffi::blood_surface_set_wet(rigged_object.add(RIGGED_OBJECT_BLOOD_SURFACE), wet);
    }
}

// DefineRiggedObjectTypePublic
pub(crate) unsafe extern "C" fn define_rigged_object_type_public(ctx: Ptr) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::as_context_type_exists(
                ctx,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"AnimationClient"));
                }),
            )
        } {
            return;
        }
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"AnimationClient"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        HostCall::Method(
            crate::graphics::animationclient::animation_client_get_animation_event_time
                as *const (),
        )
        .method(
            ctx,
            c"AnimationClient",
            c"float GetAnimationEventTime(const string &in event)",
            None,
        );
        HostCall::Method(
            crate::graphics::animationclient::animation_client_get_time_until_event as *const (),
        )
        .method(
            ctx,
            c"AnimationClient",
            c"float GetTimeUntilEvent(const string &in event)",
            None,
        );
        HostCall::Method(
            crate::graphics::animationclient::animation_client_set_callback_string as *const (),
        )
        .method(
            ctx,
            c"AnimationClient",
            c"void SetAnimationCallback(const string &in function)",
            None,
        );
        HostCall::Method(
            crate::graphics::animationclient::animation_client_add_animation_offset as *const (),
        )
        .method(
            ctx,
            c"AnimationClient",
            c"void AddAnimationOffset(const vec3 &in)",
            None,
        );
        HostCall::Method(
            crate::graphics::animationclient::animation_client_add_animation_rot_offset
                as *const (),
        )
        .method(
            ctx,
            c"AnimationClient",
            c"void AddAnimationRotOffset(float radians)",
            None,
        );
        HostCall::Method(crate::graphics::animationclient::animation_client_add_layer as *const ())
            .method(
                ctx,
                c"AnimationClient",
                c"int AddLayer(const string &in anim_path, float transition_speed, int8 flags)",
                None,
            );
        HostCall::Method(crate::graphics::animationclient::script_remove_layer as *const ())
            .method(
                ctx,
                c"AnimationClient",
                c"int RemoveLayer(int id, float transition_speed)",
                None,
            );
        HostCall::Method(
            crate::graphics::animationclient::animation_client_set_blend_coord as *const (),
        )
        .method(
            ctx,
            c"AnimationClient",
            c"void SetBlendCoord(const string &in coord_label, float coord_value)",
            None,
        );
        HostCall::Method(
            crate::graphics::animationclient::animation_client_set_layer_opacity as *const (),
        )
        .method(
            ctx,
            c"AnimationClient",
            c"void SetLayerOpacity(int id, float opacity)",
            None,
        );
        HostCall::Method(
            crate::graphics::animationclient::animation_client_set_speed_mult as *const (),
        )
        .method(ctx, c"AnimationClient", c"void SetSpeedMult(float)", None);
        HostCall::Method(
            crate::graphics::animationclient::animation_client_set_animated_item_id as *const (),
        )
        .method(
            ctx,
            c"AnimationClient",
            c"void SetAnimatedItemID(int index, int id)",
            None,
        );
        HostCall::Method(
            crate::graphics::animationclient::animation_client_set_layer_item_id as *const (),
        )
        .method(
            ctx,
            c"AnimationClient",
            c"void SetLayerItemID(int layer, int index, int id)",
            None,
        );
        HostCall::Method(
            crate::graphics::animationclient::animation_client_get_curr_anim as *const (),
        )
        .method(
            ctx,
            c"AnimationClient",
            c"const string& GetCurrAnim()",
            None,
        );
        HostCall::Method(
            crate::graphics::animationclient::animation_client_get_normalized_anim_time
                as *const (),
        )
        .method(
            ctx,
            c"AnimationClient",
            c"float GetNormalizedAnimTime()",
            None,
        );
        HostCall::Method(
            crate::graphics::animationclient::animation_client_get_animation_speed as *const (),
        )
        .method(ctx, c"AnimationClient", c"float GetAnimationSpeed()", None);
        HostCall::ObjectFirst(crate::objects::riggedobject::as_remove_all_layers as *const ())
            .method(ctx, c"AnimationClient", c"void RemoveAllLayers()", None);
        HostCall::Method(crate::graphics::animationclient::animation_client_reset as *const ())
            .method(ctx, c"AnimationClient", c"void Reset()", None);
        ffi::as_context_docs_close_brace(ctx);
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"Skeleton"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        HostCall::Method(crate::graphics::skeleton::skeleton_get_center_of_mass as *const ())
            .method(ctx, c"Skeleton", c"vec3 GetCenterOfMass()", None);
        HostCall::ObjectFirst(crate::objects::riggedobject::as_set_bone_inflate as *const ())
            .method(
                ctx,
                c"Skeleton",
                c"void SetBoneInflate(int bone_id, float amount)",
                None,
            );
        HostCall::ObjectFirst(crate::objects::riggedobject::as_get_parent as *const ()).method(
            ctx,
            c"Skeleton",
            c"int GetParent(int bone_id)",
            None,
        );
        HostCall::ObjectFirst(crate::objects::riggedobject::asik_bone_exists as *const ()).method(
            ctx,
            c"Skeleton",
            c"bool IKBoneExists(const string& in)",
            None,
        );
        HostCall::ObjectFirst(crate::objects::riggedobject::as_get_bone_mass as *const ()).method(
            ctx,
            c"Skeleton",
            c"float GetBoneMass(int bone_id)",
            None,
        );
        HostCall::ObjectFirst(crate::objects::riggedobject::asik_bone_start as *const ()).method(
            ctx,
            c"Skeleton",
            c"int IKBoneStart(const string& in IK_label)",
            None,
        );
        HostCall::ObjectFirst(crate::objects::riggedobject::asik_bone_length as *const ()).method(
            ctx,
            c"Skeleton",
            c"int IKBoneLength(const string& in IK_label)",
            None,
        );
        HostCall::ObjectFirst(crate::objects::riggedobject::as_num_bones as *const ()).method(
            ctx,
            c"Skeleton",
            c"int NumBones()",
            None,
        );
        HostCall::ObjectFirst(self::as_get_bone_linear_velocity as *const ()).method(
            ctx,
            c"Skeleton",
            c"vec3 GetBoneLinearVelocity(int which)",
            None,
        );
        HostCall::ObjectFirst(self::as_get_bone_transform as *const ()).method(
            ctx,
            c"Skeleton",
            c"mat4 GetBoneTransform(int bone_id)",
            None,
        );
        HostCall::ObjectFirst(crate::objects::riggedobject::as_set_bone_transform as *const ())
            .method(
                ctx,
                c"Skeleton",
                c"void SetBoneTransform(int bone_id, const mat4 &in transform)",
                None,
            );
        HostCall::ObjectFirst(self::as_get_point_pos as *const ()).method(
            ctx,
            c"Skeleton",
            c"vec3 GetPointPos(int bone_id)",
            None,
        );
        HostCall::ObjectFirst(crate::objects::riggedobject::as_get_bone_point as *const ()).method(
            ctx,
            c"Skeleton",
            c"int GetBonePoint(int bone_id, int which_point)",
            None,
        );
        HostCall::ObjectFirst(crate::objects::riggedobject::as_add_velocity as *const ()).method(
            ctx,
            c"Skeleton",
            c"void AddVelocity(const vec3 &in vel)",
            None,
        );
        HostCall::ObjectFirst(crate::objects::riggedobject::as_get_bind_matrix as *const ())
            .method(ctx, c"Skeleton", c"mat4 GetBindMatrix(int bone_id)", None);
        HostCall::ObjectFirst(crate::objects::riggedobject::as_has_physics as *const ()).method(
            ctx,
            c"Skeleton",
            c"bool HasPhysics(int bone_id)",
            None,
        );
        HostCall::ObjectFirst(crate::objects::riggedobject::as_get_convex_hull_points as *const ())
            .method(
                ctx,
                c"Skeleton",
                c"array<float> @GetConvexHullPoints(int bone_id)",
                None,
            );
        HostCall::ObjectFirst(self::as_apply_parent_rotations as *const ()).method(
            ctx,
            c"Skeleton",
            c"BoneTransform ApplyParentRotations(const array<BoneTransform> &in matrices, int id)",
            None,
        );
        ffi::as_context_docs_close_brace(ctx);
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"RiggedObject"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"RiggedObject"),
            c_text(c"bool ik_enabled"),
            RIGGED_OBJECT_IK_ENABLED as i32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"RiggedObject"),
            c_text(c"int anim_update_period"),
            RIGGED_OBJECT_ANIM_UPDATE_PERIOD as i32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"RiggedObject"),
            c_text(c"int curr_anim_update_time"),
            RIGGED_OBJECT_CURR_ANIM_UPDATE_TIME as i32,
        );
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_get_bone_position as *const (),
        )
        .method(
            ctx,
            c"RiggedObject",
            c"vec3 GetBonePosition(int bone)",
            None,
        );
        HostCall::Method(crate::objects::riggedobject::rigged_object_add_water_cube as *const ())
            .method(
                ctx,
                c"RiggedObject",
                c"void AddWaterCube(const mat4 &in transform)",
                None,
            );
        HostCall::ObjectFirst(crate::objects::riggedobject::as_ignite as *const ()).method(
            ctx,
            c"RiggedObject",
            c"void Ignite()",
            None,
        );
        HostCall::ObjectFirst(crate::objects::riggedobject::as_extinguish as *const ()).method(
            ctx,
            c"RiggedObject",
            c"void Extinguish()",
            None,
        );
        HostCall::ObjectFirst(crate::objects::riggedobject::as_set_fire as *const ()).method(
            ctx,
            c"RiggedObject",
            c"void SetFire(float fire)",
            None,
        );
        HostCall::ObjectFirst(crate::objects::riggedobject::as_set_wet as *const ()).method(
            ctx,
            c"RiggedObject",
            c"void SetWet(float wet)",
            None,
        );
        HostCall::ObjectFirst(self::as_get_frame_matrix as *const ()).method(
            ctx,
            c"RiggedObject",
            c"BoneTransform GetFrameMatrix(int which)",
            None,
        );
        HostCall::ObjectFirst(crate::objects::riggedobject::as_set_frame_matrix as *const ())
            .method(
                ctx,
                c"RiggedObject",
                c"void SetFrameMatrix(int which, const BoneTransform &in transform)",
                None,
            );
        HostCall::Method(crate::objects::riggedobject::rigged_object_get_char_scale as *const ())
            .method(ctx, c"RiggedObject", c"float GetCharScale()", None);
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_get_relative_char_scale as *const (),
        )
        .method(ctx, c"RiggedObject", c"float GetRelativeCharScale()", None);
        HostCall::Method(script_draw as *const ()).method(
            ctx,
            c"RiggedObject",
            c"void Draw()",
            None,
        );
        HostCall::Method(crate::objects::riggedobject::rigged_object_cut_plane as *const ()).method(
            ctx,
            c"RiggedObject",
            c"void CutPlane(const vec3 &in normal, const vec3 &in position, const vec3 &in direction, int type, int depth)",
            None,
        );
        HostCall::Method(crate::objects::riggedobject::rigged_object_stab as *const ()).method(
            ctx,
            c"RiggedObject",
            c"void Stab(const vec3 &in position, const vec3 &in direction, int type, int depth)",
            None,
        );
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_set_ragdoll_strength as *const (),
        )
        .method(
            ctx,
            c"RiggedObject",
            c"void SetRagdollStrength(float)",
            None,
        );
        HostCall::Method(crate::objects::riggedobject::rigged_object_refresh_ragdoll as *const ())
            .method(ctx, c"RiggedObject", c"void RefreshRagdoll()", None);
        HostCall::Method(crate::objects::riggedobject::rigged_object_set_damping as *const ())
            .method(ctx, c"RiggedObject", c"void SetRagdollDamping(float)", None);
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_apply_force_to_ragdoll as *const (),
        )
        .method(
            ctx,
            c"RiggedObject",
            c"void ApplyForceToRagdoll(const vec3 &in force, const vec3 &in position)",
            None,
        );
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_apply_force_to_bone as *const (),
        )
        .method(
            ctx,
            c"RiggedObject",
            c"void ApplyForceToBone(const vec3 &in force, const int &in bone)",
            None,
        );
        HostCall::Method(crate::objects::riggedobject::rigged_object_apply_force_line_to_ragdoll as *const ()).method(
            ctx,
            c"RiggedObject",
            c"void ApplyForceLineToRagdoll(const vec3 &in force, const vec3 &in position, const vec3 &in line_direction)",
            None,
        );
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_move_ragdoll_part as *const (),
        )
        .method(
            ctx,
            c"RiggedObject",
            c"void MoveRagdollPart(const string &in, const vec3 &in, float)",
            None,
        );
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_fixed_ragdoll_part as *const (),
        )
        .method(
            ctx,
            c"RiggedObject",
            c"void FixedRagdollPart(int boneID, const vec3 &in)",
            None,
        );
        HostCall::Method(crate::objects::riggedobject::rigged_object_spike_ragdoll_part as *const ()).method(
            ctx,
            c"RiggedObject",
            c"void SpikeRagdollPart(int boneID, const vec3 &start, const vec3 &end, const vec3 &pos)",
            None,
        );
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_clear_bone_constraints as *const (),
        )
        .method(ctx, c"RiggedObject", c"void ClearBoneConstraints()", None);
        HostCall::Method(crate::objects::riggedobject::rigged_object_get_avg_position as *const ())
            .method(ctx, c"RiggedObject", c"vec3 GetAvgPosition()", None);
        HostCall::Method(crate::objects::riggedobject::rigged_object_get_avg_velocity as *const ())
            .method(ctx, c"RiggedObject", c"vec3 GetAvgVelocity()", None);
        HostCall::Method(crate::objects::riggedobject::rigged_object_clean_blood as *const ())
            .method(ctx, c"RiggedObject", c"void CleanBlood()", None);
        HostCall::Method(crate::objects::riggedobject::rigged_object_create_blood_drip as *const ()).method(
            ctx,
            c"RiggedObject",
            c"void CreateBloodDrip(const string &in IK_label, int IK_link, const vec3 &in raycast_direction)",
            None,
        );
        HostCall::Method(crate::objects::riggedobject::rigged_object_create_blood_drip_at_bone as *const ()).method(
            ctx,
            c"RiggedObject",
            c"void CreateBloodDripAtBone(int bone_id, int IK_link, const vec3 &in raycast_direction)",
            None,
        );
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_get_avg_angular_velocity as *const (),
        )
        .method(ctx, c"RiggedObject", c"vec3 GetAvgAngularVelocity()", None);
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_get_ik_target_position as *const (),
        )
        .method(
            ctx,
            c"RiggedObject",
            c"vec3 GetIKTargetPosition(const string &in IK_label)",
            None,
        );
        HostCall::Method(crate::objects::riggedobject::rigged_object_get_ik_weight as *const ())
            .method(
                ctx,
                c"RiggedObject",
                c"float GetIKWeight(const string &in IK_label)",
                None,
            );
        HostCall::ObjectFirst(crate::objects::riggedobject::get_ik_transform as *const ()).method(
            ctx,
            c"RiggedObject",
            c"BoneTransform GetIKTransform(const string &in IK_label)",
            None,
        );
        HostCall::ObjectFirst(
            crate::objects::riggedobject::get_unmodified_ik_transform as *const (),
        )
        .method(
            ctx,
            c"RiggedObject",
            c"mat4 GetUnmodifiedIKTransform(const string &in IK_label)",
            None,
        );
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_get_ik_target_transform as *const (),
        )
        .method(
            ctx,
            c"RiggedObject",
            c"mat4 GetIKTargetTransform(const string &in IK_label)",
            None,
        );
        HostCall::Method(crate::objects::riggedobject::rigged_object_set_mt_target_weight as *const ()).method(
            ctx,
            c"RiggedObject",
            c"void SetMorphTargetWeight(const string &in morph_label, float weight, float weight_weight)",
            None,
        );
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_get_status_key_value as *const (),
        )
        .method(
            ctx,
            c"RiggedObject",
            c"float GetStatusKeyValue(const string &in status_key_label)",
            None,
        );
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_get_ik_target_anim_position as *const (),
        )
        .method(
            ctx,
            c"RiggedObject",
            c"vec3 GetIKTargetAnimPosition(const string &in IK_label)",
            None,
        );
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_get_avg_ik_chain_transform as *const (),
        )
        .method(
            ctx,
            c"RiggedObject",
            c"mat4 GetAvgIKChainTransform(const string &in IK_label)",
            None,
        );
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_get_ik_chain_transform as *const (),
        )
        .method(
            ctx,
            c"RiggedObject",
            c"mat4 GetIKChainTransform(const string &in IK_label, int IK_link)",
            None,
        );
        HostCall::Method(crate::objects::riggedobject::rigged_object_get_ik_chain_pos as *const ())
            .method(
                ctx,
                c"RiggedObject",
                c"vec3 GetIKChainPos(const string &in IK_label, int IK_link)",
                None,
            );
        HostCall::Method(crate::objects::riggedobject::rigged_object_disable_sleep as *const ())
            .method(ctx, c"RiggedObject", c"void DisableSleep()", None);
        HostCall::Method(crate::objects::riggedobject::rigged_object_enable_sleep as *const ())
            .method(ctx, c"RiggedObject", c"void EnableSleep()", None);
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_get_avg_ik_chain_pos as *const (),
        )
        .method(
            ctx,
            c"RiggedObject",
            c"vec3 GetAvgIKChainPos(const string &in IK_label)",
            None,
        );
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_set_anim_update_period as *const (),
        )
        .method(
            ctx,
            c"RiggedObject",
            c"void SetAnimUpdatePeriod(int steps)",
            Some(c"Animation is updated every N engine time steps"),
        );
        HostCall::Method(crate::objects::riggedobject::rigged_object_sheathe_item as *const ())
            .method(
                ctx,
                c"RiggedObject",
                c"void SheatheItem(int item_id, bool on_right)",
                None,
            );
        HostCall::Method(crate::objects::riggedobject::rigged_object_un_sheathe_item as *const ())
            .method(
                ctx,
                c"RiggedObject",
                c"void UnSheatheItem(int item_id, bool on_right)",
                None,
            );
        HostCall::Method(crate::objects::riggedobject::rigged_object_un_stick_item as *const ())
            .method(ctx, c"RiggedObject", c"void UnStickItem(int item_id)", None);
        HostCall::Method(
            crate::objects::riggedobject::rigged_object_set_primary_weapon_id as *const (),
        )
        .method(
            ctx,
            c"RiggedObject",
            c"void SetPrimaryWeaponID(int item_id)",
            None,
        );
        HostCall::ObjectFirst(self::as_get_model_center_script as *const ()).method(
            ctx,
            c"RiggedObject",
            c"vec3 GetModelCenter()",
            None,
        );
        HostCall::ObjectFirst(crate::objects::riggedobject::rotate_bone_to_match_vec as *const ())
            .method(
                ctx,
                c"RiggedObject",
                c"void RotateBoneToMatchVec(const vec3 &in a, const vec3 &in b, int bone)",
                None,
            );
        HostCall::ObjectFirst(crate::objects::riggedobject::rotate_bones_to_match_vec as *const ()).method(
            ctx,
            c"RiggedObject",
            c"void RotateBonesToMatchVec(const vec3 &in a, const vec3 &in c, int bone, int bone2, float weight)",
            None,
        );
        HostCall::ObjectFirst(crate::objects::riggedobject::transform_all_frame_mats as *const ())
            .method(
                ctx,
                c"RiggedObject",
                c"void TransformAllFrameMats(const BoneTransform &in transform)",
                None,
            );
        HostCall::ObjectFirst(self::get_frame_center_of_mass as *const ()).method(
            ctx,
            c"RiggedObject",
            c"vec3 GetFrameCenterOfMass()",
            None,
        );
        HostCall::ObjectFirst(self::get_transformed_bone_point_script as *const ()).method(
            ctx,
            c"RiggedObject",
            c"vec3 GetTransformedBonePoint(int bone, int point)",
            None,
        );
        HostCall::ObjectFirst(self::get_display_bone_matrix as *const ()).method(
            ctx,
            c"RiggedObject",
            c"mat4 GetDisplayBoneMatrix(int bone)",
            None,
        );
        HostCall::ObjectFirst(crate::objects::riggedobject::set_display_bone_matrix as *const ())
            .method(
                ctx,
                c"RiggedObject",
                c"void SetDisplayBoneMatrix(int bone, const mat4 &in transform)",
                None,
            );
        HostCall::Method(crate::objects::riggedobject::rigged_object_skeleton as *const ()).method(
            ctx,
            c"RiggedObject",
            c"Skeleton &skeleton()",
            None,
        );
        HostCall::Method(crate::objects::riggedobject::rigged_object_get_anim_client as *const ())
            .method(
                ctx,
                c"RiggedObject",
                c"AnimationClient &anim_client()",
                None,
            );
        ffi::as_context_docs_close_brace(ctx);
    }
}

// RiggedObject::GetAnimClient
pub(crate) unsafe extern "C" fn rigged_object_get_anim_client(this: Ptr) -> Ptr {
    unsafe { this.add(RIGGED_OBJECT_ANIM_CLIENT) }
}

// RiggedObject::AppearanceObjectPath
pub(crate) unsafe extern "C" fn rigged_object_appearance_object_path(this: Ptr) -> Ptr {
    unsafe { (ffi::asset_ref_get(this.add(RIGGED_OBJECT_OFC))).add(ASSET_PATH) }
}

// RiggedObject::SaveSimplificationCache
pub(crate) unsafe extern "C" fn rigged_object_save_simplification_cache(
    this: Ptr,
    path: Ptr,
    rig_checksum: u16,
) {
    unsafe {
        let mut file: Ptr = NULL;
        let found_path_storage = std::pin::pin!(Storage::<4108>::new(None));
        let found_path = found_path_storage.create(|dst| {
            ffi::find_file_path_2(dst, view::characters(path).first, K_ANY_PATH as i32, false);
        });
        if ffi::path_is_valid(found_path) {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                file = ffi::my_fopen(
                    view::characters(tmp_4.create(|dst| {
                        ffi::std_add(
                            dst,
                            tmp_3.create(|dst| {
                                ffi::std_add_2(
                                    dst,
                                    view::characters(tmp_2.create(|dst| {
                                        ffi::get_write_path(
                                            dst,
                                            tmp.create(|dst| {
                                                ffi::path_get_modsource(dst, found_path);
                                            }),
                                        );
                                    }))
                                    .first,
                                    path,
                                );
                            }),
                            c_text(c".lod_cache"),
                        );
                    }))
                    .first,
                    c_text(c"wb"),
                );
            }
        } else {
            {
                crate::logging::Line::new(WARNING, b"__", b"ragdoll.cpp", 3801)
                    .bytes(b"Couldn't find path to \x22")
                    .text(path)
                    .bytes(b"\x22 when saving simplification cache. This might result in a mod writing to the wrong directory")
                    .newline();
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                file = ffi::my_fopen(
                    view::characters(tmp_8.create(|dst| {
                        ffi::std_add(
                            dst,
                            tmp_7.create(|dst| {
                                ffi::std_add_2(
                                    dst,
                                    view::characters(tmp_6.create(|dst| {
                                        ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                                    }))
                                    .first,
                                    path,
                                );
                            }),
                            c_text(c".lod_cache"),
                        );
                    }))
                    .first,
                    c_text(c"wb"),
                );
            }
        }
        if file.is_null() {
            return;
        }
        let mut checksum: u16 = (rig_checksum as i32).wrapping_add(
            *((ffi::models_get_model(
                ffi::models_instance(),
                *this.add(RIGGED_OBJECT_MODEL_ID).cast::<i32>(),
            ))
            .add(MODEL_CHECKSUM))
            .cast::<u16>() as i32,
        ) as u16;
        {
            let range1: Ptr = this.add(RIGGED_OBJECT_MORPH_TARGETS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<496>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<496>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let morph_target: Ptr = view::cursor(begin1);
                    {
                        checksum = (checksum as i32).wrapping_add(
                            *morph_target.add(MORPH_TARGET_CHECKSUM).cast::<u16>() as i32,
                        ) as u16;
                    }
                }
                view::advance_cursor(begin1, 496);
            }
        }
        ffi::fwrite(
            {
                static CONSTANT: i32 = 11i32;
                (&raw const CONSTANT).cast_mut().cast::<u8>()
            },
            4u64,
            1i32 as u64,
            file,
        );
        ffi::fwrite((&raw mut checksum).cast::<u8>(), 2u64, 1i32 as u64, file);
        {
            let mut i: u32 = 1i32 as u32;
            while i < (4i32 as u32) {
                {
                    let model: Ptr = ffi::models_get_model(
                        ffi::models_instance(),
                        *(array_element::<4>(this.add(RIGGED_OBJECT_MODEL_ID), i as isize))
                            .cast::<i32>(),
                    );
                    let mut model_num_verts: i32 =
                        (view::elements::<4>(model.add(MODEL_VERTICES)).len())
                            .wrapping_div(3i32 as u64) as i32;
                    ffi::fwrite(
                        (&raw mut model_num_verts).cast::<u8>(),
                        4u64,
                        1i32 as u64,
                        file,
                    );
                    ffi::fwrite(
                        view::elements::<4>(model.add(MODEL_VERTICES)).get(0i32 as u64),
                        4u64,
                        model_num_verts.wrapping_mul(3i32) as u64,
                        file,
                    );
                    ffi::fwrite(
                        view::elements::<16>(model.add(MODEL_BONE_WEIGHTS)).get(0i32 as u64),
                        16u64,
                        model_num_verts as u64,
                        file,
                    );
                    ffi::fwrite(
                        view::elements::<16>(model.add(MODEL_BONE_IDS)).get(0i32 as u64),
                        16u64,
                        model_num_verts as u64,
                        file,
                    );
                    ffi::fwrite(
                        view::elements::<4>(model.add(MODEL_TEX_COORDS)).get(0i32 as u64),
                        4u64,
                        model_num_verts.wrapping_mul(2i32) as u64,
                        file,
                    );
                    let mut num_faces: i32 = (view::elements::<4>(model.add(MODEL_FACES)).len())
                        .wrapping_div(3i32 as u64)
                        as i32;
                    ffi::fwrite((&raw mut num_faces).cast::<u8>(), 4u64, 1i32 as u64, file);
                    ffi::fwrite(
                        view::elements::<4>(model.add(MODEL_FACES)).get(0i32 as u64),
                        4u64,
                        view::elements::<4>(model.add(MODEL_FACES)).len(),
                        file,
                    );
                }
                i = i.wrapping_add(1u32);
            }
        }
        {
            let mut num_morphs: i32 =
                view::elements::<496>(this.add(RIGGED_OBJECT_MORPH_TARGETS)).len() as i32;
            ffi::fwrite((&raw mut num_morphs).cast::<u8>(), 4u64, 1i32 as u64, file);
        }
        let queue_storage = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_queue)));
        let queue = queue_storage.create(|dst| {
            ffi::init_queue(dst);
        });
        {
            let range1_2: Ptr = this.add(RIGGED_OBJECT_MORPH_TARGETS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<496>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<496>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let morph_target_2: Ptr = view::cursor(begin1_2);
                    {
                        {
                            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::queue_push(queue, tmp_9.put(morph_target_2));
                        }
                    }
                }
                view::advance_cursor(begin1_2, 496);
            }
        }
        while !ffi::queue_empty(queue) {
            let morph: Ptr = *ffi::queue_front(queue).cast::<Ptr>();
            ffi::queue_pop(queue);
            {
                let range2: Ptr = morph.add(MORPH_TARGET_MORPH_TARGETS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<496>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<496>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let morph_target_3: Ptr = view::cursor(begin2);
                        {
                            {
                                let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::queue_push(queue, tmp_10.put(morph_target_3));
                            }
                        }
                    }
                    view::advance_cursor(begin2, 496);
                }
            }
            {
                let mut i_2: u32 = 1i32 as u32;
                while i_2 < (4i32 as u32) {
                    {
                        let model_2: Ptr = ffi::models_get_model(
                            ffi::models_instance(),
                            *(array_element::<4>(morph.add(MORPH_TARGET_MODEL_ID), i_2 as isize))
                                .cast::<i32>(),
                        );
                        let model_num_verts_2: i32 =
                            (view::elements::<4>(model_2.add(MODEL_VERTICES)).len())
                                .wrapping_div(3i32 as u64) as i32;
                        ffi::fwrite(
                            view::elements::<4>(model_2.add(MODEL_VERTICES)).get(0i32 as u64),
                            4u64,
                            model_num_verts_2.wrapping_mul(3i32) as u64,
                            file,
                        );
                        ffi::fwrite(
                            view::elements::<4>(model_2.add(MODEL_TEX_COORDS)).get(0i32 as u64),
                            4u64,
                            model_num_verts_2.wrapping_mul(2i32) as u64,
                            file,
                        );
                        let vm: Ptr = array_element::<24>(
                            morph.add(MORPH_TARGET_VERTS_MODIFIED),
                            i_2 as isize,
                        );
                        ffi::fwrite(
                            view::elements::<1>(vm).get(0i32 as u64),
                            1u64,
                            model_num_verts_2 as u64,
                            file,
                        );
                        let mut mv_size: i32 = view::elements::<4>(array_element::<24>(
                            morph.add(MORPH_TARGET_MODIFIED_VERTS),
                            i_2 as isize,
                        ))
                        .len() as i32;
                        ffi::fwrite((&raw mut mv_size).cast::<u8>(), 4u64, 1i32 as u64, file);
                        if mv_size != 0i32 {
                            let mv: Ptr = array_element::<24>(
                                morph.add(MORPH_TARGET_MODIFIED_VERTS),
                                i_2 as isize,
                            );
                            ffi::fwrite(
                                view::elements::<4>(mv).get(0i32 as u64),
                                4u64,
                                mv_size as u64,
                                file,
                            );
                        }
                        let tcm: Ptr =
                            array_element::<24>(morph.add(MORPH_TARGET_TC_MODIFIED), i_2 as isize);
                        ffi::fwrite(
                            view::elements::<1>(tcm).get(0i32 as u64),
                            1u64,
                            model_num_verts_2 as u64,
                            file,
                        );
                        let mut mtc_size: i32 = view::elements::<4>(array_element::<24>(
                            morph.add(MORPH_TARGET_MODIFIED_TC),
                            i_2 as isize,
                        ))
                        .len() as i32;
                        ffi::fwrite((&raw mut mtc_size).cast::<u8>(), 4u64, 1i32 as u64, file);
                        if mtc_size != 0i32 {
                            let mtc: Ptr = array_element::<24>(
                                morph.add(MORPH_TARGET_MODIFIED_TC),
                                i_2 as isize,
                            );
                            ffi::fwrite(
                                view::elements::<4>(mtc).get(0i32 as u64),
                                4u64,
                                mtc_size as u64,
                                file,
                            );
                        }
                    }
                    i_2 = i_2.wrapping_add(1u32);
                }
            }
        }
        ffi::fclose(file);
    }
}

// RiggedObject::LoadSimplificationCache
pub(crate) unsafe extern "C" fn rigged_object_load_simplification_cache(
    this: Ptr,
    path: Ptr,
    rig_checksum: u16,
) -> bool {
    unsafe {
        let lod_cache_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let lod_cache_path = lod_cache_path_storage.zeroed();
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::find_file_path_3(
                view::characters(tmp.create(|dst| {
                    ffi::std_add_3(dst, path, c_text(c".lod_cache"));
                }))
                .first,
                lod_cache_path,
                2048i32,
                K_ANY_PATH as i32,
                false,
            ) == 1i32.wrapping_neg()
        } {
            return false;
        }
        let file: Ptr = ffi::my_fopen(lod_cache_path, c_text(c"rb"));
        if file.is_null() {
            return false;
        }
        let mut vers: i32 = 0i32;
        let input_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_unique_ptr)));
        let _input = {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            input_storage.create(|dst| {
                ffi::init_unique_ptr(dst, file, tmp_2.put(libc::fclose as *const () as Ptr));
            })
        };
        if (ffi::fread((&raw mut vers).cast::<u8>(), 4u64, 1i32 as u64, file) != (1i32 as u64))
            || (vers != 11i32)
        {
            return false;
        }
        let mut checksum: u16 = (rig_checksum as i32).wrapping_add(
            *((ffi::models_get_model(
                ffi::models_instance(),
                *this.add(RIGGED_OBJECT_MODEL_ID).cast::<i32>(),
            ))
            .add(MODEL_CHECKSUM))
            .cast::<u16>() as i32,
        ) as u16;
        {
            let range1: Ptr = this.add(RIGGED_OBJECT_MORPH_TARGETS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<496>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<496>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let morph_target: Ptr = view::cursor(begin1);
                    {
                        checksum = (checksum as i32).wrapping_add(
                            *morph_target.add(MORPH_TARGET_CHECKSUM).cast::<u16>() as i32,
                        ) as u16;
                    }
                }
                view::advance_cursor(begin1, 496);
            }
        }
        let mut file_checksum: u16 = 0u16;
        if (ffi::fread(
            (&raw mut file_checksum).cast::<u8>(),
            2u64,
            1i32 as u64,
            file,
        ) != (1i32 as u64))
            || ((file_checksum as i32) != (checksum as i32))
        {
            return false;
        }
        {
            let mut i: u32 = 1i32 as u32;
            while i < (4i32 as u32) {
                {
                    *(array_element::<4>(this.add(RIGGED_OBJECT_MODEL_ID), i as isize))
                        .cast::<i32>() = ffi::models_add_model(ffi::models_instance());
                    let model: Ptr = ffi::models_get_model(
                        ffi::models_instance(),
                        *(array_element::<4>(this.add(RIGGED_OBJECT_MODEL_ID), i as isize))
                            .cast::<i32>(),
                    );
                    let mut model_num_verts: i32 = 0i32;
                    ffi::fread(
                        (&raw mut model_num_verts).cast::<u8>(),
                        4u64,
                        1i32 as u64,
                        file,
                    );
                    ffi::vector_resize_9(
                        model.add(MODEL_VERTICES),
                        model_num_verts.wrapping_mul(3i32) as u64,
                    );
                    ffi::vector_resize_14(model.add(MODEL_BONE_WEIGHTS), model_num_verts as u64);
                    ffi::vector_resize_14(model.add(MODEL_BONE_IDS), model_num_verts as u64);
                    ffi::vector_resize_9(
                        model.add(MODEL_TEX_COORDS),
                        model_num_verts.wrapping_mul(2i32) as u64,
                    );
                    ffi::vector_resize_8(
                        model.add(MODEL_TEX_TRANSFORM_VEC),
                        model_num_verts as u64,
                    );
                    ffi::vector_resize_6(
                        model.add(MODEL_MORPH_TRANSFORM_VEC),
                        model_num_verts as u64,
                    );
                    ffi::fread(
                        view::elements::<4>(model.add(MODEL_VERTICES)).get(0i32 as u64),
                        4u64,
                        model_num_verts.wrapping_mul(3i32) as u64,
                        file,
                    );
                    ffi::fread(
                        view::elements::<16>(model.add(MODEL_BONE_WEIGHTS)).get(0i32 as u64),
                        16u64,
                        model_num_verts as u64,
                        file,
                    );
                    ffi::fread(
                        view::elements::<16>(model.add(MODEL_BONE_IDS)).get(0i32 as u64),
                        16u64,
                        model_num_verts as u64,
                        file,
                    );
                    ffi::fread(
                        view::elements::<4>(model.add(MODEL_TEX_COORDS)).get(0i32 as u64),
                        4u64,
                        model_num_verts.wrapping_mul(2i32) as u64,
                        file,
                    );
                    let mut num_faces: i32 = 0i32;
                    ffi::fread((&raw mut num_faces).cast::<u8>(), 4u64, 1i32 as u64, file);
                    ffi::vector_resize_15(
                        model.add(MODEL_FACES),
                        num_faces.wrapping_mul(3i32) as u64,
                    );
                    ffi::fread(
                        view::elements::<4>(model.add(MODEL_FACES)).get(0i32 as u64),
                        4u64,
                        num_faces.wrapping_mul(3i32) as u64,
                        file,
                    );
                }
                i = i.wrapping_add(1u32);
            }
        }
        {
            let mut num_morphs: i32 = 0i32;
            ffi::fread((&raw mut num_morphs).cast::<u8>(), 4u64, 1i32 as u64, file);
            if num_morphs
                != (view::elements::<496>(this.add(RIGGED_OBJECT_MORPH_TARGETS)).len() as i32)
            {
                return false;
            }
        }
        let queue_storage = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_queue)));
        let queue = queue_storage.create(|dst| {
            ffi::init_queue(dst);
        });
        {
            let range1_2: Ptr = this.add(RIGGED_OBJECT_MORPH_TARGETS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<496>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<496>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let morph_target_2: Ptr = view::cursor(begin1_2);
                    {
                        {
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::queue_push(queue, tmp_3.put(morph_target_2));
                        }
                    }
                }
                view::advance_cursor(begin1_2, 496);
            }
        }
        while !ffi::queue_empty(queue) {
            let morph: Ptr = *ffi::queue_front(queue).cast::<Ptr>();
            ffi::queue_pop(queue);
            {
                let range2: Ptr = morph.add(MORPH_TARGET_MORPH_TARGETS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<496>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<496>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let morph_target_3: Ptr = view::cursor(begin2);
                        {
                            {
                                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::queue_push(queue, tmp_4.put(morph_target_3));
                            }
                        }
                    }
                    view::advance_cursor(begin2, 496);
                }
            }
            {
                let mut i_2: u32 = 1i32 as u32;
                while i_2 < (4i32 as u32) {
                    {
                        *(array_element::<4>(morph.add(MORPH_TARGET_MODEL_ID), i_2 as isize))
                            .cast::<i32>() = ffi::models_add_model(ffi::models_instance());
                        *(array_element::<1>(morph.add(MORPH_TARGET_MODEL_COPY), i_2 as isize))
                            .cast::<bool>() = true;
                        let base_model: Ptr = ffi::models_get_model(
                            ffi::models_instance(),
                            *(array_element::<4>(this.add(RIGGED_OBJECT_MODEL_ID), i_2 as isize))
                                .cast::<i32>(),
                        );
                        let model_2: Ptr = ffi::models_get_model(
                            ffi::models_instance(),
                            *(array_element::<4>(morph.add(MORPH_TARGET_MODEL_ID), i_2 as isize))
                                .cast::<i32>(),
                        );
                        let model_num_verts_2: i32 =
                            (view::elements::<4>(base_model.add(MODEL_VERTICES)).len())
                                .wrapping_div(3i32 as u64) as i32;
                        let base_model_num_verts: i32 =
                            (view::elements::<4>(base_model.add(MODEL_VERTICES)).len())
                                .wrapping_div(3i32 as u64) as i32;
                        ffi::vector_resize_9(
                            model_2.add(MODEL_VERTICES),
                            base_model_num_verts.wrapping_mul(3i32) as u64,
                        );
                        ffi::vector_resize_9(
                            model_2.add(MODEL_TEX_COORDS),
                            base_model_num_verts.wrapping_mul(2i32) as u64,
                        );
                        ffi::vector_resize_16(
                            array_element::<24>(
                                morph.add(MORPH_TARGET_VERTS_MODIFIED),
                                i_2 as isize,
                            ),
                            base_model_num_verts as u64,
                        );
                        ffi::vector_resize_16(
                            array_element::<24>(morph.add(MORPH_TARGET_TC_MODIFIED), i_2 as isize),
                            base_model_num_verts as u64,
                        );
                        ffi::fread(
                            view::elements::<4>(model_2.add(MODEL_VERTICES)).get(0i32 as u64),
                            4u64,
                            model_num_verts_2.wrapping_mul(3i32) as u64,
                            file,
                        );
                        ffi::fread(
                            view::elements::<4>(model_2.add(MODEL_TEX_COORDS)).get(0i32 as u64),
                            4u64,
                            model_num_verts_2.wrapping_mul(2i32) as u64,
                            file,
                        );
                        let vm: Ptr = array_element::<24>(
                            morph.add(MORPH_TARGET_VERTS_MODIFIED),
                            i_2 as isize,
                        );
                        ffi::fread(
                            view::elements::<1>(vm).get(0i32 as u64),
                            1u64,
                            model_num_verts_2 as u64,
                            file,
                        );
                        let mut mv_size: i32 = 0i32;
                        ffi::fread((&raw mut mv_size).cast::<u8>(), 4u64, 1i32 as u64, file);
                        ffi::vector_resize_3(
                            array_element::<24>(
                                morph.add(MORPH_TARGET_MODIFIED_VERTS),
                                i_2 as isize,
                            ),
                            mv_size as u64,
                        );
                        let mv: Ptr = array_element::<24>(
                            morph.add(MORPH_TARGET_MODIFIED_VERTS),
                            i_2 as isize,
                        );
                        if mv_size != 0i32 {
                            ffi::fread(
                                view::elements::<4>(mv).get(0i32 as u64),
                                4u64,
                                mv_size as u64,
                                file,
                            );
                        }
                        let tcm: Ptr =
                            array_element::<24>(morph.add(MORPH_TARGET_TC_MODIFIED), i_2 as isize);
                        ffi::fread(
                            view::elements::<1>(tcm).get(0i32 as u64),
                            1u64,
                            model_num_verts_2 as u64,
                            file,
                        );
                        let mut mtc_size: i32 = 0i32;
                        ffi::fread((&raw mut mtc_size).cast::<u8>(), 4u64, 1i32 as u64, file);
                        ffi::vector_resize_3(
                            array_element::<24>(morph.add(MORPH_TARGET_MODIFIED_TC), i_2 as isize),
                            mtc_size as u64,
                        );
                        let mtc: Ptr =
                            array_element::<24>(morph.add(MORPH_TARGET_MODIFIED_TC), i_2 as isize);
                        if mtc_size != 0i32 {
                            ffi::fread(
                                view::elements::<4>(mtc).get(0i32 as u64),
                                4u64,
                                mtc_size as u64,
                                file,
                            );
                        }
                    }
                    i_2 = i_2.wrapping_add(1u32);
                }
            }
        }
        true
    }
}

// RiggedObject::CreateFurModel
pub(crate) unsafe extern "C" fn rigged_object_create_fur_model(
    this: Ptr,
    model_id: i32,
    fur_model_id: i32,
) {
    unsafe {
        let base_model: Ptr = ffi::models_get_model(ffi::models_instance(), model_id);
        let fur_ref_model: Ptr = ffi::models_get_model(ffi::models_instance(), fur_model_id);
        // Create map to look up duplicate vertex positions
        let base_model_points_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_4)));
        let base_model_points = base_model_points_storage.create(|dst| {
            ffi::init_map_4(dst);
        });
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<4>(base_model.add(MODEL_VERTICES)).len() {
                {
                    {
                        let tmp = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::vector_push_back_8(
                            ffi::map_at_4(
                                base_model_points,
                                tmp.create(|dst| {
                                    (view::Components::<3>([
                                        *(view::elements::<4>(base_model.add(MODEL_VERTICES))
                                            .get(i.wrapping_add(0i32 as u32) as u64))
                                        .cast::<f32>(),
                                        *(view::elements::<4>(base_model.add(MODEL_VERTICES))
                                            .get(i.wrapping_add(1i32 as u32) as u64))
                                        .cast::<f32>(),
                                        *(view::elements::<4>(base_model.add(MODEL_VERTICES))
                                            .get(i.wrapping_add(2i32 as u32) as u64))
                                        .cast::<f32>(),
                                    ]))
                                    .store(dst);
                                }),
                            ),
                            tmp_2.put(i.wrapping_div(3i32 as u32) as i32),
                        );
                    }
                }
                i = i.wrapping_add(3i32 as u32);
            }
        }
        {
            // Create vector of fur vertices offset by base model center
            let fur_verts_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let fur_verts = fur_verts_storage.create(|dst| {
                ffi::init_vector_3(dst);
            });
            ffi::vector_reserve(
                fur_verts,
                (view::elements::<4>(fur_ref_model.add(MODEL_VERTICES)).len())
                    .wrapping_div(3i32 as u64),
            );
            {
                let mut i_2: u32 = 0i32 as u32;
                while (i_2 as u64) < view::elements::<4>(fur_ref_model.add(MODEL_VERTICES)).len() {
                    {
                        {
                            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::vector_push_back_15(
                                fur_verts,
                                tmp_3.create(|dst| {
                                    (view::Components::<3>([
                                        *(view::elements::<4>(fur_ref_model.add(MODEL_VERTICES))
                                            .get(i_2.wrapping_add(0i32 as u32) as u64))
                                        .cast::<f32>(),
                                        *(view::elements::<4>(fur_ref_model.add(MODEL_VERTICES))
                                            .get(i_2.wrapping_add(1i32 as u32) as u64))
                                        .cast::<f32>(),
                                        *(view::elements::<4>(fur_ref_model.add(MODEL_VERTICES))
                                            .get(i_2.wrapping_add(2i32 as u32) as u64))
                                        .cast::<f32>(),
                                    ]))
                                    .store(dst);
                                }),
                            );
                        }
                        {
                            let target = view::elements::<12>(fur_verts).back();
                            view::Components::<3>::load(target)
                                .sub(view::Components::<3>::load(
                                    base_model.add(MODEL_OLD_CENTER),
                                ))
                                .store(target)
                        };
                    }
                    i_2 = i_2.wrapping_add(3i32 as u32);
                }
            }
            // Create fur model and populate it with tris that have at least one vertex
            // that is not in the base model
            let mut new_tris: i32 = 0i32;
            let faces: Ptr = fur_ref_model.add(MODEL_FACES);
            {
                let mut i_3: u32 = 0i32 as u32;
                while (i_3 as u64) < view::elements::<4>(faces).len() {
                    {
                        if {
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                            (ffi::std_equal_5(
                                tmp_4.create(|dst| {
                                    ffi::map_find_5(
                                        dst,
                                        base_model_points,
                                        view::elements::<12>(fur_verts).get(
                                            *(view::elements::<4>(faces)
                                                .get(i_3.wrapping_add(0i32 as u32) as u64))
                                            .cast::<u32>()
                                                as u64,
                                        ),
                                    );
                                }),
                                tmp_5.create(|dst| {
                                    ffi::map_end_7(dst, base_model_points);
                                }),
                            ) || ffi::std_equal_5(
                                tmp_6.create(|dst| {
                                    ffi::map_find_5(
                                        dst,
                                        base_model_points,
                                        view::elements::<12>(fur_verts).get(
                                            *(view::elements::<4>(faces)
                                                .get(i_3.wrapping_add(1i32 as u32) as u64))
                                            .cast::<u32>()
                                                as u64,
                                        ),
                                    );
                                }),
                                tmp_7.create(|dst| {
                                    ffi::map_end_7(dst, base_model_points);
                                }),
                            )) || ffi::std_equal_5(
                                tmp_8.create(|dst| {
                                    ffi::map_find_5(
                                        dst,
                                        base_model_points,
                                        view::elements::<12>(fur_verts).get(
                                            *(view::elements::<4>(faces)
                                                .get(i_3.wrapping_add(2i32 as u32) as u64))
                                            .cast::<u32>()
                                                as u64,
                                        ),
                                    );
                                }),
                                tmp_9.create(|dst| {
                                    ffi::map_end_7(dst, base_model_points);
                                }),
                            )
                        } {
                            new_tris = new_tris.wrapping_add(1i32);
                            ffi::vector_push_back_16(
                                this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES),
                                view::elements::<4>(faces)
                                    .get(i_3.wrapping_add(0i32 as u32) as u64),
                            );
                            ffi::vector_push_back_16(
                                this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES),
                                view::elements::<4>(faces)
                                    .get(i_3.wrapping_add(1i32 as u32) as u64),
                            );
                            ffi::vector_push_back_16(
                                this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES),
                                view::elements::<4>(faces)
                                    .get(i_3.wrapping_add(2i32 as u32) as u64),
                            );
                        }
                    }
                    i_3 = i_3.wrapping_add(3i32 as u32);
                }
            }
        }
        {
            let included_storage = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_vector_13)));
            let included = {
                let tmp_10 = std::pin::pin!(Storage::<1>::new(None));
                included_storage.create(|dst| {
                    ffi::init_vector_14(
                        dst,
                        (view::elements::<4>(fur_ref_model.add(MODEL_VERTICES)).len())
                            .wrapping_div(3i32 as u64),
                        tmp_10.put(false),
                    );
                })
            };
            {
                let range1: Ptr = this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES);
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
                        let face: u32 = *view::cursor(begin1).cast::<u32>();
                        {
                            {
                                let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::bit_reference_assign(
                                    tmp_11.create(|dst| {
                                        ffi::vector_at(dst, included, face as u64);
                                    }),
                                    true,
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin1, 4);
                }
            }
            let mut remap_index: i32 = 0i32;
            let mut vert_index: i32 = 0i32;
            let remapped_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
            let remapped = remapped_storage.create(|dst| {
                ffi::init_vector_15(
                    dst,
                    (view::elements::<4>(fur_ref_model.add(MODEL_VERTICES)).len())
                        .wrapping_div(3i32 as u64),
                );
            });
            {
                let mut i_4: i32 = 0i32;
                let len: i32 = (view::elements::<4>(fur_ref_model.add(MODEL_VERTICES)).len())
                    .wrapping_div(3i32 as u64) as i32;
                while i_4 < len {
                    {
                        if {
                            let tmp_12 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::bit_reference_as_bool(tmp_12.create(|dst| {
                                ffi::vector_at(dst, included, i_4 as u64);
                            }))
                        } {
                            *(view::elements::<4>(remapped).get(i_4 as u64)).cast::<i32>() = {
                                let previous = remap_index;
                                remap_index = remap_index.wrapping_add(1i32);
                                previous
                            };
                            vert_index = i_4.wrapping_mul(3i32);
                            {
                                let tmp_13 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::vector_push_back_17(
                                    this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES),
                                    tmp_13.put(
                                        *(view::elements::<4>(fur_ref_model.add(MODEL_VERTICES))
                                            .get(vert_index.wrapping_add(0i32) as u64))
                                        .cast::<f32>()
                                            - *(base_model
                                                .add(MODEL_OLD_CENTER)
                                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>(),
                                    ),
                                );
                            }
                            {
                                let tmp_14 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::vector_push_back_17(
                                    this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES),
                                    tmp_14.put(
                                        *(view::elements::<4>(fur_ref_model.add(MODEL_VERTICES))
                                            .get(vert_index.wrapping_add(1i32) as u64))
                                        .cast::<f32>()
                                            - *(base_model
                                                .add(MODEL_OLD_CENTER)
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>(),
                                    ),
                                );
                            }
                            {
                                let tmp_15 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::vector_push_back_17(
                                    this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES),
                                    tmp_15.put(
                                        *(view::elements::<4>(fur_ref_model.add(MODEL_VERTICES))
                                            .get(vert_index.wrapping_add(2i32) as u64))
                                        .cast::<f32>()
                                            - *(base_model
                                                .add(MODEL_OLD_CENTER)
                                                .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>(),
                                    ),
                                );
                            }
                        }
                    }
                    i_4 = i_4.wrapping_add(1i32);
                }
            }
            {
                let range1_2: Ptr = this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES);
                let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1_2 = begin1_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range1_2).first);
                });
                let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1_2 = end1_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range1_2).last);
                });
                while view::cursor(begin1_2) != view::cursor(end1_2) {
                    {
                        let face_2: Ptr = view::cursor(begin1_2);
                        {
                            *face_2.cast::<u32>() =
                                *(view::elements::<4>(remapped).get(*face_2.cast::<u32>() as u64))
                                    .cast::<i32>() as u32;
                        }
                    }
                    view::advance_cursor(begin1_2, 4);
                }
            }
        }
        // Get vec3 vector of fur vertices
        let fur_verts_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let fur_verts_2 = fur_verts_2_storage.create(|dst| {
            ffi::init_vector_3(dst);
        });
        ffi::vector_reserve(
            fur_verts_2,
            (view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES)).len())
                .wrapping_div(3i32 as u64),
        );
        {
            let mut i_5: u32 = 0i32 as u32;
            while (i_5 as u64)
                < view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES)).len()
            {
                {
                    {
                        let tmp_16 = std::pin::pin!(Storage::<12>::new(None));
                        ffi::vector_push_back_15(
                            fur_verts_2,
                            tmp_16.create(|dst| {
                                (view::Components::<3>([
                                    *(view::elements::<4>(
                                        this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES),
                                    )
                                    .get(i_5.wrapping_add(0i32 as u32) as u64))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(
                                        this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES),
                                    )
                                    .get(i_5.wrapping_add(1i32 as u32) as u64))
                                    .cast::<f32>(),
                                    *(view::elements::<4>(
                                        this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES),
                                    )
                                    .get(i_5.wrapping_add(2i32 as u32) as u64))
                                    .cast::<f32>(),
                                ]))
                                .store(dst);
                            }),
                        );
                    }
                }
                i_5 = i_5.wrapping_add(3i32 as u32);
            }
        }
        // Collapse duplicate vertices
        {
            let vert_dup_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
            let vert_dup = {
                let tmp_17 = std::pin::pin!(Storage::<4>::new(None));
                vert_dup_storage.create(|dst| {
                    ffi::init_vector_16(
                        dst,
                        (view::elements::<4>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES),
                        )
                        .len())
                        .wrapping_div(3i32 as u64),
                        tmp_17.put(1i32.wrapping_neg()),
                    );
                })
            };
            let fur_model_points_storage =
                std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_4)));
            let fur_model_points = fur_model_points_storage.create(|dst| {
                ffi::init_map_4(dst);
            });
            {
                let mut i_6: u32 = 0i32 as u32;
                while (i_6 as u64)
                    < view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES))
                        .len()
                {
                    {
                        {
                            let tmp_18 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_19 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::vector_push_back_8(
                                ffi::map_at_4(
                                    fur_model_points,
                                    tmp_18.create(|dst| {
                                        (view::Components::<3>([
                                            *(view::elements::<4>(
                                                this.add(RIGGED_OBJECT_FUR_MODEL)
                                                    .add(MODEL_VERTICES),
                                            )
                                            .get(i_6.wrapping_add(0i32 as u32) as u64))
                                            .cast::<f32>(),
                                            *(view::elements::<4>(
                                                this.add(RIGGED_OBJECT_FUR_MODEL)
                                                    .add(MODEL_VERTICES),
                                            )
                                            .get(i_6.wrapping_add(1i32 as u32) as u64))
                                            .cast::<f32>(),
                                            *(view::elements::<4>(
                                                this.add(RIGGED_OBJECT_FUR_MODEL)
                                                    .add(MODEL_VERTICES),
                                            )
                                            .get(i_6.wrapping_add(2i32 as u32) as u64))
                                            .cast::<f32>(),
                                        ]))
                                        .store(dst);
                                    }),
                                ),
                                tmp_19.put(i_6.wrapping_div(3i32 as u32) as i32),
                            );
                        }
                    }
                    i_6 = i_6.wrapping_add(3i32 as u32);
                }
            }
            {
                let mut i_7: i32 = 0i32;
                let len_2: i32 =
                    (view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES))
                        .len())
                    .wrapping_div(3i32 as u64) as i32;
                while i_7 < len_2 {
                    {
                        *(view::elements::<4>(vert_dup).get(i_7 as u64)).cast::<i32>() =
                            *(view::elements::<4>(ffi::map_at_5(
                                fur_model_points,
                                view::elements::<12>(fur_verts_2).get(i_7 as u64),
                            ))
                            .first)
                                .cast::<i32>();
                    }
                    i_7 = i_7.wrapping_add(1i32);
                }
            }
            {
                let range1_3: Ptr = this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES);
                let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1_3 = begin1_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range1_3).first);
                });
                let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1_3 = end1_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range1_3).last);
                });
                while view::cursor(begin1_3) != view::cursor(end1_3) {
                    {
                        let face_3: Ptr = view::cursor(begin1_3);
                        {
                            *face_3.cast::<u32>() =
                                *(view::elements::<4>(vert_dup).get(*face_3.cast::<u32>() as u64))
                                    .cast::<i32>() as u32;
                        }
                    }
                    view::advance_cursor(begin1_3, 4);
                }
            }
        }
        // Get a vector of the base vertices at each fur vertex
        let attachments_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_14)));
        let attachments = attachments_storage.create(|dst| {
            ffi::init_vector_17(
                dst,
                (view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES)).len())
                    .wrapping_div(3i32 as u64),
            );
        });
        {
            let mut i_8: u32 = 0i32 as u32;
            while (i_8 as u64) < view::elements::<12>(fur_verts_2).len() {
                {
                    let iter_storage = std::pin::pin!(Storage::<8>::new(None));
                    let iter = iter_storage.create(|dst| {
                        ffi::map_find_5(
                            dst,
                            base_model_points,
                            view::elements::<12>(fur_verts_2).get(i_8 as u64),
                        );
                    });
                    if {
                        let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different_11(
                            iter,
                            tmp_20.create(|dst| {
                                ffi::map_end_7(dst, base_model_points);
                            }),
                        )
                    } {
                        *(view::elements::<8>(attachments).get(i_8 as u64)).cast::<Ptr>() =
                            ffi::rb_tree_iterator_get_2(iter).add(PAIR_SECOND_7);
                    }
                }
                i_8 = i_8.wrapping_add(1u32);
            }
        }
        // Get a set of the fur vertices connected to each fur vertex
        let connections_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_15)));
        let connections = connections_storage.create(|dst| {
            ffi::init_vector_18(
                dst,
                (view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES)).len())
                    .wrapping_div(3i32 as u64),
            );
        });
        {
            let mut i_9: u32 = 0i32 as u32;
            while (i_9 as u64)
                < view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES)).len()
            {
                {
                    {
                        let mut j: u32 = 0i32 as u32;
                        while j < (3i32 as u32) {
                            {
                                {
                                    let tmp_21 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_22 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_22.create(|dst| {
                                        ffi::set_insert_2(
                                            dst,
                                            view::elements::<48>(connections).get(
                                                *(view::elements::<4>(
                                                    this.add(RIGGED_OBJECT_FUR_MODEL)
                                                        .add(MODEL_FACES),
                                                )
                                                .get(i_9.wrapping_add(j) as u64))
                                                .cast::<u32>()
                                                    as u64,
                                            ),
                                            tmp_21.put(
                                                *(view::elements::<4>(
                                                    this.add(RIGGED_OBJECT_FUR_MODEL)
                                                        .add(MODEL_FACES),
                                                )
                                                .get(
                                                    i_9.wrapping_add(
                                                        ((1i32 as u32).wrapping_add(j))
                                                            .wrapping_rem(3i32 as u32),
                                                    )
                                                        as u64,
                                                ))
                                                .cast::<u32>()
                                                    as i32,
                                            ),
                                        );
                                    });
                                }
                                {
                                    let tmp_23 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_24 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_24.create(|dst| {
                                        ffi::set_insert_2(
                                            dst,
                                            view::elements::<48>(connections).get(
                                                *(view::elements::<4>(
                                                    this.add(RIGGED_OBJECT_FUR_MODEL)
                                                        .add(MODEL_FACES),
                                                )
                                                .get(i_9.wrapping_add(j) as u64))
                                                .cast::<u32>()
                                                    as u64,
                                            ),
                                            tmp_23.put(
                                                *(view::elements::<4>(
                                                    this.add(RIGGED_OBJECT_FUR_MODEL)
                                                        .add(MODEL_FACES),
                                                )
                                                .get(
                                                    i_9.wrapping_add(
                                                        ((2i32 as u32).wrapping_add(j))
                                                            .wrapping_rem(3i32 as u32),
                                                    )
                                                        as u64,
                                                ))
                                                .cast::<u32>()
                                                    as i32,
                                            ),
                                        );
                                    });
                                }
                            }
                            j = j.wrapping_add(1u32);
                        }
                    }
                }
                i_9 = i_9.wrapping_add(3i32 as u32);
            }
        }
        // Get a set of the base vertices connected to each base vertex
        let base_connections_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_15)));
        let base_connections = base_connections_storage.create(|dst| {
            ffi::init_vector_18(
                dst,
                (view::elements::<4>(base_model.add(MODEL_VERTICES)).len())
                    .wrapping_div(3i32 as u64),
            );
        });
        {
            let mut i_10: u32 = 0i32 as u32;
            while (i_10 as u64) < view::elements::<4>(base_model.add(MODEL_FACES)).len() {
                {
                    {
                        let mut j_2: u32 = 0i32 as u32;
                        while j_2 < (3i32 as u32) {
                            {
                                {
                                    let tmp_25 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_26 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_26.create(|dst| {
                                        ffi::set_insert_2(
                                            dst,
                                            view::elements::<48>(base_connections).get(
                                                *(view::elements::<4>(base_model.add(MODEL_FACES))
                                                    .get(i_10.wrapping_add(j_2) as u64))
                                                .cast::<u32>()
                                                    as u64,
                                            ),
                                            tmp_25.put(
                                                *(view::elements::<4>(base_model.add(MODEL_FACES))
                                                    .get(
                                                        i_10.wrapping_add(
                                                            ((1i32 as u32).wrapping_add(j_2))
                                                                .wrapping_rem(3i32 as u32),
                                                        )
                                                            as u64,
                                                    ))
                                                .cast::<u32>()
                                                    as i32,
                                            ),
                                        );
                                    });
                                }
                                {
                                    let tmp_27 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_28 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_28.create(|dst| {
                                        ffi::set_insert_2(
                                            dst,
                                            view::elements::<48>(base_connections).get(
                                                *(view::elements::<4>(base_model.add(MODEL_FACES))
                                                    .get(i_10.wrapping_add(j_2) as u64))
                                                .cast::<u32>()
                                                    as u64,
                                            ),
                                            tmp_27.put(
                                                *(view::elements::<4>(base_model.add(MODEL_FACES))
                                                    .get(
                                                        i_10.wrapping_add(
                                                            ((2i32 as u32).wrapping_add(j_2))
                                                                .wrapping_rem(3i32 as u32),
                                                        )
                                                            as u64,
                                                    ))
                                                .cast::<u32>()
                                                    as i32,
                                            ),
                                        );
                                    });
                                }
                            }
                            j_2 = j_2.wrapping_add(1u32);
                        }
                    }
                }
                i_10 = i_10.wrapping_add(3i32 as u32);
            }
        }
        // Map fur edges to their equivalent base edges
        let base_pairs_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_5)));
        let base_pairs = base_pairs_storage.create(|dst| {
            ffi::init_map_5(dst);
        });
        {
            let mut found_edge: bool = false;
            let attach_ptr_storage = std::pin::pin!(Storage::<16>::new(None));
            let attach_ptr = attach_ptr_storage.zeroed();
            let attach_iter_storage = std::pin::pin!(Storage::<16>::new(None));
            let attach_iter =
                attach_iter_storage.create(|dst| ffi::init_array_normal_iterator(dst));
            let connect_iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let connect_iter = connect_iter_storage.create(|dst| {
                ffi::init_rb_tree_const_iterator_2(dst);
            });
            let edge_storage = std::pin::pin!(Storage::<8>::new(None));
            let edge = edge_storage.create(|dst| {
                ffi::init_pair(dst);
            });
            {
                let mut i_11: i32 = 0i32;
                let len_3: i32 =
                    (view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES)).len())
                        .wrapping_div(3i32 as u64) as i32;
                while i_11 < len_3 {
                    'body_16: {
                        *edge.add(PAIR_FIRST_2).cast::<i32>() = 1i32.wrapping_neg();
                        *edge.add(PAIR_SECOND_8).cast::<i32>() = 1i32.wrapping_neg();
                        {
                            let mut j_3: u32 = 0i32 as u32;
                            while j_3 < (3i32 as u32) {
                                {
                                    if !(*(view::elements::<8>(attachments).get(
                                        *(view::elements::<4>(
                                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES),
                                        )
                                        .get((i_11.wrapping_mul(3i32) as u32).wrapping_add(j_3)
                                            as u64))
                                        .cast::<u32>()
                                            as u64,
                                    ))
                                    .cast::<Ptr>())
                                    .is_null()
                                    {
                                        if *edge.add(PAIR_FIRST_2).cast::<i32>()
                                            == 1i32.wrapping_neg()
                                        {
                                            *edge.add(PAIR_FIRST_2).cast::<i32>() =
                                                *(view::elements::<4>(
                                                    this.add(RIGGED_OBJECT_FUR_MODEL)
                                                        .add(MODEL_FACES),
                                                )
                                                .get(
                                                    (i_11.wrapping_mul(3i32) as u32)
                                                        .wrapping_add(j_3)
                                                        as u64,
                                                ))
                                                .cast::<u32>()
                                                    as i32;
                                        } else {
                                            *edge.add(PAIR_SECOND_8).cast::<i32>() =
                                                *(view::elements::<4>(
                                                    this.add(RIGGED_OBJECT_FUR_MODEL)
                                                        .add(MODEL_FACES),
                                                )
                                                .get(
                                                    (i_11.wrapping_mul(3i32) as u32)
                                                        .wrapping_add(j_3)
                                                        as u64,
                                                ))
                                                .cast::<u32>()
                                                    as i32;
                                        }
                                    }
                                }
                                j_3 = j_3.wrapping_add(1u32);
                            }
                        }
                        if (*edge.add(PAIR_FIRST_2).cast::<i32>() == 1i32.wrapping_neg())
                            || (*edge.add(PAIR_SECOND_8).cast::<i32>() == 1i32.wrapping_neg())
                        {
                            break 'body_16;
                        }
                        if *edge.add(PAIR_FIRST_2).cast::<i32>()
                            > *edge.add(PAIR_SECOND_8).cast::<i32>()
                        {
                            ffi::std_swap_2(edge.add(PAIR_FIRST_2), edge.add(PAIR_SECOND_8));
                        }
                        found_edge = false;
                        *attach_ptr.cast::<Ptr>() = *(view::elements::<8>(attachments)
                            .get(*edge.add(PAIR_FIRST_2).cast::<i32>() as u64))
                        .cast::<Ptr>();
                        *attach_ptr.wrapping_add(8).cast::<Ptr>() =
                            *(view::elements::<8>(attachments)
                                .get(*edge.add(PAIR_SECOND_8).cast::<i32>() as u64))
                            .cast::<Ptr>();
                        {
                            {
                                let tmp_29 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::normal_iterator_assign(
                                    attach_iter,
                                    tmp_29.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<4>(*attach_ptr.cast::<Ptr>()).first,
                                        );
                                    }),
                                );
                            }
                            while {
                                let tmp_30 = std::pin::pin!(Storage::<8>::new(None));
                                view::cursor(attach_iter)
                                    != view::cursor(tmp_30.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<4>(*attach_ptr.cast::<Ptr>()).last,
                                        );
                                    }))
                            } {
                                {
                                    let connect_ptr: Ptr = view::elements::<48>(base_connections)
                                        .get(*view::cursor(attach_iter).cast::<i32>() as u64);
                                    {
                                        {
                                            let tmp_31 = std::pin::pin!(Storage::<8>::new(None));
                                            ffi::rb_tree_const_iterator_assign_2(
                                                connect_iter,
                                                tmp_31.create(|dst| {
                                                    ffi::set_begin(dst, connect_ptr);
                                                }),
                                            );
                                        }
                                        'cycle_19: while {
                                            let tmp_32 = std::pin::pin!(Storage::<8>::new(None));
                                            ffi::std_different_12(
                                                connect_iter,
                                                tmp_32.create(|dst| {
                                                    ffi::set_end_2(dst, connect_ptr);
                                                }),
                                            )
                                        } {
                                            {
                                                {
                                                    {
                                                        let tmp_33 =
                                                            std::pin::pin!(Storage::<8>::new(None));
                                                        ffi::normal_iterator_assign(
                                                            attach_iter.wrapping_add(8),
                                                            tmp_33.create(|dst| {
                                                                view::set_pointer(
                                                                    dst,
                                                                    view::elements::<4>(
                                                                        *attach_ptr
                                                                            .wrapping_add(8)
                                                                            .cast::<Ptr>(),
                                                                    )
                                                                    .first,
                                                                );
                                                            }),
                                                        );
                                                    }
                                                    'cycle_20: while {
                                                        let tmp_34 =
                                                            std::pin::pin!(Storage::<8>::new(None));
                                                        view::cursor(attach_iter.wrapping_add(8))
                                                            != view::cursor(tmp_34.create(|dst| {
                                                                view::set_pointer(
                                                                    dst,
                                                                    view::elements::<4>(
                                                                        *attach_ptr
                                                                            .wrapping_add(8)
                                                                            .cast::<Ptr>(),
                                                                    )
                                                                    .last,
                                                                );
                                                            }))
                                                    } {
                                                        {
                                                            if *ffi::rb_tree_const_iterator_star(
                                                                connect_iter,
                                                            )
                                                            .cast::<i32>()
                                                                == *(view::cursor(
                                                                    attach_iter.wrapping_add(8),
                                                                ))
                                                                .cast::<i32>()
                                                            {
                                                                {
                                                                    let tmp_35 = std::pin::pin!(
                                                                        Storage::<8>::new(None)
                                                                    );
                                                                    ffi::pair_assign(
                                                                        ffi::map_at_6(base_pairs, edge),
                                                                         tmp_35.create(|dst|{
                                                                            ffi::init_pair_2(
                                                                                dst,
                                                                                 view::cursor(attach_iter),
                                                                                 view::cursor(attach_iter.wrapping_add(8))
                                                                            );
                                                                        })
                                                                    );
                                                                }
                                                                found_edge = true;
                                                                break 'cycle_20;
                                                            }
                                                        }
                                                        view::advance_cursor(
                                                            attach_iter.wrapping_add(8),
                                                            4,
                                                        );
                                                    }
                                                }
                                                if found_edge {
                                                    break 'cycle_19;
                                                }
                                            }
                                            ffi::rb_tree_const_iterator_next_2(connect_iter);
                                        }
                                    }
                                }
                                view::advance_cursor(attach_iter, 4);
                            }
                        }
                    }
                    i_11 = i_11.wrapping_add(1i32);
                }
            }
        }
        let face_attach_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
        let face_attach = face_attach_storage.create(|dst| {
            ffi::init_vector_15(
                dst,
                view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES)).len(),
            );
        });
        {
            // Get vector specifying which fur verts are attached to base mesh
            let in_base_pair_storage =
                std::pin::pin!(Storage::<40>::new(Some(ffi::drop_vector_13)));
            let in_base_pair = {
                let tmp_36 = std::pin::pin!(Storage::<1>::new(None));
                in_base_pair_storage.create(|dst| {
                    ffi::init_vector_14(
                        dst,
                        (view::elements::<4>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES),
                        )
                        .len())
                        .wrapping_div(3i32 as u64),
                        tmp_36.put(false),
                    );
                })
            };
            {
                let iter_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let iter_2 = iter_2_storage.create(|dst| {
                    ffi::init_rb_tree_const_iterator_3(dst);
                });
                {
                    {
                        let tmp_37 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_38 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_const_iterator_assign_3(
                            iter_2,
                            tmp_38.create(|dst| {
                                ffi::init_rb_tree_const_iterator_4(
                                    dst,
                                    tmp_37.create(|dst| {
                                        ffi::map_begin_3(dst, base_pairs);
                                    }),
                                );
                            }),
                        );
                    }
                    while {
                        let tmp_39 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_40 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different_13(
                            iter_2,
                            tmp_40.create(|dst| {
                                ffi::init_rb_tree_const_iterator_4(
                                    dst,
                                    tmp_39.create(|dst| {
                                        ffi::map_end_8(dst, base_pairs);
                                    }),
                                );
                            }),
                        )
                    } {
                        {
                            {
                                let tmp_41 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::bit_reference_assign(
                                    tmp_41.create(|dst| {
                                        ffi::vector_at(
                                            dst,
                                            in_base_pair,
                                            *ffi::rb_tree_const_iterator_get_4(iter_2)
                                                .add(PAIR_FIRST_3)
                                                .add(PAIR_FIRST_2)
                                                .cast::<i32>()
                                                as u64,
                                        );
                                    }),
                                    true,
                                );
                            }
                            {
                                let tmp_42 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::bit_reference_assign(
                                    tmp_42.create(|dst| {
                                        ffi::vector_at(
                                            dst,
                                            in_base_pair,
                                            *ffi::rb_tree_const_iterator_get_4(iter_2)
                                                .add(PAIR_FIRST_3)
                                                .add(PAIR_SECOND_8)
                                                .cast::<i32>()
                                                as u64,
                                        );
                                    }),
                                    true,
                                );
                            }
                        }
                        ffi::rb_tree_const_iterator_next_3(iter_2);
                    }
                }
            }
            // Get map of the neighbors for each triangle
            // Get map of the faces that share each edge
            let face_neighbors_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_6)));
            let face_neighbors = face_neighbors_storage.create(|dst| {
                ffi::init_map_6(dst);
            });
            let edge_tris_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_7)));
            let edge_tris = edge_tris_storage.create(|dst| {
                ffi::init_map_7(dst);
            });
            {
                let edge_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let edge_2 = edge_2_storage.create(|dst| {
                    ffi::init_pair(dst);
                });
                {
                    let mut i_12: i32 = 0i32;
                    let len_4: i32 =
                        (view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES))
                            .len())
                        .wrapping_div(3i32 as u64) as i32;
                    while i_12 < len_4 {
                        {
                            {
                                let mut j_4: u32 = 0i32 as u32;
                                while j_4 < (3i32 as u32) {
                                    {
                                        *edge_2.add(PAIR_FIRST_2).cast::<i32>() =
                                            *(view::elements::<4>(
                                                this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES),
                                            )
                                            .get(
                                                (i_12.wrapping_mul(3i32) as u32).wrapping_add(j_4)
                                                    as u64,
                                            ))
                                            .cast::<u32>()
                                                as i32;
                                        *edge_2.add(PAIR_SECOND_8).cast::<i32>() =
                                            *(view::elements::<4>(
                                                this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES),
                                            )
                                            .get(
                                                (i_12.wrapping_mul(3i32) as u32).wrapping_add(
                                                    (j_4.wrapping_add(1i32 as u32))
                                                        .wrapping_rem(3i32 as u32),
                                                )
                                                    as u64,
                                            ))
                                            .cast::<u32>()
                                                as i32;
                                        if *edge_2.add(PAIR_FIRST_2).cast::<i32>()
                                            > *edge_2.add(PAIR_SECOND_8).cast::<i32>()
                                        {
                                            ffi::std_swap_2(
                                                edge_2.add(PAIR_FIRST_2),
                                                edge_2.add(PAIR_SECOND_8),
                                            );
                                        }
                                        {
                                            let tmp_43 = std::pin::pin!(Storage::<16>::new(None));
                                            tmp_43.create(|dst| {
                                                ffi::set_insert_3(
                                                    dst,
                                                    ffi::map_at_7(edge_tris, edge_2),
                                                    (&raw mut i_12).cast::<u8>(),
                                                );
                                            });
                                        }
                                    }
                                    j_4 = j_4.wrapping_add(1u32);
                                }
                            }
                        }
                        i_12 = i_12.wrapping_add(1i32);
                    }
                }
                let edge_iter_storage = std::pin::pin!(Storage::<8>::new(None));
                let edge_iter = edge_iter_storage.create(|dst| {
                    ffi::init_rb_tree_const_iterator_5(dst);
                });
                let set_iter_storage = std::pin::pin!(Storage::<8>::new(None));
                let set_iter = set_iter_storage.create(|dst| {
                    ffi::init_rb_tree_const_iterator_2(dst);
                });
                {
                    let tmp_44 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_45 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::rb_tree_const_iterator_assign_4(
                        edge_iter,
                        tmp_45.create(|dst| {
                            ffi::init_rb_tree_const_iterator_6(
                                dst,
                                tmp_44.create(|dst| {
                                    ffi::map_begin_4(dst, edge_tris);
                                }),
                            );
                        }),
                    );
                }
                while {
                    let tmp_46 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_47 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_different_14(
                        edge_iter,
                        tmp_47.create(|dst| {
                            ffi::init_rb_tree_const_iterator_6(
                                dst,
                                tmp_46.create(|dst| {
                                    ffi::map_end_9(dst, edge_tris);
                                }),
                            );
                        }),
                    )
                } {
                    {
                        {
                            let tmp_48 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::rb_tree_const_iterator_assign_2(
                                set_iter,
                                tmp_48.create(|dst| {
                                    ffi::set_begin(
                                        dst,
                                        ffi::rb_tree_const_iterator_get_5(edge_iter)
                                            .add(PAIR_SECOND_9),
                                    );
                                }),
                            );
                        }
                        while {
                            let tmp_49 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_12(
                                set_iter,
                                tmp_49.create(|dst| {
                                    ffi::set_end_2(
                                        dst,
                                        ffi::rb_tree_const_iterator_get_5(edge_iter)
                                            .add(PAIR_SECOND_9),
                                    );
                                }),
                            )
                        } {
                            {
                                {
                                    let tmp_50 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_51 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::set_insert_4(
                                        ffi::map_at_8(
                                            face_neighbors,
                                            ffi::rb_tree_const_iterator_star(set_iter),
                                        ),
                                        tmp_50.create(|dst| {
                                            ffi::set_begin(
                                                dst,
                                                ffi::rb_tree_const_iterator_get_5(edge_iter)
                                                    .add(PAIR_SECOND_9),
                                            );
                                        }),
                                        tmp_51.create(|dst| {
                                            ffi::set_end_2(
                                                dst,
                                                ffi::rb_tree_const_iterator_get_5(edge_iter)
                                                    .add(PAIR_SECOND_9),
                                            );
                                        }),
                                    );
                                }
                            }
                            ffi::rb_tree_const_iterator_next_2(set_iter);
                        }
                    }
                    ffi::rb_tree_const_iterator_next_4(edge_iter);
                }
                {
                    let mut i_13: i32 = 0i32;
                    let len_5: i32 =
                        (view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES))
                            .len())
                        .wrapping_div(3i32 as u64) as i32;
                    while i_13 < len_5 {
                        {
                            ffi::set_erase(
                                ffi::map_at_8(face_neighbors, (&raw mut i_13).cast::<u8>()),
                                (&raw mut i_13).cast::<u8>(),
                            );
                        }
                        i_13 = i_13.wrapping_add(1i32);
                    }
                }
            }
            // Get map of extruded edges and their base-attached equivalents
            let edge_pairs_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_5)));
            let edge_pairs = edge_pairs_storage.create(|dst| {
                ffi::init_map_5(dst);
            });
            {
                let mut base_tri: i32 = 0i32;
                let mut closest_dist: f32 = 0.0f32;
                let mut dist: f32 = 0.0f32;
                let edge_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let edge_3 = edge_3_storage.create(|dst| {
                    ffi::init_pair(dst);
                });
                let set_iter_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let set_iter_2 = set_iter_2_storage.create(|dst| {
                    ffi::init_rb_tree_const_iterator_2(dst);
                });
                let base_pair_iter_storage = std::pin::pin!(Storage::<8>::new(None));
                let base_pair_iter = {
                    let tmp_52 = std::pin::pin!(Storage::<8>::new(None));
                    base_pair_iter_storage.create(|dst| {
                        ffi::init_rb_tree_const_iterator_4(
                            dst,
                            tmp_52.create(|dst| {
                                ffi::map_begin_3(dst, base_pairs);
                            }),
                        );
                    })
                };
                while {
                    let tmp_53 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_54 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_different_13(
                        base_pair_iter,
                        tmp_54.create(|dst| {
                            ffi::init_rb_tree_const_iterator_4(
                                dst,
                                tmp_53.create(|dst| {
                                    ffi::map_end_8(dst, base_pairs);
                                }),
                            );
                        }),
                    )
                } {
                    {
                        closest_dist = -1.0f32;
                        {
                            let tmp_55 = std::pin::pin!(Storage::<8>::new(None));
                            base_tri = *(ffi::rb_tree_const_iterator_star(tmp_55.create(|dst| {
                                ffi::set_begin(
                                    dst,
                                    ffi::map_at_7(
                                        edge_tris,
                                        ffi::rb_tree_const_iterator_get_4(base_pair_iter)
                                            .add(PAIR_FIRST_3),
                                    ),
                                );
                            })))
                            .cast::<i32>();
                        }
                        let neighbors: Ptr =
                            ffi::map_at_8(face_neighbors, (&raw mut base_tri).cast::<u8>());
                        {
                            {
                                let tmp_56 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::rb_tree_const_iterator_assign_2(
                                    set_iter_2,
                                    tmp_56.create(|dst| {
                                        ffi::set_begin(dst, neighbors);
                                    }),
                                );
                            }
                            while {
                                let tmp_57 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::std_different_12(
                                    set_iter_2,
                                    tmp_57.create(|dst| {
                                        ffi::set_end_2(dst, neighbors);
                                    }),
                                )
                            } {
                                {
                                    {
                                        let mut j_5: u32 = 0i32 as u32;
                                        while j_5 < (3i32 as u32) {
                                            'body_29: {
                                                *edge_3.add(PAIR_FIRST_2).cast::<i32>() =
                                                    *(view::elements::<4>(
                                                        this.add(RIGGED_OBJECT_FUR_MODEL)
                                                            .add(MODEL_FACES),
                                                    )
                                                    .get(
                                                        ((*ffi::rb_tree_const_iterator_star(
                                                            set_iter_2,
                                                        )
                                                        .cast::<i32>())
                                                        .wrapping_mul(3i32)
                                                            as u32)
                                                            .wrapping_add(j_5)
                                                            as u64,
                                                    ))
                                                    .cast::<u32>()
                                                        as i32;
                                                *edge_3.add(PAIR_SECOND_8).cast::<i32>() =
                                                    *(view::elements::<4>(
                                                        this.add(RIGGED_OBJECT_FUR_MODEL)
                                                            .add(MODEL_FACES),
                                                    )
                                                    .get(
                                                        ((*ffi::rb_tree_const_iterator_star(
                                                            set_iter_2,
                                                        )
                                                        .cast::<i32>())
                                                        .wrapping_mul(3i32)
                                                            as u32)
                                                            .wrapping_add(
                                                                (j_5.wrapping_add(1i32 as u32))
                                                                    .wrapping_rem(3i32 as u32),
                                                            )
                                                            as u64,
                                                    ))
                                                    .cast::<u32>()
                                                        as i32;
                                                if {
                                                    let tmp_58 =
                                                        std::pin::pin!(Storage::<16>::new(None));
                                                    let tmp_59 =
                                                        std::pin::pin!(Storage::<16>::new(None));
                                                    ffi::bit_reference_as_bool(tmp_58.create(
                                                        |dst| {
                                                            ffi::vector_at(
                                                                dst,
                                                                in_base_pair,
                                                                *edge_3
                                                                    .add(PAIR_FIRST_2)
                                                                    .cast::<i32>()
                                                                    as u64,
                                                            );
                                                        },
                                                    )) || ffi::bit_reference_as_bool(tmp_59.create(
                                                        |dst| {
                                                            ffi::vector_at(
                                                                dst,
                                                                in_base_pair,
                                                                *edge_3
                                                                    .add(PAIR_SECOND_8)
                                                                    .cast::<i32>()
                                                                    as u64,
                                                            );
                                                        },
                                                    ))
                                                } {
                                                    break 'body_29;
                                                }
                                                if *edge_3.add(PAIR_FIRST_2).cast::<i32>()
                                                    > *edge_3.add(PAIR_SECOND_8).cast::<i32>()
                                                {
                                                    ffi::std_swap_2(
                                                        edge_3.add(PAIR_FIRST_2),
                                                        edge_3.add(PAIR_SECOND_8),
                                                    );
                                                }
                                                {
                                                    let tmp_60 =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    let tmp_61 =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    dist = view::Components::<3>::load(
                                                        tmp_60.create(|dst|{
                                                            view::Components::<3>::load(
                                                                view::elements::<12>(fur_verts_2).get(*edge_3.add(PAIR_FIRST_2).cast::<i32>() as u64)
                                                            ).add(view::Components::<3>::load(
                                                                view::elements::<12>(fur_verts_2).get(*edge_3.add(PAIR_SECOND_8).cast::<i32>() as u64)
                                                            )).store(dst);
                                                        })
                                                    ).sub(view::Components::<3>::load(
                                                        tmp_61.create(|dst|{
                                                            view::Components::<3>::load(
                                                                view::elements::<12>(fur_verts_2).get(*ffi::rb_tree_const_iterator_get_4(base_pair_iter).add(PAIR_FIRST_3).add(PAIR_FIRST_2).cast::<i32>() as u64)
                                                            ).add(view::Components::<3>::load(
                                                                view::elements::<12>(fur_verts_2).get(*ffi::rb_tree_const_iterator_get_4(base_pair_iter).add(PAIR_FIRST_3).add(PAIR_SECOND_8).cast::<i32>() as u64)
                                                            )).store(dst);
                                                        })
                                                    )).length_squared();
                                                }
                                                if (closest_dist == -1.0f32)
                                                    || (dist < closest_dist)
                                                {
                                                    closest_dist = dist;
                                                } else {
                                                    break 'body_29;
                                                }
                                                ffi::pair_assign_2(
                                                    ffi::map_at_6(
                                                        edge_pairs,
                                                        ffi::rb_tree_const_iterator_get_4(
                                                            base_pair_iter,
                                                        )
                                                        .add(PAIR_FIRST_3),
                                                    ),
                                                    edge_3,
                                                );
                                            }
                                            j_5 = j_5.wrapping_add(1u32);
                                        }
                                    }
                                }
                                ffi::rb_tree_const_iterator_next_2(set_iter_2);
                            }
                        }
                    }
                    ffi::rb_tree_const_iterator_next_3(base_pair_iter);
                }
            }
            {
                let edge_pair_iter_storage = std::pin::pin!(Storage::<8>::new(None));
                let edge_pair_iter = {
                    let tmp_62 = std::pin::pin!(Storage::<8>::new(None));
                    edge_pair_iter_storage.create(|dst| {
                        ffi::init_rb_tree_const_iterator_4(
                            dst,
                            tmp_62.create(|dst| {
                                ffi::map_begin_3(dst, edge_pairs);
                            }),
                        );
                    })
                };
                let vert_attach_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_8)));
                let vert_attach = vert_attach_storage.create(|dst| {
                    ffi::init_map_8(dst);
                });
                let edge_vert_attach_storage =
                    std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_8)));
                let edge_vert_attach = edge_vert_attach_storage.create(|dst| {
                    ffi::init_map_8(dst);
                });
                while {
                    let tmp_63 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_64 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_different_13(
                        edge_pair_iter,
                        tmp_64.create(|dst| {
                            ffi::init_rb_tree_const_iterator_4(
                                dst,
                                tmp_63.create(|dst| {
                                    ffi::map_end_8(dst, edge_pairs);
                                }),
                            );
                        }),
                    )
                } {
                    {
                        ffi::map_clear_2(vert_attach);
                        let edge_pair: Ptr =
                            ffi::rb_tree_const_iterator_get_4(edge_pair_iter).add(PAIR_SECOND_10);
                        let base_pair: Ptr =
                            ffi::rb_tree_const_iterator_get_4(edge_pair_iter).add(PAIR_FIRST_3);
                        *(ffi::map_at_9(vert_attach, base_pair.add(PAIR_FIRST_2))).cast::<i32>() =
                            *ffi::map_at_6(base_pairs, base_pair)
                                .add(PAIR_FIRST_2)
                                .cast::<i32>();
                        *(ffi::map_at_9(vert_attach, base_pair.add(PAIR_SECOND_8))).cast::<i32>() =
                            *ffi::map_at_6(base_pairs, base_pair)
                                .add(PAIR_SECOND_8)
                                .cast::<i32>();
                        let edge_tri: i32 = {
                            let tmp_65 = std::pin::pin!(Storage::<8>::new(None));
                            *(ffi::rb_tree_const_iterator_star(tmp_65.create(|dst| {
                                ffi::set_begin(dst, ffi::map_at_7(edge_tris, edge_pair));
                            })))
                            .cast::<i32>()
                        };
                        let base_tri_2: i32 = {
                            let tmp_66 = std::pin::pin!(Storage::<8>::new(None));
                            *(ffi::rb_tree_const_iterator_star(tmp_66.create(|dst| {
                                ffi::set_begin(dst, ffi::map_at_7(edge_tris, base_pair));
                            })))
                            .cast::<i32>()
                        };
                        let mut edge_vert_in_base: i32 = 0i32;
                        let mut base_vert_in_edge: i32 = 0i32;
                        {
                            let mut i_14: u32 = 0i32 as u32;
                            while i_14 < (3i32 as u32) {
                                {
                                    if {
                                        let tmp_67 = std::pin::pin!(Storage::<16>::new(None));
                                        ffi::bit_reference_as_bool(tmp_67.create(|dst| {
                                            ffi::vector_at(
                                                dst,
                                                in_base_pair,
                                                *(view::elements::<4>(
                                                    this.add(RIGGED_OBJECT_FUR_MODEL)
                                                        .add(MODEL_FACES),
                                                )
                                                .get(
                                                    (edge_tri.wrapping_mul(3i32) as u32)
                                                        .wrapping_add(i_14)
                                                        as u64,
                                                ))
                                                .cast::<u32>()
                                                    as u64,
                                            );
                                        }))
                                    } {
                                        edge_vert_in_base = *(view::elements::<4>(
                                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES),
                                        )
                                        .get(
                                            (edge_tri.wrapping_mul(3i32) as u32).wrapping_add(i_14)
                                                as u64,
                                        ))
                                        .cast::<u32>()
                                            as i32;
                                    }
                                    if {
                                        let tmp_68 = std::pin::pin!(Storage::<16>::new(None));
                                        !(ffi::bit_reference_as_bool(tmp_68.create(|dst| {
                                            ffi::vector_at(
                                                dst,
                                                in_base_pair,
                                                *(view::elements::<4>(
                                                    this.add(RIGGED_OBJECT_FUR_MODEL)
                                                        .add(MODEL_FACES),
                                                )
                                                .get(
                                                    (base_tri_2.wrapping_mul(3i32) as u32)
                                                        .wrapping_add(i_14)
                                                        as u64,
                                                ))
                                                .cast::<u32>()
                                                    as u64,
                                            );
                                        })))
                                    } {
                                        base_vert_in_edge = *(view::elements::<4>(
                                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES),
                                        )
                                        .get(
                                            (base_tri_2.wrapping_mul(3i32) as u32)
                                                .wrapping_add(i_14)
                                                as u64,
                                        ))
                                        .cast::<u32>()
                                            as i32;
                                    }
                                }
                                i_14 = i_14.wrapping_add(1u32);
                            }
                        }
                        if ((edge_vert_in_base == *base_pair.add(PAIR_FIRST_2).cast::<i32>())
                            && (base_vert_in_edge == *edge_pair.add(PAIR_FIRST_2).cast::<i32>()))
                            || ((edge_vert_in_base == *base_pair.add(PAIR_SECOND_8).cast::<i32>())
                                && (base_vert_in_edge
                                    == *edge_pair.add(PAIR_SECOND_8).cast::<i32>()))
                        {
                            *(ffi::map_at_9(vert_attach, edge_pair.add(PAIR_FIRST_2)))
                                .cast::<i32>() =
                                *(ffi::map_at_9(vert_attach, base_pair.add(PAIR_SECOND_8)))
                                    .cast::<i32>();
                            *(ffi::map_at_9(vert_attach, edge_pair.add(PAIR_SECOND_8)))
                                .cast::<i32>() =
                                *(ffi::map_at_9(vert_attach, base_pair.add(PAIR_FIRST_2)))
                                    .cast::<i32>();
                            *(ffi::map_at_9(edge_vert_attach, edge_pair.add(PAIR_FIRST_2)))
                                .cast::<i32>() = *base_pair.add(PAIR_SECOND_8).cast::<i32>();
                            *(ffi::map_at_9(edge_vert_attach, edge_pair.add(PAIR_SECOND_8)))
                                .cast::<i32>() = *base_pair.add(PAIR_FIRST_2).cast::<i32>();
                        } else {
                            *(ffi::map_at_9(vert_attach, edge_pair.add(PAIR_FIRST_2)))
                                .cast::<i32>() =
                                *(ffi::map_at_9(vert_attach, base_pair.add(PAIR_FIRST_2)))
                                    .cast::<i32>();
                            *(ffi::map_at_9(vert_attach, edge_pair.add(PAIR_SECOND_8)))
                                .cast::<i32>() =
                                *(ffi::map_at_9(vert_attach, base_pair.add(PAIR_SECOND_8)))
                                    .cast::<i32>();
                            *(ffi::map_at_9(edge_vert_attach, edge_pair.add(PAIR_FIRST_2)))
                                .cast::<i32>() = *base_pair.add(PAIR_FIRST_2).cast::<i32>();
                            *(ffi::map_at_9(edge_vert_attach, edge_pair.add(PAIR_SECOND_8)))
                                .cast::<i32>() = *base_pair.add(PAIR_SECOND_8).cast::<i32>();
                        }
                        {
                            let mut i_15: u32 = 0i32 as u32;
                            while i_15 < (3i32 as u32) {
                                {
                                    {
                                        let tmp_69 = std::pin::pin!(Storage::<4>::new(None));
                                        *(view::elements::<4>(face_attach).get(
                                            (edge_tri.wrapping_mul(3i32) as u32).wrapping_add(i_15)
                                                as u64,
                                        ))
                                        .cast::<i32>() = *(ffi::map_at_10(
                                            vert_attach,
                                            tmp_69.put(
                                                *(view::elements::<4>(
                                                    this.add(RIGGED_OBJECT_FUR_MODEL)
                                                        .add(MODEL_FACES),
                                                )
                                                .get(
                                                    (edge_tri.wrapping_mul(3i32) as u32)
                                                        .wrapping_add(i_15)
                                                        as u64,
                                                ))
                                                .cast::<u32>()
                                                    as i32,
                                            ),
                                        ))
                                        .cast::<i32>();
                                    }
                                    {
                                        let tmp_70 = std::pin::pin!(Storage::<4>::new(None));
                                        *(view::elements::<4>(face_attach).get(
                                            (base_tri_2.wrapping_mul(3i32) as u32)
                                                .wrapping_add(i_15)
                                                as u64,
                                        ))
                                        .cast::<i32>() = *(ffi::map_at_10(
                                            vert_attach,
                                            tmp_70.put(
                                                *(view::elements::<4>(
                                                    this.add(RIGGED_OBJECT_FUR_MODEL)
                                                        .add(MODEL_FACES),
                                                )
                                                .get(
                                                    (base_tri_2.wrapping_mul(3i32) as u32)
                                                        .wrapping_add(i_15)
                                                        as u64,
                                                ))
                                                .cast::<u32>()
                                                    as i32,
                                            ),
                                        ))
                                        .cast::<i32>();
                                    }
                                }
                                i_15 = i_15.wrapping_add(1u32);
                            }
                        }
                    }
                    ffi::rb_tree_const_iterator_next_3(edge_pair_iter);
                }
                {
                    let tmp_71 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::vector_resize_17(
                        this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_TEX_COORDS2),
                        ((view::elements::<4>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES),
                        )
                        .len())
                        .wrapping_div(3i32 as u64))
                        .wrapping_mul(2i32 as u64),
                        tmp_71.put(0.0f32),
                    );
                }
                {
                    let edge_pair_iter_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let edge_pair_iter_2 = {
                        let tmp_72 = std::pin::pin!(Storage::<8>::new(None));
                        edge_pair_iter_2_storage.create(|dst| {
                            ffi::init_rb_tree_const_iterator_4(
                                dst,
                                tmp_72.create(|dst| {
                                    ffi::map_begin_3(dst, edge_pairs);
                                }),
                            );
                        })
                    };
                    while {
                        let tmp_73 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_74 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different_13(
                            edge_pair_iter_2,
                            tmp_74.create(|dst| {
                                ffi::init_rb_tree_const_iterator_4(
                                    dst,
                                    tmp_73.create(|dst| {
                                        ffi::map_end_8(dst, edge_pairs);
                                    }),
                                );
                            }),
                        )
                    } {
                        {
                            let edge_pair_2: Ptr =
                                ffi::rb_tree_const_iterator_get_4(edge_pair_iter_2)
                                    .add(PAIR_SECOND_10);
                            *(view::elements::<4>(
                                this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_TEX_COORDS2),
                            )
                            .get(
                                ((*edge_pair_2.add(PAIR_FIRST_2).cast::<i32>()).wrapping_mul(2i32))
                                    .wrapping_add(1i32) as u64,
                            ))
                            .cast::<f32>() = 1.0f32;
                            *(view::elements::<4>(
                                this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_TEX_COORDS2),
                            )
                            .get(
                                ((*edge_pair_2.add(PAIR_SECOND_8).cast::<i32>()).wrapping_mul(2i32))
                                    .wrapping_add(1i32) as u64,
                            ))
                            .cast::<f32>() = 1.0f32;
                        }
                        ffi::rb_tree_const_iterator_next_3(edge_pair_iter_2);
                    }
                }
                {
                    let mut tex_val: f32 = 0.0f32;
                    static mut tex_scale: f32 = 20.0f32;
                    let mut num_base_connections: i32 = 0i32;
                    let mut starting_point: i32 = 0i32;
                    let mut last_point: i32 = 0i32;
                    let mut point: i32 = 0i32;
                    let mut next_point: i32 = 0i32;
                    let set_iter_3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let set_iter_3 = set_iter_3_storage.create(|dst| {
                        ffi::init_rb_tree_const_iterator_2(dst);
                    });
                    let fur_tex_set_storage =
                        std::pin::pin!(Storage::<40>::new(Some(ffi::drop_vector_13)));
                    let fur_tex_set = {
                        let tmp_75 = std::pin::pin!(Storage::<1>::new(None));
                        fur_tex_set_storage.create(|dst| {
                            ffi::init_vector_14(
                                dst,
                                (view::elements::<4>(
                                    this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES),
                                )
                                .len())
                                .wrapping_div(3i32 as u64),
                                tmp_75.put(false),
                            );
                        })
                    };
                    {
                        let mut i_16: i32 = 0i32;
                        let len_6: i32 = (view::elements::<4>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES),
                        )
                        .len())
                        .wrapping_div(3i32 as u64) as i32;
                        while i_16 < len_6 {
                            'body_34: {
                                if {
                                    let tmp_76 = std::pin::pin!(Storage::<16>::new(None));
                                    let tmp_77 = std::pin::pin!(Storage::<16>::new(None));
                                    !(ffi::bit_reference_as_bool(tmp_76.create(|dst| {
                                        ffi::vector_at(dst, in_base_pair, i_16 as u64);
                                    }))) || ffi::bit_reference_as_bool(tmp_77.create(|dst| {
                                        ffi::vector_at(dst, fur_tex_set, i_16 as u64);
                                    }))
                                } {
                                    break 'body_34;
                                }
                                starting_point = i_16;
                                point = starting_point;
                                next_point = starting_point;
                                num_base_connections = 2i32;
                                loop {
                                    {
                                        last_point = point;
                                        point = next_point;
                                        num_base_connections = 0i32;
                                        {
                                            let tmp_78 = std::pin::pin!(Storage::<8>::new(None));
                                            ffi::rb_tree_const_iterator_assign_2(
                                                set_iter_3,
                                                tmp_78.create(|dst| {
                                                    ffi::set_begin(
                                                        dst,
                                                        view::elements::<48>(connections)
                                                            .get(point as u64),
                                                    );
                                                }),
                                            );
                                        }
                                        while {
                                            let tmp_79 = std::pin::pin!(Storage::<8>::new(None));
                                            ffi::std_different_12(
                                                set_iter_3,
                                                tmp_79.create(|dst| {
                                                    ffi::set_end_2(
                                                        dst,
                                                        view::elements::<48>(connections)
                                                            .get(point as u64),
                                                    );
                                                }),
                                            )
                                        } {
                                            {
                                                if {
                                                    let tmp_80 =
                                                        std::pin::pin!(Storage::<16>::new(None));
                                                    ffi::bit_reference_as_bool(tmp_80.create(
                                                        |dst| {
                                                            ffi::vector_at(
                                                                dst,
                                                                in_base_pair,
                                                                *ffi::rb_tree_const_iterator_star(
                                                                    set_iter_3,
                                                                )
                                                                .cast::<i32>()
                                                                    as u64,
                                                            );
                                                        },
                                                    ))
                                                } {
                                                    if *ffi::rb_tree_const_iterator_star(set_iter_3)
                                                        .cast::<i32>()
                                                        != last_point
                                                    {
                                                        next_point =
                                                            *ffi::rb_tree_const_iterator_star(
                                                                set_iter_3,
                                                            )
                                                            .cast::<i32>();
                                                    }
                                                    num_base_connections =
                                                        num_base_connections.wrapping_add(1i32);
                                                }
                                            }
                                            ffi::rb_tree_const_iterator_next_2(set_iter_3);
                                        }
                                    }
                                    if !((starting_point != next_point)
                                        && (num_base_connections == 2i32))
                                    {
                                        break;
                                    }
                                }
                                tex_val = 0.0f32;
                                next_point = point;
                                loop {
                                    {
                                        tex_val = tex_val
                                            + ffi::distance(
                                                view::elements::<12>(fur_verts_2).get(point as u64),
                                                view::elements::<12>(fur_verts_2)
                                                    .get(next_point as u64),
                                            );
                                        point = next_point;
                                        *(view::elements::<4>(
                                            this.add(RIGGED_OBJECT_FUR_MODEL)
                                                .add(MODEL_TEX_COORDS2),
                                        )
                                        .get(point.wrapping_mul(2i32).wrapping_add(0i32) as u64))
                                        .cast::<f32>() = tex_val * tex_scale;
                                        {
                                            let tmp_82 = std::pin::pin!(Storage::<16>::new(None));
                                            ffi::bit_reference_assign(
                                                tmp_82.create(|dst| {
                                                    ffi::vector_at(dst, fur_tex_set, point as u64);
                                                }),
                                                true,
                                            );
                                        }
                                        {
                                            let tmp_83 = std::pin::pin!(Storage::<8>::new(None));
                                            ffi::rb_tree_const_iterator_assign_2(
                                                set_iter_3,
                                                tmp_83.create(|dst| {
                                                    ffi::set_begin(
                                                        dst,
                                                        view::elements::<48>(connections)
                                                            .get(point as u64),
                                                    );
                                                }),
                                            );
                                        }
                                        while {
                                            let tmp_84 = std::pin::pin!(Storage::<8>::new(None));
                                            ffi::std_different_12(
                                                set_iter_3,
                                                tmp_84.create(|dst| {
                                                    ffi::set_end_2(
                                                        dst,
                                                        view::elements::<48>(connections)
                                                            .get(point as u64),
                                                    );
                                                }),
                                            )
                                        } {
                                            {
                                                if {
                                                    let tmp_85 =
                                                        std::pin::pin!(Storage::<16>::new(None));
                                                    let tmp_86 =
                                                        std::pin::pin!(Storage::<16>::new(None));
                                                    ffi::bit_reference_as_bool(tmp_85.create(
                                                        |dst| {
                                                            ffi::vector_at(
                                                                dst,
                                                                in_base_pair,
                                                                *ffi::rb_tree_const_iterator_star(
                                                                    set_iter_3,
                                                                )
                                                                .cast::<i32>()
                                                                    as u64,
                                                            );
                                                        },
                                                    )) && !(ffi::bit_reference_as_bool(
                                                        tmp_86.create(|dst| {
                                                            ffi::vector_at(
                                                                dst,
                                                                fur_tex_set,
                                                                *ffi::rb_tree_const_iterator_star(
                                                                    set_iter_3,
                                                                )
                                                                .cast::<i32>()
                                                                    as u64,
                                                            );
                                                        }),
                                                    ))
                                                } {
                                                    next_point = *ffi::rb_tree_const_iterator_star(
                                                        set_iter_3,
                                                    )
                                                    .cast::<i32>();
                                                }
                                            }
                                            ffi::rb_tree_const_iterator_next_2(set_iter_3);
                                        }
                                    }
                                    if !({
                                        let tmp_81 = std::pin::pin!(Storage::<16>::new(None));
                                        (ffi::bit_reference_as_bool(tmp_81.create(|dst| {
                                            ffi::vector_at(dst, fur_tex_set, next_point as u64);
                                        })) as i32)
                                            == (false as i32)
                                    }) {
                                        break;
                                    }
                                }
                            }
                            i_16 = i_16.wrapping_add(1i32);
                        }
                    }
                }
                {
                    let iter_3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let iter_3 = iter_3_storage.create(|dst| {
                        ffi::map_begin_5(dst, edge_vert_attach);
                    });
                    while {
                        let tmp_87 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different_15(
                            iter_3,
                            tmp_87.create(|dst| {
                                ffi::map_end_10(dst, edge_vert_attach);
                            }),
                        )
                    } {
                        {
                            *(view::elements::<4>(
                                this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_TEX_COORDS2),
                            )
                            .get(
                                ((*ffi::rb_tree_iterator_get_3(iter_3)
                                    .add(PAIR_FIRST_4)
                                    .cast::<i32>())
                                .wrapping_mul(2i32))
                                .wrapping_add(0i32) as u64,
                            ))
                            .cast::<f32>() = *(view::elements::<4>(
                                this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_TEX_COORDS2),
                            )
                            .get(
                                ((*ffi::rb_tree_iterator_get_3(iter_3)
                                    .add(PAIR_SECOND_11)
                                    .cast::<i32>())
                                .wrapping_mul(2i32))
                                .wrapping_add(0i32) as u64,
                            ))
                            .cast::<f32>();
                        }
                        ffi::rb_tree_iterator_next_2(iter_3);
                    }
                }
            }
        }
        let mut next_vert: i32 =
            (view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES)).len())
                .wrapping_div(3i32 as u64) as i32;
        let vert_attach_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_16)));
        let vert_attach_2 = vert_attach_2_storage.create(|dst| {
            ffi::init_vector_19(
                dst,
                (view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES)).len())
                    .wrapping_div(3i32 as u64),
            );
        });
        let attach_base_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
        let attach_base = attach_base_storage.create(|dst| {
            ffi::init_vector_15(
                dst,
                (view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES)).len())
                    .wrapping_div(3i32 as u64),
            );
        });
        let edge_4_storage = std::pin::pin!(Storage::<8>::new(None));
        let _edge_4 = edge_4_storage.create(|dst| {
            ffi::init_pair(dst);
        });
        let mut attach_id: i32 = 0i32;
        let mut v_id: i32 = 0i32;
        {
            let mut i_17: i32 = 0i32;
            let len_7: i32 = view::elements::<4>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES))
                .len() as i32;
            while i_17 < len_7 {
                'body_40: {
                    if ((*(view::elements::<4>(face_attach).get(i_17.wrapping_add(0i32) as u64))
                        .cast::<i32>()
                        == 0i32)
                        && (*(view::elements::<4>(face_attach)
                            .get(i_17.wrapping_add(1i32) as u64))
                        .cast::<i32>()
                            == 0i32))
                        && (*(view::elements::<4>(face_attach).get(i_17.wrapping_add(2i32) as u64))
                            .cast::<i32>()
                            == 0i32)
                    {
                        *(view::elements::<4>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES),
                        )
                        .get(i_17.wrapping_add(0i32) as u64))
                        .cast::<u32>() = 0i32 as u32;
                        *(view::elements::<4>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES),
                        )
                        .get(i_17.wrapping_add(1i32) as u64))
                        .cast::<u32>() = 0i32 as u32;
                        *(view::elements::<4>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES),
                        )
                        .get(i_17.wrapping_add(2i32) as u64))
                        .cast::<u32>() = 0i32 as u32;
                        break 'body_40;
                    }
                    {
                        let mut j_6: u32 = 0i32 as u32;
                        while j_6 < (3i32 as u32) {
                            {
                                v_id = *(view::elements::<4>(
                                    this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES),
                                )
                                .get((i_17 as u32).wrapping_add(j_6) as u64))
                                .cast::<u32>() as i32;
                                attach_id = *(view::elements::<4>(face_attach)
                                    .get((i_17 as u32).wrapping_add(j_6) as u64))
                                .cast::<i32>();
                                if {
                                    let tmp_88 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_89 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::std_equal_6(
                                        tmp_88.create(|dst| {
                                            ffi::map_find_6(
                                                dst,
                                                view::elements::<48>(vert_attach_2)
                                                    .get(v_id as u64),
                                                (&raw mut attach_id).cast::<u8>(),
                                            );
                                        }),
                                        tmp_89.create(|dst| {
                                            ffi::map_end_10(
                                                dst,
                                                view::elements::<48>(vert_attach_2)
                                                    .get(v_id as u64),
                                            );
                                        }),
                                    )
                                } {
                                    if ffi::map_empty(
                                        view::elements::<48>(vert_attach_2).get(v_id as u64),
                                    ) {
                                        *(ffi::map_at_9(
                                            view::elements::<48>(vert_attach_2).get(v_id as u64),
                                            (&raw mut attach_id).cast::<u8>(),
                                        ))
                                        .cast::<i32>() = v_id;
                                        *(view::elements::<4>(attach_base).get(v_id as u64))
                                            .cast::<i32>() = attach_id;
                                    } else {
                                        ffi::vector_push_back_14(
                                            attach_base,
                                            (&raw mut attach_id).cast::<u8>(),
                                        );
                                        ffi::vector_push_back_5(
                                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES),
                                            view::elements::<4>(
                                                this.add(RIGGED_OBJECT_FUR_MODEL)
                                                    .add(MODEL_VERTICES),
                                            )
                                            .get(v_id.wrapping_mul(3i32).wrapping_add(0i32) as u64),
                                        );
                                        ffi::vector_push_back_5(
                                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES),
                                            view::elements::<4>(
                                                this.add(RIGGED_OBJECT_FUR_MODEL)
                                                    .add(MODEL_VERTICES),
                                            )
                                            .get(v_id.wrapping_mul(3i32).wrapping_add(1i32) as u64),
                                        );
                                        ffi::vector_push_back_5(
                                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_VERTICES),
                                            view::elements::<4>(
                                                this.add(RIGGED_OBJECT_FUR_MODEL)
                                                    .add(MODEL_VERTICES),
                                            )
                                            .get(v_id.wrapping_mul(3i32).wrapping_add(2i32) as u64),
                                        );
                                        ffi::vector_push_back_5(
                                            this.add(RIGGED_OBJECT_FUR_MODEL)
                                                .add(MODEL_TEX_COORDS2),
                                            view::elements::<4>(
                                                this.add(RIGGED_OBJECT_FUR_MODEL)
                                                    .add(MODEL_TEX_COORDS2),
                                            )
                                            .get(v_id.wrapping_mul(2i32).wrapping_add(0i32) as u64),
                                        );
                                        ffi::vector_push_back_5(
                                            this.add(RIGGED_OBJECT_FUR_MODEL)
                                                .add(MODEL_TEX_COORDS2),
                                            view::elements::<4>(
                                                this.add(RIGGED_OBJECT_FUR_MODEL)
                                                    .add(MODEL_TEX_COORDS2),
                                            )
                                            .get(v_id.wrapping_mul(2i32).wrapping_add(1i32) as u64),
                                        );
                                        *(view::elements::<4>(
                                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES),
                                        )
                                        .get((i_17 as u32).wrapping_add(j_6) as u64))
                                        .cast::<u32>() = next_vert as u32;
                                        *(ffi::map_at_9(
                                            view::elements::<48>(vert_attach_2).get(v_id as u64),
                                            (&raw mut attach_id).cast::<u8>(),
                                        ))
                                        .cast::<i32>() = {
                                            let previous = next_vert;
                                            next_vert = next_vert.wrapping_add(1i32);
                                            previous
                                        };
                                    }
                                } else {
                                    *(view::elements::<4>(
                                        this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_FACES),
                                    )
                                    .get((i_17 as u32).wrapping_add(j_6) as u64))
                                    .cast::<u32>() = *(ffi::map_at_9(
                                        view::elements::<48>(vert_attach_2).get(v_id as u64),
                                        (&raw mut attach_id).cast::<u8>(),
                                    ))
                                    .cast::<i32>()
                                        as u32;
                                }
                            }
                            j_6 = j_6.wrapping_add(1u32);
                        }
                    }
                }
                i_17 = i_17.wrapping_add(3i32);
            }
        }
        let fur_model_num_vertices: i32 = view::elements::<4>(attach_base).len() as i32;
        ffi::vector_resize_9(
            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_NORMALS),
            (if view::elements::<4>(base_model.add(MODEL_NORMALS)).is_empty() {
                0i32
            } else {
                fur_model_num_vertices.wrapping_mul(3i32)
            }) as u64,
        );
        ffi::vector_resize_9(
            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_TANGENTS),
            (if view::elements::<4>(base_model.add(MODEL_TANGENTS)).is_empty() {
                0i32
            } else {
                fur_model_num_vertices.wrapping_mul(3i32)
            }) as u64,
        );
        ffi::vector_resize_9(
            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_BITANGENTS),
            (if view::elements::<4>(base_model.add(MODEL_BITANGENTS)).is_empty() {
                0i32
            } else {
                fur_model_num_vertices.wrapping_mul(3i32)
            }) as u64,
        );
        ffi::vector_resize_9(
            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_TEX_COORDS),
            fur_model_num_vertices.wrapping_mul(2i32) as u64,
        );
        ffi::vector_resize_14(
            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_BONE_WEIGHTS),
            fur_model_num_vertices as u64,
        );
        ffi::vector_resize_14(
            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_BONE_IDS),
            fur_model_num_vertices as u64,
        );
        ffi::vector_resize_3(
            this.add(RIGGED_OBJECT_FUR_BASE_VERTEX_IDS),
            fur_model_num_vertices as u64,
        );
        {
            let mut i_18: i32 = 0i32;
            while i_18 < fur_model_num_vertices {
                {
                    let base_id: Ptr = view::elements::<4>(attach_base).get(i_18 as u64);
                    *(view::elements::<4>(this.add(RIGGED_OBJECT_FUR_BASE_VERTEX_IDS))
                        .get(i_18 as u64))
                    .cast::<i32>() = *base_id.cast::<i32>();
                    if !view::elements::<4>(base_model.add(MODEL_NORMALS)).is_empty() {
                        *(view::elements::<4>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_NORMALS),
                        )
                        .get(i_18.wrapping_mul(3i32).wrapping_add(0i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(base_model.add(MODEL_NORMALS)).get(
                            ((*base_id.cast::<i32>()).wrapping_mul(3i32)).wrapping_add(0i32) as u64,
                        ))
                        .cast::<f32>();
                        *(view::elements::<4>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_NORMALS),
                        )
                        .get(i_18.wrapping_mul(3i32).wrapping_add(1i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(base_model.add(MODEL_NORMALS)).get(
                            ((*base_id.cast::<i32>()).wrapping_mul(3i32)).wrapping_add(1i32) as u64,
                        ))
                        .cast::<f32>();
                        *(view::elements::<4>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_NORMALS),
                        )
                        .get(i_18.wrapping_mul(3i32).wrapping_add(2i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(base_model.add(MODEL_NORMALS)).get(
                            ((*base_id.cast::<i32>()).wrapping_mul(3i32)).wrapping_add(2i32) as u64,
                        ))
                        .cast::<f32>();
                    }
                    if !view::elements::<4>(base_model.add(MODEL_TANGENTS)).is_empty() {
                        *(view::elements::<4>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_TANGENTS),
                        )
                        .get(i_18.wrapping_mul(3i32).wrapping_add(0i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(base_model.add(MODEL_TANGENTS))
                            .get(
                                ((*base_id.cast::<i32>()).wrapping_mul(3i32)).wrapping_add(0i32)
                                    as u64,
                            ))
                        .cast::<f32>();
                        *(view::elements::<4>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_TANGENTS),
                        )
                        .get(i_18.wrapping_mul(3i32).wrapping_add(1i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(base_model.add(MODEL_TANGENTS))
                            .get(
                                ((*base_id.cast::<i32>()).wrapping_mul(3i32)).wrapping_add(1i32)
                                    as u64,
                            ))
                        .cast::<f32>();
                        *(view::elements::<4>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_TANGENTS),
                        )
                        .get(i_18.wrapping_mul(3i32).wrapping_add(2i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(base_model.add(MODEL_TANGENTS))
                            .get(
                                ((*base_id.cast::<i32>()).wrapping_mul(3i32)).wrapping_add(2i32)
                                    as u64,
                            ))
                        .cast::<f32>();
                    }
                    if !view::elements::<4>(base_model.add(MODEL_BITANGENTS)).is_empty() {
                        *(view::elements::<4>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_BITANGENTS),
                        )
                        .get(i_18.wrapping_mul(3i32).wrapping_add(0i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(base_model.add(MODEL_BITANGENTS))
                            .get(
                                ((*base_id.cast::<i32>()).wrapping_mul(3i32)).wrapping_add(0i32)
                                    as u64,
                            ))
                        .cast::<f32>();
                        *(view::elements::<4>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_BITANGENTS),
                        )
                        .get(i_18.wrapping_mul(3i32).wrapping_add(1i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(base_model.add(MODEL_BITANGENTS))
                            .get(
                                ((*base_id.cast::<i32>()).wrapping_mul(3i32)).wrapping_add(1i32)
                                    as u64,
                            ))
                        .cast::<f32>();
                        *(view::elements::<4>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_BITANGENTS),
                        )
                        .get(i_18.wrapping_mul(3i32).wrapping_add(2i32) as u64))
                        .cast::<f32>() = *(view::elements::<4>(base_model.add(MODEL_BITANGENTS))
                            .get(
                                ((*base_id.cast::<i32>()).wrapping_mul(3i32)).wrapping_add(2i32)
                                    as u64,
                            ))
                        .cast::<f32>();
                    }
                    *(view::elements::<4>(
                        this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_TEX_COORDS),
                    )
                    .get(i_18.wrapping_mul(2i32).wrapping_add(0i32) as u64))
                    .cast::<f32>() = *(view::elements::<4>(base_model.add(MODEL_TEX_COORDS)).get(
                        ((*base_id.cast::<i32>()).wrapping_mul(2i32)).wrapping_add(0i32) as u64,
                    ))
                    .cast::<f32>();
                    *(view::elements::<4>(
                        this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_TEX_COORDS),
                    )
                    .get(i_18.wrapping_mul(2i32).wrapping_add(1i32) as u64))
                    .cast::<f32>() = *(view::elements::<4>(base_model.add(MODEL_TEX_COORDS)).get(
                        ((*base_id.cast::<i32>()).wrapping_mul(2i32)).wrapping_add(1i32) as u64,
                    ))
                    .cast::<f32>();
                    view::Components::<4>::load(
                        view::elements::<16>(base_model.add(MODEL_BONE_WEIGHTS))
                            .get(*base_id.cast::<i32>() as u64),
                    )
                    .store(
                        view::elements::<16>(
                            this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_BONE_WEIGHTS),
                        )
                        .get(i_18 as u64),
                    );
                    view::Components::<4>::load(
                        view::elements::<16>(base_model.add(MODEL_BONE_IDS))
                            .get(*base_id.cast::<i32>() as u64),
                    )
                    .store(
                        view::elements::<16>(this.add(RIGGED_OBJECT_FUR_MODEL).add(MODEL_BONE_IDS))
                            .get(i_18 as u64),
                    );
                }
                i_18 = i_18.wrapping_add(1i32);
            }
        }
        {
            let tmp_90 = std::pin::pin!(Storage::<8>::new(None));
            ffi::vector_resize_18(
                this.add(RIGGED_OBJECT_FUR_MODEL)
                    .add(MODEL_TEX_TRANSFORM_VEC),
                fur_model_num_vertices as u64,
                tmp_90.create(|dst| {
                    (view::Components::<2>::splat(0.0f32)).store(dst);
                }),
            );
        }
        {
            let tmp_91 = std::pin::pin!(Storage::<12>::new(None));
            ffi::vector_resize(
                this.add(RIGGED_OBJECT_FUR_MODEL)
                    .add(MODEL_MORPH_TRANSFORM_VEC),
                fur_model_num_vertices as u64,
                tmp_91.create(|dst| {
                    (view::Components::<3>::splat(0.0f32)).store(dst);
                }),
            );
        }
    }
}

// RiggedObject::MoveRagdollPart
pub(crate) unsafe extern "C" fn rigged_object_move_ragdoll_part(
    this: Ptr,
    label: Ptr,
    position: Ptr,
    _strength_mult: f32,
) {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::sherwood_v3_table_find_2(
                dst,
                this.add(RIGGED_OBJECT_SKELETON)
                    .add(SKELETON_SIMPLE_IK_BONES),
                label,
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::ska_detailv3_equal_2(
                iter,
                tmp.create(|dst| {
                    ffi::sherwood_v3_table_end_2(
                        dst,
                        this.add(RIGGED_OBJECT_SKELETON)
                            .add(SKELETON_SIMPLE_IK_BONES),
                    );
                }),
            )
        } {
            return;
        }
        let sib: Ptr = ffi::templated_iterator_get_2(iter).add(PAIR_SECOND_2);
        let mut bo: Ptr = *((view::elements::<112>(
            this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
        )
        .get(*sib.add(SIMPLE_IK_BONE_BONE_ID).cast::<i32>() as u64))
        .add(PHYSICS_BONE_BULLET_OBJECT))
        .cast::<Ptr>();
        let curr_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let curr_pos = curr_pos_storage.create(|dst| {
            ffi::bullet_object_get_position(bo).store(dst);
        });
        if ffi::vector_at_2(
            this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_FIXED_OBJ),
            *sib.add(SIMPLE_IK_BONE_BONE_ID).cast::<i32>() as u64,
        ) {
            bo = *((view::elements::<112>(
                this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
            )
            .get(
                *(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS))
                    .get(*sib.add(SIMPLE_IK_BONE_BONE_ID).cast::<i32>() as u64))
                .cast::<i32>() as u64,
            ))
            .add(PHYSICS_BONE_BULLET_OBJECT))
            .cast::<Ptr>();
        }
        if ffi::vector_at_2(
            this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_FIXED_OBJ),
            *(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS))
                .get(*sib.add(SIMPLE_IK_BONE_BONE_ID).cast::<i32>() as u64))
            .cast::<i32>() as u64,
        ) {
            bo = *((view::elements::<112>(
                this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
            )
            .get(
                *(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS)).get(
                    *(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS))
                        .get(*sib.add(SIMPLE_IK_BONE_BONE_ID).cast::<i32>() as u64))
                    .cast::<i32>() as u64,
                ))
                .cast::<i32>() as u64,
            ))
            .add(PHYSICS_BONE_BULLET_OBJECT))
            .cast::<Ptr>();
        }
        ffi::bullet_world_create_temp_drag_constraint(
            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                .cast::<Ptr>(),
            bo,
            curr_pos,
            position,
        );
    }
}

// RiggedObject::FixedRagdollPart
pub(crate) unsafe extern "C" fn rigged_object_fixed_ragdoll_part(
    this: Ptr,
    bone_id: i32,
    position: Ptr,
) {
    unsafe {
        let mut bo: Ptr = *((view::elements::<112>(
            this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
        )
        .get(bone_id as u64))
        .add(PHYSICS_BONE_BULLET_OBJECT))
        .cast::<Ptr>();
        if ffi::vector_at_2(
            this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_FIXED_OBJ),
            bone_id as u64,
        ) {
            bo = *((view::elements::<112>(
                this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
            )
            .get(
                *(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS))
                    .get(bone_id as u64))
                .cast::<i32>() as u64,
            ))
            .add(PHYSICS_BONE_BULLET_OBJECT))
            .cast::<Ptr>();
        }
        if ffi::vector_at_2(
            this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_FIXED_OBJ),
            *(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS))
                .get(bone_id as u64))
            .cast::<i32>() as u64,
        ) {
            bo = *((view::elements::<112>(
                this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
            )
            .get(
                *(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS)).get(
                    *(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS))
                        .get(bone_id as u64))
                    .cast::<i32>() as u64,
                ))
                .cast::<i32>() as u64,
            ))
            .add(PHYSICS_BONE_BULLET_OBJECT))
            .cast::<Ptr>();
        }
        let curr_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let curr_pos = curr_pos_storage.create(|dst| {
            ffi::bullet_object_get_position(bo).store(dst);
        });
        ffi::bullet_world_create_bone_constraint(
            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                .cast::<Ptr>(),
            bo,
            curr_pos,
            position,
        );
    }
}

// RiggedObject::SpikeRagdollPart
pub(crate) unsafe extern "C" fn rigged_object_spike_ragdoll_part(
    this: Ptr,
    bone_id: i32,
    start: Ptr,
    end: Ptr,
    pos: Ptr,
) {
    unsafe {
        let mut bo: Ptr = *((view::elements::<112>(
            this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
        )
        .get(bone_id as u64))
        .add(PHYSICS_BONE_BULLET_OBJECT))
        .cast::<Ptr>();
        if ffi::vector_at_2(
            this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_FIXED_OBJ),
            bone_id as u64,
        ) {
            bo = *((view::elements::<112>(
                this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
            )
            .get(
                *(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS))
                    .get(bone_id as u64))
                .cast::<i32>() as u64,
            ))
            .add(PHYSICS_BONE_BULLET_OBJECT))
            .cast::<Ptr>();
        }
        if (*(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS))
            .get(bone_id as u64))
        .cast::<i32>()
            != 1i32.wrapping_neg())
            && ffi::vector_at_2(
                this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_FIXED_OBJ),
                *(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS))
                    .get(bone_id as u64))
                .cast::<i32>() as u64,
            )
        {
            bo = *((view::elements::<112>(
                this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
            )
            .get(
                *(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS)).get(
                    *(view::elements::<4>(this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PARENTS))
                        .get(bone_id as u64))
                    .cast::<i32>() as u64,
                ))
                .cast::<i32>() as u64,
            ))
            .add(PHYSICS_BONE_BULLET_OBJECT))
            .cast::<Ptr>();
        }
        ffi::bullet_world_create_spike_constraint(
            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                .cast::<Ptr>(),
            bo,
            start,
            end,
            pos,
        );
    }
}

// RiggedObject::ClearBoneConstraints
pub(crate) unsafe extern "C" fn rigged_object_clear_bone_constraints(this: Ptr) {
    unsafe {
        ffi::bullet_world_clear_bone_constraints(
            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                .cast::<Ptr>(),
        );
    }
}

// RiggedObject::ApplyPalette
pub(crate) unsafe extern "C" fn rigged_object_apply_palette(
    this: Ptr,
    palette: Ptr,
    _from_socket: bool,
) {
    unsafe {
        let num_iters: u32 = {
            crate::math::scalar::minimum::<u64>(
                view::elements::<12>(this.add(RIGGED_OBJECT_PALETTE_COLORS)).len(),
                view::elements::<48>(palette).len(),
            ) as u32
        };
        {
            let mut i: u32 = 0i32 as u32;
            while i < num_iters {
                {
                    view::Components::<3>::load(
                        (view::elements::<48>(palette).get(i as u64)).add(LABELED_COLOR_COLOR),
                    )
                    .store(
                        view::elements::<12>(this.add(RIGGED_OBJECT_PALETTE_COLORS_SRGB)).get(
                            *((view::elements::<48>(palette).get(i as u64))
                                .add(LABELED_COLOR_CHANNEL))
                            .cast::<i8>() as u64,
                        ),
                    );
                    view::Components::<3>::load(
                        (view::elements::<48>(palette).get(i as u64)).add(LABELED_COLOR_COLOR),
                    )
                    .store(
                        view::elements::<12>(this.add(RIGGED_OBJECT_PALETTE_COLORS)).get(
                            *((view::elements::<48>(palette).get(i as u64))
                                .add(LABELED_COLOR_CHANNEL))
                            .cast::<i8>() as u64,
                        ),
                    );
                    *((view::elements::<12>(this.add(RIGGED_OBJECT_PALETTE_COLORS)).get(
                        *((view::elements::<48>(palette).get(i as u64)).add(LABELED_COLOR_CHANNEL))
                            .cast::<i8>() as u64,
                    ))
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                    .cast::<f32>() = ffi::std_pow(
                        *((view::elements::<12>(this.add(RIGGED_OBJECT_PALETTE_COLORS)).get(
                            *((view::elements::<48>(palette).get(i as u64))
                                .add(LABELED_COLOR_CHANNEL))
                            .cast::<i8>() as u64,
                        ))
                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>(),
                        1.0f32 / 2.2_f32,
                    );
                    *((view::elements::<12>(this.add(RIGGED_OBJECT_PALETTE_COLORS)).get(
                        *((view::elements::<48>(palette).get(i as u64)).add(LABELED_COLOR_CHANNEL))
                            .cast::<i8>() as u64,
                    ))
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                    .cast::<f32>() = ffi::std_pow(
                        *((view::elements::<12>(this.add(RIGGED_OBJECT_PALETTE_COLORS)).get(
                            *((view::elements::<48>(palette).get(i as u64))
                                .add(LABELED_COLOR_CHANNEL))
                            .cast::<i8>() as u64,
                        ))
                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>(),
                        1.0f32 / 2.2_f32,
                    );
                    *((view::elements::<12>(this.add(RIGGED_OBJECT_PALETTE_COLORS)).get(
                        *((view::elements::<48>(palette).get(i as u64)).add(LABELED_COLOR_CHANNEL))
                            .cast::<i8>() as u64,
                    ))
                    .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                    .cast::<f32>() = ffi::std_pow(
                        *((view::elements::<12>(this.add(RIGGED_OBJECT_PALETTE_COLORS)).get(
                            *((view::elements::<48>(palette).get(i as u64))
                                .add(LABELED_COLOR_CHANNEL))
                            .cast::<i8>() as u64,
                        ))
                        .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                        .cast::<f32>(),
                        1.0f32 / 2.2_f32,
                    );
                }
                i = i.wrapping_add(1u32);
            }
        }
    }
}

// RiggedObject::StickItem
pub(crate) unsafe extern "C" fn rigged_object_stick_item(
    this: Ptr,
    id: i32,
    start: Ptr,
    end: Ptr,
    transform: Ptr,
) {
    unsafe {
        let bone: i32 =
            ffi::skeleton_check_ray_collision_bone(this.add(RIGGED_OBJECT_SKELETON), start, end);
        if bone != 1i32.wrapping_neg() {
            let obj: Ptr =
                ffi::scene_graph_get_object_from_id(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(), id);
            if obj.is_null() || ((ffi::object_get_type(obj) as i32) != (ITEM_OBJECT as i32)) {
                ffi::fatal_error_2(c_text(c"Error"), c_text(c"There is no item object %d"), id);
            }
            let io: Ptr = obj;
            let old_vel_storage = std::pin::pin!(Storage::<12>::new(None));
            let old_vel = old_vel_storage.create(|dst| {
                ffi::item_object_get_linear_velocity(io).store(dst);
            });
            ffi::item_object_set_physics_transform(io, transform);
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                ffi::item_object_set_linear_velocity(
                    io,
                    crate::view::Components::<3>::load(tmp.create(|dst| {
                        copy_bytes(old_vel, dst, 12);
                    })),
                );
            }
            let rel_mat_storage = std::pin::pin!(Storage::<64>::new(None));
            let rel_mat = {
                let tmp_2 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
                rel_mat_storage.create(|dst| {
                    ffi::mat4_star(
                        dst,
                        tmp_3.create(|dst| {
                            ffi::invert(
                                dst,
                                tmp_2.create(|dst| {
                                    ffi::bullet_object_get_transform(
                                        dst,
                                        *((view::elements::<112>(
                                            this.add(RIGGED_OBJECT_SKELETON)
                                                .add(SKELETON_PHYSICS_BONES),
                                        )
                                        .get(bone as u64))
                                        .add(PHYSICS_BONE_BULLET_OBJECT))
                                        .cast::<Ptr>(),
                                    );
                                }),
                            );
                        }),
                        transform,
                    );
                })
            };
            {
                let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
                ffi::attached_items_add(
                    this.add(RIGGED_OBJECT_STUCK_ITEMS),
                    io,
                    bone,
                    tmp_4.create(|dst| {
                        ffi::init_mat4(dst, rel_mat);
                    }),
                    *this.add(RIGGED_OBJECT_CHAR_ID).cast::<i32>(),
                    *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                        .cast::<Ptr>(),
                    this.add(RIGGED_OBJECT_SKELETON),
                );
            }
            if !(*this.add(RIGGED_OBJECT_ANIMATED).cast::<bool>()) {
                ffi::item_object_script_reader_activate_physics(
                    (ffi::list_back(
                        this.add(RIGGED_OBJECT_STUCK_ITEMS)
                            .add(ATTACHED_ITEMS_ITEMS),
                    ))
                    .add(ATTACHED_ITEM_ITEM),
                );
                ffi::item_object_script_reader_add_constraint(
                    (ffi::list_back(
                        this.add(RIGGED_OBJECT_STUCK_ITEMS)
                            .add(ATTACHED_ITEMS_ITEMS),
                    ))
                    .add(ATTACHED_ITEM_ITEM),
                    *((view::elements::<112>(
                        this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
                    )
                    .get(bone as u64))
                    .add(PHYSICS_BONE_BULLET_OBJECT))
                    .cast::<Ptr>(),
                );
            }
        }
    }
}

// RiggedObject::StickItemOnBone

// Overgrowth Online: an item another machine stuck in this character, on the
// same bone at the same place on it (this machine shows the body elsewhere)
pub(crate) unsafe extern "C" fn rigged_object_stick_item_on_bone(
    this: Ptr,
    id: i32,
    bone: i32,
    rel_mat: Ptr,
) -> bool {
    unsafe {
        if ((bone < 0i32)
            || (bone
                >= (view::elements::<112>(
                    this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
                )
                .len() as i32)))
            || (*((view::elements::<112>(
                this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
            )
            .get(bone as u64))
            .add(PHYSICS_BONE_BULLET_OBJECT))
            .cast::<Ptr>()
                == NULL)
        {
            return false;
        }
        let obj: Ptr =
            ffi::scene_graph_get_object_from_id(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(), id);
        if obj.is_null() || ((ffi::object_get_type(obj) as i32) != (ITEM_OBJECT as i32)) {
            return false;
        }
        let io: Ptr = obj;
        let old_vel_storage = std::pin::pin!(Storage::<12>::new(None));
        let old_vel = old_vel_storage.create(|dst| {
            ffi::item_object_get_linear_velocity(io).store(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<64>::new(None));
            ffi::item_object_set_physics_transform(
                io,
                tmp_2.create(|dst| {
                    ffi::mat4_star(
                        dst,
                        tmp.create(|dst| {
                            ffi::bullet_object_get_transform(
                                dst,
                                *((view::elements::<112>(
                                    this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
                                )
                                .get(bone as u64))
                                .add(PHYSICS_BONE_BULLET_OBJECT))
                                .cast::<Ptr>(),
                            );
                        }),
                        rel_mat,
                    );
                }),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            ffi::item_object_set_linear_velocity(
                io,
                crate::view::Components::<3>::load(tmp_3.create(|dst| {
                    copy_bytes(old_vel, dst, 12);
                })),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
            ffi::attached_items_add(
                this.add(RIGGED_OBJECT_STUCK_ITEMS),
                io,
                bone,
                tmp_4.create(|dst| {
                    ffi::init_mat4(dst, rel_mat);
                }),
                *this.add(RIGGED_OBJECT_CHAR_ID).cast::<i32>(),
                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                    .cast::<Ptr>(),
                this.add(RIGGED_OBJECT_SKELETON),
            );
        }
        if !(*this.add(RIGGED_OBJECT_ANIMATED).cast::<bool>()) {
            ffi::item_object_script_reader_activate_physics(
                (ffi::list_back(
                    this.add(RIGGED_OBJECT_STUCK_ITEMS)
                        .add(ATTACHED_ITEMS_ITEMS),
                ))
                .add(ATTACHED_ITEM_ITEM),
            );
            ffi::item_object_script_reader_add_constraint(
                (ffi::list_back(
                    this.add(RIGGED_OBJECT_STUCK_ITEMS)
                        .add(ATTACHED_ITEMS_ITEMS),
                ))
                .add(ATTACHED_ITEM_ITEM),
                *((view::elements::<112>(
                    this.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES),
                )
                .get(bone as u64))
                .add(PHYSICS_BONE_BULLET_OBJECT))
                .cast::<Ptr>(),
            );
        }
        true
    }
}

// RiggedObject::UnStickItem
pub(crate) unsafe extern "C" fn rigged_object_un_stick_item(this: Ptr, id: i32) {
    unsafe {
        let mut had: bool = false;
        {
            let range1: Ptr = this
                .add(RIGGED_OBJECT_STUCK_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS);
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
                    let a: Ptr = ffi::list_iterator_star(begin1);
                    {
                        had = had
                            || (ffi::object_get_id(ffi::item_object_script_reader_get(
                                a.add(ATTACHED_ITEM_ITEM),
                            )) == id);
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        ffi::attached_items_remove(this.add(RIGGED_OBJECT_STUCK_ITEMS), id);
        if had {
            ffi::online_send_item_unstick(
                ffi::online_instance(),
                *this.add(RIGGED_OBJECT_CHAR_ID).cast::<i32>(),
                id,
            );
        }
    }
}

// RiggedObject::GetWieldedItemRefs
pub(crate) unsafe extern "C" fn rigged_object_get_wielded_item_refs(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let mut num_wielded: i32 = 0i32;
        {
            let range1: Ptr = this
                .add(RIGGED_OBJECT_ATTACHED_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::list_begin_3(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::list_end_3(dst, range1);
            });
            while ffi::std_different_16(begin1, end1) {
                {
                    let iter: Ptr = ffi::list_const_iterator_star(begin1);
                    {
                        let item: Ptr = iter.add(ATTACHED_ITEM_ITEM);
                        if ffi::object_get_id(ffi::item_object_script_reader_get(item))
                            == *this.add(RIGGED_OBJECT_PRIMARY_WEAPON_ID).cast::<i32>()
                        {
                            num_wielded = num_wielded.wrapping_add(1i32);
                        }
                    }
                }
                ffi::list_const_iterator_next(begin1);
            }
        }
        let wielded_item_refs_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_9)));
        let wielded_item_refs = wielded_item_refs_storage.create(|dst| {
            ffi::init_vector_20(dst, num_wielded as u64);
        });
        num_wielded = 0i32;
        {
            let range1_2: Ptr = this
                .add(RIGGED_OBJECT_ATTACHED_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::list_begin_3(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::list_end_3(dst, range1_2);
            });
            while ffi::std_different_16(begin1_2, end1_2) {
                {
                    let iter_2: Ptr = ffi::list_const_iterator_star(begin1_2);
                    {
                        let item_2: Ptr = iter_2.add(ATTACHED_ITEM_ITEM);
                        if ffi::object_get_id(ffi::item_object_script_reader_get(item_2))
                            == *this.add(RIGGED_OBJECT_PRIMARY_WEAPON_ID).cast::<i32>()
                        {
                            ffi::asset_ref_assign_6(
                                view::elements::<16>(wielded_item_refs).get(
                                    ({
                                        let previous = num_wielded;
                                        num_wielded = num_wielded.wrapping_add(1i32);
                                        previous
                                    } as u64),
                                ),
                                ffi::item_object_item_ref(ffi::item_object_script_reader_get(
                                    item_2,
                                )),
                            );
                        }
                    }
                }
                ffi::list_const_iterator_next(begin1_2);
            }
        }
        ffi::init_vector_21(output, wielded_item_refs);
        output
    }
}

// RiggedObject::SetCharacterScriptGetter
pub(crate) unsafe extern "C" fn rigged_object_set_character_script_getter(this: Ptr, csg: Ptr) {
    unsafe {
        *this
            .add(RIGGED_OBJECT_CHARACTER_SCRIPT_GETTER)
            .cast::<Ptr>() = csg;
    }
}

// RiggedObject::SetPrimaryWeaponID
pub(crate) unsafe extern "C" fn rigged_object_set_primary_weapon_id(this: Ptr, id: i32) {
    unsafe {
        *this.add(RIGGED_OBJECT_PRIMARY_WEAPON_ID).cast::<i32>() = id;
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_9)));
            ffi::character_script_getter_items_changed(
                *this
                    .add(RIGGED_OBJECT_CHARACTER_SCRIPT_GETTER)
                    .cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::rigged_object_get_wielded_item_refs(dst, this);
                }),
            );
        }
    }
}

// DrawAvailableAttachmentSlot
pub(crate) unsafe extern "C" fn draw_available_attachment_slot(
    item_ref: Ptr,
    type_value: u32,
    skeleton: Ptr,
    mirrored: bool,
    list: Ptr,
) {
    unsafe {
        let mut bone_id: i32 = 0i32;
        let rel_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let rel_mat = rel_mat_storage.create(|dst| {
            ffi::load_attach_pose(
                dst,
                ffi::item_get_attach_anim_path(ffi::asset_ref_get_5(item_ref), type_value),
                ffi::item_get_ik_attach(ffi::asset_ref_get_5(item_ref), type_value),
                skeleton,
                (&raw mut bone_id).cast::<u8>(),
                mirrored,
                true,
                0i32,
            );
        });
        if (((bone_id as u32) as u64)
            >= view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES)).len())
            || (*((view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES))
                .get(bone_id as u64))
            .add(PHYSICS_BONE_BULLET_OBJECT))
            .cast::<Ptr>())
            .is_null()
        {
            return;
        }
        let bone_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let bone_mat = bone_mat_storage.create(|dst| {
            ffi::bullet_object_get_transform(
                dst,
                *((view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES))
                    .get(bone_id as u64))
                .add(PHYSICS_BONE_BULLET_OBJECT))
                .cast::<Ptr>(),
            );
        });
        let world_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let world_mat = world_mat_storage.create(|dst| {
            ffi::mat4_star(dst, bone_mat, rel_mat);
        });
        ffi::list_resize(list, ffi::list_size(list).wrapping_add(1i32 as u64));
        let slot_2: Ptr = ffi::list_back_2(list);
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::mat4_get_translation_part(world_mat).store(dst);
            }))
            .store(slot_2.add(ATTACHMENT_SLOT_POS));
        }
        *slot_2.add(ATTACHMENT_SLOT_TYPE).cast::<u32>() = type_value;
        *slot_2.add(ATTACHMENT_SLOT_MIRRORED).cast::<bool>() = mirrored;
    }
}

// DrawAvailableAttachment
pub(crate) unsafe extern "C" fn draw_available_attachment(
    attachment_ref: Ptr,
    skeleton: Ptr,
    mirrored: bool,
    list: Ptr,
) {
    unsafe {
        let mut bone_id: i32 = 0i32;
        let rel_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let rel_mat = rel_mat_storage.create(|dst| {
            ffi::load_attach_pose(
                dst,
                ffi::asset_ref_get_6(attachment_ref).add(ATTACHMENT_ANIM),
                ffi::asset_ref_get_6(attachment_ref).add(ATTACHMENT_IK_CHAIN_LABEL),
                skeleton,
                (&raw mut bone_id).cast::<u8>(),
                mirrored,
                false,
                *ffi::asset_ref_get_6(attachment_ref)
                    .add(ATTACHMENT_IK_CHAIN_BONE)
                    .cast::<i32>(),
            );
        });
        if (((bone_id as u32) as u64)
            >= view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES)).len())
            || (*((view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES))
                .get(bone_id as u64))
            .add(PHYSICS_BONE_BULLET_OBJECT))
            .cast::<Ptr>())
            .is_null()
        {
            return;
        }
        let bone_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let bone_mat = bone_mat_storage.create(|dst| {
            ffi::bullet_object_get_transform(
                dst,
                *((view::elements::<112>(skeleton.add(SKELETON_PHYSICS_BONES))
                    .get(bone_id as u64))
                .add(PHYSICS_BONE_BULLET_OBJECT))
                .cast::<Ptr>(),
            );
        });
        let world_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let world_mat = world_mat_storage.create(|dst| {
            ffi::mat4_star(dst, bone_mat, rel_mat);
        });
        ffi::list_resize(list, ffi::list_size(list).wrapping_add(1i32 as u64));
        let slot_2: Ptr = ffi::list_back_2(list);
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::mat4_get_translation_part(world_mat).store(dst);
            }))
            .store(slot_2.add(ATTACHMENT_SLOT_POS));
        }
        *slot_2.add(ATTACHMENT_SLOT_TYPE).cast::<u32>() = AT_ATTACHMENT;
        ffi::asset_ref_assign_7(slot_2.add(ATTACHMENT_SLOT_ATTACHMENT_REF), attachment_ref);
        *slot_2.add(ATTACHMENT_SLOT_MIRRORED).cast::<bool>() = mirrored;
    }
}

// DrawAvailableAttachmentSlots
pub(crate) unsafe extern "C" fn draw_available_attachment_slots(
    item_ref: Ptr,
    type_value: u32,
    skeleton: Ptr,
    list: Ptr,
) {
    unsafe {
        ffi::draw_available_attachment_slot(item_ref, type_value, skeleton, false, list);
        ffi::draw_available_attachment_slot(item_ref, type_value, skeleton, true, list);
    }
}

// RiggedObject::AvailableItemSlots
pub(crate) unsafe extern "C" fn rigged_object_available_item_slots(
    this: Ptr,
    item_ref: Ptr,
    list: Ptr,
) {
    unsafe {
        if ffi::item_has_attachment(ffi::asset_ref_get_5(item_ref), AT_GRIP) {
            ffi::draw_available_attachment_slots(
                item_ref,
                AT_GRIP,
                this.add(RIGGED_OBJECT_SKELETON),
                list,
            );
        }
        if ffi::item_has_attachment(ffi::asset_ref_get_5(item_ref), AT_SHEATHE) {
            ffi::draw_available_attachment_slots(
                item_ref,
                AT_SHEATHE,
                this.add(RIGGED_OBJECT_SKELETON),
                list,
            );
        }
        let attachment_list: Ptr = ffi::item_get_attachment_list(ffi::asset_ref_get_5(item_ref));
        {
            let range1: Ptr = attachment_list;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::list_begin_4(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::list_end_4(dst, range1);
            });
            while ffi::std_different_17(begin1, end1) {
                {
                    let iter: Ptr = ffi::list_const_iterator_star_2(begin1);
                    {
                        let attachment_ref_storage =
                            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_7)));
                        let attachment_ref = attachment_ref_storage.create(|dst| {
                            ffi::asset_manager_load_sync_8(
                                dst,
                                ffi::engine_get_asset_manager(ffi::engine_instance()),
                                iter,
                            );
                        });
                        {
                            let tmp =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_7)));
                            ffi::draw_available_attachment(
                                tmp.create(|dst| {
                                    ffi::init_asset_ref_6(dst, attachment_ref);
                                }),
                                this.add(RIGGED_OBJECT_SKELETON),
                                false,
                                list,
                            );
                        }
                        if *ffi::asset_ref_get_6(attachment_ref)
                            .add(ATTACHMENT_MIRROR_ALLOWED)
                            .cast::<bool>()
                        {
                            {
                                let tmp_2 =
                                    std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_7)));
                                ffi::draw_available_attachment(
                                    tmp_2.create(|dst| {
                                        ffi::init_asset_ref_6(dst, attachment_ref);
                                    }),
                                    this.add(RIGGED_OBJECT_SKELETON),
                                    true,
                                    list,
                                );
                            }
                        }
                    }
                }
                ffi::list_const_iterator_next_2(begin1);
            }
        }
    }
}

// RiggedObject::AttachItemToSlot
pub(crate) unsafe extern "C" fn rigged_object_attach_item_to_slot(
    this: Ptr,
    item_object: Ptr,
    type_value: u32,
    mirrored: bool,
    attachment_ref: Ptr,
) {
    unsafe {
        // Detach item if it is already attached
        ffi::rigged_object_detach_item(this, item_object);
        // Set up item attachment
        ffi::list_resize_2(
            this.add(RIGGED_OBJECT_ATTACHED_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS),
            (ffi::list_size_2(
                this.add(RIGGED_OBJECT_ATTACHED_ITEMS)
                    .add(ATTACHED_ITEMS_ITEMS),
            ))
            .wrapping_add(1i32 as u64),
        );
        let stuck_item: Ptr = ffi::list_back(
            this.add(RIGGED_OBJECT_ATTACHED_ITEMS)
                .add(ATTACHED_ITEMS_ITEMS),
        );
        let item: Ptr = stuck_item.add(ATTACHED_ITEM_ITEM);
        *item.add(ITEM_OBJECT_SCRIPT_READER_CHAR_ID).cast::<i32>() =
            *this.add(RIGGED_OBJECT_CHAR_ID).cast::<i32>();
        *item.add(ITEM_OBJECT_SCRIPT_READER_HOLDING).cast::<bool>() = true;
        *item
            .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE)
            .cast::<u32>() = type_value;
        *item
            .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR)
            .cast::<bool>() = mirrored;
        if !attachment_ref.is_null() {
            ffi::asset_ref_assign_7(
                item.add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF),
                attachment_ref,
            );
        }
        ffi::item_object_script_reader_set_invalidate_callback(
            item,
            crate::objects::riggedobject::rigged_object_invalidated_item_callback as *const ()
                as Ptr,
            this,
        );
        ffi::item_object_script_reader_attach_to_item_object(item, item_object);
        if (type_value as i32) == (AT_GRIP as i32) {
            ffi::item_object_set_state(ffi::item_object_script_reader_get(item), K_WIELDED);
        } else {
            if (type_value as i32) == (AT_SHEATHE as i32) {
                ffi::item_object_set_state(ffi::item_object_script_reader_get(item), K_SHEATHED);
            }
        }
        if !attachment_ref.is_null() && ffi::asset_ref_valid_5(attachment_ref) {
            {
                let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_7)));
                ffi::rigged_object_set_item_attachment(
                    this,
                    stuck_item,
                    tmp.create(|dst| {
                        ffi::init_asset_ref_6(dst, attachment_ref);
                    }),
                    mirrored,
                );
            }
        } else {
            ffi::rigged_object_set_weapon_offset(this, stuck_item, type_value, mirrored);
        }
        if *this.add(RIGGED_OBJECT_ANIMATED).cast::<bool>() {
            {
                ffi::update_attached_item(
                    stuck_item,
                    this.add(RIGGED_OBJECT_SKELETON),
                    *this.add(RIGGED_OBJECT_MODEL_CHAR_SCALE).cast::<f32>(),
                    this.add(RIGGED_OBJECT_WEAPON_OFFSET),
                    this.add(RIGGED_OBJECT_WEAP_ANIM_INFO_MAP),
                    this.add(RIGGED_OBJECT_WEAPON_OFFSET_RETARGET),
                );
            }
        } else {
            ffi::update_attached_item_ragdoll(
                stuck_item,
                this.add(RIGGED_OBJECT_SKELETON),
                this.add(RIGGED_OBJECT_WEAPON_OFFSET),
            );
        }
    }
}

// RiggedObject::skeleton
pub(crate) unsafe extern "C" fn rigged_object_skeleton(this: Ptr) -> Ptr {
    unsafe { this.add(RIGGED_OBJECT_SKELETON) }
}

// RiggedObject::SetCharScale
pub(crate) unsafe extern "C" fn rigged_object_set_char_scale(this: Ptr, val: f32) {
    unsafe {
        *this.add(RIGGED_OBJECT_CHAR_SCALE).cast::<f32>() = val
            * ffi::character_script_getter_get_default_scale(
                *this
                    .add(RIGGED_OBJECT_CHARACTER_SCRIPT_GETTER)
                    .cast::<Ptr>(),
            );
        *this.add(RIGGED_OBJECT_MODEL_CHAR_SCALE).cast::<f32>() =
            *this.add(RIGGED_OBJECT_CHAR_SCALE).cast::<f32>()
                / ffi::character_script_getter_get_model_scale(
                    *this
                        .add(RIGGED_OBJECT_CHARACTER_SCRIPT_GETTER)
                        .cast::<Ptr>(),
                );
    }
}

// RiggedObject::GetCharScale
pub(crate) unsafe extern "C" fn rigged_object_get_char_scale(this: Ptr) -> f32 {
    unsafe { *this.add(RIGGED_OBJECT_CHAR_SCALE).cast::<f32>() }
}

// RiggedObject::GetRelativeCharScale
pub(crate) unsafe extern "C" fn rigged_object_get_relative_char_scale(this: Ptr) -> f32 {
    unsafe {
        *this.add(RIGGED_OBJECT_CHAR_SCALE).cast::<f32>()
            / ffi::character_script_getter_get_default_scale(
                *this
                    .add(RIGGED_OBJECT_CHARACTER_SCRIPT_GETTER)
                    .cast::<Ptr>(),
            )
    }
}

// RiggedObject::GetShaderNames
pub(crate) unsafe extern "C" fn rigged_object_get_shader_names(this: Ptr, shaders: Ptr) {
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
        ffi::format_string_2(
            *shader_str.cast::<Ptr>(),
            k_shader_str_size,
            c_text(c"%s #GPU_SKINNING"),
            view::characters(
                (ffi::asset_ref_get(this.add(RIGGED_OBJECT_OFC))).add(OBJECT_FILE_SHADER_NAME),
            )
            .first,
        );
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at_11(
                shaders,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, *shader_str.cast::<Ptr>());
                }),
            ))
            .cast::<i32>() = K_PRELOAD_TYPE_ALL as i32;
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at_11(
                shaders,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, *this.add(RIGGED_OBJECT_WATER_CUBE).cast::<Ptr>());
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at_11(
                shaders,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        *this.add(RIGGED_OBJECT_WATER_CUBE_EXPAND).cast::<Ptr>(),
                    );
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        ffi::blood_surface_get_shader_names(this.add(RIGGED_OBJECT_BLOOD_SURFACE), shaders);
    }
}

// AttachedItems::Add
pub(crate) unsafe extern "C" fn attached_items_add(
    this: Ptr,
    io: Ptr,
    bone: i32,
    rel_mat: Ptr,
    char_id: i32,
    _bw: Ptr,
    _skeleton: Ptr,
) {
    unsafe {
        ffi::list_resize_2(
            this.add(ATTACHED_ITEMS_ITEMS),
            (ffi::list_size_2(this.add(ATTACHED_ITEMS_ITEMS))).wrapping_add(1i32 as u64),
        );
        let item: Ptr = ffi::list_back(this.add(ATTACHED_ITEMS_ITEMS));
        *item.add(ATTACHED_ITEM_BONE_ID).cast::<i32>() = bone;
        ffi::mat4_assign(item.add(ATTACHED_ITEM_REL_MAT), rel_mat);
        let iosr: Ptr = item.add(ATTACHED_ITEM_ITEM);
        *iosr.add(ITEM_OBJECT_SCRIPT_READER_STUCK).cast::<bool>() = true;
        *iosr.add(ITEM_OBJECT_SCRIPT_READER_CHAR_ID).cast::<i32>() = char_id;
        ffi::item_object_script_reader_set_invalidate_callback(
            iosr,
            crate::objects::riggedobject::attached_items_invalidated_item_callback as *const ()
                as Ptr,
            this,
        );
        ffi::item_object_script_reader_attach_to_item_object(iosr, io);
    }
}

// AttachedItems::InvalidatedItem
pub(crate) unsafe extern "C" fn attached_items_invalidated_item(this: Ptr, invalidated: Ptr) {
    unsafe {
        {
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = iter_storage.create(|dst| {
                ffi::list_begin(dst, this.add(ATTACHED_ITEMS_ITEMS));
            });
            while {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    iter,
                    tmp.create(|dst| {
                        ffi::list_end(dst, this.add(ATTACHED_ITEMS_ITEMS));
                    }),
                )
            } {
                if ffi::list_iterator_get(iter).add(ATTACHED_ITEM_ITEM) == invalidated {
                    ffi::item_object_activate_physics(ffi::item_object_script_reader_get(
                        ffi::list_iterator_get(iter).add(ATTACHED_ITEM_ITEM),
                    ));
                    {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::list_iterator_assign(
                            iter,
                            tmp_3.create(|dst| {
                                ffi::list_erase(
                                    dst,
                                    this.add(ATTACHED_ITEMS_ITEMS),
                                    tmp_2.create(|dst| {
                                        ffi::init_list_const_iterator(dst, iter);
                                    }),
                                );
                            }),
                        );
                    }
                } else {
                    ffi::list_iterator_next(iter);
                }
            }
        }
    }
}

// AttachedItems::InvalidatedItemCallback
pub(crate) unsafe extern "C" fn attached_items_invalidated_item_callback(
    invalidated: Ptr,
    this_ptr: Ptr,
) {
    unsafe {
        ffi::attached_items_invalidated_item(this_ptr, invalidated);
    }
}

// AttachedItems::Remove
pub(crate) unsafe extern "C" fn attached_items_remove(this: Ptr, id: i32) {
    unsafe {
        {
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = iter_storage.create(|dst| {
                ffi::list_begin(dst, this.add(ATTACHED_ITEMS_ITEMS));
            });
            while {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    iter,
                    tmp.create(|dst| {
                        ffi::list_end(dst, this.add(ATTACHED_ITEMS_ITEMS));
                    }),
                )
            } {
                if ffi::object_get_id(ffi::item_object_script_reader_get(
                    ffi::list_iterator_get(iter).add(ATTACHED_ITEM_ITEM),
                )) == id
                {
                    ffi::item_object_activate_physics(ffi::item_object_script_reader_get(
                        ffi::list_iterator_get(iter).add(ATTACHED_ITEM_ITEM),
                    ));
                    {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::list_iterator_assign(
                            iter,
                            tmp_3.create(|dst| {
                                ffi::list_erase(
                                    dst,
                                    this.add(ATTACHED_ITEMS_ITEMS),
                                    tmp_2.create(|dst| {
                                        ffi::init_list_const_iterator(dst, iter);
                                    }),
                                );
                            }),
                        );
                    }
                } else {
                    ffi::list_iterator_next(iter);
                }
            }
        }
    }
}

// AttachedItems::RemoveAll
pub(crate) unsafe extern "C" fn attached_items_remove_all(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(ATTACHED_ITEMS_ITEMS);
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
                    let item: Ptr = ffi::list_iterator_star(begin1);
                    {
                        ffi::item_object_activate_physics(ffi::item_object_script_reader_get(
                            item.add(ATTACHED_ITEM_ITEM),
                        ));
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
        ffi::list_clear(this.add(ATTACHED_ITEMS_ITEMS));
    }
}

// RiggedTransformedVertexGetter::GetTransformedVertex
pub(crate) unsafe extern "C" fn rigged_transformed_vertex_getter_get_transformed_vertex(
    this: Ptr,
    val: i32,
) -> crate::view::Components<3> {
    unsafe {
        ffi::rigged_object_get_transformed_vertex(
            *this
                .add(RIGGED_TRANSFORMED_VERTEX_GETTER_RIGGED_OBJECT)
                .cast::<Ptr>(),
            val,
        )
    }
}

// Narrow opt-in trace to locate the first different animation stage on seek.
// Hash only the seven initialized pose scalars per bone, never a handle.
pub(crate) unsafe fn trace_pose(rig: Ptr, stage: &'static str) {
    static FROM: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    let Some(from) = *FROM.get_or_init(|| std::env::var("LICH_TRACE_POSE").ok()?.parse().ok())
    else {
        return;
    };
    let Some(tick) = crate::timeline::current_tick() else {
        return;
    };
    if !(from..=from + 12).contains(&tick) || rig.is_null() {
        return;
    }
    unsafe {
        let id = rig.add(RIGGED_OBJECT_CHAR_ID).cast::<i32>().read();
        let pose = view::elements::<28>(rig.add(RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES));
        let mut h = 0xcbf29ce484222325u64;
        for i in 0..pose.len() {
            for v in pose.get(i).cast::<[u32; 7]>().read_unaligned() {
                h = (h ^ u64::from(v)).wrapping_mul(1099511628211);
            }
        }
        eprintln!("Pose {tick} {id} {stage} {h:016x}");
    }
}

pub(crate) mod witness;

mod vertex_source {
    crate::class::derived_class!("29RiggedTransformedVertexGetter","N12BloodSurface23TransformedVertexGetterE";super::rigged_transformed_vertex_getter_get_transformed_vertex);
    pub(super) unsafe fn init(p: crate::Ptr, owner: crate::Ptr) {
        unsafe {
            p.cast::<*const ()>().write(VIRTUALS);
            p.add(8).cast::<crate::Ptr>().write(owner);
        }
    }
}

pub(in crate::objects) mod lifetime;
