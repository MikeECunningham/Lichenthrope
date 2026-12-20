//! Main/engine from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/engine.rs"]
mod ffi;
pub(crate) mod lifetime;
pub(crate) mod state;
pub(crate) mod voxel;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const DEBUG_DRAW_AUX_VISIBLE_SOUND_SPHERES: usize = 0;
const SCENE_GRAPH_SKY: usize = 48;
const SCENE_GRAPH_TERRAIN_OBJECT: usize = 264;
const SCENE_GRAPH_LEVEL: usize = 40;
const SCENE_GRAPH_PARTICLE_SYSTEM: usize = 256;
const PARTICLE_SYSTEM_SCRIPT_CONTEXT: usize = 8;
const ENGINE_STATE_TYPE: usize = 0;
const ENGINE_STATE_POP_PAST: usize = 4;
const ENGINE_STATE_ID: usize = 8;
const ENGINE_STATE_PATH: usize = 40;
const ENGINE_STATE_CAMPAIGN: usize = 4152;
const ENGINE_PLAYER_MENUS: usize = 16448;
const ENGINE_SCENEGRAPH: usize = 16256;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_GUI: usize = 8;
const ENGINE_SCRIPTABLE_MENU: usize = 16440;
const ENGINE_PARTICLE_TYPES: usize = 16088;
const ENGINE_SOUND: usize = 15328;
const ENGINE_ASSET_MANAGER: usize = 15344;
const ENGINE_AS_NETWORK: usize = 16144;
const ENGINE_LIP_SYNC_SYSTEM: usize = 16096;
const MAP_EDITOR_STATE: usize = 0;
const ENGINE_PAUSED: usize = 47;
const ENGINE_WAITING_FOR_INPUT: usize = 6648;
const SDL_EVENT_TYPE: usize = 0;
const ENGINE_LOADING_MUTEX: usize = 16392;
const GRAPHICS_SDL_WINDOW: usize = 184;
const ENGINE_LAST_LOADING_INPUT_TIME: usize = 16244;
const SDL_EVENT_KEY: usize = 0;
const SDL_KEYBOARD_EVENT_KEYSYM: usize = 16;
const SDL_KEYSYM_SCANCODE: usize = 0;
const SDL_KEYBOARD_EVENT_REPEAT: usize = 13;
const SDL_EVENT_CBUTTON: usize = 0;
const SDL_CONTROLLER_BUTTON_EVENT_BUTTON: usize = 12;
const SDL_KEYSYM_SYM: usize = 4;
const ENGINE_CURRENT_ENGINE_STATE: usize = 368;
const SDL_EVENT_WINDOW: usize = 0;
const SDL_WINDOW_EVENT_EVENT: usize = 12;
const ENGINE_RESIZE_EVENT_FRAME_COUNTER: usize = 20632;
const ENGINE_RESIZE_VALUE: usize = 20636;
const SDL_WINDOW_EVENT_DATA1: usize = 16;
const SDL_WINDOW_EVENT_DATA2: usize = 20;
const INPUT_IGNORE_MOUSE_FRAME: usize = 16;
const ENGINE_LEVEL_LOADED: usize = 20564;
const INPUT_DEBUG_KEYS: usize = 1;
const PLAYER_INPUT_KEY_DOWN: usize = 8;
const KEY_STATE_COUNT: usize = 0;
const ENGINE_SLOW_MOTION: usize = 82;
const ENGINE_USER_PAUSED: usize = 48;
const GRAPHICS_QUEUED_SCREENSHOT: usize = 248;
const GRAPHICS_SCREENSHOT_MODE: usize = 292;
const GRAPHICS_PRE_SCREENSHOT_MEDIA_MODE_STATE: usize = 288;
const PLAYER_INPUT_ENABLED: usize = 0;
const PLAYER_INPUT_REMOTE_CONTROLLED: usize = 1;
const PAIR_SECOND: usize = 32;
const ENGINE_CURRENT_MENU_PLAYER: usize = 88;
const SHADERS_CREATE_PROGRAM_WARNING: usize = 4196;
const ENGINE_CURSOR: usize = 15112;
const VOXEL_SPAN_HEIGHT: usize = 0;
const VOXEL_FIELD_VOXEL_FIELD_DIMS: usize = 24;
const VOXEL_FIELD_VOXEL_SIZE: usize = 60;
const VOXEL_FIELD_VOXEL_FIELD_BOUNDS: usize = 36;
const VOXEL_FIELD_SPANS: usize = 0;
const MAT4_ENTRIES: usize = 0;
const SCENE_GRAPH_COLLIDE_OBJECTS: usize = 13144;
const ENV_OBJECT_BULLET_OBJECT: usize = 680;
const ENV_OBJECT_MODEL_ID: usize = 1072;
const TERRAIN_OBJECT_BULLET_OBJECT: usize = 656;
const TERRAIN_OBJECT_TERRAIN: usize = 664;
const BULLET_OBJECT_SHAPE: usize = 160;
const OBJECT_SCENEGRAPH: usize = 344;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const BULLET_OBJECT_BODY: usize = 152;
const MODEL_FACES: usize = 200;
const MODEL_VERTICES: usize = 8;
const PAIR_FIRST: usize = 0;
const SCENE_GRAPH_MOVEMENT_OBJECTS: usize = 13336;
const MOVEMENT_OBJECT_AS_CONTEXT: usize = 1056;
const OBJECT_ENABLED: usize = 45;
const MOVEMENT_OBJECT_CONTROLLED: usize = 792;
const MOVEMENT_OBJECT_CAMERA_ID: usize = 1212;
const MOVEMENT_OBJECT_UPDATE_SCRIPT_COUNTER: usize = 1200;
const MOVEMENT_OBJECT_UPDATE_SCRIPT_PERIOD: usize = 1204;
const MOVEMENT_OBJECT_POSITION: usize = 1492;
const MOVEMENT_OBJECT_VELOCITY: usize = 1504;
const AS_CONTEXT_MODULE: usize = 4488;
const SCENE_GRAPH_ITEM_OBJECTS: usize = 13408;
const BULLET_WORLD_DYNAMIC_OBJECTS: usize = 168;
const SCENE_GRAPH_ABSTRACT_BULLET_WORLD: usize = 33408;
const SKELETON_PHYSICS_BONES: usize = 112;
const PHYSICS_BONE_BULLET_OBJECT: usize = 8;
const MOD_INSTANCE_PATH: usize = 264;
const MOD_INSTANCE_ID: usize = 296;
const MOD_INSTANCE_VERSION: usize = 555;
pub(crate) const ENGINE_SAVE_FILE: usize = 256;
const CONFIG_SHADOW_MAP: usize = 48;
const ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING: usize = 83;
const TIMER_TIMESTEP: usize = 8;
const ENGINE_QUEUED_ENGINE_STATE: usize = 14968;
const ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED: usize = 85;
const ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_QUIT_IF_NOT_CANCELLED: usize = 84;
const ENGINE_CHECK_SAVE_LEVEL_CHANGES_LAST_RESULT: usize = 86;
const ENGINE_STATE_ACTION_TYPE: usize = 4176;
const ENGINE_STATE_HISTORY: usize = 6656;
const ENGINE_STATE_ACTION_STATE: usize = 8;
const LICH_STATE_SKIP: usize = 0;
const LICH_STATE_SAME_TYPE: usize = 1;
const LICH_STATE_SAME_ID: usize = 2;
const ENGINE_STATE_ACTION_ALLOW_GAME_EXIT: usize = 0;
const CAMPAIGN_LEVELS: usize = 928;
const LEVEL_ID: usize = 0;
const AS_DATA_SCENEGRAPH: usize = 0;
const ENGINE_GUI: usize = 320;
const AS_DATA_GUI: usize = 8;
const ENGINE_LATEST_MENU_PATH: usize = 10856;
const ENGINE_QUEUED_LEVEL: usize = 16456;
const TIMER_UPDATES_SINCE_LAST_FRAME: usize = 28;
const ENGINE_QUITTING: usize = 46;
const SCENE_GRAPH_LEVEL_PATH: usize = 712;
const ENGINE_POPUP_MUTEX: usize = 15048;
const ENGINE_PENDING_POPUPS: usize = 15088;
const PAIR_FIRST_2: usize = 0;
const PAIR_SECOND_2: usize = 32;
const ENGINE_FINISHED_LOADING_TIME: usize = 16432;
const ENGINE_LOAD_SCREEN_TIP: usize = 4600;
const TIMER_TIMESTEP_ERROR: usize = 12;
const TIMER_WALL_TIME: usize = 20;
const TIMER_WALL_TICKS: usize = 24;
const ENGINE_AVATAR_CONTROL_MANAGER: usize = 20664;
const SCENE_GRAPH_FLARES: usize = 56;
const TIMER_GAME_TIME: usize = 16;
const SCENE_GRAPH_VISIBLE_STATIC_MESHES: usize = 13192;
const SCENE_GRAPH_OBJECT_IDS_TO_DELETE: usize = 13552;
const AS_CONTEXT_PROFILER: usize = 4392;
const TIMER_TIME_SCALE: usize = 4;
const ENGINE_CURRENT_GLOBAL_SCALE_MULT: usize = 20644;
const ENGINE_LEVEL_UPDATED: usize = 16248;
const ENGINE_TRACKED_LEVEL_FOCUS: usize = 45;
const ENGINE_CACHE_GENERATION_PATHS: usize = 16;
const ENGINE_BACK_TO_MENU: usize = 8;
const ENGINE_FRAME_COUNTER: usize = 20648;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_DEPTH_WRITE: usize = 3;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_BLEND_SRC: usize = 4;
const GL_STATE_BLEND_DST: usize = 8;
const GRAPHICS_VIEWPORT_DIM: usize = 1088;
const GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS: usize = 1160;
const GRAPHICS_SCREEN_COLOR_TEX: usize = 1404;
const GRAPHICS_SCENE_DIMS: usize = 1440;
const GRAPHICS_POST_COLOR_TEX: usize = 1456;
const GRAPHICS_RENDER_DIMS: usize = 1756;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const GRAPHICS_POST_EFFECTS: usize = 196;
const POST_EFFECTS_TEMP_SCREEN_TEX: usize = 0;
const SHADERS_BOUND_PROGRAM: usize = 48;
const GRAPHICS_CONFIG: usize = 100;
const GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT: usize = 4;
const CAMERA_PREV_VIEW_MAT: usize = 596;
const GRAPHICS_SCREEN_VEL_TEX: usize = 1408;
const GRAPHICS_PURE_NOISE_REF: usize = 232;
const GRAPHICS_SCREEN_DEPTH_TEX: usize = 1412;
const POST_EFFECTS_MOTION_BLUR_TEX: usize = 8;
const CAMERA_FAR_BLUR_AMOUNT: usize = 664;
const CAMERA_NEAR_BLUR_AMOUNT: usize = 660;
const CAMERA_NEAR_SHARP_DIST: usize = 668;
const CAMERA_FAR_SHARP_DIST: usize = 672;
const CAMERA_NEAR_BLUR_TRANSITION_SIZE: usize = 676;
const CAMERA_FAR_BLUR_TRANSITION_SIZE: usize = 680;
const GRAPHICS_HDR_BLACK_POINT: usize = 992;
const GRAPHICS_HDR_WHITE_POINT: usize = 988;
const CAMERA_TINT: usize = 572;
const CAMERA_VIGNETTE_TINT: usize = 584;
const POST_EFFECTS_TONE_MAPPED_TEX: usize = 4;
const GRAPHICS_HDR_BLOOM_MULT: usize = 996;
const GRAPHICS_NOISE_REF: usize = 216;
const GRAPHICS_MULTISAMPLE_TARGET: usize = 1164;
const GRAPHICS_SCENE_TARGET: usize = 1292;
const RENDER_TARGET_NUM_COLOR: usize = 96;
const GRAPHICS_DRAWING_SHADOW: usize = 1004;
const ENGINE_VIEW_OVERRIDE: usize = 49;
const ENGINE_VIEW_OVERRIDE_POS: usize = 52;
const ENGINE_VIEW_OVERRIDE_TARGET: usize = 64;
const ENGINE_VIEW_OVERRIDE_FOV: usize = 76;
const SCENE_GRAPH_OBJECTS: usize = 13120;
const OBJECT_PARENT: usize = 240;
const ENGINE_ACTIVE_SCREEN_START: usize = 4584;
const ENGINE_ACTIVE_SCREEN_END: usize = 4592;
const GRAPHICS_DEPTH_PREPASS: usize = 192;
const CAMERA_FRUSTUM_PLANES: usize = 684;
const SCENE_GRAPH_LIGHT_PROBE_COLLECTION: usize = 272;
const SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION: usize = 584;
const GRAPHICS_POST_SHADER_NAME: usize = 1464;
const ENGINE_STARTED_LOADING_TIME: usize = 16240;
const ENGINE_LEVEL_HAS_SCREENSHOT: usize = 224;
const ENGINE_LOADING_SCREEN_LOGO: usize = 144;
const ENGINE_LEVEL_SCREENSHOT: usize = 232;
const ENGINE_LOADING_SCREEN_OG_LOGO: usize = 160;
const ENGINE_FONT_RENDERER: usize = 16232;
const TEXT_ATLAS_RENDERER_NUM_CHARACTERS: usize = 0;
const NATIVE_LOADING_TEXT_BUF: usize = 40;
const TEXT_METRICS_BOUNDS: usize = 8;
const RECT_LEFT: usize = 0;
const RECT_BOTTOM: usize = 4;
const RECT_RIGHT: usize = 8;
const RECT_TOP: usize = 12;
const CAMERA_FLEXIBLE_FOV: usize = 1232;
const MODEL_MIN_COORDS: usize = 368;
const MODEL_MAX_COORDS: usize = 380;
const SCENE_GRAPH_PRIMARY_LIGHT: usize = 0;
const SCENE_LIGHT_POS: usize = 0;
const SCENE_GRAPH_VISIBLE_STATIC_MESHES_SHADOW_CACHE_BOUNDS: usize = 13216;
const SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_IGNORED: usize = 17;
const SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_CALCULATED: usize = 16;
const SCENE_GRAPH_TERRAIN_OBJECTS_SHADOW_CACHE_BOUNDS: usize = 13288;
const ENV_OBJECT_ATTACHED: usize = 1080;
const SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MIN_BOUNDS: usize = 0;
const SCENE_GRAPH_TERRAIN_OBJECTS: usize = 13264;
const SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MAX_BOUNDS: usize = 8;
const GRAPHICS_STATIC_SHADOW_TARGET: usize = 428;
const GRAPHICS_SHADOW_RES: usize = 1000;
const GRAPHICS_CASCADE_SHADOW_RES: usize = 312;
const GRAPHICS_SIMPLE_SHADOW_MAT: usize = 908;
const GRAPHICS_CASCADE_SHADOW_COLOR_TARGET: usize = 540;
const GRAPHICS_CASCADE_SHADOW_COLOR_REF: usize = 308;
const SHADOW_CASCADE_PARAMS_VIEWPORT: usize = 640;
const GRAPHICS_CASCADE_SHADOW_MAT: usize = 652;
const SHADOW_CASCADE_PARAMS_PROJ_VIEW_MATRIX: usize = 0;
const SHADOW_CASCADE_PARAMS_FRUSTUM_PLANES: usize = 256;
const GRAPHICS_CASCADE_SHADOW_TARGET: usize = 316;
const X: usize = 0;
const Y: usize = 4;
const Z: usize = 8;
const W: usize = 12;
const TEXTURE_REF_ID: usize = 0;
const ENGINE_DEBUG_LOCAL_SPLIT_SCREEN: usize = 44;
const ENGINE_FORCED_SPLIT_SCREEN_MODE: usize = 40;
const PLAYER_STATE_LOCAL_INDEX: usize = 8;
const PLAYER_STATE_OBJECT_ID: usize = 56;
const PATH_SOURCE: usize = 4100;
const PATH_MOD_SOURCE: usize = 0;
const ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM: usize = 1016;
const ENV_OBJECT_LEDGE_LINES: usize = 1040;
const ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY: usize = 1068;
const IM_VEC2_X: usize = 0;
const ENGINE_DRAW_FRAME: usize = 6736;
const GAME_CURSOR_VISIBLE: usize = 0;
const ENGINE_AVATAR_IDS: usize = 20584;
const ENGINE_NUM_AVATARS: usize = 20568;
const ENGINE_RENDERED_VIEW_COUNT: usize = 20572;
const SCENE_GRAPH_REFLECTION_DATA_LOADED: usize = 697;
const REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF: usize = 652;
const SCENE_GRAPH_REF_CAP_MATRIX: usize = 616;
const SCENE_GRAPH_REF_CAP_MATRIX_INVERSE: usize = 640;
const SCENE_GRAPH_SUB_CUBEMAPS: usize = 672;
const SCENE_GRAPH_CUBEMAPS_NEED_REFRESH: usize = 696;
const SCENE_GRAPH_CUBEMAPS: usize = 664;
const GRAPHICS_CONFIG_DYNAMIC_CHARACTER_CUBEMAP: usize = 0;
const MOVEMENT_OBJECT_VISIBLE: usize = 1216;
const RIGGED_OBJECT_CUBE_MAP: usize = 1040;
const LIGHT_PROBE_COLLECTION_TO_PROCESS: usize = 144;
const LIGHT_PROBE_UPDATE_ENTRY_ID: usize = 0;
const SCENE_LIGHT_INTENSITY: usize = 24;
const LIGHT_PROBE_UPDATE_ENTRY_PASS: usize = 4;
const LIGHT_PROBE_COLLECTION_CUBE_MAP: usize = 0;
const LIGHT_PROBE_POS: usize = 4;
const LIGHT_PROBE_AMBIENT_CUBE_COLOR: usize = 20;
const LIGHT_PROBE_AMBIENT_CUBE_COLOR_BUF: usize = 92;
const LIGHT_PROBE_COLLECTION_LIGHT_PROBES: usize = 8;
const GRAPHICS_RENDER_OUTPUT_DIMS: usize = 1764;
const LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED: usize = 292;
const SCENE_GRAPH_LIGHT_VOLUME_OBJECTS: usize = 13528;
const LIGHT_VOLUME_OBJECT_DIRTY: usize = 648;
const ALLOCATION_STACK: usize = 0;
const LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX: usize = 4;
const REFLECTION_CAPTURE_OBJECT_DIRTY: usize = 648;
const REFLECTION_CAPTURE_OBJECT_AVG_COLOR: usize = 656;
const ENGINE_VIEW_OVERRIDE_GUI: usize = 80;
const IM_VEC2_Y: usize = 4;
const GRAPHICS_NAV_MESH_OUT_OF_DATE: usize = 1720;
const ENGINE_FPS_LABEL_STR: usize = 16264;
const ENGINE_FRAME_TIME_LABEL_STR: usize = 16328;
const ENGINE_FIRST_LEVEL_DRAWN: usize = 248;
const ENGINE_PRINTED_RENDERING_ERROR_MESSAGE: usize = 20656;
const SHADERS_SHADER_DIR_PATH: usize = 56;
const ASSET_ALL_LEVELS: usize = 64;
const ASSET_LEVEL_NAME: usize = 32;
const ASSET_PATH: usize = 0;
const ASSET_ASSET_TYPE: usize = 68;
const ASSET_LOAD_FLAGS: usize = 72;
const PHYSICS_GRAVITY: usize = 0;
const SCENE_GRAPH_PLANT_BULLET_WORLD: usize = 33416;
const ENGINE_LOADING_IN_PROGRESS: usize = 6744;
const ENGINE_NPC_AVATAR_IDS: usize = 20608;
const ENGINE_NUM_NPC_AVATARS: usize = 20576;
const SHADERS_LEVEL_PATH: usize = 88;
const ENGINE_LATEST_LEVEL_PATH: usize = 6748;
const ENGINE_LOADING_SCREEN_OG_LOGO_CASUAL: usize = 176;
const ENGINE_LOADING_SCREEN_OG_LOGO_HARDCORE: usize = 192;
const ENGINE_LOADING_SCREEN_OG_LOGO_EXPERT: usize = 208;
const TIMER_FRAME_COUNT: usize = 40;
const ENGINE_MENU_PAUSED: usize = 81;
const LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED: usize = 291;
const PARTICLE_SYSTEM_PARTICLE_TYPES: usize = 0;
const FLARES_SCENEGRAPH: usize = 0;
const LIGHT_PROBE_COLLECTION_SHOW_PROBES: usize = 289;
const ONLINE_EDIT_SYNC: usize = 5008;
const LEVEL_LOADING_SCREEN: usize = 80;
const LOADING_SCREEN_IMAGE: usize = 0;
const MOD_INSTANCE_LEVELS: usize = 9040;
const LEVEL_PATH: usize = 355;
const MOD_INSTANCE_CAMPAIGNS: usize = 9064;
const INPUT_CURSOR: usize = 24;
const MANIFEST_XML_PARSER_MANIFEST: usize = 8;
const MANIFEST_BUILDER_RESULTS: usize = 0;
const BUILDER_RESULT_TYPE: usize = 128;
const BUILDER_RESULT_DEST: usize = 0;
const TIMER_TARGET_TIME_SCALE: usize = 0;
const SCRIPTABLE_UI_AS_CONTEXT: usize = 88;
const CAMPAIGN_ID: usize = 0;
const CAMPAIGN_MAIN_SCRIPT: usize = 644;
const SCRIPT_FILE_CACHE_FILES: usize = 0;
const PAIR_SECOND_3: usize = 32;
const SCRIPT_FILE_LATEST_MODIFICATION: usize = 4232;
const RELOAD: u32 = 3u32;
const K_ENGINE_NO_STATE: u32 = 0u32;
const K_ENGINE_LEVEL_STATE: u32 = 1u32;
const K_ENGINE_EDITOR_LEVEL_STATE: u32 = 2u32;
const K_ENGINE_SCRIPTABLE_UI_STATE: u32 = 3u32;
const K_ENGINE_CAMPAIGN_STATE: u32 = 4u32;
const INFO: u32 = 4u32;
const K_IN_GAME: u32 = 0u32;
const SDL_QUIT: u32 = 256u32;
const ERROR: u32 = 16u32;
const SDL_WINDOW_INPUT_FOCUS: u32 = 512u32;
const SDL_MOUSEBUTTONDOWN: u32 = 1025u32;
const SDL_KEYDOWN: u32 = 768u32;
const SDL_JOYBUTTONDOWN: u32 = 1539u32;
const SDL_KEYUP: u32 = 769u32;
const SDL_JOYBUTTONUP: u32 = 1540u32;
const SDL_TEXTINPUT: u32 = 771u32;
const SDL_MOUSEWHEEL: u32 = 1027u32;
const SDLK_ESCAPE: u32 = 27u32;
const IM_GUI_POPUP_FLAGS_ANY_POPUP: u32 = 384u32;
const SDL_WINDOWEVENT: u32 = 512u32;
const SDL_WINDOWEVENT_FOCUS_LOST: u32 = 13u32;
const SDL_WINDOWEVENT_FOCUS_GAINED: u32 = 12u32;
const SDL_WINDOWEVENT_RESIZED: u32 = 5u32;
const SDL_SCANCODE_TAB: u32 = 43u32;
const KIMF_PLAYING: u32 = 2u32;
const K_PAUSE: u32 = 41u32;
const KIMF_LEVEL_EDITOR_GENERAL: u32 = 4u32;
const K_NEW_LEVEL: u32 = 44u32;
const K_OPEN_LEVEL: u32 = 45u32;
const K_GAMEPLAY: u32 = 0u32;
const K_TRANSPARENT_GAMEPLAY: u32 = 1u32;
const K_QUIT: u32 = 0u32;
const KIMF_MENU: u32 = 1u32;
const K_BACK: u32 = 1u32;
const K_PRINT_OBJECTS: u32 = 40u32;
const K_TOGGLE_LEVEL_LOAD_STRESS: u32 = 43u32;
const K_LOAD_ITEM_SEARCH: u32 = 48u32;
const K_OPEN_CUSTOM_EDITOR: u32 = 51u32;
const HOTSPOT_OBJECT: u32 = 26u32;
const K_MAKE_SELECTED_CHARACTER_SAVED_CORPSE: u32 = 49u32;
const K_REVIVE_SELECTED_CHARACTER_AND_UNSAVE_CORPSE: u32 = 50u32;
const K_REFRESH: u32 = 42u32;
const KIMF_ANY: u32 = 268435455u32;
const SDL_SCANCODE_8: u32 = 37u32;
const KMOD_CTRL: u32 = 192u32;
const KMOD_ALT: u32 = 768u32;
const KMOD_GUI: u32 = 3072u32;
const KMOD_SHIFT: u32 = 3u32;
const SDL_SCANCODE_P: u32 = 19u32;
const SDL_SCANCODE_F1: u32 = 58u32;
const PERSISTENT: u32 = 3u32;
const ENV_OBJECT: u32 = 20u32;
const TERRAIN_TYPE: u32 = 11u32;
const TRIANGLE_MESH_SHAPE_PROXYTYPE: u32 = 21u32;
const SCALED_TRIANGLE_MESH_SHAPE_PROXYTYPE: u32 = 22u32;
const FATAL: u32 = 32u32;
const MOVEMENT_OBJECT: u32 = 21u32;
const AS_TYPEID_BOOL: u32 = 1u32;
const AS_TYPEID_FLOAT: u32 = 10u32;
const AS_TYPEID_INT32: u32 = 4u32;
const AS_TYPEID_UINT32: u32 = 8u32;
const AS_TYPEID_DOUBLE: u32 = 11u32;
const K_ANY_PATH: u32 = 31u32;
const K_ENGINE_STATE_ACTION_PUSH_STATE: u32 = 0u32;
const DEFAULT_CURSOR: u32 = 0u32;
const K_ENGINE_STATE_ACTION_POP_STATE: u32 = 1u32;
const K_BAKE_GI: u32 = 37u32;
const K_ENGINE_STATE_ACTION_POP_UNTIL_TYPE: u32 = 2u32;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_STATIC: u32 = 4u32;
const K_FINAL: u32 = 1u32;
const K_STRAIGHT: u32 = 0u32;
const K_VIEWPORT: u32 = 0u32;
const K_SCREEN: u32 = 1u32;
const K_DEPTH_PRE_PASS: u32 = 2u32;
const K_SHARP: u32 = 1u32;
const K_PREVIEW_CAMERA: u32 = 2u32;
const K_VBO_ELEMENT: u32 = 1u32;
const INFO_HEIGHT: u32 = 2u32;
const K_TEXT_ATLAS_MONO: u32 = 0u32;
const K_TEXT_SHADOW: u32 = 1u32;
const K_TEXTURE: u32 = 2u32;
const K_STATIC_ONLY: u32 = 0u32;
const K_DEPTH_SHADOW: u32 = 0u32;
const DD_XRAY: u32 = 1u32;
const K_STATIC_AND_DYNAMIC: u32 = 1u32;
const K_DEPTH_ALL_SHADOW_CASCADES: u32 = 1u32;
const K_FORCED_MODE_SPLIT: u32 = 2u32;
const K_FORCED_MODE_NONE: u32 = 0u32;
const K_ABS_PATH: u32 = 8u32;
const YES_OVERWRITE: u32 = 1u32;
const IM_GUI_COND_ALWAYS: u32 = 1u32;
const IM_GUI_WINDOW_FLAGS_NO_DECORATION: u32 = 43u32;
const IM_GUI_WINDOW_FLAGS_NO_INPUTS: u32 = 786944u32;
const IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE: u32 = 64u32;
const IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS: u32 = 256u32;
const IM_GUI_WINDOW_FLAGS_NO_FOCUS_ON_APPEARING: u32 = 4096u32;
const IM_GUI_WINDOW_FLAGS_NO_NAV: u32 = 786432u32;
const REFLECTION_CAPTURE_OBJECT: u32 = 41u32;
const MIPMAPS: u32 = 0u32;
const SPHERE: u32 = 1u32;
const K_WINDOW: u32 = 0u32;
const DELETE_ON_DRAW: u32 = 0u32;
const K_RENDER: u32 = 1u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const OK: u32 = 2u32;
const TEXTURE_ASSET: u32 = 26u32;
const PX_NOCONVERT: u32 = 4u32;
const PX_NOREDUCE: u32 = 16u32;
const PX_NOMIPMAP: u32 = 2u32;
const K_IDLE: u32 = 1u32;
const LIGHT_PROBE_OBJECT: u32 = 36u32;
const WARNING: u32 = 8u32;
const K_MONO_FONT_PATH: u32 = 2u32;
const K_TEXT_ATLAS_DYNAMIC: u32 = 1u32;
const K_DYNAMIC_FONT_PATH: u32 = 3u32;
const PX_SRGB: u32 = 1u32;
const K_ENGINE_STATE_ACTION_POP_UNTIL_ID: u32 = 3u32;

// PushGPUProfileRange
pub(crate) unsafe extern "C" fn push_gpu_profile_range(_cstr: Ptr) {
    {}
}

// PopGPUProfileRange
pub(crate) unsafe extern "C" fn pop_gpu_profile_range() {
    {}
}

// RequestLiveUpdate
pub(crate) unsafe extern "C" fn request_live_update() {
    unsafe {
        *ffi::global_live_update_countdown().cast::<i32>() = 10i32;
    }
}

// LiveUpdate
pub(crate) unsafe extern "C" fn live_update(
    scenegraph: Ptr,
    asset_manager: Ptr,
    scriptable_ui: Ptr,
) {
    unsafe {
        let input: Ptr = ffi::input_instance();
        let graphics: Ptr = ffi::graphics_instance();
        let engine: Ptr = ffi::engine_instance();
        if ffi::config_primary_source_modified(ffi::global_config()) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::config_load(
                    ffi::global_config(),
                    tmp.create(|dst| {
                        ffi::config_get_primary_path(dst, ffi::global_config());
                    }),
                );
            }
            {
                ffi::engine_set_game_speed(
                    engine,
                    crate::internal::config::lookup::float("global_time_scale_mult"),
                    true,
                );
            }
            ffi::input_set_from_config(input, ffi::global_config());
            ffi::graphics_set_from_config(graphics, ffi::global_config(), true);
            {
                ffi::camera_set_auto_camera(
                    ffi::active_cameras_get(),
                    crate::internal::config::lookup::boolean("auto_camera"),
                );
            }
            ffi::graphics_init_screen(graphics);
            {
                *ffi::debug_draw_aux_instance()
                    .add(DEBUG_DRAW_AUX_VISIBLE_SOUND_SPHERES)
                    .cast::<bool>() =
                    crate::internal::config::lookup::boolean("visible_sound_spheres");
            }
            {
                ffi::threaded_sound_set_music_volume(
                    ffi::engine_get_sound(engine),
                    crate::internal::config::lookup::float("music_volume"),
                );
            }
            {
                ffi::threaded_sound_set_master_volume(
                    ffi::engine_get_sound(engine),
                    crate::internal::config::lookup::float("master_volume"),
                );
            }
        }
        ffi::mod_loading_reload(ffi::mod_loading_instance());
        ffi::asset_preload_reload(ffi::asset_preload_instance());
        ffi::textures_reload(ffi::textures_instance());
        if !scenegraph.is_null() {
            if !(*scenegraph.add(SCENE_GRAPH_SKY).cast::<Ptr>()).is_null() {
                ffi::sky_reload(*scenegraph.add(SCENE_GRAPH_SKY).cast::<Ptr>());
                ffi::sky_lighting_changed(
                    *scenegraph.add(SCENE_GRAPH_SKY).cast::<Ptr>(),
                    *scenegraph.add(SCENE_GRAPH_TERRAIN_OBJECT).cast::<Ptr>() != NULL,
                );
            }
        }
        crate::asset::assetmanager::sync::reload_changes(asset_manager);
        if !scenegraph.is_null() {
            ffi::scene_graph_send_message_to_all_objects(scenegraph, RELOAD);
            ffi::level_live_update_check(*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>());
            ffi::as_context_reload(
                (*scenegraph.add(SCENE_GRAPH_PARTICLE_SYSTEM).cast::<Ptr>())
                    .add(PARTICLE_SYSTEM_SCRIPT_CONTEXT),
            );
        }
        if !scriptable_ui.is_null() {
            ffi::scriptable_ui_reload(scriptable_ui);
        }
        ffi::animation_retargeter_reload(ffi::animation_retargeter_instance());
        ffi::shaders_reload(ffi::shaders_instance());
        ffi::reload_im_gui();
    }
}

// CStrEngineStateType
pub(crate) unsafe extern "C" fn c_str_engine_state_type(state: Ptr) -> Ptr {
    unsafe {
        {
            match *state.cast::<u32>() as i32 {
                key if key == (K_ENGINE_NO_STATE as i32) => {
                    return c_text(c"EngineNoState");
                }
                key if key == (K_ENGINE_LEVEL_STATE as i32) => {
                    return c_text(c"EngineLevelState");
                }
                key if key == (K_ENGINE_EDITOR_LEVEL_STATE as i32) => {
                    return c_text(c"EngineEditorLevelState");
                }
                key if key == (K_ENGINE_SCRIPTABLE_UI_STATE as i32) => {
                    return c_text(c"EngineScriptableUIState");
                }
                key if key == (K_ENGINE_CAMPAIGN_STATE as i32) => {
                    return c_text(c"EngineCampaignState");
                }
                _ => {}
            }
        }
        c_text(c"Unknown")
    }
}

// EngineState::EngineState
// EngineState::EngineState
pub(crate) unsafe extern "C" fn initialize_engine_state_engine_state_2(
    this: Ptr,
    id: Ptr,
    type_value: u32,
) {
    unsafe {
        *this.add(ENGINE_STATE_TYPE).cast::<u32>() = type_value;
        *this.add(ENGINE_STATE_POP_PAST).cast::<bool>() = false;
        ffi::init_basic_string_2(this.add(ENGINE_STATE_ID), id);
        ffi::init_path(this.add(ENGINE_STATE_PATH));
        ffi::init_reference_counter(this.add(ENGINE_STATE_CAMPAIGN));
    }
}

// EngineState::EngineState
// EngineState::EngineState
pub(crate) unsafe extern "C" fn initialize_engine_state_engine_state_4(this: Ptr) {
    unsafe {
        *this.add(ENGINE_STATE_TYPE).cast::<u32>() = K_ENGINE_NO_STATE;
        *this.add(ENGINE_STATE_POP_PAST).cast::<bool>() = true;
        ffi::init_basic_string_3(this.add(ENGINE_STATE_ID));
        ffi::init_path(this.add(ENGINE_STATE_PATH));
        ffi::init_reference_counter(this.add(ENGINE_STATE_CAMPAIGN));
    }
}

// operator<<

pub(crate) unsafe fn log_state(out: &mut crate::logging::value::Message, state: Ptr) {
    unsafe {
        let kind = state.add(ENGINE_STATE_TYPE).cast::<i32>().read();
        out.bytes(b"Type(")
            .number(kind)
            .bytes(b",")
            .path(&*state.add(ENGINE_STATE_PATH).cast())
            .bytes(b")");
    }
}
// Engine::Dispose
pub(crate) unsafe extern "C" fn engine_dispose(this: Ptr) {
    unsafe {
        ffi::difficulty_hud_dispose();
        ffi::progression_ui_clear();
        ffi::unique_ptr_reset(this.add(ENGINE_PLAYER_MENUS));
        ffi::mod_loading_de_register_callback(ffi::mod_loading_instance(), this);
        ffi::mod_loading_dispose(ffi::mod_loading_instance());
        ffi::string_variant_assign(
            ffi::config_get_ref(ffi::global_config(), c_text(c"menu_show_state")),
            *ffi::global_show_state().cast::<bool>(),
        );
        ffi::string_variant_assign(
            ffi::config_get_ref(ffi::global_config(), c_text(c"menu_show_performance")),
            *ffi::global_show_performance().cast::<bool>(),
        );
        ffi::string_variant_assign(
            ffi::config_get_ref(ffi::global_config(), c_text(c"menu_show_log")),
            *ffi::global_show_log().cast::<bool>(),
        );
        ffi::string_variant_assign(
            ffi::config_get_ref(ffi::global_config(), c_text(c"menu_show_warnings")),
            *ffi::global_show_warnings().cast::<bool>(),
        );
        ffi::string_variant_assign(
            ffi::config_get_ref(ffi::global_config(), c_text(c"menu_show_save")),
            *ffi::global_show_save().cast::<bool>(),
        );
        ffi::string_variant_assign(
            ffi::config_get_ref(ffi::global_config(), c_text(c"menu_show_sound")),
            *ffi::global_show_sound().cast::<bool>(),
        );
        ffi::string_variant_assign(
            ffi::config_get_ref(ffi::global_config(), c_text(c"menu_show_mod_menu")),
            *ffi::global_show_mod_menu().cast::<bool>(),
        );
        ffi::string_variant_assign(
            ffi::config_get_ref(
                ffi::global_config(),
                c_text(c"menu_show_asdebugger_contexts"),
            ),
            *ffi::global_show_asdebugger_contexts().cast::<bool>(),
        );
        ffi::string_variant_assign(
            ffi::config_get_ref(ffi::global_config(), c_text(c"menu_show_asprofiler")),
            *ffi::global_show_asprofiler().cast::<bool>(),
        );
        ffi::string_variant_assign(
            ffi::config_get_ref(ffi::global_config(), c_text(c"menu_show_mp_debug")),
            *ffi::global_show_mp_debug().cast::<bool>(),
        );
        ffi::string_variant_assign(
            ffi::config_get_ref(ffi::global_config(), c_text(c"menu_show_mp_info")),
            *ffi::global_show_mp_info().cast::<bool>(),
        );
        ffi::string_variant_assign(
            ffi::config_get_ref(ffi::global_config(), c_text(c"menu_show_input_debug")),
            *ffi::global_show_input_debug().cast::<bool>(),
        );
        ffi::string_variant_assign(
            ffi::config_get_ref(ffi::global_config(), c_text(c"menu_show_mp_settings")),
            *ffi::global_show_mp_settings().cast::<bool>(),
        );
        if !(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).is_null() {
            *((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>())
            .add(MAP_EDITOR_GUI))
            .cast::<Ptr>() = NULL;
            ffi::scene_graph_dispose(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>());
            ffi::delete_scene_graph(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>());
            *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>() = NULL;
        }
        let menu = this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>();
        if !menu.read().is_null() {
            ffi::delete_scriptable_ui(menu.read());
            menu.write(NULL);
        }
        // Releasing the GUI queues its last panels. At shutdown there is
        // no next frame to service that queue. Children can enqueue more.
        ffi::im_element_destroy_queued_im_elements();
        crate::gui::imui::imui_script::clear_contexts();
        {
            let range1: Ptr = ffi::global_g_text_atlas();
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((2i64 as isize) * 40);
            while begin1 != end1 {
                {
                    let g_text_atla: Ptr = begin1;
                    {
                        ffi::text_atlas_dispose(g_text_atla);
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 40);
            }
        }
        ffi::models_dispose(ffi::models_instance());
        ffi::camera_set_camera_object(ffi::active_cameras_get(), NULL);
        ffi::animation_effect_system_dispose(this.add(ENGINE_PARTICLE_TYPES));
        ffi::text_atlas_renderer_dispose(ffi::global_g_text_atlas_renderer());
        ffi::input_dispose(ffi::input_instance());
        ffi::decal_textures_dispose();
        // Cursor, loading-screen and renderer owners outlive the texture
        // manager. Their normal destructors run too late to drop these.
        for field in [
            ENGINE_LOADING_SCREEN_LOGO,
            ENGINE_LOADING_SCREEN_OG_LOGO,
            ENGINE_LOADING_SCREEN_OG_LOGO_CASUAL,
            ENGINE_LOADING_SCREEN_OG_LOGO_HARDCORE,
            ENGINE_LOADING_SCREEN_OG_LOGO_EXPERT,
            ENGINE_LEVEL_SCREENSHOT,
        ] {
            crate::asset::assetref::clear(this.add(field));
        }
        crate::graphics::cursor::release_textures(this.add(ENGINE_CURSOR));
        crate::graphics::graphics::release_textures(ffi::graphics_instance());
        crate::asset::asset::animation::release_retarget_cache();
        ffi::textures_dispose(ffi::textures_instance());
        ffi::shaders_dispose(ffi::shaders_instance());
        ffi::debug_draw_dispose(ffi::debug_draw_instance());
        ffi::dispose_text_atlases();
        ffi::script_file_cache_dispose(ffi::script_file_cache_instance());
        ffi::threaded_sound_dispose(this.add(ENGINE_SOUND));
        ffi::active_cameras_dispose(ffi::active_cameras_instance());
        ffi::graphics_dispose(ffi::graphics_instance());
        ffi::asset_manager_dispose(this.add(ENGINE_ASSET_MANAGER));
        ffi::im_reference_count_tracker_log_sanity_check(ffi::global_i_mref_count_tracker());
        ffi::online_dispose(ffi::online_instance());
        ffi::as_network_dispose(this.add(ENGINE_AS_NETWORK));
        ffi::dispose_im_gui();
        lichenthrope_platform::window::shutdown();
        // Save config on shutdown, in case we have some global data stored in the configuration.
        let config_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let config_path = config_path_storage.create(|dst| {
            ffi::get_config_path(dst);
        });
        if ffi::config_has_changed_since_last_save(ffi::global_config()) {
            {
                crate::logging::Line::new(INFO, b"__", b"engine.cpp", 628)
                    .bytes(b"Saving the configuration because we're disposing the engine and there are unsaved changes")
                    .newline();
            }
            ffi::config_save(ffi::global_config(), config_path);
        }
        *ffi::global_instance().cast::<Ptr>() = NULL;
        ffi::asset_preload_dispose(ffi::asset_preload_instance());
    }
}

// Engine::Instance
pub(crate) unsafe extern "C" fn engine_instance() -> Ptr {
    unsafe { *ffi::global_instance().cast::<Ptr>() }
}

// Engine::GetSound
pub(crate) unsafe extern "C" fn engine_get_sound(this: Ptr) -> Ptr {
    unsafe { this.add(ENGINE_SOUND) }
}

// Engine::GetAssetManager
pub(crate) unsafe extern "C" fn engine_get_asset_manager(this: Ptr) -> Ptr {
    unsafe { this.add(ENGINE_ASSET_MANAGER) }
}

// Engine::GetLipSyncSystem
pub(crate) unsafe extern "C" fn engine_get_lip_sync_system(this: Ptr) -> Ptr {
    unsafe { this.add(ENGINE_LIP_SYNC_SYSTEM) }
}

// Engine::GetASNetwork
pub(crate) unsafe extern "C" fn engine_get_as_network(this: Ptr) -> Ptr {
    unsafe { this.add(ENGINE_AS_NETWORK) }
}

// Engine::GetSceneGraph
pub(crate) unsafe extern "C" fn engine_get_scene_graph(this: Ptr) -> Ptr {
    unsafe { *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>() }
}

// Engine::UpdateControls
pub(crate) unsafe extern "C" fn engine_update_controls(
    this: Ptr,
    timestep: f32,
    loading_screen: bool,
) {
    unsafe {
        if ((!(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).is_null()
            && !(*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>())
            .is_null())
            && ((*((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>())
            .add(MAP_EDITOR_STATE))
            .cast::<u32>() as i32)
                != (K_IN_GAME as i32)))
            && !(*this.add(ENGINE_PAUSED).cast::<bool>())
        {
            ffi::input_allow_controller_input(ffi::input_instance(), false);
        } else {
            ffi::input_allow_controller_input(ffi::input_instance(), true);
        }
        if ((loading_screen as i32) == (true as i32))
            || *this.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>()
        {
            let event_storage = std::pin::pin!(Storage::<56>::new(None));
            let event = event_storage.create(|dst| {
                zero_bytes(dst, 56);
            });
            // We want to poll events during load screen to allow SDL to handle basic window drag/resize events
            while ffi::sdl_poll_event(event) != 0i32 {
                if *event.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_QUIT {
                    {
                        ffi::mutex_lock(this.add(ENGINE_LOADING_MUTEX));
                        {
                            crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 690)
                                .bytes(b"User requested interrupt, shutting down loading")
                                .newline();
                        }
                        *ffi::global_interrupt_loading().cast::<bool>() = true;
                        ffi::mutex_unlock(this.add(ENGINE_LOADING_MUTEX));
                    }
                }
                if (ffi::sdl_get_window_flags(
                    *ffi::graphics_instance()
                        .add(GRAPHICS_SDL_WINDOW)
                        .cast::<Ptr>(),
                ) & SDL_WINDOW_INPUT_FOCUS)
                    != 0u32
                {
                    {
                        match *event.add(SDL_EVENT_TYPE).cast::<u32>() {
                            key if key == (SDL_MOUSEBUTTONDOWN)
                                || key == (SDL_KEYDOWN)
                                || key == (SDL_JOYBUTTONDOWN) =>
                            {
                                if ffi::online_is_active(ffi::online_instance()) {
                                    if ffi::online_is_hosting(ffi::online_instance())
                                        && ffi::online_all_clients_ready(ffi::online_instance())
                                    {
                                        *this.add(ENGINE_LAST_LOADING_INPUT_TIME).cast::<i32>() =
                                            ffi::sdl_ts_get_ticks() as i32;
                                        ffi::online_session_started(ffi::online_instance(), true);
                                    }
                                } else {
                                    *this.add(ENGINE_LAST_LOADING_INPUT_TIME).cast::<i32>() =
                                        ffi::sdl_ts_get_ticks() as i32;
                                    ffi::online_session_started(ffi::online_instance(), true);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                ffi::queue_push(ffi::global_queued_events(), event);
            }
        } else {
            let input: Ptr = ffi::input_instance();
            let graphics: Ptr = ffi::graphics_instance();
            // reset deltas on userinterfaces
            ffi::mouse_update(ffi::input_get_mouse(input));
            if (loading_screen as i32) == (false as i32) {
                let _p724 = crate::graphics::frame_timers::zone(c"UpdateKeyboardFocus");
                ffi::input_update_keyboard_focus(input);
            }
            ffi::keyboard_clear_key_presses(ffi::input_get_keyboard(input));
            ffi::key_command_clear_key_presses();
            // Process all the events queued during the loading screen if necessary.
            // We never want to miss events because our keyboard/mouse state would get out of sync
            if !(ffi::queue_empty(ffi::global_queued_events())) {
                let _p734 = crate::graphics::frame_timers::zone(c"Push queued events");
                let event_2_storage = std::pin::pin!(Storage::<56>::new(None));
                let event_2 = event_2_storage.create(|dst| {
                    zero_bytes(dst, 56);
                });
                while ffi::sdl_poll_event(event_2) != 0i32 {
                    ffi::queue_push(ffi::global_queued_events(), event_2);
                }
                while !(ffi::queue_empty(ffi::global_queued_events())) {
                    ffi::sdl_push_event(ffi::queue_front(ffi::global_queued_events()));
                    ffi::queue_pop(ffi::global_queued_events());
                }
            }
            {
                let _p746 = crate::graphics::frame_timers::zone(c"Process SDL events");
                let event_3_storage = std::pin::pin!(Storage::<56>::new(None));
                let event_3 = event_3_storage.create(|dst| {
                    zero_bytes(dst, 56);
                });
                crate::user_input::input::update_viewer_cursor(input);
                while ffi::sdl_poll_event(event_3) != 0i32 {
                    if crate::user_input::input::viewer_pointer_event(event_3) {
                        continue;
                    }
                    'body_5: {
                        {
                            let _p750 = crate::graphics::frame_timers::zone(
                                c"ImGui_ImplSdlGL3_ProcessEvent",
                            );
                            if ((*event_3.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_KEYDOWN)
                                || (*event_3.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_KEYUP))
                                && ffi::lich_viewer_command(
                                    *event_3
                                        .add(SDL_EVENT_KEY)
                                        .add(SDL_KEYBOARD_EVENT_KEYSYM)
                                        .add(SDL_KEYSYM_SCANCODE)
                                        .cast::<u32>() as i32,
                                    false,
                                    (*event_3.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_KEYDOWN)
                                        && !(*event_3
                                            .add(SDL_EVENT_KEY)
                                            .add(SDL_KEYBOARD_EVENT_REPEAT)
                                            .cast::<u8>()
                                            != 0u8),
                                )
                            {
                                crate::user_input::input::update_viewer_cursor(input);
                                break 'body_5;
                            }
                            if ((*event_3.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_JOYBUTTONDOWN)
                                || (*event_3.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_JOYBUTTONUP))
                                && ffi::lich_viewer_command(
                                    *event_3
                                        .add(SDL_EVENT_CBUTTON)
                                        .add(SDL_CONTROLLER_BUTTON_EVENT_BUTTON)
                                        .cast::<u8>() as i32,
                                    true,
                                    *event_3.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_JOYBUTTONDOWN,
                                )
                            {
                                crate::user_input::input::update_viewer_cursor(input);
                                break 'body_5;
                            }
                            ffi::process_event_im_gui(event_3);
                        }
                        // A non-leader keyboard may still join with Enter. Keep all
                        // other presses out of legacy shortcuts as well as ImGui.
                        if ((((((*event_3.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_KEYDOWN)
                            || (*event_3.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_TEXTINPUT))
                            || (*event_3.add(SDL_EVENT_TYPE).cast::<u32>()
                                == SDL_MOUSEBUTTONDOWN))
                            || (*event_3.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_MOUSEWHEEL))
                            && ffi::online_is_active(ffi::online_instance()))
                            && ffi::online_lobby_waiting(ffi::online_instance()))
                            && !(ffi::online_can_drive_lobby_menu(
                                ffi::online_instance(),
                                ffi::input_local_keyboard_player_index(input),
                            ))
                        {
                            ffi::input_record_keyboard_join_event(input, event_3);
                            break 'body_5;
                        }
                        // Dear ImGui captures lobby keyboard navigation, including
                        // Escape. Route an unconsumed Back through the current UI's
                        // permission check once; dropdowns and active edits keep it.
                        if (((((((*event_3.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_KEYDOWN)
                            && !(*event_3
                                .add(SDL_EVENT_KEY)
                                .add(SDL_KEYBOARD_EVENT_REPEAT)
                                .cast::<u8>()
                                != 0u8))
                            && (*event_3
                                .add(SDL_EVENT_KEY)
                                .add(SDL_KEYBOARD_EVENT_KEYSYM)
                                .add(SDL_KEYSYM_SYM)
                                .cast::<i32>()
                                == (SDLK_ESCAPE as i32)))
                            && ((*this
                                .add(ENGINE_CURRENT_ENGINE_STATE)
                                .add(ENGINE_STATE_TYPE)
                                .cast::<u32>() as i32)
                                == (K_ENGINE_SCRIPTABLE_UI_STATE as i32)))
                            && ffi::online_is_active(ffi::online_instance()))
                            && ffi::online_lobby_waiting(ffi::online_instance()))
                            && !(ffi::im_gui_is_popup_open(
                                NULL,
                                IM_GUI_POPUP_FLAGS_ANY_POPUP as i32,
                            )))
                            && !ffi::im_gui_is_any_item_active()
                        {
                            ffi::string_variant_assign_2(
                                ffi::config_get_ref(
                                    ffi::global_config(),
                                    c_text(c"controller_menu_owner"),
                                ),
                                ffi::input_local_keyboard_player_index(input),
                            );
                            ffi::input_record_menu_pointer_or_key(input, event_3);
                            {
                                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::engine_scriptable_ui_callback(
                                    this,
                                    tmp_2.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"back"));
                                    }),
                                );
                            }
                            break 'body_5;
                        }
                        let mouse_captured: bool = ((*event_3.add(SDL_EVENT_TYPE).cast::<u32>()
                            == SDL_MOUSEBUTTONDOWN)
                            || (*event_3.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_MOUSEWHEEL))
                            && ffi::want_mouse_im_gui();
                        let key_captured: bool = ((*event_3.add(SDL_EVENT_TYPE).cast::<u32>()
                            == SDL_KEYDOWN)
                            || (*event_3.add(SDL_EVENT_TYPE).cast::<u32>() == SDL_TEXTINPUT))
                            && ffi::want_keyboard_im_gui();
                        if mouse_captured || key_captured {
                            ffi::input_record_menu_pointer_or_key(input, event_3);
                            ffi::input_record_keyboard_join_event(input, event_3);
                            break 'body_5;
                        }
                        // Redirect input events to the controller
                        {
                            match *event_3.add(SDL_EVENT_TYPE).cast::<u32>() {
                                key if key == (SDL_WINDOWEVENT) => {
                                    match *event_3
                                        .add(SDL_EVENT_WINDOW)
                                        .add(SDL_WINDOW_EVENT_EVENT)
                                        .cast::<u8>()
                                        as i32
                                    {
                                        key if key == (SDL_WINDOWEVENT_FOCUS_LOST as i32) => {
                                            ffi::input_handle_event(input, event_3);
                                        }
                                        key if key == (SDL_WINDOWEVENT_FOCUS_GAINED as i32) => {
                                            ffi::request_live_update();
                                            ffi::input_handle_event(input, event_3);
                                        }
                                        key if key == (SDL_WINDOWEVENT_RESIZED as i32) => {
                                            *this
                                                .add(ENGINE_RESIZE_EVENT_FRAME_COUNTER)
                                                .cast::<i32>() = 10i32;
                                            {
                                                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                                ffi::ivec2_assign(
                                                    this.add(ENGINE_RESIZE_VALUE),
                                                    tmp_3.create(|dst| {
                                                        ffi::init_ivec2(
                                                            dst,
                                                            *event_3
                                                                .add(SDL_EVENT_WINDOW)
                                                                .add(SDL_WINDOW_EVENT_DATA1)
                                                                .cast::<i32>(),
                                                            *event_3
                                                                .add(SDL_EVENT_WINDOW)
                                                                .add(SDL_WINDOW_EVENT_DATA2)
                                                                .cast::<i32>(),
                                                        );
                                                    }),
                                                );
                                            }
                                        }
                                        _ => {}
                                    }
                                }
                                key if key == (SDL_QUIT) => {
                                    ffi::input_request_quit(ffi::input_instance());
                                    return;
                                }
                                _ => {
                                    ffi::input_handle_event(input, event_3);
                                }
                            }
                        }
                    }
                }
            }
            *input.add(INPUT_IGNORE_MOUSE_FRAME).cast::<bool>() = false;
            ffi::update_local_lobby_input();
            ffi::input_set_keyboard_menu_navigation_shared(
                input,
                (!(*this.add(ENGINE_LEVEL_LOADED).cast::<bool>())
                    || *this.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>())
                    && !(ffi::online_lobby_waiting(ffi::online_instance())),
            );
            ffi::input_process_controllers(ffi::input_instance(), timestep);
            let controller: Ptr = ffi::input_get_controller(ffi::input_instance(), 0i32);
            static ONCE_K_SLOW: OnceValue<32> = OnceValue::new(Some(ffi::drop_basic_string));
            let k_slow = ONCE_K_SLOW.get(|dst| {
                ffi::init_basic_string(dst, c_text(c"slow"));
            });
            if *ffi::input_instance().add(INPUT_DEBUG_KEYS).cast::<bool>()
                && ((*this
                    .add(ENGINE_CURRENT_ENGINE_STATE)
                    .add(ENGINE_STATE_TYPE)
                    .cast::<u32>() as i32)
                    == (K_ENGINE_EDITOR_LEVEL_STATE as i32))
            {
                let scoreboard_tab: bool = {
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ((((!(ffi::online_lobby_build(ffi::online_instance()))
                        && !(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).is_null())
                        && !(*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_MAP_EDITOR))
                        .cast::<Ptr>())
                        .is_null())
                        && ((*((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_MAP_EDITOR))
                        .cast::<Ptr>())
                        .add(MAP_EDITOR_STATE))
                        .cast::<u32>() as i32)
                            == (K_IN_GAME as i32)))
                        && ffi::std_equal(
                            tmp_5.create(|dst| {
                                ffi::string_variant_str(
                                    dst,
                                    ffi::config_at(
                                        ffi::global_config(),
                                        tmp_4.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"key[slow]"));
                                        }),
                                    ),
                                );
                            }),
                            c_text(c"tab"),
                        ))
                        && ffi::keyboard_is_scancode_down(
                            ffi::input_get_keyboard(input),
                            SDL_SCANCODE_TAB,
                            KIMF_PLAYING,
                        )
                };
                if (!scoreboard_tab && !controller.is_null())
                    && (*((ffi::map_at(controller.add(PLAYER_INPUT_KEY_DOWN), k_slow))
                        .add(KEY_STATE_COUNT))
                    .cast::<i32>()
                        == 1i32)
                {
                    *this.add(ENGINE_SLOW_MOTION).cast::<bool>() =
                        !(*this.add(ENGINE_SLOW_MOTION).cast::<bool>());
                    ffi::engine_commit_pause(this);
                }
                if ffi::key_command_check_pressed(
                    ffi::input_get_keyboard(input),
                    K_PAUSE as i32,
                    KIMF_LEVEL_EDITOR_GENERAL,
                ) {
                    *this.add(ENGINE_USER_PAUSED).cast::<bool>() =
                        !(*this.add(ENGINE_USER_PAUSED).cast::<bool>());
                    ffi::engine_commit_pause(this);
                }
            }
            let file_menu_active: bool = (((*this
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_SCRIPTABLE_UI_STATE as i32))
                || ((*this
                    .add(ENGINE_CURRENT_ENGINE_STATE)
                    .add(ENGINE_STATE_TYPE)
                    .cast::<u32>() as i32)
                    == (K_ENGINE_CAMPAIGN_STATE as i32)))
                || (((*this
                    .add(ENGINE_CURRENT_ENGINE_STATE)
                    .add(ENGINE_STATE_TYPE)
                    .cast::<u32>() as i32)
                    == (K_ENGINE_EDITOR_LEVEL_STATE as i32))
                    && *ffi::input_instance().add(INPUT_DEBUG_KEYS).cast::<bool>());
            if file_menu_active {
                if ffi::key_command_check_pressed(
                    ffi::input_get_keyboard(input),
                    K_NEW_LEVEL as i32,
                    KIMF_LEVEL_EDITOR_GENERAL,
                ) {
                    ffi::engine_new_level();
                }
                if ffi::key_command_check_pressed(
                    ffi::input_get_keyboard(input),
                    K_OPEN_LEVEL as i32,
                    KIMF_LEVEL_EDITOR_GENERAL,
                ) {
                    ffi::load_level(false);
                }
            }
            static ONCE_K_SHOW_TIMING: OnceValue<32> = OnceValue::new(Some(ffi::drop_basic_string));
            let k_show_timing = ONCE_K_SHOW_TIMING.get(|dst| {
                ffi::init_basic_string(dst, c_text(c"show_timing"));
            });
            if (controller != NULL)
                && (*((ffi::map_at(controller.add(PLAYER_INPUT_KEY_DOWN), k_show_timing))
                    .add(KEY_STATE_COUNT))
                .cast::<i32>()
                    == 1i32)
            {}
            static ONCE_K_SCREENSHOT: OnceValue<32> = OnceValue::new(Some(ffi::drop_basic_string));
            let k_screenshot = ONCE_K_SCREENSHOT.get(|dst| {
                ffi::init_basic_string(dst, c_text(c"screenshot"));
            });
            if (controller != NULL)
                && (*((ffi::map_at(controller.add(PLAYER_INPUT_KEY_DOWN), k_screenshot))
                    .add(KEY_STATE_COUNT))
                .cast::<i32>()
                    == 1i32)
            {
                *graphics.add(GRAPHICS_QUEUED_SCREENSHOT).cast::<i32>() = 1i32;
                *graphics.add(GRAPHICS_SCREENSHOT_MODE).cast::<u32>() = K_GAMEPLAY;
                *graphics
                    .add(GRAPHICS_PRE_SCREENSHOT_MEDIA_MODE_STATE)
                    .cast::<bool>() = ffi::graphics_media_mode(graphics);
                ffi::graphics_set_media_mode(graphics, true);
            }
            static ONCE_K_TRANSPARENT_SCREENSHOT: OnceValue<32> =
                OnceValue::new(Some(ffi::drop_basic_string));
            let k_transparent_screenshot = ONCE_K_TRANSPARENT_SCREENSHOT.get(|dst| {
                ffi::init_basic_string(dst, c_text(c"transparent_screenshot"));
            });
            if (controller != NULL)
                && (*((ffi::map_at(
                    controller.add(PLAYER_INPUT_KEY_DOWN),
                    k_transparent_screenshot,
                ))
                .add(KEY_STATE_COUNT))
                .cast::<i32>()
                    == 1i32)
            {
                *graphics.add(GRAPHICS_QUEUED_SCREENSHOT).cast::<i32>() = 1i32;
                *graphics.add(GRAPHICS_SCREENSHOT_MODE).cast::<u32>() = K_TRANSPARENT_GAMEPLAY;
                *graphics
                    .add(GRAPHICS_PRE_SCREENSHOT_MEDIA_MODE_STATE)
                    .cast::<bool>() = ffi::graphics_media_mode(graphics);
                ffi::graphics_set_media_mode(graphics, true);
            }
            if ffi::key_command_check_pressed(
                ffi::input_get_keyboard(input),
                K_QUIT as i32,
                KIMF_MENU,
            ) {
                ffi::input_request_quit(input);
            }
            if ffi::key_command_check_pressed(
                ffi::input_get_keyboard(input),
                K_BACK as i32,
                KIMF_MENU,
            ) {
                {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::engine_scriptable_ui_callback(
                        this,
                        tmp_6.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"back"));
                        }),
                    );
                }
            }
            if ffi::key_command_check_pressed(
                ffi::input_get_keyboard(input),
                K_PRINT_OBJECTS as i32,
                (((KIMF_MENU as i32) | (KIMF_LEVEL_EDITOR_GENERAL as i32)) | (KIMF_PLAYING as i32))
                    as u32,
            ) {
                if !(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).is_null() {
                    ffi::scene_graph_print_current_objects(
                        *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                    );
                }
            }
            if ffi::key_command_check_pressed(
                ffi::input_get_keyboard(input),
                K_TOGGLE_LEVEL_LOAD_STRESS as i32,
                (((KIMF_MENU as i32) | (KIMF_LEVEL_EDITOR_GENERAL as i32)) | (KIMF_PLAYING as i32))
                    as u32,
            ) {
                if crate::internal::config::lookup::boolean("level_load_stress") {
                    if *ffi::global_runtime_level_load_stress().cast::<bool>() {
                        {
                            crate::logging::Line::new(INFO, b"__", b"engine.cpp", 883)
                                .bytes(b"Disabling level load stress.")
                                .newline();
                        }
                        *ffi::global_runtime_level_load_stress().cast::<bool>() = false;
                    } else {
                        {
                            crate::logging::Line::new(INFO, b"__", b"engine.cpp", 886)
                                .bytes(b"Enabling level load stress.")
                                .newline();
                        }
                        *ffi::global_runtime_level_load_stress().cast::<bool>() = true;
                    }
                } else {
                    {
                        crate::logging::Line::new(INFO, b"__", b"engine.cpp", 890)
                            .bytes(b"level load stress has not been enabled.")
                            .newline();
                    }
                }
            }
            if ((*this
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_EDITOR_LEVEL_STATE as i32))
                && ffi::key_command_check_pressed(
                    ffi::input_get_keyboard(input),
                    K_LOAD_ITEM_SEARCH as i32,
                    KIMF_LEVEL_EDITOR_GENERAL,
                )
            {
                *ffi::global_show_load_item_search().cast::<bool>() = true;
            }
            if ((*this
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_EDITOR_LEVEL_STATE as i32))
                && ffi::key_command_check_pressed(
                    ffi::input_get_keyboard(input),
                    K_OPEN_CUSTOM_EDITOR as i32,
                    KIMF_LEVEL_EDITOR_GENERAL,
                )
            {
                {
                    crate::logging::Line::new(INFO, b"__", b"engine.cpp", 899)
                        .bytes(b"Launch custom editor(s)")
                        .newline();
                }
                {
                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::level_message(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                            .cast::<Ptr>(),
                        tmp_12.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"edit_selected_dialogue"));
                        }),
                    );
                }
                let selected_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let selected = selected_storage.create(|dst| {
                    ffi::init_vector(dst);
                });
                ffi::scene_graph_return_selected(
                    *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                    selected,
                );
                {
                    let range3: Ptr = selected;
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
                            let selected_i: Ptr = view::cursor(begin3);
                            {
                                if (ffi::object_get_type(*selected_i.cast::<Ptr>()) as i32)
                                    == (HOTSPOT_OBJECT as i32)
                                {
                                    let hotspot: Ptr = *selected_i.cast::<Ptr>();
                                    if ffi::hotspot_has_custom_gui(hotspot) {
                                        ffi::hotspot_launch_custom_gui(hotspot);
                                    }
                                }
                            }
                        }
                        view::advance_cursor(begin3, 8);
                    }
                }
            }
            if ((*this
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_EDITOR_LEVEL_STATE as i32))
                && ffi::key_command_check_pressed(
                    ffi::input_get_keyboard(input),
                    K_MAKE_SELECTED_CHARACTER_SAVED_CORPSE as i32,
                    KIMF_LEVEL_EDITOR_GENERAL,
                )
            {
                {
                    crate::logging::Line::new(INFO, b"__", b"engine.cpp", 917)
                        .bytes(b"Make currently selected characters into saved corpses")
                        .newline();
                }
                {
                    let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::level_message(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                            .cast::<Ptr>(),
                        tmp_14.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"make_selected_character_saved_corpse"),
                            );
                        }),
                    );
                }
            }
            if ((*this
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_EDITOR_LEVEL_STATE as i32))
                && ffi::key_command_check_pressed(
                    ffi::input_get_keyboard(input),
                    K_REVIVE_SELECTED_CHARACTER_AND_UNSAVE_CORPSE as i32,
                    KIMF_LEVEL_EDITOR_GENERAL,
                )
            {
                {
                    crate::logging::Line::new(INFO, b"__", b"engine.cpp", 922)
                        .bytes(b"Revive currently selected character corpses, and remove saved corpse state")
                        .newline();
                }
                {
                    let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::level_message(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                            .cast::<Ptr>(),
                        tmp_16.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"revive_selected_character_and_unsave_corpse"),
                            );
                        }),
                    );
                }
            }
            if (*this
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_SCRIPTABLE_UI_STATE as i32)
            {
                if ffi::key_command_check_pressed(
                    ffi::input_get_keyboard(input),
                    K_REFRESH as i32,
                    KIMF_ANY,
                ) {
                    {
                        crate::logging::Line::new(INFO, b"__", b"engine.cpp", 928)
                            .bytes(b"Request refresh of current menu script")
                            .newline();
                    }
                    ffi::scriptable_ui_reload_2(
                        *this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>(),
                        true,
                    );
                }
            }
            if *this.add(ENGINE_RESIZE_EVENT_FRAME_COUNTER).cast::<i32>() >= 0i32 {
                if *this.add(ENGINE_RESIZE_EVENT_FRAME_COUNTER).cast::<i32>() == 0i32 {
                    {
                        let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::graphics_window_resized(
                            ffi::graphics_instance(),
                            (tmp_18.create(|dst| {
                                copy_bytes(this.add(ENGINE_RESIZE_VALUE), dst, 8);
                            }))
                            .cast::<crate::view::WindowSize>()
                            .read_unaligned(),
                        );
                    }
                    if !loading_screen && !(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).is_null() {
                        {
                            let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::level_window_resized(
                                *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_LEVEL))
                                .cast::<Ptr>(),
                                (tmp_19.create(|dst| {
                                    copy_bytes(this.add(ENGINE_RESIZE_VALUE), dst, 8);
                                }))
                                .cast::<crate::view::WindowSize>()
                                .read_unaligned(),
                            );
                        }
                        let campaign_script: Ptr = ffi::engine_get_current_campaign(this);
                        if !campaign_script.is_null() {
                            {
                                let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::scriptable_campaign_window_resized(
                                    campaign_script,
                                    (tmp_20.create(|dst| {
                                        copy_bytes(this.add(ENGINE_RESIZE_VALUE), dst, 8);
                                    }))
                                    .cast::<crate::view::WindowSize>()
                                    .read_unaligned(),
                                );
                            }
                        }
                    }
                }
                {
                    let place = this.add(ENGINE_RESIZE_EVENT_FRAME_COUNTER);
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
                };
            }
        }
    }
}

// Engine::HandleRabbotToggleControls
pub(crate) unsafe extern "C" fn engine_handle_rabbot_toggle_controls(this: Ptr) {
    unsafe {
        let keyboard: Ptr = ffi::input_get_keyboard(ffi::input_instance());
        let rabbot_mode: bool = (*((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
            .add(SCENE_GRAPH_MAP_EDITOR))
        .cast::<Ptr>())
        .add(MAP_EDITOR_STATE))
        .cast::<u32>() as i32)
            == (K_IN_GAME as i32);
        if !rabbot_mode
            && ffi::keyboard_was_scancode_pressed(
                keyboard,
                SDL_SCANCODE_8,
                ((KIMF_PLAYING as i32) | (KIMF_LEVEL_EDITOR_GENERAL as i32)) as u32,
            )
        {
            ffi::map_editor_send_in_rabbot(
                *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                    .cast::<Ptr>(),
            );
        }
        // Each local input owns an independent menu context. Process every Start
        // press in the same tick, including simultaneous presses on different pads.
        let mut personal_menus: bool = (((*this
            .add(ENGINE_CURRENT_ENGINE_STATE)
            .add(ENGINE_STATE_TYPE)
            .cast::<u32>() as i32)
            == (K_ENGINE_LEVEL_STATE as i32))
            || ((*this
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_EDITOR_LEVEL_STATE as i32)))
            && rabbot_mode;
        if personal_menus && ffi::friendly_progression_shop_open() {
            if ffi::unique_ptr_as_bool(this.add(ENGINE_PLAYER_MENUS))
                && ffi::local_player_menus_any_open(ffi::unique_ptr_get(
                    this.add(ENGINE_PLAYER_MENUS),
                ))
            {
                ffi::local_player_menus_clear(ffi::unique_ptr_get(this.add(ENGINE_PLAYER_MENUS)));
            }
            ffi::input_set_grab_mouse(ffi::input_instance(), false);
            return;
        }
        if personal_menus {
            if !(ffi::unique_ptr_as_bool(this.add(ENGINE_PLAYER_MENUS))) {
                ffi::unique_ptr_reset_2(
                    this.add(ENGINE_PLAYER_MENUS),
                    ffi::new_local_player_menus(this),
                );
            }
            let input: Ptr = ffi::input_instance();
            {
                let mut local: u32 = 0i32 as u32;
                let count = crate::timeline::views::local_count()
                    .unwrap_or_else(|| ffi::input_get_num_local_players(input));
                while local < count {
                    'body_1: {
                        let actual: i32 = ffi::input_get_local_player_input_id(input, local);
                        let controller: Ptr = ffi::input_get_controller(input, actual);
                        if ((controller == NULL)
                            || !(*controller.add(PLAYER_INPUT_ENABLED).cast::<bool>()))
                            || *controller
                                .add(PLAYER_INPUT_REMOTE_CONTROLLED)
                                .cast::<bool>()
                        {
                            break 'body_1;
                        }
                        let pressed_storage = std::pin::pin!(Storage::<8>::new(None));
                        let pressed = {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            pressed_storage.create(|dst| {
                                ffi::map_find(
                                    dst,
                                    controller.add(PLAYER_INPUT_KEY_DOWN),
                                    tmp.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"quit"));
                                    }),
                                );
                            })
                        };
                        let pause_pressed_storage = std::pin::pin!(Storage::<8>::new(None));
                        let pause_pressed = {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            pause_pressed_storage.create(|dst| {
                                ffi::map_find(
                                    dst,
                                    controller.add(PLAYER_INPUT_KEY_DOWN),
                                    tmp_2.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"menu_pause_shortcut"));
                                    }),
                                );
                            })
                        };
                        let shortcut: bool = {
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            ((((((((((local as i32)
                                == ffi::input_local_keyboard_player_index(input))
                                && ffi::std_different(
                                    pause_pressed,
                                    tmp_3.create(|dst| {
                                        ffi::map_end(dst, controller.add(PLAYER_INPUT_KEY_DOWN));
                                    }),
                                ))
                                && (*ffi::rb_tree_iterator_get(pause_pressed)
                                    .add(PAIR_SECOND)
                                    .add(KEY_STATE_COUNT)
                                    .cast::<i32>()
                                    == 1i32))
                                && !(ffi::local_player_menus_is_open(
                                    ffi::unique_ptr_get(this.add(ENGINE_PLAYER_MENUS)),
                                    actual,
                                )))
                                && !(ffi::level_has_script_focus(
                                    *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                        .add(SCENE_GRAPH_LEVEL))
                                    .cast::<Ptr>(),
                                )))
                                && !ffi::want_keyboard_im_gui())
                                && !(((ffi::sdl_get_mod_state() as i32)
                                    & ((((KMOD_CTRL as i32) | (KMOD_ALT as i32))
                                        | (KMOD_GUI as i32))
                                        | (KMOD_SHIFT as i32)))
                                    != 0i32))
                                && ffi::online_is_active(ffi::online_instance()))
                                && ffi::online_has_multiple_lobby_humans(ffi::online_instance()))
                                && !(ffi::input_has_keyboard_binding(
                                    input,
                                    SDL_SCANCODE_P,
                                    *input.add(INPUT_DEBUG_KEYS).cast::<bool>()
                                        && ((*this
                                            .add(ENGINE_CURRENT_ENGINE_STATE)
                                            .add(ENGINE_STATE_TYPE)
                                            .cast::<u32>()
                                            as i32)
                                            == (K_ENGINE_EDITOR_LEVEL_STATE as i32)),
                                ))
                        };
                        if {
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            shortcut
                                || (ffi::std_different(
                                    pressed,
                                    tmp_4.create(|dst| {
                                        ffi::map_end(dst, controller.add(PLAYER_INPUT_KEY_DOWN));
                                    }),
                                ) && (*ffi::rb_tree_iterator_get(pressed)
                                    .add(PAIR_SECOND)
                                    .add(KEY_STATE_COUNT)
                                    .cast::<i32>()
                                    == 1i32))
                        } {
                            if !(ffi::local_player_menus_toggle(
                                ffi::unique_ptr_get(this.add(ENGINE_PLAYER_MENUS)),
                                actual,
                                shortcut,
                            )) {
                                personal_menus = false;
                            }
                            ffi::graphics_set_media_mode(ffi::graphics_instance(), false);
                        }
                    }
                    local = local.wrapping_add(1u32);
                }
            }
            ffi::local_player_menus_update(ffi::unique_ptr_get(this.add(ENGINE_PLAYER_MENUS)));
        } else {
            if ffi::unique_ptr_as_bool(this.add(ENGINE_PLAYER_MENUS))
                && ffi::local_player_menus_any_open(ffi::unique_ptr_get(
                    this.add(ENGINE_PLAYER_MENUS),
                ))
            {
                ffi::local_player_menus_clear(ffi::unique_ptr_get(this.add(ENGINE_PLAYER_MENUS)));
            }
        }
        let menu_player: i32 = if personal_menus {
            1i32.wrapping_neg()
        } else {
            ffi::input_player_opened_menu(ffi::input_instance())
        };
        if (menu_player != 1i32.wrapping_neg())
            && ((*this.add(ENGINE_CURRENT_MENU_PLAYER).cast::<i32>() == 1i32.wrapping_neg())
                || (*this.add(ENGINE_CURRENT_MENU_PLAYER).cast::<i32>() == menu_player))
        {
            if rabbot_mode {
                if (*this
                    .add(ENGINE_CURRENT_ENGINE_STATE)
                    .add(ENGINE_STATE_TYPE)
                    .cast::<u32>() as i32)
                    == (K_ENGINE_EDITOR_LEVEL_STATE as i32)
                {
                    ffi::map_editor_stop_rabbot(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                            .cast::<Ptr>(),
                    );
                } else {
                    *this.add(ENGINE_CURRENT_MENU_PLAYER).cast::<i32>() = menu_player;
                    {
                        let tmp_5 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::level_message(
                            *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                                .cast::<Ptr>(),
                            tmp_5.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"open_menu"));
                            }),
                        );
                    }
                    let buffer_storage = std::pin::pin!(Storage::<48>::new(None));
                    let buffer = buffer_storage.zeroed();
                    ffi::sprintf(buffer, c_text(c"menu_player%i"), menu_player);
                    {
                        let tmp_6 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::level_message(
                            *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                                .cast::<Ptr>(),
                            tmp_6.create(|dst| {
                                ffi::init_basic_string(dst, buffer);
                            }),
                        );
                    }
                }
            } else {
                {
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::level_message(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                            .cast::<Ptr>(),
                        tmp_7.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"open_menu"));
                        }),
                    );
                }
                *this.add(ENGINE_CURRENT_MENU_PLAYER).cast::<i32>() = menu_player;
                let buffer_2_storage = std::pin::pin!(Storage::<48>::new(None));
                let buffer_2 = buffer_2_storage.zeroed();
                ffi::sprintf(buffer_2, c_text(c"menu_player%i"), menu_player);
                {
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::level_message(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                            .cast::<Ptr>(),
                        tmp_8.create(|dst| {
                            ffi::init_basic_string(dst, buffer_2);
                        }),
                    );
                }
            }
            ffi::graphics_set_media_mode(ffi::graphics_instance(), false);
        }
        // Overgrowth Online: in a session the editor is the host's, and a builder's while building
        if !(ffi::online_may_use_editor(ffi::online_instance()))
            && ((*this
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_EDITOR_LEVEL_STATE as i32))
        {
            ffi::engine_set_editor_open(this, false);
        }
        if ffi::keyboard_was_scancode_pressed(
            keyboard,
            SDL_SCANCODE_F1,
            ((KIMF_PLAYING as i32) | (KIMF_LEVEL_EDITOR_GENERAL as i32)) as u32,
        ) {
            ffi::engine_press_editor_key(this);
        }
    }
}

// Engine::PressEditorKey

// plays or builds the way F1 does offline: Online::EditorKeyPressed)
pub(crate) unsafe extern "C" fn engine_press_editor_key(this: Ptr) {
    unsafe {
        if ((*this
            .add(ENGINE_CURRENT_ENGINE_STATE)
            .add(ENGINE_STATE_TYPE)
            .cast::<u32>() as i32)
            != (K_ENGINE_LEVEL_STATE as i32))
            && ((*this
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                != (K_ENGINE_EDITOR_LEVEL_STATE as i32))
        {
            return;
        }
        // (one switch per press: two within a moment undo each other)
        static ONCE_LAST_PRESS_TICKS: OnceValue<4> = OnceValue::new(None);
        let last_press_ticks = ONCE_LAST_PRESS_TICKS.get(|dst| {
            *dst.cast::<u32>() = 0i32 as u32;
        });
        let now: u32 = ffi::sdl_ts_get_ticks();
        if (*last_press_ticks.cast::<u32>() != (0i32 as u32))
            && (now.wrapping_sub(*last_press_ticks.cast::<u32>()) < (400i32 as u32))
        {
            return;
        }
        *last_press_ticks.cast::<u32>() = now;
        let open: bool = (*this
            .add(ENGINE_CURRENT_ENGINE_STATE)
            .add(ENGINE_STATE_TYPE)
            .cast::<u32>() as i32)
            == (K_ENGINE_LEVEL_STATE as i32);
        ffi::online_editor_key_pressed(
            ffi::online_instance(),
            open,
            ffi::engine_set_editor_open(this, open),
        );
    }
}

// Engine::SetEditorOpen

// Overgrowth Online: F1's switch, for the test bridge too. Refused while this machine may not
// use the editor (a session where it isn't building)
pub(crate) unsafe extern "C" fn engine_set_editor_open(this: Ptr, open: bool) -> bool {
    unsafe {
        if open && !(ffi::online_may_use_editor(ffi::online_instance())) {
            return false;
        }
        if open
            && ((*this
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_LEVEL_STATE as i32))
        {
            *this
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() = K_ENGINE_EDITOR_LEVEL_STATE;
            if (*((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>())
            .add(MAP_EDITOR_STATE))
            .cast::<u32>() as i32)
                == (K_IN_GAME as i32)
            {
                ffi::map_editor_stop_rabbot(
                    *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                        .cast::<Ptr>(),
                );
            }
            *ffi::shaders_instance()
                .add(SHADERS_CREATE_PROGRAM_WARNING)
                .cast::<bool>() = false;
            // The editor's cursor: the mouse free, the cursor shown (a level loads with it hidden, shown again
            // when the mouse is let go; Build a level opens the editor before anything grabbed it)
            ffi::input_set_grab_mouse(ffi::input_instance(), false);
            ffi::game_cursor_set_visible(this.add(ENGINE_CURSOR), true);
        } else {
            if !open
                && ((*this
                    .add(ENGINE_CURRENT_ENGINE_STATE)
                    .add(ENGINE_STATE_TYPE)
                    .cast::<u32>() as i32)
                    == (K_ENGINE_EDITOR_LEVEL_STATE as i32))
            {
                *this
                    .add(ENGINE_CURRENT_ENGINE_STATE)
                    .add(ENGINE_STATE_TYPE)
                    .cast::<u32>() = K_ENGINE_LEVEL_STATE;
                // (the editor's "8" sends the character in with the editor still open: closing it then
                // asserted in SendInRabbot)
                if (*((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                    .cast::<Ptr>())
                .add(MAP_EDITOR_STATE))
                .cast::<u32>() as i32)
                    != (K_IN_GAME as i32)
                {
                    ffi::map_editor_send_in_rabbot(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                            .cast::<Ptr>(),
                    );
                }
            }
        }
        true
    }
}

// ClipPolyToPlane
pub(crate) unsafe extern "C" fn clip_poly_to_plane(
    poly_verts: Ptr,
    plane_normal: Ptr,
    plane_distance: f32,
) {
    unsafe {
        let clipped_verts_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let clipped_verts = clipped_verts_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        // Check each line segment against the plane
        {
            let mut i: u64 = 0i32 as u64;
            let len: u64 = view::elements::<12>(poly_verts).len();
            while i < len {
                {
                    let start_storage = std::pin::pin!(Storage::<12>::new(None));
                    let start = start_storage.create(|dst| {
                        copy_bytes(ffi::vector_at(poly_verts, i), dst, 12);
                    });
                    let end_storage = std::pin::pin!(Storage::<12>::new(None));
                    let end = end_storage.create(|dst| {
                        copy_bytes(
                            ffi::vector_at(
                                poly_verts,
                                (i.wrapping_add(1i32 as u64)).wrapping_rem(len),
                            ),
                            dst,
                            12,
                        );
                    });
                    let start_dot: f32 = view::Components::<3>::load(start)
                        .dot(view::Components::<3>::load(plane_normal));
                    let end_dot: f32 = view::Components::<3>::load(end)
                        .dot(view::Components::<3>::load(plane_normal));
                    if start_dot >= plane_distance {
                        // Preserve start point if it is on the correct side of the plane
                        ffi::vector_push_back(clipped_verts, start);
                    }
                    if ((start_dot < plane_distance) as i32) != ((end_dot < plane_distance) as i32)
                    {
                        // Line segment intersects the plane, add intersection point
                        // Solve for t: start_dot + t * (end_dot - start_dot) = plane_distance
                        // We know (end_dot != start_dot) so no risk of divide by zero
                        let t: f32 = (plane_distance - start_dot) / (end_dot - start_dot);
                        let intersection_point_storage = std::pin::pin!(Storage::<12>::new(None));
                        let intersection_point = {
                            let tmp = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                            intersection_point_storage.create(|dst| {
                                view::Components::<3>::load(start)
                                    .add(view::Components::<3>::load(tmp_2.create(|dst| {
                                        view::Components::<3>::load(tmp.create(|dst| {
                                            view::Components::<3>::load(end)
                                                .sub(view::Components::<3>::load(start))
                                                .store(dst);
                                        }))
                                        .mul(view::Components::<3>::splat(t))
                                        .store(dst);
                                    })))
                                    .store(dst);
                            })
                        };
                        ffi::vector_push_back(clipped_verts, intersection_point);
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        ffi::vector_assign(poly_verts, clipped_verts);
    }
}

// VoxelSpanHeightSort
pub(crate) unsafe extern "C" fn voxel_span_height_sort(a: Ptr, b: Ptr) -> bool {
    unsafe { *a.add(VOXEL_SPAN_HEIGHT).cast::<i32>() > *b.add(VOXEL_SPAN_HEIGHT).cast::<i32>() }
}

// RasterizeTrisToVoxelField
pub(crate) unsafe extern "C" fn rasterize_tris_to_voxel_field(tri_verts: Ptr, field: Ptr) {
    unsafe {
        let intersect_bounds_storage = std::pin::pin!(Storage::<24>::new(None));
        let intersect_bounds = intersect_bounds_storage.create(|dst| {
            {
                zero_bytes(dst, 24);
                (view::Components::<3>::splat(3.402_823_5E38_f32)).store(dst.add(0));
                (view::Components::<3>::splat(-3.402_823_5E38_f32)).store(dst.add(12));
            };
        });
        {
            let range1: Ptr = tri_verts;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let tri_vert: Ptr = view::cursor(begin1);
                    {
                        {
                            let mut j: i32 = 0i32;
                            while j < 3i32 {
                                {
                                    *(intersect_bounds
                                        .wrapping_offset((j as isize).wrapping_mul(4)))
                                    .cast::<f32>() = crate::math::scalar::minimum::<f32>(
                                        (intersect_bounds
                                            .wrapping_offset((j as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                        .read(),
                                        (tri_vert.wrapping_offset((j as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                            .read(),
                                    );
                                    *(intersect_bounds
                                        .wrapping_add(12)
                                        .wrapping_offset((j as isize).wrapping_mul(4)))
                                    .cast::<f32>() = crate::math::scalar::maximum::<f32>(
                                        (intersect_bounds
                                            .wrapping_add(12)
                                            .wrapping_offset((j as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                        .read(),
                                        (tri_vert.wrapping_offset((j as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                            .read(),
                                    );
                                }
                                j = j.wrapping_add(1i32);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 12);
            }
        }
        static mut k_draw_bounds: bool = false;
        if k_draw_bounds {
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                ffi::debug_draw_add_wire_box(
                    ffi::debug_draw_instance(),
                    tmp_2.create(|dst| {
                        ffi::star(
                            dst,
                            tmp.create(|dst| {
                                view::Components::<3>::load(intersect_bounds)
                                    .add(view::Components::<3>::load(
                                        intersect_bounds.wrapping_add(12),
                                    ))
                                    .store(dst);
                            }),
                            0.5f32,
                        );
                    }),
                    tmp_4.create(|dst| {
                        ffi::star(
                            dst,
                            tmp_3.create(|dst| {
                                view::Components::<3>::load(intersect_bounds.wrapping_add(12))
                                    .sub(view::Components::<3>::load(intersect_bounds))
                                    .store(dst);
                            }),
                            0.5f32,
                        );
                    }),
                    tmp_5.create(|dst| {
                        (view::Components::<4>::splat(1.0f32)).store(dst);
                    }),
                    PERSISTENT,
                );
            }
        }
        // Get dimensions of voxel field
        {
            let mut j_2: i32 = 0i32;
            while j_2 < 3i32 {
                {
                    let voxel_min: i32 = f32::floor(
                        *(intersect_bounds.wrapping_offset((j_2 as isize).wrapping_mul(4)))
                            .cast::<f32>()
                            / *field.add(VOXEL_FIELD_VOXEL_SIZE).cast::<f32>(),
                    ) as i32;
                    let voxel_max: i32 = f32::ceil(
                        *(intersect_bounds
                            .wrapping_add(12)
                            .wrapping_offset((j_2 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                            / *field.add(VOXEL_FIELD_VOXEL_SIZE).cast::<f32>(),
                    ) as i32;
                    *(field
                        .add(VOXEL_FIELD_VOXEL_FIELD_BOUNDS)
                        .wrapping_offset((j_2 as isize).wrapping_mul(4)))
                    .cast::<f32>() =
                        (voxel_min as f32) * *field.add(VOXEL_FIELD_VOXEL_SIZE).cast::<f32>();
                    *(field
                        .add(VOXEL_FIELD_VOXEL_FIELD_BOUNDS)
                        .wrapping_add(12)
                        .wrapping_offset((j_2 as isize).wrapping_mul(4)))
                    .cast::<f32>() =
                        (voxel_max as f32) * *field.add(VOXEL_FIELD_VOXEL_SIZE).cast::<f32>();
                    *(array_element::<4>(field.add(VOXEL_FIELD_VOXEL_FIELD_DIMS), j_2 as isize))
                        .cast::<i32>() = voxel_max.wrapping_sub(voxel_min);
                }
                j_2 = j_2.wrapping_add(1i32);
            }
        }
        // Create storage for voxel spans
        ffi::vector_clear(field.add(VOXEL_FIELD_SPANS));
        ffi::vector_resize(
            field.add(VOXEL_FIELD_SPANS),
            (*field.add(VOXEL_FIELD_VOXEL_FIELD_DIMS).cast::<i32>()).wrapping_mul(
                *field
                    .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                    .wrapping_add(8)
                    .cast::<i32>(),
            ) as u64,
        );
        // Rasterize triangles to voxel field
        {
            let mut tri_index: u64 = 0i32 as u64;
            let num_tri_verts: u64 = view::elements::<12>(tri_verts).len();
            while tri_index < num_tri_verts {
                {
                    // Get bounding box of triangle
                    let bounds_min_storage = std::pin::pin!(Storage::<12>::new(None));
                    let bounds_min = bounds_min_storage.create(|dst| {
                        (view::Components::<3>::splat(3.402_823_5E38_f32)).store(dst);
                    });
                    let bounds_max_storage = std::pin::pin!(Storage::<12>::new(None));
                    let bounds_max = bounds_max_storage.create(|dst| {
                        (view::Components::<3>::splat(-3.402_823_5E38_f32)).store(dst);
                    });
                    {
                        let mut i: i32 = 0i32;
                        while i < 3i32 {
                            {
                                {
                                    let mut j_3: i32 = 0i32;
                                    while j_3 < 3i32 {
                                        {
                                            *(bounds_min
                                                .wrapping_offset((j_3 as isize).wrapping_mul(4)))
                                            .cast::<f32>() = *(ffi::std_min(
                                                bounds_min.wrapping_offset(
                                                    (j_3 as isize).wrapping_mul(4),
                                                ),
                                                (view::elements::<12>(tri_verts)
                                                    .get(tri_index.wrapping_add(i as u64)))
                                                .wrapping_offset((j_3 as isize).wrapping_mul(4)),
                                            ))
                                            .cast::<f32>();
                                            *(bounds_max
                                                .wrapping_offset((j_3 as isize).wrapping_mul(4)))
                                            .cast::<f32>() = *(ffi::std_max(
                                                bounds_max.wrapping_offset(
                                                    (j_3 as isize).wrapping_mul(4),
                                                ),
                                                (view::elements::<12>(tri_verts)
                                                    .get(tri_index.wrapping_add(i as u64)))
                                                .wrapping_offset((j_3 as isize).wrapping_mul(4)),
                                            ))
                                            .cast::<f32>();
                                        }
                                        j_3 = j_3.wrapping_add(1i32);
                                    }
                                }
                            }
                            i = i.wrapping_add(1i32);
                        }
                    }
                    static mut k_draw_tri_bounds: bool = false;
                    if k_draw_tri_bounds {
                        {
                            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::debug_draw_add_wire_box(
                                ffi::debug_draw_instance(),
                                tmp_7.create(|dst| {
                                    ffi::star(
                                        dst,
                                        tmp_6.create(|dst| {
                                            view::Components::<3>::load(bounds_max)
                                                .add(view::Components::<3>::load(bounds_min))
                                                .store(dst);
                                        }),
                                        0.5f32,
                                    );
                                }),
                                tmp_9.create(|dst| {
                                    ffi::star(
                                        dst,
                                        tmp_8.create(|dst| {
                                            view::Components::<3>::load(bounds_max)
                                                .sub(view::Components::<3>::load(bounds_min))
                                                .store(dst);
                                        }),
                                        0.5f32,
                                    );
                                }),
                                tmp_10.create(|dst| {
                                    (view::Components::<4>::splat(1.0f32)).store(dst);
                                }),
                                PERSISTENT,
                            );
                        }
                    }
                    // Get bounding box of triangle in terms of voxels
                    let voxel_bounds_min_storage = std::pin::pin!(Storage::<12>::new(None));
                    let voxel_bounds_min = voxel_bounds_min_storage.create(|dst| {
                        (view::Components::<3>::splat(0.0)).store(dst);
                    });
                    let voxel_bounds_max_storage = std::pin::pin!(Storage::<12>::new(None));
                    let voxel_bounds_max = voxel_bounds_max_storage.create(|dst| {
                        (view::Components::<3>::splat(0.0)).store(dst);
                    });
                    let voxel_size_storage = std::pin::pin!(Storage::<12>::new(None));
                    let voxel_size = voxel_size_storage.zeroed();
                    {
                        let mut i_2: i32 = 0i32;
                        while i_2 < 3i32 {
                            {
                                *(voxel_bounds_min
                                    .wrapping_offset((i_2 as isize).wrapping_mul(4)))
                                .cast::<f32>() = f32::floor(
                                    *(bounds_min.wrapping_offset((i_2 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                        / *field.add(VOXEL_FIELD_VOXEL_SIZE).cast::<f32>(),
                                );
                                *(voxel_bounds_max
                                    .wrapping_offset((i_2 as isize).wrapping_mul(4)))
                                .cast::<f32>() = f32::ceil(
                                    *(bounds_max.wrapping_offset((i_2 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                        / *field.add(VOXEL_FIELD_VOXEL_SIZE).cast::<f32>(),
                                );
                                *(array_element::<4>(voxel_size, i_2 as isize)).cast::<i32>() =
                                    (*(voxel_bounds_max
                                        .wrapping_offset((i_2 as isize).wrapping_mul(4)))
                                    .cast::<f32>() as i32)
                                        .wrapping_sub(
                                            *(voxel_bounds_min
                                                .wrapping_offset((i_2 as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                                as i32,
                                        );
                                {
                                    let place = voxel_bounds_min
                                        .wrapping_offset((i_2 as isize).wrapping_mul(4));
                                    *place.cast::<f32>() = *place.cast::<f32>()
                                        * *field.add(VOXEL_FIELD_VOXEL_SIZE).cast::<f32>();
                                };
                                {
                                    let place = voxel_bounds_max
                                        .wrapping_offset((i_2 as isize).wrapping_mul(4));
                                    *place.cast::<f32>() = *place.cast::<f32>()
                                        * *field.add(VOXEL_FIELD_VOXEL_SIZE).cast::<f32>();
                                };
                            }
                            i_2 = i_2.wrapping_add(1i32);
                        }
                    }
                    // Clip poly to each voxel slice
                    {
                        let mut voxel_x: i32 = 0i32;
                        while voxel_x < *voxel_size.cast::<i32>() {
                            {
                                // Start with initial triangle
                                let poly_verts_storage =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                                let poly_verts = poly_verts_storage.create(|dst| {
                                    ffi::init_vector_2(dst);
                                });
                                ffi::vector_reserve(poly_verts, 3i32 as u64);
                                {
                                    let mut i_3: i32 = 0i32;
                                    while i_3 < 3i32 {
                                        {
                                            ffi::vector_push_back(
                                                poly_verts,
                                                view::elements::<12>(tri_verts)
                                                    .get(tri_index.wrapping_add(i_3 as u64)),
                                            );
                                        }
                                        i_3 = i_3.wrapping_add(1i32);
                                    }
                                }
                                // Clip to slice bounds
                                {
                                    let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                                    ffi::clip_poly_to_plane(
                                        poly_verts,
                                        tmp_11.create(|dst| {
                                            (view::Components::<3>([
                                                1_f32,
                                                (0i32 as f32),
                                                (0i32 as f32),
                                            ]))
                                            .store(dst);
                                        }),
                                        *(voxel_bounds_min
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            + ((voxel_x as f32)
                                                * *field.add(VOXEL_FIELD_VOXEL_SIZE).cast::<f32>()),
                                    );
                                }
                                {
                                    let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                                    ffi::clip_poly_to_plane(
                                        poly_verts,
                                        tmp_12.create(|dst| {
                                            (view::Components::<3>([
                                                (1i32.wrapping_neg() as f32),
                                                (0i32 as f32),
                                                (0i32 as f32),
                                            ]))
                                            .store(dst);
                                        }),
                                        -(*(voxel_bounds_min
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            + ((voxel_x.wrapping_add(1i32) as f32)
                                                * *field
                                                    .add(VOXEL_FIELD_VOXEL_SIZE)
                                                    .cast::<f32>())),
                                    );
                                }
                                // Clip poly along other axis
                                {
                                    let mut voxel_z: i32 = 0i32;
                                    while voxel_z < *voxel_size.wrapping_add(8).cast::<i32>() {
                                        {
                                            // Start with initial triangle
                                            let new_poly_verts_storage =
                                                std::pin::pin!(Storage::<24>::new(Some(
                                                    ffi::drop_vector_2
                                                )));
                                            let new_poly_verts =
                                                new_poly_verts_storage.create(|dst| {
                                                    ffi::init_vector_3(dst, poly_verts);
                                                });
                                            // Clip to slice bounds
                                            {
                                                let tmp_13 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                ffi::clip_poly_to_plane(
                                                    new_poly_verts,
                                                    tmp_13.create(|dst| {
                                                        (view::Components::<3>([
                                                            (0i32 as f32),
                                                            (0i32 as f32),
                                                            1_f32,
                                                        ]))
                                                        .store(dst);
                                                    }),
                                                    *(voxel_bounds_min.wrapping_offset(
                                                        (2i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>()
                                                        + ((voxel_z as f32)
                                                            * *field
                                                                .add(VOXEL_FIELD_VOXEL_SIZE)
                                                                .cast::<f32>()),
                                                );
                                            }
                                            {
                                                let tmp_14 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                ffi::clip_poly_to_plane(
                                                    new_poly_verts,
                                                    tmp_14.create(|dst| {
                                                        (view::Components::<3>([
                                                            (0i32 as f32),
                                                            (0i32 as f32),
                                                            (1i32.wrapping_neg() as f32),
                                                        ]))
                                                        .store(dst);
                                                    }),
                                                    -(*(voxel_bounds_min.wrapping_offset(
                                                        (2i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>()
                                                        + ((voxel_z.wrapping_add(1i32) as f32)
                                                            * *field
                                                                .add(VOXEL_FIELD_VOXEL_SIZE)
                                                                .cast::<f32>())),
                                                );
                                            }
                                            // Rasterize clipped polygon to voxel field
                                            if !(view::elements::<12>(new_poly_verts).is_empty()) {
                                                let poly_bounds_min_storage =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let poly_bounds_min = poly_bounds_min_storage
                                                    .create(|dst| {
                                                        (view::Components::<3>::splat(
                                                            3.402_823_5E38_f32,
                                                        ))
                                                        .store(dst);
                                                    });
                                                let poly_bounds_max_storage =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let poly_bounds_max = poly_bounds_max_storage
                                                    .create(|dst| {
                                                        (view::Components::<3>::splat(
                                                            -3.402_823_5E38_f32,
                                                        ))
                                                        .store(dst);
                                                    });
                                                {
                                                    let range5: Ptr = new_poly_verts;
                                                    let begin5_storage =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let begin5 = begin5_storage.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<12>(range5).first,
                                                        );
                                                    });
                                                    let end5_storage =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let end5 = end5_storage.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<12>(range5).last,
                                                        );
                                                    });
                                                    while view::cursor(begin5) != view::cursor(end5)
                                                    {
                                                        {
                                                            let new_poly_vert: Ptr =
                                                                view::cursor(begin5);
                                                            {
                                                                {
                                                                    let mut j_4: i32 = 0i32;
                                                                    while j_4 < 3i32 {
                                                                        {
                                                                            *(poly_bounds_min.wrapping_offset((j_4 as isize).wrapping_mul(4))).cast::<f32>() = crate::math::scalar::minimum::<f32>((poly_bounds_min.wrapping_offset((j_4 as isize).wrapping_mul(4))).cast::<f32>().read(), (new_poly_vert.wrapping_offset((j_4 as isize).wrapping_mul(4))).cast::<f32>().read());
                                                                            *(poly_bounds_max.wrapping_offset((j_4 as isize).wrapping_mul(4))).cast::<f32>() = crate::math::scalar::maximum::<f32>((poly_bounds_max.wrapping_offset((j_4 as isize).wrapping_mul(4))).cast::<f32>().read(), (new_poly_vert.wrapping_offset((j_4 as isize).wrapping_mul(4))).cast::<f32>().read());
                                                                        }
                                                                        j_4 =
                                                                            j_4.wrapping_add(1i32);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        view::advance_cursor(begin5, 12);
                                                    }
                                                }
                                                let span_top: i32 = f32::ceil(
                                                    *(poly_bounds_max.wrapping_offset(
                                                        (1i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>()
                                                        / *field
                                                            .add(VOXEL_FIELD_VOXEL_SIZE)
                                                            .cast::<f32>(),
                                                )
                                                    as i32;
                                                let span_bottom: i32 = f32::floor(
                                                    *(poly_bounds_min.wrapping_offset(
                                                        (1i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>()
                                                        / *field
                                                            .add(VOXEL_FIELD_VOXEL_SIZE)
                                                            .cast::<f32>(),
                                                )
                                                    as i32;
                                                let span_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let span = span_storage.create(|dst| {
                                                    zero_bytes(dst, 8);
                                                });
                                                *span.add(VOXEL_SPAN_HEIGHT).cast::<i32>() =
                                                    span_top;
                                                *span
                                                    .add(VOXEL_SPAN_HEIGHT)
                                                    .wrapping_add(4)
                                                    .cast::<i32>() = span_bottom;
                                                let abs_voxel_x: i32 = voxel_x.wrapping_add(
                                                    ((*(voxel_bounds_min.wrapping_offset(
                                                        (0i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>()
                                                        - *(field
                                                            .add(VOXEL_FIELD_VOXEL_FIELD_BOUNDS)
                                                            .wrapping_offset(
                                                                (0i32 as isize).wrapping_mul(4),
                                                            ))
                                                        .cast::<f32>())
                                                        / *field
                                                            .add(VOXEL_FIELD_VOXEL_SIZE)
                                                            .cast::<f32>())
                                                        as i32,
                                                );
                                                let abs_voxel_z: i32 = voxel_z.wrapping_add(
                                                    ((*(voxel_bounds_min.wrapping_offset(
                                                        (2i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>()
                                                        - *(field
                                                            .add(VOXEL_FIELD_VOXEL_FIELD_BOUNDS)
                                                            .wrapping_offset(
                                                                (2i32 as isize).wrapping_mul(4),
                                                            ))
                                                        .cast::<f32>())
                                                        / *field
                                                            .add(VOXEL_FIELD_VOXEL_SIZE)
                                                            .cast::<f32>())
                                                        as i32,
                                                );
                                                ffi::list_push_back(
                                                    view::elements::<24>(
                                                        field.add(VOXEL_FIELD_SPANS),
                                                    )
                                                    .get(
                                                        (abs_voxel_x.wrapping_mul(
                                                            *field
                                                                .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                                                                .wrapping_add(8)
                                                                .cast::<i32>(),
                                                        ))
                                                        .wrapping_add(abs_voxel_z)
                                                            as u64,
                                                    ),
                                                    span,
                                                );
                                                static mut k_draw_spans: bool = false;
                                                if k_draw_spans {
                                                    let pos_storage =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    let pos = pos_storage.create(|dst| {
                                                        (view::Components::<3>([
                                                            (*(voxel_bounds_min.wrapping_offset(
                                                                (0i32 as isize).wrapping_mul(4),
                                                            ))
                                                            .cast::<f32>()
                                                                + (((voxel_x as f32) + 0.5f32)
                                                                    * *field
                                                                        .add(VOXEL_FIELD_VOXEL_SIZE)
                                                                        .cast::<f32>())),
                                                            (((span_top.wrapping_add(span_bottom)
                                                                as f32)
                                                                * 0.5f32)
                                                                * *field
                                                                    .add(VOXEL_FIELD_VOXEL_SIZE)
                                                                    .cast::<f32>()),
                                                            (*(voxel_bounds_min.wrapping_offset(
                                                                (2i32 as isize).wrapping_mul(4),
                                                            ))
                                                            .cast::<f32>()
                                                                + (((voxel_z as f32) + 0.5f32)
                                                                    * *field
                                                                        .add(VOXEL_FIELD_VOXEL_SIZE)
                                                                        .cast::<f32>())),
                                                        ]))
                                                        .store(dst);
                                                    });
                                                    let box_size_storage =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    let box_size = box_size_storage.create(|dst| {
                                                        (view::Components::<3>([
                                                            (*field
                                                                .add(VOXEL_FIELD_VOXEL_SIZE)
                                                                .cast::<f32>()
                                                                * 0.5f32),
                                                            (((span_top.wrapping_sub(span_bottom)
                                                                as f32)
                                                                * 0.5f32)
                                                                * *field
                                                                    .add(VOXEL_FIELD_VOXEL_SIZE)
                                                                    .cast::<f32>()),
                                                            (*field
                                                                .add(VOXEL_FIELD_VOXEL_SIZE)
                                                                .cast::<f32>()
                                                                * 0.5f32),
                                                        ]))
                                                        .store(dst);
                                                    });
                                                    {
                                                        let tmp_15 = std::pin::pin!(
                                                            Storage::<16>::new(None)
                                                        );
                                                        ffi::debug_draw_add_wire_box(
                                                            ffi::debug_draw_instance(),
                                                            pos,
                                                            box_size,
                                                            tmp_15.create(|dst| {
                                                                (view::Components::<4>::splat(
                                                                    1.0f32,
                                                                ))
                                                                .store(dst);
                                                            }),
                                                            PERSISTENT,
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                        voxel_z = voxel_z.wrapping_add(1i32);
                                    }
                                }
                            }
                            voxel_x = voxel_x.wrapping_add(1i32);
                        }
                    }
                }
                tri_index = tri_index.wrapping_add(3i32 as u64);
            }
        }
        // Merge overlapping voxel spans
        {
            let range1_2: Ptr = field.add(VOXEL_FIELD_SPANS);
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
                    let span_list: Ptr = view::cursor(begin1_2);
                    {
                        ffi::list_sort(
                            span_list,
                            crate::main::engine::voxel_span_height_sort as *const () as Ptr,
                        );
                        {
                            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
                            let iter = iter_storage.create(|dst| {
                                ffi::list_begin(dst, span_list);
                            });
                            while {
                                let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::std_different_2(
                                    iter,
                                    tmp_16.create(|dst| {
                                        ffi::list_end(dst, span_list);
                                    }),
                                )
                            } {
                                {
                                    let mut stop: bool = false;
                                    while !stop {
                                        let next_iter_storage =
                                            std::pin::pin!(Storage::<8>::new(None));
                                        let next_iter = next_iter_storage.create(|dst| {
                                            copy_bytes(iter, dst, 8);
                                        });
                                        ffi::list_iterator_next(next_iter);
                                        if {
                                            let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                                            ffi::std_different_2(
                                                next_iter,
                                                tmp_17.create(|dst| {
                                                    ffi::list_end(dst, span_list);
                                                }),
                                            )
                                        } {
                                            let span_2: Ptr = ffi::list_iterator_star(iter);
                                            let next_span: Ptr = ffi::list_iterator_star(next_iter);
                                            if (*span_2
                                                .add(VOXEL_SPAN_HEIGHT)
                                                .wrapping_add(4)
                                                .cast::<i32>()
                                                <= (*next_span
                                                    .add(VOXEL_SPAN_HEIGHT)
                                                    .cast::<i32>())
                                                .wrapping_add(1i32))
                                                && (*span_2.add(VOXEL_SPAN_HEIGHT).cast::<i32>()
                                                    >= (*next_span
                                                        .add(VOXEL_SPAN_HEIGHT)
                                                        .wrapping_add(4)
                                                        .cast::<i32>())
                                                    .wrapping_sub(1i32))
                                            {
                                                *span_2.add(VOXEL_SPAN_HEIGHT).cast::<i32>() =
                                                    crate::math::scalar::maximum::<i32>(
                                                        (span_2.add(VOXEL_SPAN_HEIGHT))
                                                            .cast::<i32>()
                                                            .read(),
                                                        (next_span.add(VOXEL_SPAN_HEIGHT))
                                                            .cast::<i32>()
                                                            .read(),
                                                    );
                                                *span_2
                                                    .add(VOXEL_SPAN_HEIGHT)
                                                    .wrapping_add(4)
                                                    .cast::<i32>() = crate::math::scalar::minimum::<
                                                    i32,
                                                >(
                                                    (span_2.add(VOXEL_SPAN_HEIGHT).wrapping_add(4))
                                                        .cast::<i32>()
                                                        .read(),
                                                    (next_span
                                                        .add(VOXEL_SPAN_HEIGHT)
                                                        .wrapping_add(4))
                                                    .cast::<i32>()
                                                    .read(),
                                                );
                                                {
                                                    let tmp_18 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let tmp_19 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    tmp_19.create(|dst| {
                                                        ffi::list_erase(
                                                            dst,
                                                            span_list,
                                                            tmp_18.create(|dst| {
                                                                ffi::init_list_const_iterator(
                                                                    dst, next_iter,
                                                                );
                                                            }),
                                                        );
                                                    });
                                                }
                                            } else {
                                                stop = true;
                                            }
                                        } else {
                                            stop = true;
                                        }
                                    }
                                }
                                ffi::list_iterator_next(iter);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_2, 24);
            }
        }
    }
}

// GetColumnNeighbors
pub(crate) unsafe extern "C" fn get_column_neighbors(
    num_spans: Ptr,
    spans: Ptr,
    span_start: Ptr,
    span_neighbors: Ptr,
) {
    unsafe {
        if (*num_spans.cast::<i32>() == 0i32) || (*num_spans.wrapping_add(4).cast::<i32>() == 0i32)
        {
            // If either column has no spans than we will find no new neighbors
            return;
        }
        // Start with the top side of the top span of each column
        let span_id_storage = std::pin::pin!(Storage::<8>::new(None));
        let span_id = span_id_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<i32>() = 0i32;
                *dst.add(4).cast::<i32>() = 0i32;
            };
        });
        let span_end_storage = std::pin::pin!(Storage::<8>::new(None));
        let span_end = span_end_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<i32>() = 0i32;
                *dst.add(4).cast::<i32>() = 0i32;
            };
        });
        let active_span_storage = std::pin::pin!(Storage::<8>::new(None));
        let active_span = active_span_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<i32>() = 1i32.wrapping_neg();
                *dst.add(4).cast::<i32>() = 1i32.wrapping_neg();
            };
        });
        let mut done: bool = false;
        while !done {
            let next_height_storage = std::pin::pin!(Storage::<8>::new(None));
            let next_height = next_height_storage.zeroed();
            {
                let mut i: i32 = 0i32;
                while i < 2i32 {
                    {
                        *(array_element::<4>(next_height, i as isize)).cast::<i32>() =
                            *(array_element::<4>(
                                (array_element::<8>(
                                    *(array_element::<8>(spans, i as isize)).cast::<Ptr>(),
                                    *(array_element::<4>(span_id, i as isize)).cast::<i32>()
                                        as isize,
                                ))
                                .add(VOXEL_SPAN_HEIGHT),
                                *(array_element::<4>(span_end, i as isize)).cast::<i32>() as isize,
                            ))
                            .cast::<i32>();
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            if *next_height.cast::<i32>() > *next_height.wrapping_add(4).cast::<i32>() {
                {
                    let place = span_end;
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                };
            } else {
                if *next_height.wrapping_add(4).cast::<i32>() > *next_height.cast::<i32>() {
                    {
                        let place = span_end.wrapping_add(4);
                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                    };
                } else {
                    {
                        let place = span_end;
                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                    };
                    {
                        let place = span_end.wrapping_add(4);
                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                    };
                }
            }
            // If we go off the bottom of a span, move to the top of the next span
            {
                let mut i_2: i32 = 0i32;
                while i_2 < 2i32 {
                    {
                        if *(array_element::<4>(span_end, i_2 as isize)).cast::<i32>() > 1i32 {
                            *(array_element::<4>(active_span, i_2 as isize)).cast::<i32>() =
                                1i32.wrapping_neg();
                            *(array_element::<4>(span_end, i_2 as isize)).cast::<i32>() = 0i32;
                            {
                                let place = array_element::<4>(span_id, i_2 as isize);
                                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                            };
                            if *(array_element::<4>(span_id, i_2 as isize)).cast::<i32>()
                                >= *(array_element::<4>(num_spans, i_2 as isize)).cast::<i32>()
                            {
                                done = true;
                            }
                        } else {
                            if *(array_element::<4>(span_end, i_2 as isize)).cast::<i32>() == 1i32 {
                                *(array_element::<4>(active_span, i_2 as isize)).cast::<i32>() =
                                    (*(array_element::<4>(span_start, i_2 as isize)).cast::<i32>())
                                        .wrapping_add(
                                            *(array_element::<4>(span_id, i_2 as isize))
                                                .cast::<i32>(),
                                        );
                                if (*active_span.cast::<i32>() != 1i32.wrapping_neg())
                                    && (*active_span.wrapping_add(4).cast::<i32>()
                                        != 1i32.wrapping_neg())
                                {
                                    let test_spans_storage =
                                        std::pin::pin!(Storage::<16>::new(None));
                                    let test_spans = test_spans_storage.zeroed();
                                    ffi::voxel_span_assign(
                                        test_spans,
                                        array_element::<8>(
                                            *spans.cast::<Ptr>(),
                                            *span_id.cast::<i32>() as isize,
                                        ),
                                    );
                                    ffi::voxel_span_assign(
                                        test_spans.wrapping_add(8),
                                        array_element::<8>(
                                            *spans.wrapping_add(8).cast::<Ptr>(),
                                            *span_id.wrapping_add(4).cast::<i32>() as isize,
                                        ),
                                    );
                                    if (*test_spans.add(VOXEL_SPAN_HEIGHT).cast::<i32>()
                                        < *test_spans
                                            .wrapping_add(8)
                                            .add(VOXEL_SPAN_HEIGHT)
                                            .wrapping_add(4)
                                            .cast::<i32>())
                                        || (*test_spans
                                            .wrapping_add(8)
                                            .add(VOXEL_SPAN_HEIGHT)
                                            .cast::<i32>()
                                            < *test_spans
                                                .add(VOXEL_SPAN_HEIGHT)
                                                .wrapping_add(4)
                                                .cast::<i32>())
                                    {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"engine.cpp",
                                                1307,
                                            )
                                            .bytes(b"False positive!")
                                            .newline();
                                        }
                                    }
                                    ffi::list_push_back_2(
                                        ffi::vector_at_2(
                                            span_neighbors,
                                            *active_span.cast::<i32>() as u64,
                                        ),
                                        active_span.wrapping_add(4),
                                    );
                                    ffi::list_push_back_2(
                                        ffi::vector_at_2(
                                            span_neighbors,
                                            *active_span.wrapping_add(4).cast::<i32>() as u64,
                                        ),
                                        active_span,
                                    );
                                }
                            }
                        }
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
        }
    }
}

// PlaceLightProbes
pub(crate) unsafe extern "C" fn place_light_probes(
    scenegraph: Ptr,
    mut translation: crate::view::Components<3>,
    rotation: Ptr,
    mut scale: crate::view::Components<3>,
) {
    let translation = (&raw mut translation).cast::<u8>();
    let scale = (&raw mut scale).cast::<u8>();
    unsafe {
        // Rasterize triangles in scene to g_voxel_field
        {
            let tri_verts_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let tri_verts = tri_verts_storage.create(|dst| {
                ffi::init_vector_2(dst);
            });
            {
                let transform_storage = std::pin::pin!(Storage::<64>::new(None));
                let transform = transform_storage.create(|dst| {
                    ffi::init_bt_transform(dst);
                });
                {
                    let rotation_mat_storage = std::pin::pin!(Storage::<64>::new(None));
                    let rotation_mat = rotation_mat_storage.create(|dst| {
                        ffi::mat4_from_quaternion(dst, rotation);
                    });
                    let translation_mat_storage = std::pin::pin!(Storage::<64>::new(None));
                    let translation_mat = translation_mat_storage.create(|dst| {
                        ffi::init_mat4(dst);
                    });
                    ffi::mat4_set_translation(translation_mat, translation);
                    let transform_mat_storage = std::pin::pin!(Storage::<64>::new(None));
                    let transform_mat = transform_mat_storage.create(|dst| {
                        ffi::mat4_star(dst, translation_mat, rotation_mat);
                    });
                    ffi::bt_transform_set_from_open_gl_matrix(
                        transform,
                        transform_mat.add(MAT4_ENTRIES),
                    );
                }
                // Set up box collision shape in Bullet
                let temp_object_storage =
                    std::pin::pin!(Storage::<376>::new(Some(ffi::drop_bt_collision_object)));
                let temp_object = temp_object_storage.create(|dst| {
                    ffi::init_bt_collision_object(dst);
                });
                let shape_storage =
                    std::pin::pin!(Storage::<80>::new(Some(ffi::drop_bt_box_shape)));
                let shape = {
                    let tmp = std::pin::pin!(Storage::<16>::new(None));
                    shape_storage.create(|dst| {
                        ffi::init_bt_box_shape(
                            dst,
                            tmp.create(|dst| {
                                ffi::init_bt_vector3(
                                    dst,
                                    scale.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                                    scale.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                                    scale.wrapping_offset((2i32 as isize).wrapping_mul(4)),
                                );
                            }),
                        );
                    })
                };
                ffi::bt_collision_object_set_collision_shape(temp_object, shape);
                ffi::bt_collision_object_set_world_transform(temp_object, transform);
                // Check for collision with each object
                {
                    let range2: Ptr = scenegraph.add(SCENE_GRAPH_COLLIDE_OBJECTS);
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
                            let object: Ptr = *view::cursor(begin2).cast::<Ptr>();
                            {
                                let object_type: u32 = ffi::object_get_type(object);
                                if ((object_type as i32) == (ENV_OBJECT as i32))
                                    || ((object_type as i32) == (TERRAIN_TYPE as i32))
                                {
                                    // Extract model from object
                                    let mut model: Ptr = NULL;
                                    let mut bullet_object: Ptr = NULL;
                                    {
                                        match object_type as i32 {
                                            key if key == (ENV_OBJECT as i32) => {
                                                bullet_object = *object
                                                    .add(ENV_OBJECT_BULLET_OBJECT)
                                                    .cast::<Ptr>();
                                                model = ffi::models_get_model(
                                                    ffi::models_instance(),
                                                    *object.add(ENV_OBJECT_MODEL_ID).cast::<i32>(),
                                                );
                                            }
                                            key if key == (TERRAIN_TYPE as i32) => {
                                                bullet_object = *object
                                                    .add(TERRAIN_OBJECT_BULLET_OBJECT)
                                                    .cast::<Ptr>();
                                                model = ffi::terrain_get_model(
                                                    object.add(TERRAIN_OBJECT_TERRAIN),
                                                );
                                            }
                                            _ => {}
                                        }
                                    }
                                    if (!bullet_object.is_null()
                                        && !(ffi::shared_ptr_get(
                                            bullet_object.add(BULLET_OBJECT_SHAPE),
                                        ))
                                        .is_null())
                                        && ((ffi::bt_collision_shape_get_shape_type(
                                            ffi::shared_ptr_access_get(
                                                bullet_object.add(BULLET_OBJECT_SHAPE),
                                            ),
                                        ) == (TRIANGLE_MESH_SHAPE_PROXYTYPE as i32))
                                            || (ffi::bt_collision_shape_get_shape_type(
                                                ffi::shared_ptr_access_get(
                                                    bullet_object.add(BULLET_OBJECT_SHAPE),
                                                ),
                                            ) == (SCALED_TRIANGLE_MESH_SHAPE_PROXYTYPE as i32)))
                                    {
                                        // Check for collision between box and object, with triangle list
                                        let tlr_storage =
                                            std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
                                        let tlr = tlr_storage.create(|dst| {
                                            ffi::init_map(dst);
                                        });
                                        let cb_storage = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_tri_list_callback
                                        )));
                                        let cb = cb_storage.create(|dst| {
                                            ffi::init_tri_list_callback(dst, tlr);
                                        });
                                        ffi::bullet_world_get_pair_collisions(
                                            *((*object.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                                .add(SCENE_GRAPH_BULLET_WORLD))
                                            .cast::<Ptr>(),
                                            temp_object,
                                            *bullet_object.add(BULLET_OBJECT_BODY).cast::<Ptr>(),
                                            cb,
                                        );
                                        // Add transformed triangles to list
                                        let tris: Ptr = ffi::map_at_2(
                                            tlr,
                                            (&raw mut bullet_object).cast::<u8>(),
                                        );
                                        {
                                            let range5: Ptr = tris;
                                            let begin5_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let begin5 = begin5_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<4>(range5).first,
                                                );
                                            });
                                            let end5_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let end5 = end5_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<4>(range5).last,
                                                );
                                            });
                                            while view::cursor(begin5) != view::cursor(end5) {
                                                {
                                                    let tri: i32 =
                                                        *view::cursor(begin5).cast::<i32>();
                                                    {
                                                        let vert_storage = std::pin::pin!(
                                                            Storage::<36>::new(None)
                                                        );
                                                        let vert = vert_storage.create(|dst| {
                                                            crate::math::values::clear::<9>(dst)
                                                        });
                                                        let face_index: i32 =
                                                            tri.wrapping_mul(3i32);
                                                        {
                                                            let mut j: i32 = 0i32;
                                                            while j < 3i32 {
                                                                {
                                                                    let vert_index: i32 =
                                                                        (*(view::elements::<4>(
                                                                            model.add(MODEL_FACES),
                                                                        )
                                                                        .get(
                                                                            face_index
                                                                                .wrapping_add(j)
                                                                                as u64,
                                                                        ))
                                                                        .cast::<u32>())
                                                                        .wrapping_mul(3i32 as u32)
                                                                            as i32;
                                                                    {
                                                                        let mut k: i32 = 0i32;
                                                                        while k < 3i32 {
                                                                            {
                                                                                *((array_element::<12>(vert, j as isize)).wrapping_offset((k as isize).wrapping_mul(4))).cast::<f32>() = *(view::elements::<4>(model.add(MODEL_VERTICES)).get(vert_index.wrapping_add(k) as u64)).cast::<f32>();
                                                                            }
                                                                            k = k
                                                                                .wrapping_add(1i32);
                                                                        }
                                                                    }
                                                                    {
                                                                        let tmp_2 = std::pin::pin!(
                                                                            Storage::<12>::new(
                                                                                None,
                                                                            )
                                                                        );
                                                                        ffi::vector_push_back_2(
                                                                            tri_verts,
                                                                             tmp_2.create(|dst|{
                                                                                ffi::mat4_star_2(ffi::object_get_transform(object), array_element::<12>(vert, j as isize)).store(dst);
                                                                            })
                                                                        );
                                                                    }
                                                                }
                                                                j = j.wrapping_add(1i32);
                                                            }
                                                        }
                                                    }
                                                }
                                                view::advance_cursor(begin5, 4);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        view::advance_cursor(begin2, 8);
                    }
                }
            }
            ffi::rasterize_tris_to_voxel_field(tri_verts, ffi::global_g_voxel_field());
        }
        // Create virtual box mesh, and create a voxel field from that
        let box_voxel_field_storage =
            std::pin::pin!(Storage::<64>::new(Some(ffi::drop_voxel_field)));
        let box_voxel_field = box_voxel_field_storage.create(|dst| {
            ffi::init_voxel_field(dst);
        });
        {
            let tri_verts_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let tri_verts_2 = tri_verts_2_storage.create(|dst| {
                ffi::init_vector_2(dst);
            });
            // Add box faces to voxel field
            let box_transform_storage = std::pin::pin!(Storage::<64>::new(None));
            let box_transform = box_transform_storage.create(|dst| {
                ffi::init_mat4(dst);
            });
            {
                let rotation_mat_2_storage = std::pin::pin!(Storage::<64>::new(None));
                let rotation_mat_2 = rotation_mat_2_storage.create(|dst| {
                    ffi::mat4_from_quaternion(dst, rotation);
                });
                let translation_mat_2_storage = std::pin::pin!(Storage::<64>::new(None));
                let translation_mat_2 = translation_mat_2_storage.create(|dst| {
                    ffi::init_mat4(dst);
                });
                ffi::mat4_set_translation(translation_mat_2, translation);
                let scale_mat_storage = std::pin::pin!(Storage::<64>::new(None));
                let scale_mat = scale_mat_storage.create(|dst| {
                    ffi::init_mat4(dst);
                });
                ffi::mat4_set_scale(scale_mat, scale);
                {
                    let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
                    let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::mat4_assign(
                        box_transform,
                        tmp_4.create(|dst| {
                            ffi::mat4_star(
                                dst,
                                tmp_3.create(|dst| {
                                    ffi::mat4_star(dst, translation_mat_2, rotation_mat_2);
                                }),
                                scale_mat,
                            );
                        }),
                    );
                }
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_6.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_5.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_8.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_7.create(|dst| {
                                (view::Components::<3>([
                                    1_f32,
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_10.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_9.create(|dst| {
                                (view::Components::<3>([
                                    1_f32,
                                    1_f32,
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_12.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_11.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_14.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_13.create(|dst| {
                                (view::Components::<3>([
                                    1_f32,
                                    1_f32,
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_16 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_16.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_15.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    1_f32,
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_17 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_18 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_18.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_17.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                    1_f32,
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_19 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_20 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_20.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_19.create(|dst| {
                                (view::Components::<3>([
                                    1_f32,
                                    (1i32.wrapping_neg() as f32),
                                    1_f32,
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_21 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_22 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_22.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_21.create(|dst| {
                                (view::Components::<3>([1_f32, 1_f32, 1_f32])).store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_23 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_24 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_24.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_23.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                    1_f32,
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_25 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_26 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_26.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_25.create(|dst| {
                                (view::Components::<3>([1_f32, 1_f32, 1_f32])).store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_27 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_28 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_28.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_27.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    1_f32,
                                    1_f32,
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_29 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_30 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_30.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_29.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_31 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_32 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_32.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_31.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    1_f32,
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_33 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_34 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_34.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_33.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    1_f32,
                                    1_f32,
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_35 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_36 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_36.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_35.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_37 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_38 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_38.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_37.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    1_f32,
                                    1_f32,
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_39 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_40 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_40.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_39.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                    1_f32,
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_41 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_42 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_42.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_41.create(|dst| {
                                (view::Components::<3>([
                                    1_f32,
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_43 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_44 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_44.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_43.create(|dst| {
                                (view::Components::<3>([
                                    1_f32,
                                    1_f32,
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_45 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_46 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_46.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_45.create(|dst| {
                                (view::Components::<3>([1_f32, 1_f32, 1_f32])).store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_47 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_48 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_48.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_47.create(|dst| {
                                (view::Components::<3>([
                                    1_f32,
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_49 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_50 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_50.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_49.create(|dst| {
                                (view::Components::<3>([1_f32, 1_f32, 1_f32])).store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_51 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_52 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_52.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_51.create(|dst| {
                                (view::Components::<3>([
                                    1_f32,
                                    (1i32.wrapping_neg() as f32),
                                    1_f32,
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_53 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_54 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_54.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_53.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_55 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_56 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_56.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_55.create(|dst| {
                                (view::Components::<3>([
                                    1_f32,
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_57 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_58 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_58.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_57.create(|dst| {
                                (view::Components::<3>([
                                    1_f32,
                                    (1i32.wrapping_neg() as f32),
                                    1_f32,
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_59 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_60 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_60.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_59.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_61 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_62 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_62.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_61.create(|dst| {
                                (view::Components::<3>([
                                    1_f32,
                                    (1i32.wrapping_neg() as f32),
                                    1_f32,
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_63 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_64 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_64.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_63.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    (1i32.wrapping_neg() as f32),
                                    1_f32,
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_65 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_66 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_66.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_65.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    1_f32,
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_67 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_68 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_68.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_67.create(|dst| {
                                (view::Components::<3>([
                                    1_f32,
                                    1_f32,
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_69 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_70 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_70.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_69.create(|dst| {
                                (view::Components::<3>([1_f32, 1_f32, 1_f32])).store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_71 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_72 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_72.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_71.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    1_f32,
                                    (1i32.wrapping_neg() as f32),
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_73 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_74 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_74.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_73.create(|dst| {
                                (view::Components::<3>([1_f32, 1_f32, 1_f32])).store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_75 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_76 = std::pin::pin!(Storage::<12>::new(None));
                ffi::vector_push_back_2(
                    tri_verts_2,
                    tmp_76.create(|dst| {
                        ffi::mat4_star_2(
                            box_transform,
                            tmp_75.create(|dst| {
                                (view::Components::<3>([
                                    (1i32.wrapping_neg() as f32),
                                    1_f32,
                                    1_f32,
                                ]))
                                .store(dst);
                            }),
                        )
                        .store(dst);
                    }),
                );
            }
            ffi::rasterize_tris_to_voxel_field(tri_verts_2, box_voxel_field);
        }
        let empty_box_spans_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let empty_box_spans = empty_box_spans_storage.create(|dst| {
            ffi::init_vector_4(dst);
        });
        ffi::vector_resize(
            empty_box_spans,
            view::elements::<24>(box_voxel_field.add(VOXEL_FIELD_SPANS)).len(),
        );
        // Get empty spans from box field
        {
            let mut column_index: u64 = 0i32 as u64;
            let len: u64 = view::elements::<24>(box_voxel_field.add(VOXEL_FIELD_SPANS)).len();
            while column_index < len {
                {
                    let span_list: Ptr =
                        view::elements::<24>(box_voxel_field.add(VOXEL_FIELD_SPANS))
                            .get(column_index);
                    let empty_span_list: Ptr =
                        view::elements::<24>(empty_box_spans).get(column_index);
                    ffi::list_sort(
                        span_list,
                        crate::main::engine::voxel_span_height_sort as *const () as Ptr,
                    );
                    let mut prev_span: Ptr = NULL;
                    {
                        let range2_2: Ptr = span_list;
                        let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin2_2 = begin2_2_storage.create(|dst| {
                            ffi::list_begin(dst, range2_2);
                        });
                        let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end2_2 = end2_2_storage.create(|dst| {
                            ffi::list_end(dst, range2_2);
                        });
                        while ffi::std_different_2(begin2_2, end2_2) {
                            {
                                let span: Ptr = ffi::list_iterator_star(begin2_2);
                                {
                                    if !prev_span.is_null() {
                                        let empty_span_storage =
                                            std::pin::pin!(Storage::<8>::new(None));
                                        let empty_span = empty_span_storage.create(|dst| {
                                            zero_bytes(dst, 8);
                                        });
                                        *empty_span.add(VOXEL_SPAN_HEIGHT).cast::<i32>() =
                                            *prev_span
                                                .add(VOXEL_SPAN_HEIGHT)
                                                .wrapping_add(4)
                                                .cast::<i32>();
                                        *empty_span
                                            .add(VOXEL_SPAN_HEIGHT)
                                            .wrapping_add(4)
                                            .cast::<i32>() =
                                            *span.add(VOXEL_SPAN_HEIGHT).cast::<i32>();
                                        ffi::list_push_back(empty_span_list, empty_span);
                                    }
                                    prev_span = span;
                                }
                            }
                            ffi::list_iterator_next(begin2_2);
                        }
                    }
                }
                column_index = column_index.wrapping_add(1u64);
            }
        }
        let voxel_field_start_storage = std::pin::pin!(Storage::<8>::new(None));
        let voxel_field_start = voxel_field_start_storage.zeroed();
        *voxel_field_start.cast::<i32>() = (*(ffi::global_g_voxel_field()
            .add(VOXEL_FIELD_VOXEL_FIELD_BOUNDS)
            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
        .cast::<f32>()
            / *ffi::global_g_voxel_field()
                .add(VOXEL_FIELD_VOXEL_SIZE)
                .cast::<f32>()) as i32;
        *voxel_field_start.wrapping_add(4).cast::<i32>() = (*(ffi::global_g_voxel_field()
            .add(VOXEL_FIELD_VOXEL_FIELD_BOUNDS)
            .wrapping_offset((2i32 as isize).wrapping_mul(4)))
        .cast::<f32>()
            / *ffi::global_g_voxel_field()
                .add(VOXEL_FIELD_VOXEL_SIZE)
                .cast::<f32>()) as i32;
        let box_voxel_field_start_storage = std::pin::pin!(Storage::<8>::new(None));
        let box_voxel_field_start = box_voxel_field_start_storage.zeroed();
        *box_voxel_field_start.cast::<i32>() = (*(box_voxel_field
            .add(VOXEL_FIELD_VOXEL_FIELD_BOUNDS)
            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
        .cast::<f32>()
            / *box_voxel_field.add(VOXEL_FIELD_VOXEL_SIZE).cast::<f32>())
            as i32;
        *box_voxel_field_start.wrapping_add(4).cast::<i32>() = (*(box_voxel_field
            .add(VOXEL_FIELD_VOXEL_FIELD_BOUNDS)
            .wrapping_offset((2i32 as isize).wrapping_mul(4)))
        .cast::<f32>()
            / *box_voxel_field.add(VOXEL_FIELD_VOXEL_SIZE).cast::<f32>())
            as i32;
        let cropped_voxel_field_spans_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let cropped_voxel_field_spans = cropped_voxel_field_spans_storage.create(|dst| {
            ffi::init_vector_4(dst);
        });
        ffi::vector_resize(
            cropped_voxel_field_spans,
            view::elements::<24>(box_voxel_field.add(VOXEL_FIELD_SPANS)).len(),
        );
        // Adapt triangle voxel field to box voxel field
        {
            let mut column_index_2: u64 = 0i32 as u64;
            let len_2: u64 = view::elements::<24>(box_voxel_field.add(VOXEL_FIELD_SPANS)).len();
            while column_index_2 < len_2 {
                {
                    let world_coord_storage = std::pin::pin!(Storage::<8>::new(None));
                    let world_coord = world_coord_storage.zeroed();
                    *world_coord.cast::<i32>() = *box_voxel_field_start.cast::<i32>();
                    {
                        let place = world_coord;
                        *place.cast::<i32>() = (*place.cast::<i32>() as u64).wrapping_add(
                            column_index_2.wrapping_div(
                                *box_voxel_field
                                    .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                                    .wrapping_add(8)
                                    .cast::<i32>() as u64,
                            ),
                        ) as i32;
                    };
                    *world_coord.wrapping_add(4).cast::<i32>() =
                        *box_voxel_field_start.wrapping_add(4).cast::<i32>();
                    {
                        let place = world_coord.wrapping_add(4);
                        *place.cast::<i32>() = (*place.cast::<i32>() as u64).wrapping_add(
                            column_index_2.wrapping_rem(
                                *box_voxel_field
                                    .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                                    .wrapping_add(8)
                                    .cast::<i32>() as u64,
                            ),
                        ) as i32;
                    };
                    let voxel_field_coord_storage = std::pin::pin!(Storage::<8>::new(None));
                    let voxel_field_coord = voxel_field_coord_storage.zeroed();
                    *voxel_field_coord.cast::<i32>() =
                        (*world_coord.cast::<i32>()).wrapping_sub(*voxel_field_start.cast::<i32>());
                    *voxel_field_coord.wrapping_add(4).cast::<i32>() =
                        (*world_coord.wrapping_add(4).cast::<i32>())
                            .wrapping_sub(*voxel_field_start.wrapping_add(4).cast::<i32>());
                    let voxel_field_span_index: i32 = ((*voxel_field_coord.cast::<i32>())
                        .wrapping_mul(
                            *ffi::global_g_voxel_field()
                                .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                                .wrapping_add(8)
                                .cast::<i32>(),
                        ))
                    .wrapping_add(*voxel_field_coord.wrapping_add(4).cast::<i32>());
                    let span_list_2: Ptr =
                        view::elements::<24>(cropped_voxel_field_spans).get(column_index_2);
                    let mut box_span_list: Ptr = NULL;
                    if (((*voxel_field_coord.cast::<i32>() >= 0i32)
                        && (*voxel_field_coord.wrapping_add(4).cast::<i32>() >= 0i32))
                        && (*voxel_field_coord.cast::<i32>()
                            < *ffi::global_g_voxel_field()
                                .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                                .cast::<i32>()))
                        && (*voxel_field_coord.wrapping_add(4).cast::<i32>()
                            < *ffi::global_g_voxel_field()
                                .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                                .wrapping_add(8)
                                .cast::<i32>())
                    {
                        box_span_list = view::elements::<24>(
                            ffi::global_g_voxel_field().add(VOXEL_FIELD_SPANS),
                        )
                        .get(voxel_field_span_index as u64);
                    }
                    if !box_span_list.is_null() {
                        ffi::list_assign(span_list_2, box_span_list);
                    }
                }
                column_index_2 = column_index_2.wrapping_add(1u64);
            }
        }
        // Crop tri spans to empty box field spans
        {
            let mut column_index_3: u64 = 0i32 as u64;
            let len_3: u64 = view::elements::<24>(cropped_voxel_field_spans).len();
            while column_index_3 < len_3 {
                {
                    let span_list_3: Ptr =
                        view::elements::<24>(cropped_voxel_field_spans).get(column_index_3);
                    let box_span_list_2: Ptr =
                        view::elements::<24>(empty_box_spans).get(column_index_3);
                    {
                        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
                        let iter = iter_storage.create(|dst| {
                            ffi::list_begin(dst, span_list_3);
                        });
                        while {
                            let tmp_77 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_2(
                                iter,
                                tmp_77.create(|dst| {
                                    ffi::list_end(dst, span_list_3);
                                }),
                            )
                        } {
                            let span_2: Ptr = ffi::list_iterator_star(iter);
                            if box_span_list_2.is_null() || ffi::list_empty(box_span_list_2) {
                                {
                                    let tmp_78 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_79 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::list_iterator_assign(
                                        iter,
                                        tmp_79.create(|dst| {
                                            ffi::list_erase(
                                                dst,
                                                span_list_3,
                                                tmp_78.create(|dst| {
                                                    ffi::init_list_const_iterator(dst, iter);
                                                }),
                                            );
                                        }),
                                    );
                                }
                            } else {
                                if !(ffi::list_size(box_span_list_2) == (1i32 as u64)) {
                                    {
                                        crate::logging::Line::new(
                                            FATAL,
                                            b"__",
                                            b"engine.cpp",
                                            1509,
                                        )
                                        .bytes(b"Failed assert \x22box_span_list->size() == 1\x22")
                                        .newline();
                                    }
                                }
                                let empty_span_2: Ptr = ffi::list_front(box_span_list_2);
                                if (*span_2.add(VOXEL_SPAN_HEIGHT).wrapping_add(4).cast::<i32>()
                                    > *empty_span_2.add(VOXEL_SPAN_HEIGHT).cast::<i32>())
                                    || (*span_2.add(VOXEL_SPAN_HEIGHT).cast::<i32>()
                                        < *empty_span_2
                                            .add(VOXEL_SPAN_HEIGHT)
                                            .wrapping_add(4)
                                            .cast::<i32>())
                                {
                                    {
                                        let tmp_81 = std::pin::pin!(Storage::<8>::new(None));
                                        let tmp_82 = std::pin::pin!(Storage::<8>::new(None));
                                        ffi::list_iterator_assign(
                                            iter,
                                            tmp_82.create(|dst| {
                                                ffi::list_erase(
                                                    dst,
                                                    span_list_3,
                                                    tmp_81.create(|dst| {
                                                        ffi::init_list_const_iterator(dst, iter);
                                                    }),
                                                );
                                            }),
                                        );
                                    }
                                } else {
                                    *span_2.add(VOXEL_SPAN_HEIGHT).cast::<i32>() =
                                        crate::math::scalar::minimum::<i32>(
                                            (span_2.add(VOXEL_SPAN_HEIGHT)).cast::<i32>().read(),
                                            (empty_span_2.add(VOXEL_SPAN_HEIGHT))
                                                .cast::<i32>()
                                                .read(),
                                        );
                                    *span_2.add(VOXEL_SPAN_HEIGHT).wrapping_add(4).cast::<i32>() =
                                        crate::math::scalar::maximum::<i32>(
                                            (span_2.add(VOXEL_SPAN_HEIGHT).wrapping_add(4))
                                                .cast::<i32>()
                                                .read(),
                                            (empty_span_2.add(VOXEL_SPAN_HEIGHT).wrapping_add(4))
                                                .cast::<i32>()
                                                .read(),
                                        );
                                    ffi::list_iterator_next(iter);
                                }
                            }
                        }
                    }
                }
                column_index_3 = column_index_3.wrapping_add(1u64);
            }
        }
        // Get empty spans from voxel field
        let empty_field_spans_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let empty_field_spans = empty_field_spans_storage.create(|dst| {
            ffi::init_vector_4(dst);
        });
        ffi::vector_resize(
            empty_field_spans,
            view::elements::<24>(cropped_voxel_field_spans).len(),
        );
        {
            let mut column_index_4: u64 = 0i32 as u64;
            let len_4: u64 = view::elements::<24>(cropped_voxel_field_spans).len();
            while column_index_4 < len_4 {
                {
                    let empty_box_span_list: Ptr =
                        view::elements::<24>(empty_box_spans).get(column_index_4);
                    let span_list_4: Ptr =
                        view::elements::<24>(cropped_voxel_field_spans).get(column_index_4);
                    let empty_span_list_2: Ptr =
                        view::elements::<24>(empty_field_spans).get(column_index_4);
                    let mut prev_span_2: Ptr = NULL;
                    {
                        let range2_3: Ptr = span_list_4;
                        let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin2_3 = begin2_3_storage.create(|dst| {
                            ffi::list_begin(dst, range2_3);
                        });
                        let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end2_3 = end2_3_storage.create(|dst| {
                            ffi::list_end(dst, range2_3);
                        });
                        while ffi::std_different_2(begin2_3, end2_3) {
                            {
                                let span_3: Ptr = ffi::list_iterator_star(begin2_3);
                                {
                                    if !prev_span_2.is_null() {
                                        let empty_span_3_storage =
                                            std::pin::pin!(Storage::<8>::new(None));
                                        let empty_span_3 = empty_span_3_storage.create(|dst| {
                                            zero_bytes(dst, 8);
                                        });
                                        *empty_span_3.add(VOXEL_SPAN_HEIGHT).cast::<i32>() =
                                            *prev_span_2
                                                .add(VOXEL_SPAN_HEIGHT)
                                                .wrapping_add(4)
                                                .cast::<i32>();
                                        *empty_span_3
                                            .add(VOXEL_SPAN_HEIGHT)
                                            .wrapping_add(4)
                                            .cast::<i32>() =
                                            *span_3.add(VOXEL_SPAN_HEIGHT).cast::<i32>();
                                        if *empty_span_3.add(VOXEL_SPAN_HEIGHT).cast::<i32>()
                                            != *empty_span_3
                                                .add(VOXEL_SPAN_HEIGHT)
                                                .wrapping_add(4)
                                                .cast::<i32>()
                                        {
                                            ffi::list_push_back(empty_span_list_2, empty_span_3);
                                        }
                                    }
                                    prev_span_2 = span_3;
                                }
                            }
                            ffi::list_iterator_next(begin2_3);
                        }
                    }
                    if !ffi::list_empty(empty_box_span_list) {
                        if ffi::list_empty(span_list_4) {
                            ffi::list_assign(empty_span_list_2, empty_box_span_list);
                        } else {
                            let empty_span_4_storage = std::pin::pin!(Storage::<8>::new(None));
                            let empty_span_4 = empty_span_4_storage.create(|dst| {
                                zero_bytes(dst, 8);
                            });
                            *empty_span_4.add(VOXEL_SPAN_HEIGHT).cast::<i32>() =
                                *ffi::list_front(empty_box_span_list)
                                    .add(VOXEL_SPAN_HEIGHT)
                                    .cast::<i32>();
                            *empty_span_4
                                .add(VOXEL_SPAN_HEIGHT)
                                .wrapping_add(4)
                                .cast::<i32>() = *ffi::list_front(span_list_4)
                                .add(VOXEL_SPAN_HEIGHT)
                                .cast::<i32>();
                            if *empty_span_4.add(VOXEL_SPAN_HEIGHT).cast::<i32>()
                                != *empty_span_4
                                    .add(VOXEL_SPAN_HEIGHT)
                                    .wrapping_add(4)
                                    .cast::<i32>()
                            {
                                ffi::list_push_front(empty_span_list_2, empty_span_4);
                            }
                            *empty_span_4.add(VOXEL_SPAN_HEIGHT).cast::<i32>() =
                                *ffi::list_back(span_list_4)
                                    .add(VOXEL_SPAN_HEIGHT)
                                    .wrapping_add(4)
                                    .cast::<i32>();
                            *empty_span_4
                                .add(VOXEL_SPAN_HEIGHT)
                                .wrapping_add(4)
                                .cast::<i32>() = *ffi::list_front(empty_box_span_list)
                                .add(VOXEL_SPAN_HEIGHT)
                                .wrapping_add(4)
                                .cast::<i32>();
                            if *empty_span_4.add(VOXEL_SPAN_HEIGHT).cast::<i32>()
                                != *empty_span_4
                                    .add(VOXEL_SPAN_HEIGHT)
                                    .wrapping_add(4)
                                    .cast::<i32>()
                            {
                                ffi::list_push_back(empty_span_list_2, empty_span_4);
                            }
                        }
                    }
                }
                column_index_4 = column_index_4.wrapping_add(1u64);
            }
        }
        // Flatten empty spans to contiguous memory
        let span_vector_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let span_vector = span_vector_storage.create(|dst| {
            ffi::init_vector_5(dst);
        });
        let column_start_index_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let column_start_index = column_start_index_storage.create(|dst| {
            ffi::init_vector_6(dst);
        });
        ffi::vector_resize_2(
            column_start_index,
            view::elements::<24>(empty_field_spans).len(),
        );
        {
            let mut column_index_5: u64 = 0i32 as u64;
            let len_5: u64 = view::elements::<24>(empty_field_spans).len();
            while column_index_5 < len_5 {
                {
                    *(view::elements::<4>(column_start_index).get(column_index_5)).cast::<i32>() =
                        view::elements::<8>(span_vector).len() as i32;
                    let span_list_5: Ptr =
                        view::elements::<24>(empty_field_spans).get(column_index_5);
                    {
                        let range2_4: Ptr = span_list_5;
                        let begin2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin2_4 = begin2_4_storage.create(|dst| {
                            ffi::list_begin(dst, range2_4);
                        });
                        let end2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end2_4 = end2_4_storage.create(|dst| {
                            ffi::list_end(dst, range2_4);
                        });
                        while ffi::std_different_2(begin2_4, end2_4) {
                            {
                                let iter_2: Ptr = ffi::list_iterator_star(begin2_4);
                                {
                                    ffi::vector_push_back_3(span_vector, iter_2);
                                }
                            }
                            ffi::list_iterator_next(begin2_4);
                        }
                    }
                }
                column_index_5 = column_index_5.wrapping_add(1u64);
            }
        }
        // Cap start index list to avoid special case when finding num spans per column
        {
            let tmp_83 = std::pin::pin!(Storage::<4>::new(None));
            ffi::vector_push_back_4(
                column_start_index,
                tmp_83.put(view::elements::<8>(span_vector).len() as i32),
            );
        }
        // Find neighbors to each span
        let span_neighbors_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
        let span_neighbors = span_neighbors_storage.create(|dst| {
            ffi::init_vector_7(dst);
        });
        ffi::vector_resize_3(span_neighbors, view::elements::<8>(span_vector).len());
        {
            let mut column_index_6: u64 = 0i32 as u64;
            let len_6: u64 = view::elements::<24>(empty_field_spans).len();
            while column_index_6 < len_6 {
                'body_15: {
                    let num_spans_storage = std::pin::pin!(Storage::<8>::new(None));
                    let num_spans = num_spans_storage.zeroed();
                    *num_spans.cast::<i32>() = (*(view::elements::<4>(column_start_index)
                        .get(column_index_6.wrapping_add(1i32 as u64)))
                    .cast::<i32>())
                    .wrapping_sub(
                        *(view::elements::<4>(column_start_index).get(column_index_6))
                            .cast::<i32>(),
                    );
                    if *num_spans.cast::<i32>() == 0i32 {
                        // No spans in this column, so skip to next
                        break 'body_15;
                    }
                    let coord_storage = std::pin::pin!(Storage::<8>::new(None));
                    let coord = coord_storage.zeroed();
                    *coord.cast::<i32>() = column_index_6.wrapping_div(
                        *box_voxel_field
                            .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                            .wrapping_add(8)
                            .cast::<i32>() as u64,
                    ) as i32;
                    *coord.wrapping_add(4).cast::<i32>() = column_index_6.wrapping_rem(
                        *box_voxel_field
                            .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                            .wrapping_add(8)
                            .cast::<i32>() as u64,
                    ) as i32;
                    // Check column x+1
                    if *coord.cast::<i32>()
                        < (*box_voxel_field
                            .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                            .cast::<i32>())
                        .wrapping_sub(1i32)
                    {
                        let check_column_index: u64 = column_index_6.wrapping_add(1i32 as u64);
                        *num_spans.wrapping_add(4).cast::<i32>() =
                            (*(view::elements::<4>(column_start_index)
                                .get(check_column_index.wrapping_add(1i32 as u64)))
                            .cast::<i32>())
                            .wrapping_sub(
                                *(view::elements::<4>(column_start_index).get(check_column_index))
                                    .cast::<i32>(),
                            );
                        if *num_spans.wrapping_add(4).cast::<i32>() > 0i32 {
                            let span_start_storage = std::pin::pin!(Storage::<8>::new(None));
                            let span_start = span_start_storage.zeroed();
                            *span_start.cast::<i32>() = *(view::elements::<4>(column_start_index)
                                .get(column_index_6))
                            .cast::<i32>();
                            *span_start.wrapping_add(4).cast::<i32>() =
                                *(view::elements::<4>(column_start_index).get(check_column_index))
                                    .cast::<i32>();
                            let spans_storage = std::pin::pin!(Storage::<16>::new(None));
                            let spans = spans_storage.zeroed();
                            *spans.cast::<Ptr>() = view::elements::<8>(span_vector)
                                .get(*span_start.cast::<i32>() as u64);
                            *spans.wrapping_add(8).cast::<Ptr>() = view::elements::<8>(span_vector)
                                .get(*span_start.wrapping_add(4).cast::<i32>() as u64);
                            ffi::get_column_neighbors(num_spans, spans, span_start, span_neighbors);
                        }
                    }
                    // Check column z+1
                    if *coord.wrapping_add(4).cast::<i32>()
                        < (*box_voxel_field
                            .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                            .cast::<i32>())
                        .wrapping_sub(1i32)
                    {
                        let check_column_index_2: u64 = column_index_6.wrapping_add(
                            *box_voxel_field
                                .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                                .wrapping_add(8)
                                .cast::<i32>() as u64,
                        );
                        *num_spans.wrapping_add(4).cast::<i32>() =
                            (*(view::elements::<4>(column_start_index)
                                .get(check_column_index_2.wrapping_add(1i32 as u64)))
                            .cast::<i32>())
                            .wrapping_sub(
                                *(view::elements::<4>(column_start_index)
                                    .get(check_column_index_2))
                                .cast::<i32>(),
                            );
                        if *num_spans.wrapping_add(4).cast::<i32>() > 0i32 {
                            let span_start_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let span_start_2 = span_start_2_storage.zeroed();
                            *span_start_2.cast::<i32>() =
                                *(view::elements::<4>(column_start_index).get(column_index_6))
                                    .cast::<i32>();
                            *span_start_2.wrapping_add(4).cast::<i32>() =
                                *(view::elements::<4>(column_start_index)
                                    .get(check_column_index_2))
                                .cast::<i32>();
                            let spans_2_storage = std::pin::pin!(Storage::<16>::new(None));
                            let spans_2 = spans_2_storage.zeroed();
                            *spans_2.cast::<Ptr>() = view::elements::<8>(span_vector)
                                .get(*span_start_2.cast::<i32>() as u64);
                            *spans_2.wrapping_add(8).cast::<Ptr>() =
                                view::elements::<8>(span_vector)
                                    .get(*span_start_2.wrapping_add(4).cast::<i32>() as u64);
                            ffi::get_column_neighbors(
                                num_spans,
                                spans_2,
                                span_start_2,
                                span_neighbors,
                            );
                        }
                    }
                }
                column_index_6 = column_index_6.wrapping_add(1u64);
            }
        }
        // Fill the top middle span, and flood fill from there
        let filled_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let filled = filled_storage.create(|dst| {
            ffi::init_vector_6(dst);
        });
        {
            let tmp_84 = std::pin::pin!(Storage::<4>::new(None));
            ffi::vector_resize_4(
                filled,
                view::elements::<8>(span_vector).len(),
                tmp_84.put(0i32),
            );
        }
        let to_fill_storage = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_queue)));
        let to_fill = to_fill_storage.create(|dst| {
            ffi::init_queue(dst);
        });
        ffi::queue_push_2(
            to_fill,
            view::elements::<4>(column_start_index).get(
                (((*box_voxel_field
                    .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                    .cast::<i32>())
                .wrapping_div(2i32))
                .wrapping_mul(
                    *box_voxel_field
                        .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                        .wrapping_add(8)
                        .cast::<i32>(),
                ))
                .wrapping_add(
                    (*box_voxel_field
                        .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                        .wrapping_add(8)
                        .cast::<i32>())
                    .wrapping_div(2i32),
                ) as u64,
            ),
        );
        *(view::elements::<4>(filled).get(*ffi::queue_front_2(to_fill).cast::<i32>() as u64))
            .cast::<i32>() = 1i32;
        while !ffi::queue_empty_2(to_fill) {
            let span_4: i32 = *ffi::queue_front_2(to_fill).cast::<i32>();
            ffi::queue_pop_2(to_fill);
            {
                let iter_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let iter_3 = iter_3_storage.create(|dst| {
                    ffi::list_begin_2(dst, view::elements::<24>(span_neighbors).get(span_4 as u64));
                });
                while {
                    let tmp_85 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_different_3(
                        iter_3,
                        tmp_85.create(|dst| {
                            ffi::list_end_2(
                                dst,
                                view::elements::<24>(span_neighbors).get(span_4 as u64),
                            );
                        }),
                    )
                } {
                    {
                        let mut neighbor: i32 = *ffi::list_iterator_star_2(iter_3).cast::<i32>();
                        if !(*(view::elements::<4>(filled).get(neighbor as u64)).cast::<i32>()
                            != 0i32)
                        {
                            ffi::queue_push_2(to_fill, (&raw mut neighbor).cast::<u8>());
                            *(view::elements::<4>(filled).get(neighbor as u64)).cast::<i32>() =
                                (*(view::elements::<4>(filled).get(span_4 as u64)).cast::<i32>())
                                    .wrapping_add(1i32);
                        }
                    }
                    ffi::list_iterator_next_2(iter_3);
                }
            }
        }
        let k_voxel_thin_amount: i32 = 16i32;
        // Spawn probes in voxels
        {
            let mut column_index_7: u64 = 0i32 as u64;
            let len_7: u64 = view::elements::<24>(empty_field_spans).len();
            while column_index_7 < len_7 {
                {
                    let _span_list_6: Ptr =
                        view::elements::<24>(empty_field_spans).get(column_index_7);
                    {
                        let mut i: i32 = *(view::elements::<4>(column_start_index)
                            .get(column_index_7))
                        .cast::<i32>();
                        let end: i32 = *(view::elements::<4>(column_start_index)
                            .get(column_index_7.wrapping_add(1i32 as u64)))
                        .cast::<i32>();
                        while i < end {
                            {
                                let voxel_x: i32 = column_index_7.wrapping_div(
                                    *box_voxel_field
                                        .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                                        .wrapping_add(8)
                                        .cast::<i32>() as u64,
                                ) as i32;
                                let voxel_z: i32 = column_index_7.wrapping_rem(
                                    *box_voxel_field
                                        .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                                        .wrapping_add(8)
                                        .cast::<i32>() as u64,
                                ) as i32;
                                if (voxel_x.wrapping_rem(k_voxel_thin_amount) == 0i32)
                                    && (voxel_z.wrapping_rem(k_voxel_thin_amount) == 0i32)
                                {
                                    let world_x: f32 = *(box_voxel_field
                                        .add(VOXEL_FIELD_VOXEL_FIELD_BOUNDS)
                                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        + (((voxel_x as f32) + 0.5f32)
                                            * *box_voxel_field
                                                .add(VOXEL_FIELD_VOXEL_SIZE)
                                                .cast::<f32>());
                                    let world_z: f32 = *(box_voxel_field
                                        .add(VOXEL_FIELD_VOXEL_FIELD_BOUNDS)
                                        .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        + (((voxel_z as f32) + 0.5f32)
                                            * *box_voxel_field
                                                .add(VOXEL_FIELD_VOXEL_SIZE)
                                                .cast::<f32>());
                                    let span_5: Ptr =
                                        view::elements::<8>(span_vector).get(i as u64);
                                    {
                                        let mut j_2: i32 = *span_5
                                            .add(VOXEL_SPAN_HEIGHT)
                                            .wrapping_add(4)
                                            .cast::<i32>();
                                        while j_2 < *span_5.add(VOXEL_SPAN_HEIGHT).cast::<i32>() {
                                            {
                                                if j_2.wrapping_rem(k_voxel_thin_amount) == 0i32 {
                                                    let world_y: f32 = ((j_2 as f32) + 0.5f32)
                                                        * *box_voxel_field
                                                            .add(VOXEL_FIELD_VOXEL_SIZE)
                                                            .cast::<f32>();
                                                    let pos_storage =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    let pos = pos_storage.create(|dst| {
                                                        (view::Components::<3>([
                                                            world_x, world_y, world_z,
                                                        ]))
                                                        .store(dst);
                                                    });
                                                    let ppo: Ptr = ffi::new_light_probe_object();
                                                    if !(*(view::elements::<4>(filled)
                                                        .get(i as u64))
                                                    .cast::<i32>()
                                                        != 0i32)
                                                    {
                                                        {
                                                            let tmp_86 =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string),
                                                                ));
                                                            ffi::script_params_as_set_int(
                                                                ffi::object_get_script_params(ppo),
                                                                tmp_86.create(|dst| {
                                                                    ffi::init_basic_string(
                                                                        dst,
                                                                        c_text(c"Negative"),
                                                                    );
                                                                }),
                                                                1i32,
                                                            );
                                                        }
                                                    }
                                                    ffi::object_set_translation(ppo, pos);
                                                    if ffi::actors_editor_add_entity(
                                                        scenegraph, ppo,
                                                    ) {
                                                    } else {
                                                        {
                                                            crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 1667)
                                                                .bytes(b"Failed at adding probe to scenegraph")
                                                                .newline();
                                                        }
                                                        ffi::delete_object(ppo);
                                                    }
                                                }
                                            }
                                            j_2 = j_2.wrapping_add(1i32);
                                        }
                                    }
                                }
                            }
                            i = i.wrapping_add(1i32);
                        }
                    }
                }
                column_index_7 = column_index_7.wrapping_add(1u64);
            }
        }
        let final_field_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let final_field = final_field_storage.create(|dst| {
            ffi::init_vector_4(dst);
        });
        ffi::vector_resize(final_field, view::elements::<24>(empty_field_spans).len());
        {
            let mut column_index_8: u64 = 0i32 as u64;
            let len_8: u64 = view::elements::<24>(final_field).len();
            while column_index_8 < len_8 {
                {
                    let span_list_7: Ptr = view::elements::<24>(final_field).get(column_index_8);
                    {
                        let mut i_2: i32 = *(view::elements::<4>(column_start_index)
                            .get(column_index_8))
                        .cast::<i32>();
                        let end_2: i32 = *(view::elements::<4>(column_start_index)
                            .get(column_index_8.wrapping_add(1i32 as u64)))
                        .cast::<i32>();
                        while i_2 < end_2 {
                            {
                                if *(view::elements::<4>(filled).get(i_2 as u64)).cast::<i32>()
                                    == 0i32
                                {
                                    ffi::list_push_back(
                                        span_list_7,
                                        view::elements::<8>(span_vector).get(i_2 as u64),
                                    );
                                }
                            }
                            i_2 = i_2.wrapping_add(1i32);
                        }
                    }
                }
                column_index_8 = column_index_8.wrapping_add(1u64);
            }
        }
        ffi::voxel_field_assign(ffi::global_g_voxel_field(), box_voxel_field);
        ffi::vector_assign_2(
            ffi::global_g_voxel_field().add(VOXEL_FIELD_SPANS),
            final_field,
        );
    }
}

// LichInputs
pub(crate) unsafe extern "C" fn lich_inputs(capture: bool) {
    unsafe {
        let in_value: Ptr = ffi::input_instance();
        {
            let mut seat: u32 = 0i32 as u32;
            while seat < ffi::input_get_num_local_players(in_value) {
                'body_1: {
                    let id: i32 = ffi::input_get_local_player_input_id(in_value, seat);
                    let pad: Ptr = if id < 0i32 {
                        NULL
                    } else {
                        ffi::input_get_controller(in_value, id)
                    };
                    if pad.is_null() || *pad.add(PLAYER_INPUT_REMOTE_CONTROLLED).cast::<bool>() {
                        break 'body_1;
                    }
                    if capture {
                        {
                            let range3: Ptr = pad.add(PLAYER_INPUT_KEY_DOWN);
                            let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3 = begin3_storage.create(|dst| {
                                ffi::map_begin(dst, range3);
                            });
                            let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3 = end3_storage.create(|dst| {
                                ffi::map_end(dst, range3);
                            });
                            while ffi::std_different(begin3, end3) {
                                {
                                    let kv: Ptr = ffi::rb_tree_iterator_star(begin3);
                                    {
                                        ffi::lich_read_key(
                                            seat,
                                            view::characters(kv.add(PAIR_FIRST)).first,
                                            view::characters(kv.add(PAIR_FIRST)).len(),
                                            kv.add(PAIR_SECOND),
                                        );
                                    }
                                }
                                ffi::rb_tree_iterator_next(begin3);
                            }
                        }
                    } else {
                        {
                            let range3_2: Ptr = pad.add(PLAYER_INPUT_KEY_DOWN);
                            let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3_2 = begin3_2_storage.create(|dst| {
                                ffi::map_begin(dst, range3_2);
                            });
                            let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3_2 = end3_2_storage.create(|dst| {
                                ffi::map_end(dst, range3_2);
                            });
                            while ffi::std_different(begin3_2, end3_2) {
                                {
                                    let kv_2: Ptr = ffi::rb_tree_iterator_star(begin3_2);
                                    {
                                        {
                                            let tmp = std::pin::pin!(Storage::<12>::new(None));
                                            ffi::key_state_assign(
                                                kv_2.add(PAIR_SECOND),
                                                tmp.create(|dst| {
                                                    ffi::init_key_state(dst);
                                                }),
                                            );
                                        }
                                    }
                                }
                                ffi::rb_tree_iterator_next(begin3_2);
                            }
                        }
                        {
                            let _tmp_2 = std::pin::pin!(Storage::<1>::new(None));
                            ffi::lich_write_keys(
                                seat,
                                pad,
                                lich_inputs_callback as *const () as Ptr,
                            );
                        }
                    }
                }
                seat = seat.wrapping_add(1u32);
            }
        }
    }
}
pub(crate) unsafe extern "C" fn lich_inputs_callback(
    pad: Ptr,
    key_value: Ptr,
    length: u64,
    state: Ptr,
) {
    unsafe {
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::key_state_assign_2(
                    ffi::map_at_3(
                        pad.add(PLAYER_INPUT_KEY_DOWN),
                        tmp.create(|dst| {
                            ffi::init_basic_string_4(dst, key_value, length);
                        }),
                    ),
                    state,
                );
            }
        }
    }
}

mod resets;

#[path = "engine/observe.rs"]
mod observe;
pub(crate) use observe::forget_observers;

// lich_rule_sources
#[unsafe(export_name = "lich_rule_sources")]
pub(crate) unsafe extern "C" fn lich_rule_sources(ctx: Ptr) {
    unsafe {
        {
            let range1: Ptr = ffi::mod_loading_get_mods(ffi::mod_loading_instance());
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
                    let mod_value: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        if ffi::mod_instance_is_active(mod_value) {
                            {
                                let tmp = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::lich_active_mod(
                                    ctx,
                                    mod_value.add(MOD_INSTANCE_PATH),
                                    tmp.create(|dst| {
                                        ffi::fixed_string_str(dst, mod_value.add(MOD_INSTANCE_ID));
                                    }),
                                    tmp_2.create(|dst| {
                                        ffi::fixed_string_str_2(
                                            dst,
                                            mod_value.add(MOD_INSTANCE_VERSION),
                                        );
                                    }),
                                    ffi::mod_instance_session_version(mod_value, true),
                                    ffi::mod_instance_session_version(mod_value, false),
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        {
            for root in &crate::internal::filesystem::mounts().data {
                ffi::lich_data_path(ctx, root.path.as_ptr().cast_mut().cast());
            }
        }
    }
}

// lich_rule_level
#[unsafe(export_name = "lich_rule_level")]
pub(crate) unsafe extern "C" fn lich_rule_level(ctx: Ptr, name: Ptr) {
    unsafe {
        let path_storage = std::pin::pin!(Storage::<4108>::new(None));
        let path = path_storage.create(|dst| {
            ffi::find_file_path(dst, name, K_ANY_PATH as i32, false);
        });
        if ffi::path_is_valid(path) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::lich_level_path(
                    ctx,
                    tmp.create(|dst| {
                        ffi::path_get_full_path_str(dst, path);
                    }),
                );
            }
        }
    }
}

// lich_rule_number
#[unsafe(export_name = "lich_rule_number")]
pub(crate) unsafe extern "C" fn lich_rule_number(key_value: Ptr) -> f32 {
    unsafe {
        if !(ffi::config_has_key(ffi::global_config(), key_value)) {
            return 0.0f32;
        }
        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let value: Ptr = ffi::config_at(
            ffi::global_config(),
            tmp.create(|dst| {
                ffi::init_basic_string(dst, key_value);
            }),
        );
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            if ffi::std_equal(
                tmp_2.create(|dst| {
                    ffi::string_variant_str(dst, value);
                }),
                c_text(c"true"),
            ) {
                1.0f32
            } else {
                if ffi::std_equal(
                    tmp_3.create(|dst| {
                        ffi::string_variant_str(dst, value);
                    }),
                    c_text(c"false"),
                ) {
                    0.0f32
                } else {
                    ffi::string_variant_to_number(value)
                }
            }
        }
    }
}

// lich_library_ready
#[unsafe(export_name = "lich_library_ready")]
pub(crate) unsafe extern "C" fn lich_library_ready() -> bool {
    unsafe {
        let engine: Ptr = ffi::engine_instance();
        ((!ffi::engine_is_level_loaded(engine)
            && ffi::engine_get_current_campaign(engine).is_null())
            && !(ffi::online_is_active(ffi::online_instance())))
            && !ffi::session_saves_loading()
    }
}

// lich_library_config
#[unsafe(export_name = "lich_library_config")]
pub(crate) unsafe extern "C" fn lich_library_config(save: bool) {
    unsafe {
        static ONCE_OVERLAY: OnceValue<48> = OnceValue::new(Some(ffi::drop_map_2));
        let overlay = ONCE_OVERLAY.get(|dst| {
            ffi::init_map_2(dst);
        });
        static ONCE_BACKUP: OnceValue<8> = OnceValue::new(Some(ffi::drop_unique_ptr));
        let backup = ONCE_BACKUP.get(|dst| {
            ffi::init_unique_ptr(dst);
        });
        let game: Ptr = ffi::engine_instance().add(ENGINE_SAVE_FILE);
        if save {
            ffi::map_assign(overlay, ffi::global_config().add(CONFIG_SHADOW_MAP));
            ffi::save_file_execute_queued_write(game);
            ffi::unique_ptr_reset_3(backup, ffi::new_save_file(game));
        } else {
            if ffi::unique_ptr_as_bool_3(backup) {
                ffi::map_assign_2(
                    ffi::global_config().add(CONFIG_SHADOW_MAP),
                    ffi::std_move(overlay),
                );
                ffi::save_file_assign(game, ffi::std_move_2(ffi::unique_ptr_star(backup)));
                ffi::unique_ptr_reset_4(backup);
            }
        }
    }
}

// The host restores its lobby. Invited guests and replay viewers return
// through all intermediate campaign frames to the launching menu.
unsafe fn stop_session(this: Ptr) {
    unsafe {
        if ffi::lich_menu_film() {
            if crate::screening::isolated() {
                engine_return_to_lobby(this);
            } else if !(crate::timeline::views::linked() && crate::timeline::home()) {
                // A campaign can have several level and script frames above
                // its menu. Never reopen an old level or follow a queued
                // campaign win after reaching the end of this recording.
                while !ffi::deque_empty(this.add(ENGINE_QUEUED_ENGINE_STATE)) {
                    ffi::deque_pop_front(this.add(ENGINE_QUEUED_ENGINE_STATE));
                }
                let back_storage =
                    std::pin::pin!(Storage::<4184>::new(Some(ffi::drop_engine_state_action)));
                let back = back_storage.create(|dst| {
                    ffi::init_engine_state_action_2(dst);
                });
                *back.add(ENGINE_STATE_ACTION_TYPE).cast::<u32>() =
                    K_ENGINE_STATE_ACTION_POP_UNTIL_TYPE;
                *back
                    .add(ENGINE_STATE_ACTION_STATE)
                    .add(ENGINE_STATE_TYPE)
                    .cast::<u32>() = K_ENGINE_SCRIPTABLE_UI_STATE;
                *back.add(ENGINE_STATE_ACTION_ALLOW_GAME_EXIT).cast::<bool>() = false;
                ffi::engine_queue_state(this, back);
            }
        } else {
            ffi::input_request_quit(ffi::input_instance());
        }
    }
}

unsafe extern "C" {
    fn lich_transition_gate(scene: Ptr, timer: Ptr) -> i32;
    fn lich_chain_film() -> bool;
    fn lich_chapter_begin(path: Ptr, level: Ptr);
    fn lich_chain_start(level: Ptr) -> bool;
}

// The save prompt is a UI concern, but leaving an unchanged scene is
// an engine transition. In particular, a verifier may never draw a frame.
pub(crate) unsafe fn level_has_edits(scene: Ptr) -> bool {
    unsafe {
        let editor = *scene.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>();
        let level = *scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>();
        (!editor.is_null()
            && !crate::editors::map_editor::map_editor_was_last_save_on_current_undo_chunk(editor))
            || (!level.is_null() && crate::game::level::level_is_meta_data_dirty(level))
    }
}

unsafe fn awaiting_confirmation(this: Ptr) -> bool {
    unsafe {
        *this
            .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING)
            .cast::<bool>()
    }
}

pub(super) unsafe fn needs_save_prompt(this: Ptr) -> bool {
    unsafe {
        if !awaiting_confirmation(this) {
            return false;
        }
        let scene = *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>();
        !scene.is_null() && level_has_edits(scene)
    }
}

// Engine::Update
pub(crate) unsafe fn engine_update<D: crate::Driver>(this: Ptr, driver: &mut D) {
    unsafe {
        ffi::session_saves_update(driver.confirmed_chapter_ticks());
        ffi::update_local_lobby_input();
        ffi::timer_update_wall_time(ffi::global_game_timer());
        let _p2135 = crate::graphics::frame_timers::zone(c"Update");
        if awaiting_confirmation(this) {
            let scene = *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>();
            if !scene.is_null() && level_has_edits(scene) {
                ffi::engine_update_controls(
                    this,
                    *ffi::global_ui_timer().add(TIMER_TIMESTEP).cast::<f32>(),
                    false,
                );
                return;
            }
            // Mirror the non-interactive completion in the GUI. The queued
            // action (including a quit) still follows its usual path below.
            *this
                .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING)
                .cast::<bool>() = false;
            *this
                .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED)
                .cast::<bool>() = true;
            *this
                .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_LAST_RESULT)
                .cast::<bool>() = true;
        }
        if *this.add(ENGINE_LEVEL_LOADED).cast::<bool>()
            && crate::timeline::views::linked()
            && ffi::engine_is_state_queued(this)
        {
            match lich_transition_gate(
                *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                ffi::global_game_timer(),
            ) {
                0 => return,
                3 => stop_session(this),
                2 => {
                    while !ffi::deque_empty(this.add(ENGINE_QUEUED_ENGINE_STATE)) {
                        ffi::deque_pop_front(this.add(ENGINE_QUEUED_ENGINE_STATE));
                    }
                }
                _ => {}
            }
        }
        while ffi::deque_size(this.add(ENGINE_QUEUED_ENGINE_STATE)) > (0i32 as u64) {
            let mut continue_state_change: bool = true;
            let new_engine_state_storage =
                std::pin::pin!(Storage::<4168>::new(Some(ffi::drop_engine_state)));
            let new_engine_state = new_engine_state_storage.create(|dst| {
                ffi::init_engine_state(dst);
            });
            let final_pop_storage = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_deque)));
            let final_pop = final_pop_storage.create(|dst| {
                ffi::init_deque(dst);
            });
            {
                crate::logging::Line::new(INFO, b"__", b"engine.cpp", 2172)
                    .bytes(b"Checking if we actually allow any state changes")
                    .newline();
            }
            {
                match *this
                    .add(ENGINE_CURRENT_ENGINE_STATE)
                    .add(ENGINE_STATE_TYPE)
                    .cast::<u32>() as i32
                {
                    key if key == (K_ENGINE_LEVEL_STATE as i32)
                        || key == (K_ENGINE_EDITOR_LEVEL_STATE as i32) =>
                    {
                        if !(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).is_null() {
                            if !(*this
                                .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED)
                                .cast::<bool>())
                                && !(*this
                                    .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING)
                                    .cast::<bool>())
                            {
                                // Trigger save dialog
                                ffi::input_set_grab_mouse(ffi::input_instance(), false);
                                *this
                                    .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING)
                                    .cast::<bool>() = true;
                                *this.add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_QUIT_IF_NOT_CANCELLED).cast::<bool>() = false;
                                *this
                                    .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED)
                                    .cast::<bool>() = false;
                                return;
                            }
                            continue_state_change = *this
                                .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_LAST_RESULT)
                                .cast::<bool>();
                            // Clear dialog state
                            *this
                                .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING)
                                .cast::<bool>() = false;
                            *this
                                .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_QUIT_IF_NOT_CANCELLED)
                                .cast::<bool>() = false;
                            *this
                                .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED)
                                .cast::<bool>() = false;
                            *this
                                .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_LAST_RESULT)
                                .cast::<bool>() = false;
                        }
                    }
                    key if key == (K_ENGINE_SCRIPTABLE_UI_STATE as i32) => {}
                    key if key == (K_ENGINE_CAMPAIGN_STATE as i32) => {}
                    key if key == (K_ENGINE_NO_STATE as i32) => {}
                    _ => {}
                }
            }
            let mut pushed_current_to_history: bool = false;
            if continue_state_change {
                {
                    crate::logging::Line::new(INFO, b"__", b"engine.cpp", 2206)
                        .bytes(b"Performing a state queue request ")
                        .newline();
                }
                let esa_storage =
                    std::pin::pin!(Storage::<4184>::new(Some(ffi::drop_engine_state_action)));
                let esa = esa_storage.create(|dst| {
                    ffi::init_engine_state_action(
                        dst,
                        ffi::deque_front(this.add(ENGINE_QUEUED_ENGINE_STATE)),
                    );
                });
                ffi::deque_pop_front(this.add(ENGINE_QUEUED_ENGINE_STATE));
                if (*esa.add(ENGINE_STATE_ACTION_TYPE).cast::<u32>() as i32)
                    == (K_ENGINE_STATE_ACTION_PUSH_STATE as i32)
                {
                    ffi::deque_push_front(
                        this.add(ENGINE_STATE_HISTORY),
                        this.add(ENGINE_CURRENT_ENGINE_STATE),
                    );
                    pushed_current_to_history = true;
                    ffi::engine_state_assign(new_engine_state, esa.add(ENGINE_STATE_ACTION_STATE));
                } else {
                    let candidates_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
                    let candidates = candidates_storage.create(|dst| {
                        ffi::init_vector_9(dst);
                    });
                    ffi::vector_reserve_3(
                        candidates,
                        ffi::deque_size_2(this.add(ENGINE_STATE_HISTORY)),
                    );
                    {
                        let range4: Ptr = this.add(ENGINE_STATE_HISTORY);
                        let begin4_storage = std::pin::pin!(Storage::<32>::new(None));
                        let begin4 = begin4_storage.create(|dst| {
                            ffi::deque_begin(dst, range4);
                        });
                        let end4_storage = std::pin::pin!(Storage::<32>::new(None));
                        let end4 = end4_storage.create(|dst| {
                            ffi::deque_end(dst, range4);
                        });
                        while ffi::std_different_5(begin4, end4) {
                            {
                                let item: Ptr = ffi::deque_iterator_star(begin4);
                                {
                                    {
                                        let tmp_3 = std::pin::pin!(Storage::<3>::new(None));
                                        ffi::vector_push_back_6(
                                            candidates,
                                            tmp_3.create(|dst| {
                                                {
                                                    zero_bytes(dst, 3);
                                                    *dst.add(LICH_STATE_SKIP).cast::<bool>() =
                                                        *item
                                                            .add(ENGINE_STATE_POP_PAST)
                                                            .cast::<bool>();
                                                    *dst.add(LICH_STATE_SAME_TYPE).cast::<bool>() =
                                                        (*item.add(ENGINE_STATE_TYPE).cast::<u32>()
                                                            as i32)
                                                            == (*esa
                                                                .add(ENGINE_STATE_ACTION_STATE)
                                                                .add(ENGINE_STATE_TYPE)
                                                                .cast::<u32>()
                                                                as i32);
                                                    *dst.add(LICH_STATE_SAME_ID).cast::<bool>() =
                                                        ffi::std_equal_2(
                                                            item.add(ENGINE_STATE_ID),
                                                            esa.add(ENGINE_STATE_ACTION_STATE)
                                                                .add(ENGINE_STATE_ID),
                                                        );
                                                };
                                            }),
                                        );
                                    }
                                }
                            }
                            ffi::deque_iterator_next(begin4);
                        }
                    }
                    let next: u64 = ffi::lich_destination(
                        *esa.add(ENGINE_STATE_ACTION_TYPE).cast::<u32>() as i32,
                        view::elements::<3>(candidates).first,
                        view::elements::<3>(candidates).len(),
                    );
                    if next < ffi::deque_size_2(this.add(ENGINE_STATE_HISTORY)) {
                        {
                            let mut i: u64 = 0i32 as u64;
                            while i < next {
                                {
                                    ffi::deque_push_front(
                                        final_pop,
                                        ffi::deque_front_2(this.add(ENGINE_STATE_HISTORY)),
                                    );
                                    ffi::deque_pop_front_2(this.add(ENGINE_STATE_HISTORY));
                                }
                                i = i.wrapping_add(1u64);
                            }
                        }
                        ffi::engine_state_assign(
                            new_engine_state,
                            ffi::deque_front_2(this.add(ENGINE_STATE_HISTORY)),
                        );
                        ffi::deque_pop_front_2(this.add(ENGINE_STATE_HISTORY));
                    } else {
                        if *esa.add(ENGINE_STATE_ACTION_ALLOW_GAME_EXIT).cast::<bool>() {
                            ffi::input_request_quit(ffi::input_instance());
                        }
                    }
                }
                if (pushed_current_to_history as i32) == (false as i32) {
                    ffi::deque_push_front(final_pop, this.add(ENGINE_CURRENT_ENGINE_STATE));
                }
                // Trigger final destruction of engine state
                while ffi::deque_size_2(final_pop) > (0i32 as u64) {
                    let final_state_pop_storage =
                        std::pin::pin!(Storage::<4168>::new(Some(ffi::drop_engine_state)));
                    let final_state_pop = final_state_pop_storage.create(|dst| {
                        ffi::init_engine_state_2(dst, ffi::deque_front_2(final_pop));
                    });
                    {
                        crate::logging::Line::new(INFO, b"__", b"engine.cpp", 2240)
                            .bytes(b"There are some final popping to do of ")
                            .detail(crate::main::engine::log_state, final_state_pop)
                            .newline();
                    }
                    ffi::deque_pop_front_2(final_pop);
                    {
                        match *final_state_pop.add(ENGINE_STATE_TYPE).cast::<u32>() as i32 {
                            key if key == (K_ENGINE_LEVEL_STATE as i32)
                                || key == (K_ENGINE_EDITOR_LEVEL_STATE as i32) =>
                            {
                                if ffi::online_is_active(ffi::online_instance()) {
                                    ffi::input_set_up_for_x_players(
                                        ffi::input_instance(),
                                        ffi::online_local_lobby_player_count(ffi::online_instance()),
                                        true,
                                    );
                                } else {
                                    ffi::input_set_up_for_x_players_2(
                                        ffi::input_instance(),
                                        0i32 as u32,
                                    );
                                }
                                *this.add(ENGINE_CURRENT_MENU_PLAYER).cast::<i32>() =
                                    1i32.wrapping_neg();
                            }
                            key if key == (K_ENGINE_SCRIPTABLE_UI_STATE as i32) => {}
                            key if key == (K_ENGINE_CAMPAIGN_STATE as i32) => {
                                ffi::scriptable_campaign_leave_campaign(
                                    ffi::reference_counter_get(
                                        final_state_pop.add(ENGINE_STATE_CAMPAIGN),
                                    ),
                                );
                            }
                            key if key == (K_ENGINE_NO_STATE as i32) => {
                                crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 2258)
                                    .bytes(b"No state")
                                    .newline();
                            }
                            _ => {}
                        }
                    }
                }
                // We want to load something new!
                if (*new_engine_state.add(ENGINE_STATE_TYPE).cast::<u32>() as i32)
                    != (K_ENGINE_NO_STATE as i32)
                {
                    ffi::game_cursor_set_cursor(this.add(ENGINE_CURSOR), DEFAULT_CURSOR);
                    {
                        crate::logging::Line::new(INFO, b"__", b"engine.cpp", 2266)
                            .bytes(b"Switching game state")
                            .newline();
                    }
                    let sc: Ptr = ffi::engine_get_current_campaign(this);
                    // Lets unload what we previously had loaded first.
                    {
                        match *this
                            .add(ENGINE_CURRENT_ENGINE_STATE)
                            .add(ENGINE_STATE_TYPE)
                            .cast::<u32>() as i32
                        {
                            key if key == (K_ENGINE_LEVEL_STATE as i32)
                                || key == (K_ENGINE_EDITOR_LEVEL_STATE as i32) =>
                            {
                                if !sc.is_null() {
                                    ffi::scriptable_campaign_leave_level(sc);
                                }
                                clear_for_transition(
                                    this,
                                    *new_engine_state.add(ENGINE_STATE_TYPE).cast::<u32>()
                                        == K_ENGINE_LEVEL_STATE,
                                );
                                ffi::input_set_grab_mouse(ffi::input_instance(), false);
                            }
                            key if key == (K_ENGINE_SCRIPTABLE_UI_STATE as i32) => {
                                if *this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>() != NULL {
                                    ffi::delete_scriptable_ui(
                                        *this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>(),
                                    );
                                    *this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>() = NULL;
                                    ffi::im_element_destroy_queued_im_elements();
                                    {
                                        crate::logging::Line::new(INFO, b"__", b"engine.cpp", 2283)
                                            .bytes(b"Disposing of scriptable menu")
                                            .newline();
                                    }
                                    ffi::im_reference_count_tracker_log_sanity_check(
                                        ffi::global_i_mref_count_tracker(),
                                    );
                                }
                            }
                            key if key == (K_ENGINE_CAMPAIGN_STATE as i32) => {}
                            key if key == (K_ENGINE_NO_STATE as i32) => {
                                crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 2290)
                                    .bytes(b"No state")
                                    .newline();
                            }
                            _ => {}
                        }
                    }
                    ffi::engine_state_assign(
                        this.add(ENGINE_CURRENT_ENGINE_STATE),
                        new_engine_state,
                    );
                    // Now load/initialize what is requested.
                    'choice_8: {
                        match *this
                            .add(ENGINE_CURRENT_ENGINE_STATE)
                            .add(ENGINE_STATE_TYPE)
                            .cast::<u32>() as i32
                        {
                            key if key == (K_ENGINE_LEVEL_STATE as i32)
                                || key == (K_ENGINE_EDITOR_LEVEL_STATE as i32) =>
                            {
                                {
                                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::threaded_sound_transition_to_song(
                                        ffi::engine_get_sound(ffi::engine_instance()),
                                        tmp_9.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"overgrowth_silence"),
                                            );
                                        }),
                                    );
                                }
                                ffi::online_prepare_single_player_level(ffi::online_instance());
                                if ffi::path_is_valid(
                                    this.add(ENGINE_CURRENT_ENGINE_STATE).add(ENGINE_STATE_PATH),
                                ) {
                                    ffi::engine_queue_level_to_load(
                                        this,
                                        this.add(ENGINE_CURRENT_ENGINE_STATE)
                                            .add(ENGINE_STATE_PATH),
                                    );
                                } else {
                                    let sc_2: Ptr = ffi::engine_get_current_campaign(this);
                                    if !sc_2.is_null() {
                                        let campaign_id_storage = std::pin::pin!(
                                            Storage::<32>::new(Some(ffi::drop_basic_string))
                                        );
                                        let campaign_id = campaign_id_storage.create(|dst| {
                                            ffi::scriptable_campaign_get_campaign_id(dst, sc_2);
                                        });
                                        let camp_storage = std::pin::pin!(Storage::<1168>::new(
                                            Some(ffi::drop_campaign)
                                        ));
                                        let camp = camp_storage.create(|dst| {
                                            ffi::mod_loading_get_campaign(
                                                dst,
                                                ffi::mod_loading_instance(),
                                                campaign_id,
                                            );
                                        });
                                        {
                                            let range7: Ptr = camp.add(CAMPAIGN_LEVELS);
                                            let begin7_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let begin7 = begin7_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<824>(range7).first,
                                                );
                                            });
                                            let end7_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let end7 = end7_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<824>(range7).last,
                                                );
                                            });
                                            while view::cursor(begin7) != view::cursor(end7) {
                                                {
                                                    let level: Ptr = view::cursor(begin7);
                                                    {
                                                        if ffi::strmtch(
                                                            ffi::fixed_string_as_const_char(
                                                                level.add(LEVEL_ID),
                                                            ),
                                                            this.add(ENGINE_CURRENT_ENGINE_STATE)
                                                                .add(ENGINE_STATE_ID),
                                                        ) {
                                                            let short_path_storage =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string,)
                                                                ));
                                                            let short_path = short_path_storage
                                                                .create(|dst| {
                                                                    ffi::level_asset_path(
                                                                        dst, level,
                                                                    );
                                                                });
                                                            if ffi::file_exists(
                                                                short_path,
                                                                K_ANY_PATH as i32,
                                                            ) {
                                                                let path_storage = std::pin::pin!(
                                                                    Storage::<4108>::new(None)
                                                                );
                                                                let path =
                                                                    path_storage.create(|dst| {
                                                                        ffi::find_file_path_2(
                                                                            dst,
                                                                            short_path,
                                                                            K_ANY_PATH as i32,
                                                                        );
                                                                    });
                                                                ffi::engine_queue_level_to_load(
                                                                    this, path,
                                                                );
                                                            } else {
                                                                {
                                                                    crate::logging::Line::new(
                                                                        ERROR,
                                                                        b"__",
                                                                        b"engine.cpp",
                                                                        2318,
                                                                    )
                                                                    .bytes(
                                                                        b"Unable to find level: ",
                                                                    )
                                                                    .text(short_path)
                                                                    .bytes(
                                                                        b". Will not change state",
                                                                    )
                                                                    .newline();
                                                                }
                                                                let esa_2_storage=std::pin::pin!(Storage::<4184>::new(Some(ffi::drop_engine_state_action)));
                                                                let esa_2=esa_2_storage.create(|dst|{ffi::init_engine_state_action_2(dst);});
                                                                *esa_2
                                                                    .add(ENGINE_STATE_ACTION_TYPE)
                                                                    .cast::<u32>() =
                                                                    K_ENGINE_STATE_ACTION_POP_STATE;
                                                                *esa_2.add(ENGINE_STATE_ACTION_ALLOW_GAME_EXIT).cast::<bool>() = true;
                                                                ffi::deque_push_back(
                                                                    this.add(
                                                                        ENGINE_QUEUED_ENGINE_STATE,
                                                                    ),
                                                                    esa_2,
                                                                );
                                                            }
                                                        }
                                                    }
                                                }
                                                view::advance_cursor(begin7, 824);
                                            }
                                        }
                                    } else {
                                        {
                                            crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 2327)
                                                .bytes(b"Currently no campaign is active, can't load level with id: ")
                                                .text(this.add(ENGINE_CURRENT_ENGINE_STATE).add(ENGINE_STATE_ID))
                                                .newline();
                                        }
                                        let esa_3_storage = std::pin::pin!(Storage::<4184>::new(
                                            Some(ffi::drop_engine_state_action,)
                                        ));
                                        let esa_3 = esa_3_storage.create(|dst| {
                                            ffi::init_engine_state_action_2(dst);
                                        });
                                        *esa_3.add(ENGINE_STATE_ACTION_TYPE).cast::<u32>() =
                                            K_ENGINE_STATE_ACTION_POP_STATE;
                                        *esa_3
                                            .add(ENGINE_STATE_ACTION_ALLOW_GAME_EXIT)
                                            .cast::<bool>() = true;
                                        ffi::deque_push_back(
                                            this.add(ENGINE_QUEUED_ENGINE_STATE),
                                            esa_3,
                                        );
                                    }
                                }
                                *ffi::shaders_instance()
                                    .add(SHADERS_CREATE_PROGRAM_WARNING)
                                    .cast::<bool>() = false;
                            }
                            key if key == (K_ENGINE_SCRIPTABLE_UI_STATE as i32) => {
                                {
                                    // A standalone world has no network session to tear down.
                                    // Preserve its data across chapters and in-campaign menus.
                                    if (ffi::engine_get_current_campaign(this).is_null()
                                        && ffi::online_can_adopt_local_session(
                                            ffi::online_instance(),
                                        ))
                                        && !ffi::session_saves_loading()
                                    {
                                        ffi::online_clear_single_player(ffi::online_instance());
                                        ffi::session_mods_clear();
                                    }
                                    ffi::input_set_grab_mouse(ffi::input_instance(), false);
                                    ffi::ui_show_cursor(true);
                                    *this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>() =
                                        ffi::new_scriptable_ui(
                                            this,
                                            crate::main::engine::engine_static_scriptable_ui_callback as *const () as Ptr,
                                        );
                                    let as_data_storage = std::pin::pin!(Storage::<16>::new(None));
                                    let as_data = as_data_storage.create(|dst| {
                                        ffi::init_as_data(dst);
                                    });
                                    *as_data.add(AS_DATA_SCENEGRAPH).cast::<Ptr>() =
                                        *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>();
                                    *as_data.add(AS_DATA_GUI).cast::<Ptr>() = this.add(ENGINE_GUI);
                                    let script_path_storage =
                                        std::pin::pin!(Storage::<4108>::new(None));
                                    let script_path = script_path_storage.create(|dst| {
                                        copy_bytes(
                                            this.add(ENGINE_CURRENT_ENGINE_STATE)
                                                .add(ENGINE_STATE_PATH),
                                            dst,
                                            4108,
                                        );
                                    });
                                    ffi::scriptable_ui_initialize(
                                        *this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>(),
                                        script_path,
                                        as_data,
                                        *ffi::global_break_on_script_change().cast::<bool>(),
                                    );
                                    ffi::path_assign(
                                        this.add(ENGINE_LATEST_MENU_PATH),
                                        script_path,
                                    );
                                    break 'choice_8;
                                }
                                ffi::scriptable_campaign_enter_campaign(
                                    ffi::reference_counter_get(
                                        this.add(ENGINE_CURRENT_ENGINE_STATE)
                                            .add(ENGINE_STATE_CAMPAIGN),
                                    ),
                                );
                            }
                            key if key == (K_ENGINE_CAMPAIGN_STATE as i32) => {
                                ffi::scriptable_campaign_enter_campaign(
                                    ffi::reference_counter_get(
                                        this.add(ENGINE_CURRENT_ENGINE_STATE)
                                            .add(ENGINE_STATE_CAMPAIGN),
                                    ),
                                );
                            }
                            key if key == (K_ENGINE_NO_STATE as i32) => {
                                crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 2359)
                                    .bytes(b"No state")
                                    .newline();
                            }
                            _ => {}
                        }
                    }
                }
            } else {
                ffi::deque_clear(this.add(ENGINE_QUEUED_ENGINE_STATE));
            }
        }
        if ffi::path_is_valid(this.add(ENGINE_QUEUED_LEVEL)) {
            {
                let tmp_13 = std::pin::pin!(Storage::<4108>::new(None));
                ffi::engine_load_level(
                    this,
                    tmp_13.create(|dst| {
                        copy_bytes(this.add(ENGINE_QUEUED_LEVEL), dst, 4108);
                    }),
                );
            }
            {
                let tmp_14 = std::pin::pin!(Storage::<4108>::new(None));
                ffi::path_assign_2(
                    this.add(ENGINE_QUEUED_LEVEL),
                    tmp_14.create(|dst| {
                        ffi::init_path(dst);
                    }),
                );
            }
            if *this.add(ENGINE_LEVEL_LOADED).cast::<bool>() {
                if !(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).is_null() {
                    if (*((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_MAP_EDITOR))
                    .cast::<Ptr>())
                    .add(MAP_EDITOR_STATE))
                    .cast::<u32>() as i32)
                        != (K_IN_GAME as i32)
                    {
                        ffi::game_cursor_set_visible(this.add(ENGINE_CURSOR), true);
                    }
                }
                let sc_3: Ptr = ffi::engine_get_current_campaign(this);
                if !sc_3.is_null() {
                    ffi::scriptable_campaign_enter_level(sc_3);
                }
            } else {
                let mut esa_4_storage =
                    Box::pin(Storage::<4184>::new(Some(ffi::drop_engine_state_action)));
                let esa_4_storage = esa_4_storage.as_mut();
                let esa_4 = esa_4_storage.create(|dst| {
                    ffi::init_engine_state_action_2(dst);
                });
                *esa_4.add(ENGINE_STATE_ACTION_TYPE).cast::<u32>() =
                    K_ENGINE_STATE_ACTION_POP_STATE;
                *esa_4
                    .add(ENGINE_STATE_ACTION_ALLOW_GAME_EXIT)
                    .cast::<bool>() = true;
                ffi::deque_push_back(this.add(ENGINE_QUEUED_ENGINE_STATE), esa_4);
            }
        }
        let num_ui_timesteps: i32 =
            ffi::timer_get_steps_needed(ffi::global_ui_timer(), ffi::sdl_ts_get_ticks());
        *ffi::global_ui_timer()
            .add(TIMER_UPDATES_SINCE_LAST_FRAME)
            .cast::<i32>() = num_ui_timesteps;
        if ffi::input_was_quit_requested(ffi::input_instance()) {
            if !(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).is_null() {
                if !(*this
                    .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED)
                    .cast::<bool>())
                    && !(*this
                        .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING)
                        .cast::<bool>())
                {
                    // Trigger save dialog
                    ffi::input_set_grab_mouse(ffi::input_instance(), false);
                    *this
                        .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING)
                        .cast::<bool>() = true;
                    *this
                        .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_QUIT_IF_NOT_CANCELLED)
                        .cast::<bool>() = true;
                    *this
                        .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED)
                        .cast::<bool>() = false;
                    return;
                }
                *this.add(ENGINE_QUITTING).cast::<bool>() = *this
                    .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_LAST_RESULT)
                    .cast::<bool>();
                // Clear dialog state
                *this
                    .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING)
                    .cast::<bool>() = false;
                *this
                    .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_QUIT_IF_NOT_CANCELLED)
                    .cast::<bool>() = false;
                *this
                    .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED)
                    .cast::<bool>() = false;
                *this
                    .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_LAST_RESULT)
                    .cast::<bool>() = false;
            } else {
                *this.add(ENGINE_QUITTING).cast::<bool>() = true;
            }
            ffi::input_clear_quit_requested(ffi::input_instance());
        }
        let mut frame = StepContext {
            engine: this,
            saved_interp: 0.,
            saved_time: 0.,
            saved_ticks: 0,
            saved_steps: 0,
            saved_ui_time: None,
        };
        driver.run(num_ui_timesteps, move |request| {
            use crate::EngineCall;
            match request {
                EngineCall::Step(action, index) => frame.execute::<D::Scene>(action, index as u64),
                EngineCall::ReadActors(rows, posture, reports) => {
                    observe::read_actors(
                        *frame.engine.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                        rows,
                        posture,
                        reports,
                    );
                    0
                }
                EngineCall::ReplayLevel(map, level) => {
                    // Resolve a path previously loaded by this viewer. Change
                    // levels through the engine at the next frame boundary.
                    let file = std::pin::pin!(Storage::<4108>::new(None));
                    let path = file.create(|p| {
                        ffi::find_file_path_3(p, map.as_ptr().cast_mut().cast());
                    });
                    let engine = frame.engine;
                    let state = engine.add(ENGINE_CURRENT_ENGINE_STATE);
                    if ffi::path_is_valid(path)
                        && matches!(
                            *state.add(ENGINE_STATE_TYPE).cast::<u32>(),
                            K_ENGINE_LEVEL_STATE | K_ENGINE_EDITOR_LEVEL_STATE
                        )
                    {
                        // Linear campaign scripts use the state ID, not the map
                        // filename, to resolve the next destination.
                        crate::text::assign_n(
                            state.add(ENGINE_STATE_ID),
                            level.as_ptr().cast_mut(),
                            level.len() as u64,
                        );
                        ffi::path_assign(state.add(ENGINE_STATE_PATH), path);
                        while !ffi::deque_empty(engine.add(ENGINE_QUEUED_ENGINE_STATE)) {
                            ffi::deque_pop_front(engine.add(ENGINE_QUEUED_ENGINE_STATE));
                        }
                        engine_queue_level_to_load(engine, path);
                        1
                    } else {
                        0
                    }
                }
                EngineCall::Observe(rows) => {
                    observe::sample(*frame.engine.add(ENGINE_SCENEGRAPH).cast::<Ptr>(), rows);
                    0
                }
            }
        });
        if {
            !ffi::engine_is_state_queued(this)
                && crate::internal::config::lookup::boolean("quit_after_load")
        } {
            if *ffi::global_shutdown_timer().cast::<i32>() < 0i32 {
                ffi::input_request_quit(ffi::input_instance());
            }
            {
                let place = ffi::global_shutdown_timer();
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
            };
        }
        ffi::asset_manager_update(this.add(ENGINE_ASSET_MANAGER));
        ffi::as_network_update(this.add(ENGINE_AS_NETWORK));
        // Multiplayer menus do not pause the world, so CommitPause need not run
        // when they close. Release their input owner on the actual focus transition.
        let has_owned_ui: bool = ((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>() != NULL)
            && (*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                .cast::<Ptr>()
                != NULL))
            && ffi::level_has_script_focus(
                *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                    .cast::<Ptr>(),
            );
        if has_owned_ui {
            *this.add(ENGINE_TRACKED_LEVEL_FOCUS).cast::<bool>() = true;
        } else {
            if *this.add(ENGINE_TRACKED_LEVEL_FOCUS).cast::<bool>() {
                *this.add(ENGINE_CURRENT_MENU_PLAYER).cast::<i32>() = 1i32.wrapping_neg();
                *this.add(ENGINE_TRACKED_LEVEL_FOCUS).cast::<bool>() = false;
            }
        }
        if ffi::unique_ptr_as_bool(this.add(ENGINE_PLAYER_MENUS)) {
            ffi::local_player_menus_resolve_cursor(ffi::unique_ptr_get(
                this.add(ENGINE_PLAYER_MENUS),
            ));
        }
        ffi::update_im_gui();
        let net = ffi::online_instance();
        if net != NULL {
            if crate::timeline::current_tick().is_some()
                && (ffi::online_lobby_waiting(net) || !ffi::online_is_local_only_session(net))
            {
                crate::timeline::local_world(false);
            }
            if crate::timeline::current_tick().is_none() {
                ffi::online_late_update(net, ffi::engine_get_scene_graph(this));
            }
        }
        static mut next_load_stress_level: i32 = 0i32;
        if !(view::elements::<4108>(this.add(ENGINE_CACHE_GENERATION_PATHS)).is_empty())
            && (*ffi::global_level_load_settle_frame_count().cast::<u64>() == (0i32 as u64))
        {
            *this.add(ENGINE_BACK_TO_MENU).cast::<bool>() = true;
            let mut new_state_storage =
                Box::pin(Storage::<4168>::new(Some(ffi::drop_engine_state)));
            let new_state_storage = new_state_storage.as_mut();
            let new_state = {
                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let mut tmp_18 = Box::pin(Storage::<4108>::new(None));
                let tmp_18 = tmp_18.as_mut();
                new_state_storage.create(|dst| {
                    ffi::init_engine_state_3(
                        dst,
                        tmp_17.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"IsThisUsed"));
                        }),
                        K_ENGINE_LEVEL_STATE,
                        tmp_18.create(|dst| {
                            copy_bytes(
                                view::elements::<4108>(this.add(ENGINE_CACHE_GENERATION_PATHS))
                                    .first,
                                dst,
                                4108,
                            );
                        }),
                    );
                })
            };
            ffi::engine_queue_state_2(this, new_state);
            {
                let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
                tmp_21.create(|dst| {
                    ffi::vector_erase(
                        dst,
                        this.add(ENGINE_CACHE_GENERATION_PATHS),
                        tmp_20.create(|dst| {
                            ffi::init_normal_iterator(
                                dst,
                                tmp_19.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<4108>(
                                            this.add(ENGINE_CACHE_GENERATION_PATHS),
                                        )
                                        .first,
                                    );
                                }),
                            );
                        }),
                    );
                });
            }
            *ffi::global_level_load_settle_frame_count().cast::<u64>() =
                60i32.wrapping_mul(4i32) as u64;
        } else {
            if *ffi::global_level_load_settle_frame_count().cast::<u64>() > (0i32 as u64) {
                {
                    let place = ffi::global_level_load_settle_frame_count();
                    *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_sub(1u64);
                };
            } else {
                if *ffi::global_runtime_level_load_stress().cast::<bool>() {
                    if !(crate::internal::config::lookup::boolean("level_load_stress")) {
                        *ffi::global_runtime_level_load_stress().cast::<bool>() = false;
                    } else {
                        if *(array_element::<8>(
                            ffi::global_stress_levels(),
                            next_load_stress_level as isize,
                        ))
                        .cast::<Ptr>()
                            == NULL
                        {
                            next_load_stress_level = 0i32;
                        }
                        if *(array_element::<8>(
                            ffi::global_stress_levels(),
                            next_load_stress_level as isize,
                        ))
                        .cast::<Ptr>()
                            != NULL
                        {
                            if ffi::deque_size(this.add(ENGINE_QUEUED_ENGINE_STATE))
                                == (0i32 as u64)
                            {
                                let mut level_2_storage = Box::pin(Storage::<4108>::new(None));
                                let level_2_storage = level_2_storage.as_mut();
                                let level_2 = level_2_storage.create(|dst| {
                                    ffi::find_file_path_3(
                                        dst,
                                        *(array_element::<8>(
                                            ffi::global_stress_levels(),
                                            next_load_stress_level as isize,
                                        ))
                                        .cast::<Ptr>(),
                                    );
                                });
                                if ffi::path_is_valid(level_2) {
                                    ffi::engine_queue_level_cache_generation(this, level_2);
                                }
                                next_load_stress_level = next_load_stress_level.wrapping_add(1i32);
                            }
                        }
                    }
                } else {
                    if *this.add(ENGINE_BACK_TO_MENU).cast::<bool>() {
                        ffi::vector_clear_3(this.add(ENGINE_CACHE_GENERATION_PATHS));
                        let mut esa_5_storage =
                            Box::pin(Storage::<4184>::new(Some(ffi::drop_engine_state_action)));
                        let esa_5_storage = esa_5_storage.as_mut();
                        let esa_5 = esa_5_storage.create(|dst| {
                            ffi::init_engine_state_action_2(dst);
                        });
                        *esa_5.add(ENGINE_STATE_ACTION_TYPE).cast::<u32>() =
                            K_ENGINE_STATE_ACTION_POP_UNTIL_TYPE;
                        *esa_5
                            .add(ENGINE_STATE_ACTION_ALLOW_GAME_EXIT)
                            .cast::<bool>() = false;
                        *esa_5
                            .add(ENGINE_STATE_ACTION_STATE)
                            .add(ENGINE_STATE_TYPE)
                            .cast::<u32>() = K_ENGINE_SCRIPTABLE_UI_STATE;
                        ffi::engine_queue_state(this, esa_5);
                        *this.add(ENGINE_BACK_TO_MENU).cast::<bool>() = false;
                    }
                }
            }
        }
        ffi::save_file_execute_queued_write(this.add(ENGINE_SAVE_FILE));
        if (*this
            .add(ENGINE_CURRENT_ENGINE_STATE)
            .add(ENGINE_STATE_TYPE)
            .cast::<u32>() as i32)
            != (K_ENGINE_LEVEL_STATE as i32)
        {
            if (*ffi::global_live_update_countdown().cast::<i32>() > 0i32)
                && ({
                    let place = ffi::global_live_update_countdown();
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
                    *place.cast::<i32>()
                } == 0i32)
            {
                if {
                    crate::internal::config::lookup::boolean("enable_live_update")
                        && (*this.add(ENGINE_FRAME_COUNTER).cast::<u64>() > (30i32 as u64))
                } {
                    ffi::live_update(
                        *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                        this.add(ENGINE_ASSET_MANAGER),
                        *this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>(),
                    );
                }
            }
        }
        ffi::im_element_destroy_queued_im_elements();
        {
            let place = this.add(ENGINE_FRAME_COUNTER);
            *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(1u64);
        };
        ffi::display_last_queued_error();
        if ffi::deque_size(this.add(ENGINE_QUEUED_ENGINE_STATE)) > (0i32 as u64) {
            ffi::engine_update(this, driver);
        }
    }
}

use crate::EngineOp;
struct StepContext {
    engine: Ptr,
    saved_interp: f32,
    saved_time: f32,
    saved_ticks: u32,
    saved_steps: i32,
    saved_ui_time: Option<f32>,
}
impl StepContext {
    fn execute<S: crate::SceneDriver>(&mut self, action: EngineOp, index: u64) -> i32 {
        // SAFETY: the frame is constructed only by engine_update and scoped
        // to that call. Driver upholds the game-state preconditions.
        unsafe {
            let this = self.engine;
            'choice_1: {
                match action {
                    EngineOp::Sound => {
                        ffi::threaded_sound_update_game_timestep(
                            this.add(ENGINE_SOUND),
                            *ffi::global_game_timer().add(TIMER_TIMESTEP).cast::<f32>(),
                        );
                        ffi::threaded_sound_update(this.add(ENGINE_SOUND));
                    }
                    EngineOp::ShuttingDown => {
                        return ffi::online_is_awaiting_shutdown(ffi::online_instance()) as i32;
                    }
                    EngineOp::StopNetwork => {
                        ffi::online_stop_multiplayer(ffi::online_instance());
                    }
                    EngineOp::Online => {
                        return ffi::online_is_active(ffi::online_instance()) as i32;
                    }
                    EngineOp::Receive => {
                        ffi::online_check_pending_messages(ffi::online_instance());
                    }
                    EngineOp::Loaded => {
                        return *this.add(ENGINE_LEVEL_LOADED).cast::<bool>() as i32;
                    }
                    EngineOp::Waiting => {
                        return *this.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>() as i32;
                    }
                    EngineOp::QuietAssets => {
                        ffi::asset_manager_set_load_warning_mode(
                            ffi::engine_get_asset_manager(this),
                            false,
                            c_text(c""),
                            c_text(c""),
                        );
                    }
                    EngineOp::LevelAssets => {
                        ffi::asset_manager_set_load_warning_mode(
                            ffi::engine_get_asset_manager(this),
                            true,
                            c_text(c"Main Game Mode"),
                            ffi::path_get_original_path(
                                (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_LEVEL_PATH),
                            ),
                        );
                    }
                    EngineOp::UiInput => {
                        ffi::engine_update_controls(
                            this,
                            *ffi::global_ui_timer().add(TIMER_TIMESTEP).cast::<f32>(),
                            false,
                        );
                    }
                    EngineOp::UiClock => {
                        ffi::timer_update(ffi::global_ui_timer());
                    }
                    EngineOp::MenuActive => {
                        return (*this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>() != NULL) as i32;
                    }
                    EngineOp::MenuUpdate => {
                        ffi::scriptable_ui_update(*this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>());
                    }
                    EngineOp::MenuClosing => {
                        return ffi::scriptable_ui_is_delete_scheduled(
                            *this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>(),
                        ) as i32;
                    }
                    EngineOp::DeleteMenu => {
                        ffi::delete_scriptable_ui(*this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>());
                        *this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>() = NULL;
                    }
                    EngineOp::StatePending => {
                        return !(ffi::deque_empty(this.add(ENGINE_QUEUED_ENGINE_STATE))) as i32;
                    }
                    EngineOp::Popups => {
                        {
                            let popups_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_9)));
                            let popups = popups_storage.create(|dst| {
                                ffi::init_vector_10(dst);
                            });
                            {
                                let lock_storage =
                                    std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
                                let _lock = lock_storage.create(|dst| {
                                    ffi::init_lock_guard(dst, this.add(ENGINE_POPUP_MUTEX));
                                });
                                ffi::vector_swap(popups, this.add(ENGINE_PENDING_POPUPS));
                            }
                            {
                                let range3: Ptr = popups;
                                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<64>(range3).first);
                                });
                                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<64>(range3).last);
                                });
                                while view::cursor(begin3) != view::cursor(end3) {
                                    {
                                        let p: Ptr = view::cursor(begin3);
                                        {
                                            ffi::scriptable_ui_queue_basic_popup(
                                                *this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>(),
                                                p.add(PAIR_FIRST_2),
                                                p.add(PAIR_SECOND_2),
                                            );
                                        }
                                    }
                                    view::advance_cursor(begin3, 64);
                                }
                            }
                            break 'choice_1;
                        }
                        ffi::threaded_sound_update_game_timescale(this.add(ENGINE_SOUND), 1.0f32);
                    }
                    EngineOp::MenuSound => {
                        ffi::threaded_sound_update_game_timescale(this.add(ENGINE_SOUND), 1.0f32);
                    }
                    EngineOp::LoadingInputPending => {
                        return ((*this.add(ENGINE_LAST_LOADING_INPUT_TIME).cast::<i32>() as f32)
                            < *this.add(ENGINE_FINISHED_LOADING_TIME).cast::<f32>())
                            as i32;
                    }
                    EngineOp::HasTip => {
                        return ((*this.add(ENGINE_LOAD_SCREEN_TIP).cast::<i8>() as i32) != 0i32)
                            as i32;
                    }
                    EngineOp::SkipPause => {
                        // A local lobby normally starts as soon as it loads.
                        // Avoid advancing LateUpdate in a render-only frame:
                        // verification always skips the loading prompt.
                        return (crate::internal::config::lookup::boolean("skip_loading_pause")
                            || (crate::timeline::current_tick().is_some()
                                && crate::online::online::auto_start_local(ffi::online_instance())))
                            as i32;
                    }
                    EngineOp::NoDialogs => {
                        return crate::internal::config::lookup::boolean("no_dialogues") as i32;
                    }
                    EngineOp::Interrupted => {
                        return *ffi::global_interrupt_loading().cast::<bool>() as i32;
                    }
                    EngineOp::IsClient => {
                        return ffi::online_is_client(ffi::online_instance()) as i32;
                    }
                    EngineOp::MapStart => {
                        return ffi::online_force_map_start_on_load(ffi::online_instance()) as i32;
                    }
                    EngineOp::ClearWait => {
                        *this.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>() = false;
                    }
                    EngineOp::Wait => {
                        *this.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>() = true;
                    }
                    EngineOp::StartPaused => {
                        return crate::internal::config::lookup::boolean("test_start_paused")
                            as i32;
                    }
                    EngineOp::Pause => {
                        *this.add(ENGINE_USER_PAUSED).cast::<bool>() = true;
                        ffi::engine_commit_pause(this);
                    }
                    EngineOp::Playing => {
                        return ((*((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_MAP_EDITOR))
                        .cast::<Ptr>())
                        .add(MAP_EDITOR_STATE))
                        .cast::<u32>() as i32)
                            == (K_IN_GAME as i32)) as i32;
                    }
                    EngineOp::LinkedPause(on) => {
                        crate::timeline::views::set_hold(on);
                        ffi::engine_commit_pause(this);
                    }
                    EngineOp::Paused => {
                        return *this.add(ENGINE_PAUSED).cast::<bool>() as i32;
                    }
                    EngineOp::HasSlowMo => {
                        return ffi::timer_has_timed_slow_motion(ffi::global_game_timer()) as i32;
                    }
                    EngineOp::AllowCinema => {
                        return ffi::online_allows_solo_cinematics(ffi::online_instance()) as i32;
                    }
                    EngineOp::CancelSlowMo => {
                        ffi::timer_cancel_timed_slow_motion(ffi::global_game_timer());
                    }
                    EngineOp::GameSteps => {
                        return {
                            let place =
                                ffi::global_game_timer().add(TIMER_UPDATES_SINCE_LAST_FRAME);
                            *place.cast::<i32>() = ffi::timer_get_steps_needed(
                                ffi::global_game_timer(),
                                ffi::sdl_ts_get_ticks(),
                            );
                            crate::spectator::read_clock(ffi::timer_get_interp_weight(
                                ffi::global_game_timer(),
                            ));
                            *place.cast::<i32>()
                        };
                    }
                    EngineOp::BeginTick(script_tick) => {
                        crate::timeline::watch::enter(script_tick);
                        // AngelScript's ui_time is a reference to the UI timer.
                        // Scripts such as Overhaul also read it from their camera
                        // control loop. Give them one time for this tick (including
                        // resimulation), without advancing or resetting the UI.
                        debug_assert!(self.saved_ui_time.is_none());
                        if let Some(tick) = script_tick {
                            let time = ffi::global_ui_timer().add(TIMER_GAME_TIME).cast::<f32>();
                            self.saved_ui_time = Some(time.replace((tick as f64 / 120.0) as f32));
                        }
                        self.saved_interp = *ffi::global_game_timer()
                            .add(TIMER_TIMESTEP_ERROR)
                            .cast::<f32>();
                        self.saved_time =
                            *ffi::global_game_timer().add(TIMER_WALL_TIME).cast::<f32>();
                        self.saved_ticks =
                            *ffi::global_game_timer().add(TIMER_WALL_TICKS).cast::<u32>();
                        self.saved_steps = *ffi::global_game_timer()
                            .add(TIMER_UPDATES_SINCE_LAST_FRAME)
                            .cast::<i32>();
                        *ffi::global_game_timer()
                            .add(TIMER_TIMESTEP_ERROR)
                            .cast::<f32>() = 0i32 as f32;
                        if !(ffi::online_is_active(ffi::online_instance()))
                            || ffi::online_is_local_only_session(ffi::online_instance())
                        {
                            *ffi::global_game_timer().add(TIMER_WALL_TICKS).cast::<u32>() =
                                ffi::lich_sim_millis(self.saved_ticks);
                            *ffi::global_game_timer().add(TIMER_WALL_TIME).cast::<f32>() =
                                (*ffi::global_game_timer().add(TIMER_WALL_TICKS).cast::<u32>()
                                    as f32)
                                    * 0.001_f32;
                        }
                        *ffi::global_game_timer()
                            .add(TIMER_UPDATES_SINCE_LAST_FRAME)
                            .cast::<i32>() = 1i32;
                        // Auto camera changes the actor's head pose and steering.
                        // Command peers render disjoint local views and may skip
                        // draws entirely, so do this before any script samples it.
                        let assist = ffi::string_variant_to_number_2(ffi::config_get_ref(
                            ffi::global_config(),
                            c_text(c"auto_camera"),
                        ));
                        for id in 0..ffi::active_cameras_num_cameras() {
                            let cam = ffi::active_cameras_get_camera(id);
                            if !cam.is_null() {
                                ffi::camera_set_auto_camera(cam, assist);
                                ffi::camera_apply_viewpoint(cam);
                            }
                        }
                        {
                            let range3_2: Ptr = ffi::active_cameras_get_virtual_cameras(
                                ffi::active_cameras_instance(),
                            );
                            let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3_2 = begin3_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<1248>(range3_2).first);
                            });
                            let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3_2 = end3_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<1248>(range3_2).last);
                            });
                            while view::cursor(begin3_2) != view::cursor(end3_2) {
                                {
                                    let cam_2: Ptr = view::cursor(begin3_2);
                                    {
                                        ffi::camera_apply_viewpoint(cam_2);
                                    }
                                }
                                view::advance_cursor(begin3_2, 1248);
                            }
                        }
                    }
                    EngineOp::SeatCount => {
                        return ffi::input_get_num_local_players(ffi::input_instance()) as i32;
                    }
                    EngineOp::ChangeTeam { seat, target, team } => {
                        return i32::from(crate::online::lobby::team_changes::apply(
                            seat, target, team,
                        ));
                    }
                    EngineOp::Request(action) => {
                        crate::gui::local_player_menus::perform_world_action(this, action);
                    }
                    EngineOp::Capture => {
                        ffi::lich_inputs(true);
                        // Talk only about seats whose physical menus are
                        // open. Match results and shops belong to the world.
                        if ffi::unique_ptr_as_bool(this.add(ENGINE_PLAYER_MENUS)) {
                            let menus = ffi::unique_ptr_get(this.add(ENGINE_PLAYER_MENUS));
                            let input = ffi::input_instance();
                            let mut mask = 0u32;
                            let count = crate::timeline::views::local_count()
                                .unwrap_or_else(|| ffi::input_get_num_local_players(input));
                            for i in 0..count.min(32) {
                                let id = ffi::input_get_local_player_input_id(input, i);
                                if ffi::local_player_menus_is_open(menus, id) {
                                    mask |= 1 << i;
                                }
                            }
                            return mask as i32;
                        }
                        return 0;
                    }
                    EngineOp::Inject => {
                        ffi::lich_inputs(false);
                    }
                    EngineOp::FlushCharacters => {
                        resets::flush(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>());
                    }
                    EngineOp::PredictionAnchor => {
                        return ffi::lich_prediction_anchor(
                            *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                            ffi::global_game_timer(),
                            index != (0i32 as u64),
                        ) as i32;
                    }
                    EngineOp::Checkpoint => {
                        ffi::lich_checkpoint(
                            *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                            ffi::global_game_timer(),
                        );
                    }
                    EngineOp::Campaign => {
                        let campaign = ffi::engine_get_current_campaign(this);
                        if !campaign.is_null() {
                            ffi::scriptable_campaign_update(campaign);
                        }
                    }
                    EngineOp::LocalSessionTick => {
                        let net = ffi::online_instance();
                        let graph = *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>();
                        if crate::timeline::current_tick().is_some() {
                            ffi::online_late_update(net, graph);
                        } else if !net.is_null() && !ffi::online_is_active(net) {
                            // Offline score state includes the defeated set and
                            // its expiry clock. Give it the same tick boundary
                            // as a local match, regardless of draw frequency.
                            crate::online::match_score::match_score_update(graph);
                        }
                    }
                    EngineOp::ResolveGroups => {
                        crate::main::scenegraph::placements::settle(
                            *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                        );
                    }
                    EngineOp::EndTick => {
                        crate::timeline::watch::leave();
                        if let Some(ui_time) = self.saved_ui_time.take() {
                            ffi::global_ui_timer()
                                .add(TIMER_GAME_TIME)
                                .cast::<f32>()
                                .write(ui_time);
                        }
                        *ffi::global_game_timer()
                            .add(TIMER_TIMESTEP_ERROR)
                            .cast::<f32>() = self.saved_interp;
                        *ffi::global_game_timer().add(TIMER_WALL_TIME).cast::<f32>() =
                            self.saved_time;
                        *ffi::global_game_timer().add(TIMER_WALL_TICKS).cast::<u32>() =
                            self.saved_ticks;
                        *ffi::global_game_timer()
                            .add(TIMER_UPDATES_SINCE_LAST_FRAME)
                            .cast::<i32>() = self.saved_steps;
                    }
                    EngineOp::Stop => stop_session(this),
                    EngineOp::Avatar => {
                        ffi::avatar_control_manager_update(this.add(ENGINE_AVATAR_CONTROL_MANAGER));
                    }
                    EngineOp::DebugDraw => {
                        ffi::debug_draw_update(
                            ffi::debug_draw_instance(),
                            *ffi::global_game_timer().add(TIMER_TIMESTEP).cast::<f32>(),
                        );
                        ffi::debug_draw_aux_update(
                            ffi::debug_draw_aux_instance(),
                            *ffi::global_game_timer().add(TIMER_TIMESTEP).cast::<f32>(),
                        );
                    }
                    EngineOp::GameClock => {
                        ffi::timer_update(ffi::global_game_timer());
                    }
                    EngineOp::Controls => {
                        ffi::engine_update_controls(
                            this,
                            *ffi::global_game_timer().add(TIMER_TIMESTEP).cast::<f32>(),
                            false,
                        );
                    }
                    EngineOp::Flares => {
                        ffi::flares_update(
                            (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_FLARES),
                            *ffi::global_game_timer().add(TIMER_TIMESTEP).cast::<f32>(),
                        );
                    }
                    EngineOp::Scene => {
                        super::scenegraph::tick::update::<S>(
                            *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                            *ffi::global_game_timer().add(TIMER_TIMESTEP).cast::<f32>(),
                            *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>(),
                        );
                    }
                    EngineOp::Camera => {
                        ffi::camera_object_update(
                            ffi::camera_get_camera_object(ffi::active_cameras_get()),
                            *ffi::global_game_timer().add(TIMER_TIMESTEP).cast::<f32>(),
                        );
                    }
                    EngineOp::UiCamera => {
                        ffi::camera_object_update(
                            ffi::camera_get_camera_object(ffi::active_cameras_get()),
                            *ffi::global_ui_timer().add(TIMER_TIMESTEP).cast::<f32>(),
                        );
                    }
                    EngineOp::SyncObjects => {
                        ffi::online_update_objects(
                            ffi::online_instance(),
                            *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                        );
                    }
                    EngineOp::SyncMeshes => {
                        let range3_3: Ptr = (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_VISIBLE_STATIC_MESHES);
                        let begin3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin3_3 = begin3_3_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range3_3).first);
                        });
                        let end3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end3_3 = end3_3_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range3_3).last);
                        });
                        while view::cursor(begin3_3) != view::cursor(end3_3) {
                            {
                                let eo: Ptr = *view::cursor(begin3_3).cast::<Ptr>();
                                {
                                    ffi::env_object_update(
                                        eo,
                                        *ffi::global_game_timer().add(TIMER_TIMESTEP).cast::<f32>(),
                                    );
                                }
                            }
                            view::advance_cursor(begin3_3, 8);
                        }
                    }
                    EngineOp::Editor => {
                        ffi::map_editor_update(
                            *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_MAP_EDITOR))
                            .cast::<Ptr>(),
                            this.add(ENGINE_CURSOR),
                        );
                    }
                    EngineOp::Bake => {
                        if true
                            && ffi::key_command_check_pressed(
                                ffi::input_get_keyboard(ffi::input_instance()),
                                K_BAKE_GI as i32,
                                ((KIMF_MENU as i32) | (KIMF_LEVEL_EDITOR_GENERAL as i32)) as u32,
                            )
                        {
                            ffi::map_editor_bake_light_probes(
                                *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_MAP_EDITOR))
                                .cast::<Ptr>(),
                                0i32,
                            );
                        }
                    }
                    EngineOp::Effects => {
                        ffi::animation_effect_system_update(
                            this.add(ENGINE_PARTICLE_TYPES),
                            *ffi::global_game_timer().add(TIMER_TIMESTEP).cast::<f32>(),
                        );
                    }
                    EngineOp::Level => {
                        ffi::level_update(
                            *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                                .cast::<Ptr>(),
                            *this.add(ENGINE_PAUSED).cast::<bool>(),
                        );
                    }
                    EngineOp::PausedCharacters => {
                        let range3_4: Ptr = (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                        let begin3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin3_4 = begin3_4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range3_4).first);
                        });
                        let end3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end3_4 = end3_4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range3_4).last);
                        });
                        while view::cursor(begin3_4) != view::cursor(end3_4) {
                            {
                                let actor: Ptr = view::cursor(begin3_4);
                                {
                                    let mo: Ptr = *actor.cast::<Ptr>();
                                    if *mo.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>()
                                        && ((*((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                            .add(SCENE_GRAPH_MAP_EDITOR))
                                        .cast::<Ptr>())
                                        .add(MAP_EDITOR_STATE))
                                        .cast::<u32>()
                                            as i32)
                                            == (K_IN_GAME as i32))
                                    {
                                        ffi::movement_object_update_paused(mo);
                                    }
                                }
                            }
                            view::advance_cursor(begin3_4, 8);
                        }
                    }
                    EngineOp::Toggle => {
                        ffi::engine_handle_rabbot_toggle_controls(this);
                    }
                    EngineOp::DeleteCount => {
                        return view::elements::<4>(
                            (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_OBJECT_IDS_TO_DELETE),
                        )
                        .len() as i32;
                    }
                    EngineOp::DeleteAt => {
                        {
                            let id_2: i32 = *(view::elements::<4>(
                                (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_OBJECT_IDS_TO_DELETE),
                            )
                            .get(index))
                            .cast::<i32>();
                            if id_2 >= 0i32 {
                                ffi::map_editor_delete_id(
                                    *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                        .add(SCENE_GRAPH_MAP_EDITOR))
                                    .cast::<Ptr>(),
                                    id_2,
                                );
                            }
                            break 'choice_1;
                        }
                        ffi::vector_clear_2(
                            (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_OBJECT_IDS_TO_DELETE),
                        );
                    }
                    EngineOp::ClearDeletes => {
                        ffi::vector_clear_2(
                            (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_OBJECT_IDS_TO_DELETE),
                        );
                    }
                    EngineOp::Profiles => {
                        let range3_5: Ptr = ffi::as_profiler_get_active_contexts();
                        let begin3_5_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin3_5 = begin3_5_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range3_5).first);
                        });
                        let end3_5_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end3_5 = end3_5_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range3_5).last);
                        });
                        while view::cursor(begin3_5) != view::cursor(end3_5) {
                            {
                                let ctx: Ptr = *view::cursor(begin3_5).cast::<Ptr>();
                                {
                                    ffi::as_profiler_update(ctx.add(AS_CONTEXT_PROFILER));
                                }
                            }
                            view::advance_cursor(begin3_5, 8);
                        }
                    }
                    EngineOp::GameSound => {
                        ffi::threaded_sound_update_game_timescale(
                            this.add(ENGINE_SOUND),
                            ffi::powf(
                                *ffi::global_game_timer().add(TIMER_TIME_SCALE).cast::<f32>()
                                    / *this.add(ENGINE_CURRENT_GLOBAL_SCALE_MULT).cast::<f32>(),
                                0.5f32,
                            ),
                        );
                    }
                    EngineOp::FinishLevel => {
                        *this.add(ENGINE_LEVEL_UPDATED).cast::<i32>() =
                            crate::math::scalar::minimum::<i32>(
                                10i32,
                                (*this.add(ENGINE_LEVEL_UPDATED).cast::<i32>()).wrapping_add(1i32),
                            );
                    }
                }
            }
            0
        }
    }
}

// CreateHistogram
pub(crate) unsafe extern "C" fn create_histogram(color_tex: Ptr) {
    unsafe {
        let shaders: Ptr = ffi::shaders_instance();
        let textures: Ptr = ffi::textures_instance();
        let graphics: Ptr = ffi::graphics_instance();
        static mut shader_id: i32 = 0i32;
        static ONCE_PIXEL_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
        let pixel_vbo = ONCE_PIXEL_VBO.get(|dst| {
            ffi::init_vbo_container(dst);
        });
        if !(ffi::texture_ref_valid(ffi::global_histogram_tex())) {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    ffi::global_histogram_tex(),
                    tmp.create(|dst| {
                        ffi::textures_make_texture(dst, textures, 256i32, 1i32, 34842i32, 6408i32);
                    }),
                );
            }
            ffi::textures_set_texture_name(
                textures,
                ffi::global_histogram_tex(),
                c_text(c"Histogram"),
            );
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                shader_id = ffi::shaders_return_program(
                    shaders,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"histogram_create"));
                    }),
                );
            }
            ffi::shaders_set_program(shaders, shader_id);
            let pixel_data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
            let pixel_data = pixel_data_storage.create(|dst| {
                ffi::init_vector_11(dst);
            });
            ffi::vector_resize_5(
                pixel_data,
                128i32.wrapping_mul(128i32).wrapping_mul(2i32) as u64,
            );
            {
                let mut i: i32 = 0i32;
                let mut index: i32 = 0i32;
                while i < 128i32 {
                    {
                        {
                            let mut j: i32 = 0i32;
                            while j < 128i32 {
                                {
                                    *(view::elements::<4>(pixel_data)
                                        .get(index.wrapping_add(0i32) as u64))
                                    .cast::<f32>() = ((j as f32) + 0.5f32) / 128_f32;
                                    *(view::elements::<4>(pixel_data)
                                        .get(index.wrapping_add(1i32) as u64))
                                    .cast::<f32>() = ((i as f32) + 0.5f32) / 128_f32;
                                    index = index.wrapping_add(2i32);
                                }
                                j = j.wrapping_add(1i32);
                            }
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            ffi::vbo_container_fill(
                pixel_vbo,
                ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                (view::elements::<4>(pixel_data).len()).wrapping_mul(4u64) as u32,
                view::elements::<4>(pixel_data).get(0i32 as u64),
            );
        }
        ffi::graphics_push_viewport(graphics);
        ffi::graphics_set_viewport(graphics, 0i32, 0i32, 256i32, 1i32);
        let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
        let gl_state = gl_state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        *gl_state.add(GL_STATE_BLEND).cast::<bool>() = true;
        *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = false;
        *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
        *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
        *gl_state.add(GL_STATE_BLEND_SRC).cast::<i32>() = 770i32;
        *gl_state.add(GL_STATE_BLEND_DST).cast::<i32>() = 1i32;
        ffi::graphics_set_gl_state(graphics, gl_state);
        ffi::graphics_push_render_target(graphics);
        {
            let tmp_3 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::graphics_bind_render_target(
                graphics,
                tmp_3.create(|dst| {
                    ffi::init_texture_ref(dst, ffi::global_histogram_tex());
                }),
            );
        }
        ffi::shaders_set_program(shaders, shader_id);
        ffi::textures_bind_texture(textures, color_tex);
        {
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            ffi::graphics_set_clear_color(
                graphics,
                tmp_4.create(|dst| {
                    (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 1.0f32])).store(dst);
                }),
            );
        }
        ffi::graphics_clear_color_only(graphics);
        // Overgrowth Online (GL 4.6 stage 2.4): one texel uv per point
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(layout, c_text(c"pixel_uv"), 0i32 as u32, 2i32);
        }
        let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
        let vbos = vbos_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() = pixel_vbo;
            };
        });
        ffi::graphics_begin_vertex_layout(graphics, layout, shader_id, vbos, 0i32 as u32);
        ffi::graphics_set_point_size(graphics, 1.0f32);
        ffi::graphics_draw_arrays(
            graphics,
            0i32 as u32,
            0i32,
            128i32.wrapping_mul(128i32) as u32,
        );
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
        ffi::graphics_bind_array_vbo(graphics, 0i32);
        ffi::graphics_pop_render_target(graphics);
        ffi::graphics_pop_viewport(graphics);
    }
}

// DrawHistogram
pub(crate) unsafe extern "C" fn draw_histogram() {
    unsafe {
        let shaders: Ptr = ffi::shaders_instance();
        let textures: Ptr = ffi::textures_instance();
        let graphics: Ptr = ffi::graphics_instance();
        static ONCE_SHADER_ID: OnceValue<4> = OnceValue::new(None);
        let shader_id = ONCE_SHADER_ID.get(|dst| {
            *dst.cast::<i32>() = 1i32.wrapping_neg();
        });
        static ONCE_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
        let vbo = ONCE_VBO.get(|dst| {
            ffi::init_vbo_container(dst);
        });
        if *shader_id.cast::<i32>() == 1i32.wrapping_neg() {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *shader_id.cast::<i32>() = ffi::shaders_return_program(
                    shaders,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"histogram_draw"));
                    }),
                );
            }
            let data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
            let data = data_storage.create(|dst| {
                ffi::init_vector_11(dst);
            });
            ffi::vector_resize_5(data, 256i32.wrapping_mul(4i32) as u64);
            {
                let mut i: i32 = 0i32;
                let mut index: i32 = 0i32;
                while i < 256i32 {
                    {
                        *(view::elements::<4>(data).get(index.wrapping_add(0i32) as u64))
                            .cast::<f32>() = i as f32;
                        *(view::elements::<4>(data).get(index.wrapping_add(1i32) as u64))
                            .cast::<f32>() = 0.0f32;
                        *(view::elements::<4>(data).get(index.wrapping_add(2i32) as u64))
                            .cast::<f32>() = i as f32;
                        *(view::elements::<4>(data).get(index.wrapping_add(3i32) as u64))
                            .cast::<f32>() = 1.0f32;
                        index = index.wrapping_add(4i32);
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            ffi::vbo_container_fill(
                vbo,
                ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                (view::elements::<4>(data).len()).wrapping_mul(4u64) as u32,
                view::elements::<4>(data).get(0i32 as u64),
            );
        }
        let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
        let gl_state = gl_state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        *gl_state.add(GL_STATE_BLEND).cast::<bool>() = true;
        *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = false;
        *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
        *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
        ffi::graphics_set_gl_state(graphics, gl_state);
        ffi::shaders_set_program(shaders, *shader_id.cast::<i32>());
        let uniform_mvp_id: i32 = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                shaders,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"mvp"));
                }),
                *shader_id.cast::<i32>(),
            )
        };
        let uniform_buckets_id: i32 = {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                shaders,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"num_buckets"));
                }),
                *shader_id.cast::<i32>(),
            )
        };
        let proj_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj_mat = proj_mat_storage.create(|dst| {
            ffi::init_tmat4x4(dst);
        });
        {
            let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_9 = std::pin::pin!(Storage::<64>::new(None));
            ffi::tmat4x4_assign(
                proj_mat,
                tmp_9.create(|dst| {
                    ffi::reverse_z(
                        dst,
                        tmp_8.create(|dst| {
                            ffi::glm_ortho(
                                dst,
                                tmp_4.put(0.0f32),
                                tmp_5.put(
                                    *graphics
                                        .add(GRAPHICS_VIEWPORT_DIM)
                                        .wrapping_add(8)
                                        .cast::<i32>() as f32,
                                ),
                                tmp_6.put(0.0f32),
                                tmp_7.put(
                                    *graphics
                                        .add(GRAPHICS_VIEWPORT_DIM)
                                        .wrapping_add(12)
                                        .cast::<i32>() as f32,
                                ),
                            );
                        }),
                    );
                }),
            );
        }
        let mvp_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let mvp_mat = mvp_mat_storage.create(|dst| {
            ffi::init_tmat4x4_2(dst, proj_mat);
        });
        ffi::shaders_set_uniform_int(shaders, uniform_buckets_id, {
            static CONSTANT: i32 = 256i32;
            (&raw const CONSTANT).cast_mut().cast::<u8>()
        });
        ffi::shaders_set_uniform_mat4(shaders, uniform_mvp_id, mvp_mat);
        ffi::textures_bind_texture(textures, ffi::global_histogram_tex());
        // Overgrowth Online (GL 4.6 stage 2.4): the bucket lines' 2D ends
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(layout, c_text(c"lines"), 0i32 as u32, 2i32);
        }
        let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
        let vbos = vbos_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() = vbo;
            };
        });
        ffi::graphics_begin_vertex_layout(
            graphics,
            layout,
            *shader_id.cast::<i32>(),
            vbos,
            0i32 as u32,
        );
        ffi::graphics_set_line_width(graphics, 1i32);
        ffi::graphics_draw_arrays(
            graphics,
            1i32 as u32,
            0i32,
            256i32.wrapping_mul(2i32) as u32,
        );
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
        ffi::graphics_bind_array_vbo(graphics, 0i32);
    }
}

// BeginPostQuad
pub(crate) unsafe extern "C" fn begin_post_quad(
    shader_id: i32,
    quad_vert_vbo: Ptr,
    quad_index_vbo: Ptr,
) {
    unsafe {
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
                *dst.add(0).cast::<u32>() = ffi::vbo_container_id(quad_vert_vbo);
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
        ffi::graphics_begin_vertex_layout_2(
            ffi::graphics_instance(),
            layout,
            shader_id,
            if ffi::vbo_container_valid(quad_vert_vbo) {
                1u32
            } else {
                0u32
            },
            buffers,
            offsets,
            strides,
            ffi::vbo_container_id(quad_index_vbo),
        );
    }
}

// DrawQuad
pub(crate) unsafe extern "C" fn draw_quad(shader_id: i32, quad_vert_vbo: Ptr, quad_index_vbo: Ptr) {
    unsafe {
        let _p2815 = crate::graphics::frame_timers::gpu_zone(c"Engine.cpp DrawQuad");
        let graphics: Ptr = ffi::graphics_instance();
        ffi::begin_post_quad(shader_id, quad_vert_vbo, quad_index_vbo);
        ffi::graphics_draw_elements(graphics, 4i32 as u32, 6i32 as u32, 5125i32 as u32, NULL);
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
    }
}

// ApplyPostEffects
pub(crate) unsafe extern "C" fn apply_post_effects(
    post_shader: Ptr,
    drawing_viewport: u32,
    mut active_screen_start: crate::view::Components<2>,
    mut active_screen_end: crate::view::Components<2>,
    post_effects_type: u32,
    quad_vert_vbo: Ptr,
    quad_index_vbo: Ptr,
) {
    let active_screen_start = (&raw mut active_screen_start).cast::<u8>();
    let active_screen_end = (&raw mut active_screen_end).cast::<u8>();
    unsafe {
        let mut shaders: Ptr = ffi::shaders_instance();
        let textures: Ptr = ffi::textures_instance();
        let mut graphics: Ptr = ffi::graphics_instance();
        let camera: Ptr = ffi::active_cameras_get();
        let _p2830 = crate::graphics::frame_timers::gpu_zone(c"Apply post effects");
        ffi::graphics_pop_render_target(graphics);
        if *graphics
            .add(GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS)
            .cast::<bool>()
        {
            let _p2834 = crate::graphics::frame_timers::gpu_zone(c"Blit MSAA color buffer");
            ffi::graphics_blit_color_buffer(graphics);
        }
        if (post_effects_type as i32) == (K_FINAL as i32) {
            // pass this frame (split screen), the scene brought up to its size plainly
            if !ffi::temporal_resolve(quad_vert_vbo, quad_index_vbo)
                && ffi::graphics_upscaling(graphics)
            {
                {
                    let tmp = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                    let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                    let tmp_3 = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                    let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::graphics_blit_render_target(
                        graphics,
                        ffi::render_target_color(
                            tmp.create(|dst| {
                                ffi::init_render_target(dst);
                            }),
                            graphics.add(GRAPHICS_SCREEN_COLOR_TEX),
                        ),
                        0i32,
                        tmp_2.create(|dst| {
                            ffi::init_pixel_rect(
                                dst,
                                0i32,
                                0i32,
                                *graphics.add(GRAPHICS_SCENE_DIMS).cast::<i32>(),
                                *graphics
                                    .add(GRAPHICS_SCENE_DIMS)
                                    .wrapping_add(4)
                                    .cast::<i32>(),
                            );
                        }),
                        ffi::render_target_color(
                            tmp_3.create(|dst| {
                                ffi::init_render_target(dst);
                            }),
                            graphics.add(GRAPHICS_POST_COLOR_TEX),
                        ),
                        0i32,
                        tmp_4.create(|dst| {
                            ffi::init_pixel_rect(
                                dst,
                                0i32,
                                0i32,
                                *graphics.add(GRAPHICS_RENDER_DIMS).cast::<i32>(),
                                *graphics
                                    .add(GRAPHICS_RENDER_DIMS)
                                    .wrapping_add(4)
                                    .cast::<i32>(),
                            );
                        }),
                        false,
                        true,
                    );
                }
            }
        }
        if false {
            ffi::create_histogram(graphics.add(GRAPHICS_SCREEN_COLOR_TEX));
        }
        let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
        let gl_state = gl_state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        *gl_state.add(GL_STATE_BLEND).cast::<bool>() = false;
        *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
        *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = false;
        *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
        ffi::graphics_set_gl_state(graphics, gl_state);
        if (post_effects_type as i32) == (K_STRAIGHT as i32) {
            let _p2863 = crate::graphics::frame_timers::gpu_zone(c"Draw unfiltered screen quad");
            // Draw unfiltered HDR scene (e.g. for reflection capture)
            let shader_id: i32 = {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_return_program(
                    shaders,
                    tmp_5.create(|dst| {
                        ffi::init_basic_string_2(dst, post_shader);
                    }),
                )
            };
            ffi::graphics_push_viewport(graphics);
            if (drawing_viewport as i32) != (K_VIEWPORT as i32) {
                ffi::graphics_set_viewport(
                    graphics,
                    0i32,
                    0i32,
                    *graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>(),
                    *graphics
                        .add(GRAPHICS_WINDOW_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>(),
                );
            } else {
                ffi::graphics_set_viewport_only(
                    graphics,
                    0i32,
                    0i32,
                    *graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>(),
                    *graphics
                        .add(GRAPHICS_WINDOW_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>(),
                );
            }
            ffi::shaders_set_program(shaders, shader_id);
            ffi::textures_bind_texture(textures, graphics.add(GRAPHICS_SCREEN_COLOR_TEX));
            ffi::draw_quad(shader_id, quad_vert_vbo, quad_index_vbo);
            ffi::graphics_pop_viewport(graphics);
            ffi::graphics_pop_viewport(graphics);
        } else {
            if (post_effects_type as i32) == (K_FINAL as i32) {
                let _p2893 = crate::graphics::frame_timers::gpu_zone(c"Full post effects");
                static mut all_buffers: u32 = 17664u32;
                static ONCE_ALL_ATTACHMENTS: OnceValue<12> = OnceValue::new(None);
                let _all_attachments = ONCE_ALL_ATTACHMENTS.get(|dst| {
                    {
                        zero_bytes(dst, 12);
                        *dst.add(0).cast::<u32>() = 36064i32 as u32;
                        *dst.add(4).cast::<u32>() = 36096i32 as u32;
                        *dst.add(8).cast::<u32>() = 36128i32 as u32;
                    };
                });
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
                let final_texture_storage =
                    std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                let final_texture = final_texture_storage.create(|dst| {
                    ffi::init_texture_ref(dst, ffi::graphics_post_color(graphics));
                });
                let temp_texture_storage =
                    std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                let temp_texture = temp_texture_storage.create(|dst| {
                    ffi::init_texture_ref(
                        dst,
                        graphics
                            .add(GRAPHICS_POST_EFFECTS)
                            .add(POST_EFFECTS_TEMP_SCREEN_TEX),
                    );
                });
                // Overgrowth Online (GL 4.6 stage 2.4): each pass draws the screen quad with
                // the program bound then (was: location 0, set once)
                // (stage 2.5: each pass binds its prebuilt render target, BindRenderTarget)
                let draw_quad_storage = std::pin::pin!(Storage::<32>::new(None));
                let draw_quad = draw_quad_storage.create(|dst| {
                    {
                        zero_bytes(dst, 32);
                        *dst.add(0).cast::<Ptr>() = (&raw mut shaders).cast::<u8>();
                        *dst.add(8).cast::<Ptr>() = quad_vert_vbo;
                        *dst.add(16).cast::<Ptr>() = quad_index_vbo;
                        *dst.add(24).cast::<Ptr>() = (&raw mut graphics).cast::<u8>();
                    };
                });
                let curr_time: f32 = *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>()
                    + (ffi::timer_get_interp_weight(ffi::global_game_timer()) / 120.0f32);
                if *graphics
                    .add(GRAPHICS_CONFIG)
                    .add(GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT)
                    .cast::<f32>()
                    > 0.01_f32
                {
                    let _p2914 = crate::graphics::frame_timers::gpu_zone(c"Motion blur");
                    {
                        let temp_2_storage = std::pin::pin!(Storage::<64>::new(None));
                        let temp_2 = temp_2_storage.create(|dst| {
                            ffi::camera_get_view_matrix(dst, camera);
                        });
                        let dt = curr_time - *ffi::global_prev_view_time().cast::<f32>();
                        let matrix = temp_2.cast::<[f32; 16]>();
                        let history = ffi::active_cameras_get()
                            .add(CAMERA_PREV_VIEW_MAT)
                            .cast::<[f32; 16]>();
                        let velocity = ffi::camera_get_center_vel(ffi::active_cameras_get()).0;
                        matrix.write(crate::spectator::blur_view(
                            matrix.read(),
                            history.read(),
                            dt,
                            velocity,
                        ));
                        let shader_id_2: i32 = {
                            let tmp_15 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_return_program(
                                shaders,
                                tmp_15.create(|dst| {
                                    ffi::std_add_2(dst, post_shader, c_text(c" #CALC_MOTION_BLUR"));
                                }),
                            )
                        };
                        ffi::shaders_set_program(shaders, shader_id_2);
                        {
                            let tmp_16 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_16.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"screen_width"));
                                }),
                                graphics.add(GRAPHICS_RENDER_DIMS),
                            );
                        }
                        {
                            let tmp_17 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_17.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"screen_height"));
                                }),
                                graphics.add(GRAPHICS_RENDER_DIMS).wrapping_add(4),
                            );
                        }
                        {
                            let tmp_18 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_19 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::shaders_set_uniform_mat4_2(
                                shaders,
                                tmp_18.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"proj_mat"));
                                }),
                                ffi::mat4_as_const_float(tmp_19.create(|dst| {
                                    ffi::camera_get_proj_matrix(dst, camera);
                                })),
                            );
                        }
                        {
                            let tmp_20 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_mat4_2(
                                shaders,
                                tmp_20.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"prev_view_mat"));
                                }),
                                ffi::mat4_as_const_float(temp_2),
                            );
                        }
                        {
                            let tmp_21 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_22 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::shaders_set_uniform_mat4_2(
                                shaders,
                                tmp_21.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"view_mat"));
                                }),
                                ffi::mat4_as_const_float(tmp_22.create(|dst| {
                                    ffi::camera_get_view_matrix(dst, camera);
                                })),
                            );
                        }
                        if curr_time != *ffi::global_prev_view_time().cast::<f32>() {
                            {
                                let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_24 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::shaders_set_uniform_float(
                                    shaders,
                                    tmp_23.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"time_offset"));
                                    }),
                                    tmp_24.put(
                                        curr_time - *ffi::global_prev_view_time().cast::<f32>(),
                                    ),
                                );
                            }
                        } else {
                            {
                                let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_set_uniform_float(
                                    shaders,
                                    tmp_25.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"time_offset"));
                                    }),
                                    ffi::global_game_timer().add(TIMER_TIMESTEP),
                                );
                            }
                        }
                        ffi::textures_bind_texture(textures, final_texture);
                        ffi::textures_bind_texture_2(
                            textures,
                            graphics.add(GRAPHICS_SCREEN_VEL_TEX),
                            2i32,
                        );
                        ffi::textures_bind_texture_3(
                            textures,
                            graphics.add(GRAPHICS_PURE_NOISE_REF),
                            3i32,
                        );
                        ffi::textures_bind_texture_2(
                            textures,
                            graphics.add(GRAPHICS_SCREEN_DEPTH_TEX),
                            1i32,
                        );
                        {
                            let tmp_26 =
                                std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                            ffi::graphics_bind_render_target(
                                graphics,
                                tmp_26.create(|dst| {
                                    ffi::init_texture_ref(dst, temp_texture);
                                }),
                            );
                        }
                        apply_post_effects_draw_quad(draw_quad);
                    }
                    {
                        let mut intermediate_width: i32 =
                            (*graphics.add(GRAPHICS_RENDER_DIMS).cast::<i32>()).wrapping_div(4i32);
                        let mut intermediate_height: i32 = (*graphics
                            .add(GRAPHICS_RENDER_DIMS)
                            .wrapping_add(4)
                            .cast::<i32>())
                        .wrapping_div(4i32);
                        ffi::graphics_set_viewport(
                            graphics,
                            0i32,
                            0i32,
                            intermediate_width,
                            intermediate_height,
                        );
                        {
                            let shader_id_3: i32 = {
                                let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_return_program(
                                    shaders,
                                    tmp_27.create(|dst| {
                                        ffi::std_add_2(dst, post_shader, c_text(c" #DOWNSAMPLE"));
                                    }),
                                )
                            };
                            ffi::shaders_set_program(shaders, shader_id_3);
                            {
                                let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_set_uniform_int_2(
                                    shaders,
                                    tmp_28.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"screen_width"));
                                    }),
                                    graphics.add(GRAPHICS_RENDER_DIMS),
                                );
                            }
                            {
                                let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_set_uniform_int_2(
                                    shaders,
                                    tmp_29.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"screen_height"));
                                    }),
                                    graphics.add(GRAPHICS_RENDER_DIMS).wrapping_add(4),
                                );
                            }
                            {
                                let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_31 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::shaders_set_uniform_float(
                                    shaders,
                                    tmp_30.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"src_lod"));
                                    }),
                                    tmp_31.put(0.0f32),
                                );
                            }
                            {
                                let tmp_32 =
                                    std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                                ffi::textures_bind_texture(
                                    textures,
                                    tmp_32.create(|dst| {
                                        ffi::textures_get_mip_view(
                                            dst,
                                            textures,
                                            temp_texture,
                                            0i32,
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_33 =
                                    std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                                ffi::graphics_bind_render_target_2(
                                    graphics,
                                    tmp_33.create(|dst| {
                                        ffi::init_texture_ref(dst, temp_texture);
                                    }),
                                    2i32,
                                );
                            }
                            apply_post_effects_draw_quad(draw_quad);
                        }
                        // Downsample bloom again
                        let mut downsampled_width: i32 =
                            (*graphics.add(GRAPHICS_RENDER_DIMS).cast::<i32>()).wrapping_div(16i32);
                        let mut downsampled_height: i32 = (*graphics
                            .add(GRAPHICS_RENDER_DIMS)
                            .wrapping_add(4)
                            .cast::<i32>())
                        .wrapping_div(16i32);
                        ffi::graphics_set_viewport(
                            graphics,
                            0i32,
                            0i32,
                            downsampled_width,
                            downsampled_height,
                        );
                        {
                            let shader_id_4: i32 = {
                                let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_return_program(
                                    shaders,
                                    tmp_34.create(|dst| {
                                        ffi::std_add_2(dst, post_shader, c_text(c" #DOWNSAMPLE"));
                                    }),
                                )
                            };
                            ffi::shaders_set_program(shaders, shader_id_4);
                            {
                                let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_set_uniform_int_2(
                                    shaders,
                                    tmp_35.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"screen_width"));
                                    }),
                                    (&raw mut intermediate_width).cast::<u8>(),
                                );
                            }
                            {
                                let tmp_36 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_set_uniform_int_2(
                                    shaders,
                                    tmp_36.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"screen_height"));
                                    }),
                                    (&raw mut intermediate_height).cast::<u8>(),
                                );
                            }
                            {
                                let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_38 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::shaders_set_uniform_float(
                                    shaders,
                                    tmp_37.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"src_lod"));
                                    }),
                                    tmp_38.put(0.0f32),
                                );
                            }
                            {
                                let tmp_39 =
                                    std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                                ffi::textures_bind_texture(
                                    textures,
                                    tmp_39.create(|dst| {
                                        ffi::textures_get_mip_view(
                                            dst,
                                            textures,
                                            temp_texture,
                                            2i32,
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_40 =
                                    std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                                ffi::graphics_bind_render_target_2(
                                    graphics,
                                    tmp_40.create(|dst| {
                                        ffi::init_texture_ref(dst, temp_texture);
                                    }),
                                    4i32,
                                );
                            }
                            apply_post_effects_draw_quad(draw_quad);
                        }
                        // Apply separable guassian blur to further down-sampled overbright image
                        {
                            let shader_id_5: i32 = {
                                let tmp_41 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_return_program(
                                    shaders,
                                    tmp_41.create(|dst| {
                                        ffi::std_add_2(dst, post_shader, c_text(c" #BLUR_HORZ"));
                                    }),
                                )
                            };
                            ffi::shaders_set_program(shaders, shader_id_5);
                            {
                                let tmp_42 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_set_uniform_int_2(
                                    shaders,
                                    tmp_42.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"screen_width"));
                                    }),
                                    (&raw mut downsampled_width).cast::<u8>(),
                                );
                            }
                            {
                                let tmp_43 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_set_uniform_int_2(
                                    shaders,
                                    tmp_43.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"screen_height"));
                                    }),
                                    (&raw mut downsampled_height).cast::<u8>(),
                                );
                            }
                            {
                                let tmp_44 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_45 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::shaders_set_uniform_float(
                                    shaders,
                                    tmp_44.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"src_lod"));
                                    }),
                                    tmp_45.put(4.0f32),
                                );
                            }
                            ffi::textures_bind_texture(textures, temp_texture);
                            {
                                let tmp_46 =
                                    std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                                ffi::graphics_bind_render_target_2(
                                    graphics,
                                    tmp_46.create(|dst| {
                                        ffi::init_texture_ref(dst, final_texture);
                                    }),
                                    4i32,
                                );
                            }
                            apply_post_effects_draw_quad(draw_quad);
                        }
                        {
                            let shader_id_6: i32 = {
                                let tmp_47 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_return_program(
                                    shaders,
                                    tmp_47.create(|dst| {
                                        ffi::std_add_2(dst, post_shader, c_text(c" #BLUR_VERT"));
                                    }),
                                )
                            };
                            ffi::shaders_set_program(shaders, shader_id_6);
                            {
                                let tmp_48 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_set_uniform_int_2(
                                    shaders,
                                    tmp_48.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"screen_width"));
                                    }),
                                    (&raw mut downsampled_width).cast::<u8>(),
                                );
                            }
                            {
                                let tmp_49 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_set_uniform_int_2(
                                    shaders,
                                    tmp_49.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"screen_height"));
                                    }),
                                    (&raw mut downsampled_height).cast::<u8>(),
                                );
                            }
                            {
                                let tmp_50 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_51 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::shaders_set_uniform_float(
                                    shaders,
                                    tmp_50.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"src_lod"));
                                    }),
                                    tmp_51.put(4.0f32),
                                );
                            }
                            ffi::textures_bind_texture(textures, final_texture);
                            {
                                let tmp_52 =
                                    std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                                ffi::graphics_bind_render_target_2(
                                    graphics,
                                    tmp_52.create(|dst| {
                                        ffi::init_texture_ref(dst, temp_texture);
                                    }),
                                    4i32,
                                );
                            }
                            apply_post_effects_draw_quad(draw_quad);
                        }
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
                    }
                    {
                        let shader_id_7: i32 = {
                            let tmp_53 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_return_program(
                                shaders,
                                tmp_53.create(|dst| {
                                    ffi::std_add_2(
                                        dst,
                                        post_shader,
                                        c_text(c" #APPLY_MOTION_BLUR"),
                                    );
                                }),
                            )
                        };
                        ffi::shaders_set_program(shaders, shader_id_7);
                        {
                            let tmp_54 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_54.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"screen_width"));
                                }),
                                graphics.add(GRAPHICS_RENDER_DIMS),
                            );
                        }
                        {
                            let tmp_55 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_55.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"screen_height"));
                                }),
                                graphics.add(GRAPHICS_RENDER_DIMS).wrapping_add(4),
                            );
                        }
                        {
                            let tmp_56 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_57 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_56.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"time_offset"));
                                }),
                                tmp_57.put(curr_time - *ffi::global_prev_view_time().cast::<f32>()),
                            );
                        }
                        {
                            let tmp_58 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_58.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"motion_blur_mult"));
                                }),
                                graphics
                                    .add(GRAPHICS_CONFIG)
                                    .add(GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT),
                            );
                        }
                        ffi::textures_bind_texture(textures, final_texture);
                        ffi::textures_bind_texture_2(textures, temp_texture, 2i32);
                        ffi::textures_bind_texture_3(
                            textures,
                            graphics.add(GRAPHICS_PURE_NOISE_REF),
                            3i32,
                        );
                        ffi::textures_bind_texture_2(
                            textures,
                            graphics.add(GRAPHICS_SCREEN_DEPTH_TEX),
                            1i32,
                        );
                        // (Overgrowth Online DLSS: under an upscaler the velocity is at the scene's size)
                        let blurred: Ptr = if ffi::graphics_upscaling(graphics) {
                            graphics
                                .add(GRAPHICS_POST_EFFECTS)
                                .add(POST_EFFECTS_MOTION_BLUR_TEX)
                        } else {
                            graphics.add(GRAPHICS_SCREEN_VEL_TEX)
                        };
                        {
                            let tmp_59 =
                                std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                            ffi::graphics_bind_render_target(
                                graphics,
                                tmp_59.create(|dst| {
                                    ffi::init_texture_ref(dst, blurred);
                                }),
                            );
                        }
                        apply_post_effects_draw_quad(draw_quad);
                        ffi::texture_ref_assign(final_texture, blurred);
                    }
                }
                // Depth of field
                if ffi::graphics_config_depth_of_field(graphics.add(GRAPHICS_CONFIG))
                    && ((*camera.add(CAMERA_FAR_BLUR_AMOUNT).cast::<f32>() > 0.0f32)
                        || (*camera.add(CAMERA_NEAR_BLUR_AMOUNT).cast::<f32>() > 0.0f32))
                {
                    let _p3019 = crate::graphics::frame_timers::gpu_zone(c"Depth of field");
                    let mut shader_id_8: i32 = {
                        let tmp_60 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_61 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        if ffi::graphics_config_depth_of_field_reduced(
                            graphics.add(GRAPHICS_CONFIG),
                        ) {
                            ffi::shaders_return_program(
                                shaders,
                                tmp_60.create(|dst| {
                                    ffi::std_add_2(dst, post_shader, c_text(c" #DOF #DOF_LESS"));
                                }),
                            )
                        } else {
                            ffi::shaders_return_program(
                                shaders,
                                tmp_61.create(|dst| {
                                    ffi::std_add_2(dst, post_shader, c_text(c" #DOF"));
                                }),
                            )
                        }
                    };
                    ffi::shaders_set_program(shaders, shader_id_8);
                    {
                        let tmp_62 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_int_2(
                            shaders,
                            tmp_62.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"screen_width"));
                            }),
                            graphics.add(GRAPHICS_RENDER_DIMS),
                        );
                    }
                    {
                        let tmp_63 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_int_2(
                            shaders,
                            tmp_63.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"screen_height"));
                            }),
                            graphics.add(GRAPHICS_RENDER_DIMS).wrapping_add(4),
                        );
                    }
                    {
                        let tmp_64 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_float(
                            shaders,
                            tmp_64.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"time"));
                            }),
                            ffi::global_game_timer().add(TIMER_GAME_TIME),
                        );
                    }
                    {
                        let tmp_65 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_float(
                            shaders,
                            tmp_65.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"near_blur_amount"));
                            }),
                            camera.add(CAMERA_NEAR_BLUR_AMOUNT),
                        );
                    }
                    {
                        let tmp_66 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_float(
                            shaders,
                            tmp_66.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"far_blur_amount"));
                            }),
                            camera.add(CAMERA_FAR_BLUR_AMOUNT),
                        );
                    }
                    {
                        let tmp_67 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_float(
                            shaders,
                            tmp_67.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"near_sharp_dist"));
                            }),
                            camera.add(CAMERA_NEAR_SHARP_DIST),
                        );
                    }
                    {
                        let tmp_68 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_float(
                            shaders,
                            tmp_68.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"far_sharp_dist"));
                            }),
                            camera.add(CAMERA_FAR_SHARP_DIST),
                        );
                    }
                    {
                        let tmp_69 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_float(
                            shaders,
                            tmp_69.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"near_blur_transition_size"));
                            }),
                            camera.add(CAMERA_NEAR_BLUR_TRANSITION_SIZE),
                        );
                    }
                    {
                        let tmp_70 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_float(
                            shaders,
                            tmp_70.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"far_blur_transition_size"));
                            }),
                            camera.add(CAMERA_FAR_BLUR_TRANSITION_SIZE),
                        );
                    }
                    ffi::textures_bind_texture(textures, final_texture);
                    ffi::textures_bind_texture_3(
                        textures,
                        graphics.add(GRAPHICS_PURE_NOISE_REF),
                        3i32,
                    );
                    ffi::textures_bind_texture_2(
                        textures,
                        graphics.add(GRAPHICS_SCREEN_DEPTH_TEX),
                        1i32,
                    );
                    {
                        let tmp_71 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::graphics_bind_render_target(
                            graphics,
                            tmp_71.create(|dst| {
                                ffi::init_texture_ref(dst, temp_texture);
                            }),
                        );
                    }
                    apply_post_effects_draw_quad(draw_quad);
                    {
                        let tmp_72 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        shader_id_8 = ffi::shaders_return_program(
                            shaders,
                            tmp_72.create(|dst| {
                                ffi::std_add_2(dst, post_shader, c_text(c" #COPY"));
                            }),
                        );
                    }
                    ffi::textures_bind_texture(textures, temp_texture);
                    {
                        let tmp_73 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::graphics_bind_render_target(
                            graphics,
                            tmp_73.create(|dst| {
                                ffi::init_texture_ref(dst, final_texture);
                            }),
                        );
                    }
                    apply_post_effects_draw_quad(draw_quad);
                }
                {
                    let _p3050 = crate::graphics::frame_timers::gpu_zone(c"Tone map");
                    let shader_id_9: i32 = {
                        let tmp_74 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_return_program(
                            shaders,
                            tmp_74.create(|dst| {
                                ffi::std_add_2(dst, post_shader, c_text(c" #TONE_MAP"));
                            }),
                        )
                    };
                    ffi::shaders_set_program(shaders, shader_id_9);
                    {
                        let tmp_75 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_int_2(
                            shaders,
                            tmp_75.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"screen_width"));
                            }),
                            graphics.add(GRAPHICS_RENDER_DIMS),
                        );
                    }
                    {
                        let tmp_76 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_int_2(
                            shaders,
                            tmp_76.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"screen_height"));
                            }),
                            graphics.add(GRAPHICS_RENDER_DIMS).wrapping_add(4),
                        );
                    }
                    {
                        let tmp_77 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_78 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_79 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::shaders_set_uniform_float(
                            shaders,
                            tmp_77.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"saturation"));
                            }),
                            tmp_79.put(ffi::script_params_as_get_float(
                                ffi::level_script_params(
                                    *((ffi::engine_get_scene_graph(ffi::engine_instance()))
                                        .add(SCENE_GRAPH_LEVEL))
                                    .cast::<Ptr>(),
                                ),
                                tmp_78.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Saturation"));
                                }),
                            )),
                        );
                    }
                    if *ffi::global_g_albedo_only().cast::<bool>() {
                        {
                            let tmp_80 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_81 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_80.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"black_point"));
                                }),
                                tmp_81.put(0.0f32),
                            );
                        }
                        {
                            let tmp_82 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_83 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_82.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"white_point"));
                                }),
                                tmp_83.put(1.0f32),
                            );
                        }
                    } else {
                        {
                            let tmp_84 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_84.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"black_point"));
                                }),
                                graphics.add(GRAPHICS_HDR_BLACK_POINT),
                            );
                        }
                        {
                            let tmp_85 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_85.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"white_point"));
                                }),
                                graphics.add(GRAPHICS_HDR_WHITE_POINT),
                            );
                        }
                    }
                    {
                        let tmp_86 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_vec3(
                            shaders,
                            tmp_86.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"tint"));
                            }),
                            camera.add(CAMERA_TINT),
                        );
                    }
                    {
                        let tmp_87 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_vec3(
                            shaders,
                            tmp_87.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"vignette_tint"));
                            }),
                            camera.add(CAMERA_VIGNETTE_TINT),
                        );
                    }
                    ffi::textures_bind_texture(textures, final_texture);
                    {
                        let tmp_88 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::graphics_bind_render_target(
                            graphics,
                            tmp_88.create(|dst| {
                                ffi::init_texture_ref(
                                    dst,
                                    graphics
                                        .add(GRAPHICS_POST_EFFECTS)
                                        .add(POST_EFFECTS_TONE_MAPPED_TEX),
                                );
                            }),
                        );
                    }
                    apply_post_effects_draw_quad(draw_quad);
                    ffi::texture_ref_assign(
                        final_texture,
                        graphics
                            .add(GRAPHICS_POST_EFFECTS)
                            .add(POST_EFFECTS_TONE_MAPPED_TEX),
                    );
                }
                if *graphics.add(GRAPHICS_HDR_BLOOM_MULT).cast::<f32>() > 0.0f32 {
                    let _p3072 = crate::graphics::frame_timers::gpu_zone(c"Bloom");
                    let mut intermediate_width_2: i32 =
                        (*graphics.add(GRAPHICS_RENDER_DIMS).cast::<i32>()).wrapping_div(4i32);
                    let mut intermediate_height_2: i32 = (*graphics
                        .add(GRAPHICS_RENDER_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>())
                    .wrapping_div(4i32);
                    ffi::graphics_set_viewport(
                        graphics,
                        0i32,
                        0i32,
                        intermediate_width_2,
                        intermediate_height_2,
                    );
                    {
                        let shader_id_10: i32 = {
                            let tmp_89 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_return_program(
                                shaders,
                                tmp_89.create(|dst| {
                                    ffi::std_add_2(
                                        dst,
                                        post_shader,
                                        c_text(c" #DOWNSAMPLE #OVERBRIGHT"),
                                    );
                                }),
                            )
                        };
                        ffi::shaders_set_program(shaders, shader_id_10);
                        {
                            let tmp_90 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_90.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"screen_width"));
                                }),
                                graphics.add(GRAPHICS_RENDER_DIMS),
                            );
                        }
                        {
                            let tmp_91 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_91.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"screen_height"));
                                }),
                                graphics.add(GRAPHICS_RENDER_DIMS).wrapping_add(4),
                            );
                        }
                        if *ffi::global_g_albedo_only().cast::<bool>() {
                            {
                                let tmp_92 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_93 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::shaders_set_uniform_float(
                                    shaders,
                                    tmp_92.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"black_point"));
                                    }),
                                    tmp_93.put(0.0f32),
                                );
                            }
                            {
                                let tmp_94 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_95 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::shaders_set_uniform_float(
                                    shaders,
                                    tmp_94.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"white_point"));
                                    }),
                                    tmp_95.put(1.0f32),
                                );
                            }
                        } else {
                            {
                                let tmp_96 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_set_uniform_float(
                                    shaders,
                                    tmp_96.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"black_point"));
                                    }),
                                    graphics.add(GRAPHICS_HDR_BLACK_POINT),
                                );
                            }
                            {
                                let tmp_97 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_set_uniform_float(
                                    shaders,
                                    tmp_97.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"white_point"));
                                    }),
                                    graphics.add(GRAPHICS_HDR_WHITE_POINT),
                                );
                            }
                        }
                        {
                            let tmp_98 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_98.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"bloom_mult"));
                                }),
                                graphics.add(GRAPHICS_HDR_BLOOM_MULT),
                            );
                        }
                        {
                            let tmp_99 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_100 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_99.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"src_lod"));
                                }),
                                tmp_100.put(0.0f32),
                            );
                        }
                        ffi::textures_bind_texture(textures, final_texture);
                        {
                            let tmp_101 =
                                std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                            ffi::graphics_bind_render_target_2(
                                graphics,
                                tmp_101.create(|dst| {
                                    ffi::init_texture_ref(dst, temp_texture);
                                }),
                                2i32,
                            );
                        }
                        apply_post_effects_draw_quad(draw_quad);
                    }
                    {
                        let shader_id_11: i32 = {
                            let tmp_102 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_return_program(
                                shaders,
                                tmp_102.create(|dst| {
                                    ffi::std_add_2(dst, post_shader, c_text(c" #BLUR_DIR"));
                                }),
                            )
                        };
                        ffi::shaders_set_program(shaders, shader_id_11);
                        {
                            let tmp_103 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_103.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"screen_width"));
                                }),
                                (&raw mut intermediate_width_2).cast::<u8>(),
                            );
                        }
                        {
                            let tmp_104 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_104.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"screen_height"));
                                }),
                                (&raw mut intermediate_width_2).cast::<u8>(),
                            );
                        }
                        {
                            let tmp_105 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_106 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_105.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"src_lod"));
                                }),
                                tmp_106.put(2.0f32),
                            );
                        }
                        {
                            let tmp_107 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_108 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_107.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"horz"));
                                }),
                                tmp_108.put(1i32),
                            );
                        }
                        ffi::textures_bind_texture(textures, temp_texture);
                        {
                            let tmp_109 =
                                std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                            ffi::graphics_bind_render_target_2(
                                graphics,
                                tmp_109.create(|dst| {
                                    ffi::init_texture_ref(dst, final_texture);
                                }),
                                2i32,
                            );
                        }
                        apply_post_effects_draw_quad(draw_quad);
                        {
                            let tmp_110 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_111 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_110.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"horz"));
                                }),
                                tmp_111.put(0i32),
                            );
                        }
                        ffi::textures_bind_texture(textures, final_texture);
                        {
                            let tmp_112 =
                                std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                            ffi::graphics_bind_render_target_2(
                                graphics,
                                tmp_112.create(|dst| {
                                    ffi::init_texture_ref(dst, temp_texture);
                                }),
                                2i32,
                            );
                        }
                        apply_post_effects_draw_quad(draw_quad);
                    }
                    // Downsample bloom again
                    let mut downsampled_width_2: i32 =
                        (*graphics.add(GRAPHICS_RENDER_DIMS).cast::<i32>()).wrapping_div(16i32);
                    let mut downsampled_height_2: i32 = (*graphics
                        .add(GRAPHICS_RENDER_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>())
                    .wrapping_div(16i32);
                    ffi::graphics_set_viewport(
                        graphics,
                        0i32,
                        0i32,
                        downsampled_width_2,
                        downsampled_height_2,
                    );
                    {
                        let shader_id_12: i32 = {
                            let tmp_113 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_return_program(
                                shaders,
                                tmp_113.create(|dst| {
                                    ffi::std_add_2(dst, post_shader, c_text(c" #DOWNSAMPLE"));
                                }),
                            )
                        };
                        ffi::shaders_set_program(shaders, shader_id_12);
                        {
                            let tmp_114 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_114.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"screen_width"));
                                }),
                                (&raw mut intermediate_width_2).cast::<u8>(),
                            );
                        }
                        {
                            let tmp_115 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_115.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"screen_height"));
                                }),
                                (&raw mut intermediate_height_2).cast::<u8>(),
                            );
                        }
                        {
                            let tmp_116 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_117 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_116.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"src_lod"));
                                }),
                                tmp_117.put(0.0f32),
                            );
                        }
                        {
                            let tmp_118 =
                                std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                            ffi::textures_bind_texture(
                                textures,
                                tmp_118.create(|dst| {
                                    ffi::textures_get_mip_view(dst, textures, temp_texture, 2i32);
                                }),
                            );
                        }
                        {
                            let tmp_119 =
                                std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                            ffi::graphics_bind_render_target_2(
                                graphics,
                                tmp_119.create(|dst| {
                                    ffi::init_texture_ref(dst, temp_texture);
                                }),
                                4i32,
                            );
                        }
                        apply_post_effects_draw_quad(draw_quad);
                    }
                    // Apply separable guassian blur to further down-sampled overbright image
                    {
                        let shader_id_13: i32 = {
                            let tmp_120 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_return_program(
                                shaders,
                                tmp_120.create(|dst| {
                                    ffi::std_add_2(dst, post_shader, c_text(c" #BLUR_DIR"));
                                }),
                            )
                        };
                        ffi::shaders_set_program(shaders, shader_id_13);
                        {
                            let tmp_121 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_121.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"screen_width"));
                                }),
                                (&raw mut downsampled_width_2).cast::<u8>(),
                            );
                        }
                        {
                            let tmp_122 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_122.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"screen_height"));
                                }),
                                (&raw mut downsampled_height_2).cast::<u8>(),
                            );
                        }
                        {
                            let tmp_123 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_124 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_123.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"src_lod"));
                                }),
                                tmp_124.put(4.0f32),
                            );
                        }
                        {
                            let tmp_125 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_126 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_125.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"horz"));
                                }),
                                tmp_126.put(1i32),
                            );
                        }
                        ffi::textures_bind_texture(textures, temp_texture);
                        {
                            let tmp_127 =
                                std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                            ffi::graphics_bind_render_target_2(
                                graphics,
                                tmp_127.create(|dst| {
                                    ffi::init_texture_ref(dst, final_texture);
                                }),
                                4i32,
                            );
                        }
                        apply_post_effects_draw_quad(draw_quad);
                        {
                            let tmp_128 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_129 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_128.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"horz"));
                                }),
                                tmp_129.put(0i32),
                            );
                        }
                        ffi::textures_bind_texture(textures, final_texture);
                        {
                            let tmp_130 =
                                std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                            ffi::graphics_bind_render_target_2(
                                graphics,
                                tmp_130.create(|dst| {
                                    ffi::init_texture_ref(dst, temp_texture);
                                }),
                                4i32,
                            );
                        }
                        apply_post_effects_draw_quad(draw_quad);
                    }
                    // Add downsampled and super downsampled bloom to the original tone-mapped image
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
                    {
                        let shader_id_14: i32 = {
                            let tmp_131 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_return_program(
                                shaders,
                                tmp_131.create(|dst| {
                                    ffi::std_add_2(dst, post_shader, c_text(c" #ADD"));
                                }),
                            )
                        };
                        ffi::shaders_set_program(shaders, shader_id_14);
                        // (Overgrowth Online stage 5.0: into the bloom texture's level 0, its blur
                        // read through a view of levels 1-4: nothing reads what it writes)
                        ffi::textures_bind_texture_2(textures, final_texture, 2i32);
                        {
                            let tmp_132 =
                                std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                            ffi::textures_bind_texture_2(
                                textures,
                                tmp_132.create(|dst| {
                                    ffi::textures_get_mip_view_2(
                                        dst,
                                        textures,
                                        temp_texture,
                                        1i32,
                                        4i32,
                                    );
                                }),
                                3i32,
                            );
                        }
                        {
                            let tmp_133 =
                                std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                            ffi::graphics_bind_render_target(
                                graphics,
                                tmp_133.create(|dst| {
                                    ffi::init_texture_ref(dst, temp_texture);
                                }),
                            );
                        }
                        apply_post_effects_draw_quad(draw_quad);
                    }
                    ffi::texture_ref_assign(final_texture, temp_texture);
                }
                let k_min_z_depth: bool = false;
                if k_min_z_depth {
                    ffi::graphics_set_color_mask(
                        ffi::graphics_instance(),
                        false,
                        false,
                        false,
                        false,
                    );
                    ffi::graphics_set_depth_write(graphics, true);
                    ffi::graphics_set_depth_test(graphics, true);
                    ffi::graphics_set_depth_func(graphics, 519i32);
                    let mut width: i32 = *graphics.add(GRAPHICS_RENDER_DIMS).cast::<i32>();
                    let mut height: i32 = *graphics
                        .add(GRAPHICS_RENDER_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>();
                    let mut level: i32 = 0i32;
                    let shader_id_15: i32 = {
                        let tmp_134 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_return_program(
                            shaders,
                            tmp_134.create(|dst| {
                                ffi::std_add_2(dst, post_shader, c_text(c" #DOWNSAMPLE_DEPTH"));
                            }),
                        )
                    };
                    ffi::shaders_set_program(shaders, shader_id_15);
                    ffi::textures_bind_texture(textures, graphics.add(GRAPHICS_SCREEN_DEPTH_TEX));
                    while (width > 1i32) && (height > 1i32) {
                        {
                            width =
                                crate::math::scalar::maximum::<i32>(1i32, width.wrapping_div(2i32));
                        }
                        {
                            height = crate::math::scalar::maximum::<i32>(
                                1i32,
                                height.wrapping_div(2i32),
                            );
                        }
                        level = level.wrapping_add(1i32);
                        ffi::graphics_set_viewport(graphics, 0i32, 0i32, width, height);
                        {
                            let tmp_139 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_139.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"screen_width"));
                                }),
                                (&raw mut width).cast::<u8>(),
                            );
                        }
                        {
                            let tmp_140 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_int_2(
                                shaders,
                                tmp_140.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"screen_height"));
                                }),
                                (&raw mut height).cast::<u8>(),
                            );
                        }
                        {
                            let tmp_141 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_142 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_141.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"src_lod"));
                                }),
                                tmp_142.put(level.wrapping_sub(1i32) as f32),
                            );
                        }
                        {
                            let tmp_143 =
                                std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                            let tmp_144 =
                                std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                            ffi::graphics_bind_render_target_3(
                                graphics,
                                tmp_143.create(|dst| {
                                    ffi::init_texture_ref(dst, final_texture);
                                }),
                                level,
                                tmp_144.create(|dst| {
                                    ffi::init_texture_ref(
                                        dst,
                                        graphics.add(GRAPHICS_SCREEN_DEPTH_TEX),
                                    );
                                }),
                                level,
                            );
                        }
                        apply_post_effects_draw_quad(draw_quad);
                    }
                    ffi::graphics_set_color_mask(ffi::graphics_instance(), true, true, true, true);
                    ffi::graphics_set_depth_write(graphics, false);
                    ffi::graphics_set_depth_test(graphics, false);
                    ffi::graphics_set_depth_func(graphics, 515i32);
                }
                ffi::graphics_pop_render_target(graphics);
                ffi::graphics_pop_viewport(graphics);
                {
                    let _p3198 = crate::graphics::frame_timers::gpu_zone(c"Final pass");
                    let mut shader_id_16: i32 = 0i32;
                    if *ffi::global_g_gamma_correct_final_output().cast::<bool>() {
                        {
                            let tmp_145 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            shader_id_16 = ffi::shaders_return_program(
                                shaders,
                                tmp_145.create(|dst| {
                                    ffi::std_add_2(
                                        dst,
                                        post_shader,
                                        c_text(c" #BRIGHTNESS #GAMMA_CORRECT_OUTPUT"),
                                    );
                                }),
                            );
                        }
                    } else {
                        {
                            let tmp_146 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            shader_id_16 = ffi::shaders_return_program(
                                shaders,
                                tmp_146.create(|dst| {
                                    ffi::std_add_2(dst, post_shader, c_text(c" #BRIGHTNESS"));
                                }),
                            );
                        }
                    }
                    ffi::shaders_set_program(shaders, shader_id_16);
                    ffi::graphics_set_viewport(
                        graphics,
                        (*(active_screen_start.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                            .cast::<f32>()
                            * (*graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() as f32))
                            as i32,
                        (*(active_screen_start.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                            .cast::<f32>()
                            * (*graphics
                                .add(GRAPHICS_WINDOW_DIMS)
                                .wrapping_add(4)
                                .cast::<i32>() as f32)) as i32,
                        (*(active_screen_end.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                            .cast::<f32>()
                            * (*graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() as f32))
                            as i32,
                        (*(active_screen_end.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                            .cast::<f32>()
                            * (*graphics
                                .add(GRAPHICS_WINDOW_DIMS)
                                .wrapping_add(4)
                                .cast::<i32>() as f32)) as i32,
                    );
                    let temp_viewport_dims_storage = std::pin::pin!(Storage::<16>::new(None));
                    let temp_viewport_dims = temp_viewport_dims_storage.zeroed();
                    {};
                    ffi::memcpy(
                        temp_viewport_dims,
                        graphics.add(GRAPHICS_VIEWPORT_DIM),
                        16u64,
                    );
                    ffi::graphics_set_viewport(
                        graphics,
                        0.0f32 as i32,
                        0.0f32 as i32,
                        *graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>(),
                        *graphics
                            .add(GRAPHICS_WINDOW_DIMS)
                            .wrapping_add(4)
                            .cast::<i32>(),
                    );
                    ffi::graphics_set_scissor_test(ffi::graphics_instance(), true);
                    ffi::graphics_set_scissor_rect(
                        graphics,
                        *temp_viewport_dims.cast::<i32>(),
                        *temp_viewport_dims.wrapping_add(4).cast::<i32>(),
                        *temp_viewport_dims.wrapping_add(8).cast::<i32>(),
                        *temp_viewport_dims.wrapping_add(12).cast::<i32>(),
                    );
                    {
                        let tmp_147 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_148 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::shaders_set_uniform_int_2(
                            shaders,
                            tmp_147.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"screen_width"));
                            }),
                            tmp_148.put(ffi::graphics_config_screen_width(
                                graphics.add(GRAPHICS_CONFIG),
                            )),
                        );
                    }
                    {
                        let tmp_149 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_150 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::shaders_set_uniform_int_2(
                            shaders,
                            tmp_149.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"screen_height"));
                            }),
                            tmp_150.put(ffi::graphics_config_screen_height(
                                graphics.add(GRAPHICS_CONFIG),
                            )),
                        );
                    }
                    if *ffi::global_g_albedo_only().cast::<bool>() {
                        {
                            let tmp_151 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_152 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_151.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"black_point"));
                                }),
                                tmp_152.put(0.0f32),
                            );
                        }
                        {
                            let tmp_153 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_154 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_153.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"white_point"));
                                }),
                                tmp_154.put(1.0f32),
                            );
                        }
                    } else {
                        {
                            let tmp_155 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_155.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"black_point"));
                                }),
                                graphics.add(GRAPHICS_HDR_BLACK_POINT),
                            );
                        }
                        {
                            let tmp_156 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_156.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"white_point"));
                                }),
                                graphics.add(GRAPHICS_HDR_WHITE_POINT),
                            );
                        }
                    }
                    {
                        let tmp_157 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_float(
                            shaders,
                            tmp_157.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"hdr_bloom_mult"));
                            }),
                            graphics.add(GRAPHICS_HDR_BLOOM_MULT),
                        );
                    }
                    {
                        let tmp_158 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_float(
                            shaders,
                            tmp_158.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"time"));
                            }),
                            ffi::global_game_timer().add(TIMER_GAME_TIME),
                        );
                    }
                    {
                        let tmp_159 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_vec3(
                            shaders,
                            tmp_159.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"tint"));
                            }),
                            camera.add(CAMERA_TINT),
                        );
                    }
                    {
                        let tmp_160 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_162 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::shaders_set_uniform_float(
                            shaders,
                            tmp_160.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"brightness"));
                            }),
                            tmp_162.put(crate::internal::config::lookup::float("brightness")),
                        );
                    }
                    if view::elements::<12>(ffi::global_sphere_points()).is_empty() {
                        while view::elements::<12>(ffi::global_sphere_points()).len()
                            < (32i32 as u64)
                        {
                            let point_storage = std::pin::pin!(Storage::<12>::new(None));
                            let point = point_storage.create(|dst| {
                                (view::Components::<3>([
                                    ffi::ranged_random_float(-1.0f32, 1.0f32),
                                    ffi::ranged_random_float(-1.0f32, 1.0f32),
                                    ffi::ranged_random_float(-1.0f32, 1.0f32),
                                ]))
                                .store(dst);
                            });
                            if view::Components::<3>::load(point).length_squared() <= 1.0f32 {
                                {
                                    let tmp_163 = std::pin::pin!(Storage::<12>::new(None));
                                    ffi::vector_push_back_2(
                                        ffi::global_sphere_points(),
                                        tmp_163.create(|dst| {
                                            ffi::normalize(dst, point);
                                        }),
                                    );
                                }
                            }
                        }
                    }
                    {
                        let tmp_164 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_vec3_array(
                            shaders,
                            tmp_164.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"sphere_points"));
                            }),
                            ffi::global_sphere_points(),
                        );
                    }
                    ffi::textures_bind_texture(textures, final_texture);
                    ffi::textures_bind_texture_2(
                        textures,
                        graphics.add(GRAPHICS_SCREEN_DEPTH_TEX),
                        1i32,
                    );
                    ffi::textures_bind_texture_3(textures, graphics.add(GRAPHICS_NOISE_REF), 2i32);
                    ffi::textures_bind_texture_3(
                        textures,
                        graphics.add(GRAPHICS_PURE_NOISE_REF),
                        3i32,
                    );
                    apply_post_effects_draw_quad(draw_quad);
                }
                ffi::graphics_end_vertex_layout(graphics);
                ffi::graphics_pop_viewport(graphics);
                ffi::graphics_reset_vertex_attrib_arrays(graphics);
            }
        }
    }
}
pub(crate) unsafe extern "C" fn apply_post_effects_draw_quad(environment: Ptr) {
    unsafe {
        let shaders = *environment.add(0).cast::<Ptr>();
        let quad_vert_vbo = *environment.add(8).cast::<Ptr>();
        let quad_index_vbo = *environment.add(16).cast::<Ptr>();
        let graphics = *environment.add(24).cast::<Ptr>();
        {
            ffi::begin_post_quad(
                *((*shaders.cast::<Ptr>()).add(SHADERS_BOUND_PROGRAM)).cast::<i32>(),
                quad_vert_vbo,
                quad_index_vbo,
            );
            ffi::graphics_draw_elements(
                *graphics.cast::<Ptr>(),
                4i32 as u32,
                6i32 as u32,
                5125i32 as u32,
                NULL,
            );
        }
    }
}

// Reflections and editor previews have no persistent screen.
pub(crate) unsafe extern "C" fn engine_draw_scene(
    this: Ptr,
    drawing_viewport: u32,
    post_effects_type: u32,
    scene_draw_type: u32,
) {
    unsafe {
        draw_lit_scene(
            this,
            drawing_viewport,
            post_effects_type,
            scene_draw_type,
            &mut crate::ViewLighting::default(),
        );
    }
}

unsafe fn draw_lit_scene(
    this: Ptr,
    drawing_viewport: u32,
    post_effects_type: u32,
    scene_draw_type: u32,
    lighting: &mut crate::ViewLighting,
) {
    unsafe {
        let _p3258 = crate::graphics::frame_timers::gpu_zone(c"Draw scene");
        let graphics: Ptr = ffi::graphics_instance();
        ffi::push_gpu_profile_range(c_text(c"DrawScene"));
        {
            let _p3263 = crate::graphics::frame_timers::gpu_zone(c"Setup Post Effects");
            ffi::graphics_push_render_target(graphics);
            if *graphics
                .add(GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS)
                .cast::<bool>()
            {
                ffi::graphics_bind_render_target_4(
                    graphics,
                    graphics.add(GRAPHICS_MULTISAMPLE_TARGET),
                );
            } else {
                ffi::graphics_bind_render_target_4(graphics, graphics.add(GRAPHICS_SCENE_TARGET));
            }
            ffi::graphics_push_viewport(graphics);
        }
        // Prepare for drawing
        {
            let _p3275 = crate::graphics::frame_timers::gpu_zone(c"Clear screen");
            ffi::graphics_set_draw_buffers(
                graphics,
                *ffi::graphics_current_render_target(graphics)
                    .add(RENDER_TARGET_NUM_COLOR)
                    .cast::<i32>(),
            );
            {
                let tmp = std::pin::pin!(Storage::<16>::new(None));
                ffi::graphics_set_clear_color(
                    graphics,
                    tmp.create(|dst| {
                        (view::Components::<4>::splat(0.0f32)).store(dst);
                    }),
                );
            }
            *graphics.add(GRAPHICS_DRAWING_SHADOW).cast::<bool>() = false;
            ffi::graphics_clear(graphics, true);
            ffi::graphics_set_draw_buffers(graphics, 1i32);
        }
        {
            let _p3285 = crate::graphics::frame_timers::gpu_zone(c"Apply viewpoint");
            // Overgrowth Online: the test bridge's fixed view (screenshot comparisons):
            // the camera locked there (the active camera may have changed since)
            let view_cam: Ptr = ffi::active_cameras_get();
            if *this.add(ENGINE_VIEW_OVERRIDE).cast::<bool>() {
                ffi::camera_lock_view(
                    view_cam,
                    this.add(ENGINE_VIEW_OVERRIDE_POS),
                    this.add(ENGINE_VIEW_OVERRIDE_TARGET),
                    *this.add(ENGINE_VIEW_OVERRIDE_FOV).cast::<f32>(),
                );
            } else {
                if ffi::camera_view_locked(view_cam) {
                    ffi::camera_unlock_view(view_cam);
                }
            }
            ffi::camera_apply_viewpoint(ffi::active_cameras_get());
            let virt_cam: Ptr =
                ffi::active_cameras_get_virtual_cameras(ffi::active_cameras_instance());
            {
                let range1: Ptr = virt_cam;
                let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1 = begin1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<1248>(range1).first);
                });
                let end1_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1 = end1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<1248>(range1).last);
                });
                while view::cursor(begin1) != view::cursor(end1) {
                    {
                        let cam: Ptr = view::cursor(begin1);
                        {
                            ffi::camera_apply_viewpoint(cam);
                        }
                    }
                    view::advance_cursor(begin1, 1248);
                }
            }
            // Overgrowth Online (TAA): a screen's final frame drawn jittered, its motion kept
            if (((post_effects_type as i32) == (K_FINAL as i32))
                && ((drawing_viewport as i32) == (K_SCREEN as i32)))
                && *ffi::global_temporal_one_screen().cast::<bool>()
            {
                ffi::temporal_begin_scene(
                    view_cam,
                    *graphics.add(GRAPHICS_SCENE_DIMS).cast::<i32>(),
                    *graphics
                        .add(GRAPHICS_SCENE_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>(),
                    *graphics.add(GRAPHICS_RENDER_DIMS).cast::<i32>(),
                    *graphics
                        .add(GRAPHICS_RENDER_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>(),
                );
            }
        }
        {
            let _p3309 = crate::graphics::frame_timers::gpu_zone(c"Pre-draw camera");
            {
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_2.create(|dst| {
                    (view::Components::<3>::splat(1.0f64 as f32)).store(dst);
                }))
                .store(ffi::active_cameras_get().add(CAMERA_TINT));
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_3.create(|dst| {
                    (view::Components::<3>::splat(1.0f64 as f32)).store(dst);
                }))
                .store(ffi::active_cameras_get().add(CAMERA_VIGNETTE_TINT));
            }
            let predraw_time: f32 = ffi::timer_get_render_time(ffi::global_game_timer());
            // By index: a character's PreDrawCamera script makes its blob shadows
            // the first time (CreateObject), which can grow objects_ mid-loop (a
            // range-for then read freed memory: a user's crash, 2026-10-19)
            {
                let mut i: u64 = 0i32 as u64;
                while i < view::elements::<8>(
                    (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS),
                )
                .len()
                {
                    {
                        let obj: Ptr = *(view::elements::<8>(
                            (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS),
                        )
                        .get(i))
                        .cast::<Ptr>();
                        if (*obj.add(OBJECT_PARENT).cast::<Ptr>()).is_null() {
                            ffi::object_pre_draw_camera(obj, predraw_time);
                        }
                    }
                    i = i.wrapping_add(1u64);
                }
            }
        }
        if !(*ffi::global_g_no_decals().cast::<bool>()) {
            // Cluster the scene at its render resolution, before upscaling.
            lighting.prepare(
                *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                this.add(ENGINE_ACTIVE_SCREEN_START)
                    .cast::<[f32; 2]>()
                    .read(),
                this.add(ENGINE_ACTIVE_SCREEN_END).cast::<[f32; 2]>().read(),
                graphics
                    .add(GRAPHICS_SCENE_DIMS)
                    .cast::<[i32; 2]>()
                    .read()
                    .map(|v| v as f32),
            );
        }
        // Draw everything
        {
            let _p3331 = crate::graphics::frame_timers::gpu_zone(c"Draw scenegraph");
            static ONCE_NO_DEPTH_PREPASS: OnceValue<1> = OnceValue::new(None);
            let no_depth_prepass = ONCE_NO_DEPTH_PREPASS.get(|dst| {
                {
                    *dst.cast::<bool>() =
                        crate::internal::config::lookup::boolean("debug_no_depth_prepass")
                };
            });
            if *graphics.add(GRAPHICS_DEPTH_PREPASS).cast::<bool>()
                && !(*no_depth_prepass.cast::<bool>())
            {
                let _p3334 = crate::graphics::frame_timers::gpu_zone(c"Draw depth-only pass");
                let proj_storage = std::pin::pin!(Storage::<64>::new(None));
                let proj = proj_storage.create(|dst| {
                    ffi::camera_get_proj_matrix(dst, ffi::active_cameras_get());
                });
                let view_storage = std::pin::pin!(Storage::<64>::new(None));
                let view = view_storage.create(|dst| {
                    ffi::camera_get_view_matrix(dst, ffi::active_cameras_get());
                });
                {
                    let tmp_8 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::scene_graph_draw_depth_map(
                        *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                        tmp_8.create(|dst| {
                            ffi::mat4_star(dst, proj, view);
                        }),
                        ffi::active_cameras_get().add(CAMERA_FRUSTUM_PLANES),
                        6i32,
                        K_DEPTH_PRE_PASS,
                        scene_draw_type,
                    );
                }
                // Overgrowth Online (RT): the sun's shadow and the ambient occlusion traced from
                // the prepass's depth (a single screen's final frame)
                if (((post_effects_type as i32) == (K_FINAL as i32))
                    && ((drawing_viewport as i32) == (K_SCREEN as i32)))
                    && *ffi::global_temporal_one_screen().cast::<bool>()
                {
                    ffi::raytrace_trace_lighting(
                        &mut lighting.rays,
                        *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                        ffi::active_cameras_get(),
                        proj,
                        view,
                        *graphics.add(GRAPHICS_SCENE_DIMS).cast::<i32>(),
                        *graphics
                            .add(GRAPHICS_SCENE_DIMS)
                            .wrapping_add(4)
                            .cast::<i32>(),
                    );
                }
            }
            let _p3344 = crate::graphics::frame_timers::gpu_zone(c"Draw color pass");
            ffi::scene_graph_draw(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(), scene_draw_type);
            ffi::raytrace_end_scene();
        }
        if *graphics
            .add(GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS)
            .cast::<bool>()
        {
            ffi::graphics_blit_depth_buffer(graphics);
            ffi::graphics_bind_render_target_4(graphics, graphics.add(GRAPHICS_MULTISAMPLE_TARGET));
            ffi::graphics_set_draw_buffers(graphics, 1i32);
        }
        {
            let _p3356 = crate::graphics::frame_timers::gpu_zone(c"Draw misc");
            {
                if !((*graphics.add(GRAPHICS_QUEUED_SCREENSHOT).cast::<i32>() != 0i32)
                    && ((*graphics.add(GRAPHICS_SCREENSHOT_MODE).cast::<u32>() as i32) == 1i32))
                {
                    let _p3359 = crate::graphics::frame_timers::gpu_zone(c"Draw flares");
                    ffi::flares_draw(
                        (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_FLARES),
                        K_SHARP,
                    );
                }
            }
            if ((*((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>())
            .add(MAP_EDITOR_STATE))
            .cast::<u32>() as i32)
                != (K_IN_GAME as i32))
                && (ffi::camera_get_flags(ffi::active_cameras_get()) != (K_PREVIEW_CAMERA as i32))
            {
                {
                    let _p3365 = crate::graphics::frame_timers::gpu_zone(c"Draw map editor");
                    ffi::map_editor_draw(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                            .cast::<Ptr>(),
                    );
                }
                ffi::light_probe_collection_draw(
                    (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                    *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                        .cast::<Ptr>(),
                );
                ffi::dynamic_light_collection_draw(
                    (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION),
                    *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                        .cast::<Ptr>(),
                );
            }
            {
                let _p3372 = crate::graphics::frame_timers::gpu_zone(c"Draw debug geometry");
                ffi::graphics_set_draw_buffers(graphics, 2i32);
                ffi::debug_draw_draw(ffi::debug_draw_instance());
            }
        }
        let mut temp_white_point: f32 = 0.0f32;
        let mut temp_black_point: f32 = 0.0f32;
        if ffi::scene_graph_is_collision_nav_mesh_visible(
            *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
        ) || *ffi::global_g_draw_collision().cast::<bool>()
        {
            temp_white_point = *graphics.add(GRAPHICS_HDR_WHITE_POINT).cast::<f32>();
            temp_black_point = *graphics.add(GRAPHICS_HDR_BLACK_POINT).cast::<f32>();
            *graphics.add(GRAPHICS_HDR_WHITE_POINT).cast::<f32>() = 1.0f32;
            *graphics.add(GRAPHICS_HDR_BLACK_POINT).cast::<f32>() = 0.0f32;
        }
        {
            let post_shader_name_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let post_shader_name = post_shader_name_storage.create(|dst| {
                ffi::init_basic_string_2(dst, graphics.add(GRAPHICS_POST_SHADER_NAME));
            });
            if {
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::script_params_has_param(
                    ffi::level_script_params(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                            .cast::<Ptr>(),
                    ),
                    tmp_9.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Custom Shader"));
                    }),
                ) && ffi::string_variant_to_number_2(ffi::config_get_ref(
                    ffi::global_config(),
                    c_text(c"custom_level_shaders"),
                ))
            } {
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let custom_shader: Ptr = ffi::script_params_get_string_val(
                    ffi::level_script_params(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                            .cast::<Ptr>(),
                    ),
                    tmp_10.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Custom Shader"));
                    }),
                );
                if !view::characters(custom_shader).is_empty() {
                    {
                        let tmp_11 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::basic_string_add_assign(
                            post_shader_name,
                            tmp_11.create(|dst| {
                                ffi::std_add_3(dst, c_text(c" "), custom_shader);
                            }),
                        );
                    }
                }
            }
            ffi::temporal_end_scene(ffi::active_cameras_get());
            {
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                apply_post_effects(
                    tmp_12.create(|dst| {
                        ffi::init_basic_string_2(dst, post_shader_name);
                    }),
                    drawing_viewport,
                    view::Components::load(this.add(ENGINE_ACTIVE_SCREEN_START)),
                    view::Components::load(this.add(ENGINE_ACTIVE_SCREEN_END)),
                    post_effects_type,
                    ffi::global_quad_vert_vbo(),
                    ffi::global_quad_index_vbo(),
                );
            }
        }
        if ffi::scene_graph_is_collision_nav_mesh_visible(
            *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
        ) || *ffi::global_g_draw_collision().cast::<bool>()
        {
            *graphics.add(GRAPHICS_HDR_WHITE_POINT).cast::<f32>() = temp_white_point;
            *graphics.add(GRAPHICS_HDR_BLACK_POINT).cast::<f32>() = temp_black_point;
        }
        ffi::pop_gpu_profile_range();
    }
}

// Engine::LoadScreenLoop
pub(crate) unsafe extern "C" fn engine_load_screen_loop(this: Ptr, loading_in_progress: bool) {
    unsafe {
        let _level_stream = crate::random::loading(2);
        {
            ffi::sdl_delay(16i32 as u32);
        }
        let _p3410 = crate::graphics::frame_timers::zone(c"Load screen loop");
        let num_time_steps: i32 =
            ffi::timer_get_steps_needed(ffi::global_game_timer(), ffi::sdl_ts_get_ticks());
        {
            let mut curr_step: i32 = 0i32;
            while curr_step < num_time_steps {
                {
                    let _p3413 = crate::graphics::frame_timers::zone(c"Load screen step");
                    if !crate::timeline::active() {
                        {
                            let place = ffi::global_game_timer().add(TIMER_GAME_TIME);
                            *place.cast::<f32>() = *place.cast::<f32>()
                                + *ffi::global_game_timer().add(TIMER_TIMESTEP).cast::<f32>();
                        };
                    }
                    ffi::engine_update_controls(
                        this,
                        *ffi::global_game_timer().add(TIMER_TIMESTEP).cast::<f32>(),
                        true,
                    );
                }
                curr_step = curr_step.wrapping_add(1i32);
            }
        }
        {
            let _p3418 = crate::graphics::frame_timers::gpu_zone(c"Load screen draw");
            ffi::engine_draw_load_screen(this, loading_in_progress);
        }
    }
}

// BeginTexturedQuad
pub(crate) unsafe extern "C" fn begin_textured_quad(shader_id: i32, vert_vbo: Ptr, index_vbo: Ptr) {
    unsafe {
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add_2(
                layout,
                c_text(c"vert_coord"),
                0i32 as u32,
                2i32,
                5126i32 as u32,
                0i32 as u8,
                0i32 as u32,
            );
            ffi::vertex_layout_add_2(
                layout,
                c_text(c"tex_coord"),
                0i32 as u32,
                2i32,
                5126i32 as u32,
                0i32 as u8,
                (2i32 as u64).wrapping_mul(4u64) as u32,
            );
        }
        let buffers_storage = std::pin::pin!(Storage::<8>::new(None));
        let buffers = buffers_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<u32>() = ffi::vbo_container_id(vert_vbo);
                *dst.add(4).cast::<u32>() = ffi::vbo_container_id(vert_vbo);
            };
        });
        let offsets_storage = std::pin::pin!(Storage::<16>::new(None));
        let offsets = offsets_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<i64>() = 0i32 as i64;
                *dst.add(8).cast::<i64>() = 0i32 as i64;
            };
        });
        let strides_storage = std::pin::pin!(Storage::<8>::new(None));
        let strides = strides_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<i32>() = (4i32 as u64).wrapping_mul(4u64) as i32;
                *dst.add(4).cast::<i32>() = (4i32 as u64).wrapping_mul(4u64) as i32;
            };
        });
        ffi::graphics_begin_vertex_layout_2(
            ffi::graphics_instance(),
            layout,
            shader_id,
            if ffi::vbo_container_valid(vert_vbo) {
                3u32
            } else {
                0u32
            },
            buffers,
            offsets,
            strides,
            ffi::vbo_container_id(index_vbo),
        );
    }
}

// Engine::DrawLoadScreen
pub(crate) unsafe extern "C" fn engine_draw_load_screen(this: Ptr, _loading_in_progress: bool) {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        let textures: Ptr = ffi::textures_instance();
        ffi::graphics_set_viewport(
            graphics,
            0i32,
            0i32,
            *graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>(),
            *graphics
                .add(GRAPHICS_WINDOW_DIMS)
                .wrapping_add(4)
                .cast::<i32>(),
        );
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::graphics_set_clear_color(
                graphics,
                tmp.create(|dst| {
                    (view::Components::<4>::splat(0.0f32)).store(dst);
                }),
            );
        }
        ffi::graphics_clear(graphics, true);
        let base_color_storage = std::pin::pin!(Storage::<12>::new(None));
        let base_color = {
            base_color_storage.create(|dst| {
                (view::Components::<3>::splat(crate::math::scalar::minimum::<f32>(
                    1.0f32,
                    (ffi::sdl_ts_get_ticks()
                        .wrapping_sub(*this.add(ENGINE_STARTED_LOADING_TIME).cast::<i32>() as u32)
                        as f32)
                        / 1000.0f32,
                )))
                .store(dst);
            })
        };
        if !(*this.add(ENGINE_LEVEL_HAS_SCREENSHOT).cast::<bool>())
            && ((*this.add(ENGINE_LOAD_SCREEN_TIP).cast::<i8>() as i32) == (0i8 as i32))
        {
            {
                let tmp_4 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                ffi::textures_draw_texture(
                    textures,
                    tmp_4.create(|dst| {
                        ffi::texture_asset_get_texture_ref(
                            dst,
                            ffi::asset_ref_get(this.add(ENGINE_LOADING_SCREEN_LOGO)),
                        );
                    }),
                    tmp_5.create(|dst| {
                        (view::Components::<3>([
                            ((*graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() as f32) / 2.0f32),
                            (((*graphics
                                .add(GRAPHICS_WINDOW_DIMS)
                                .wrapping_add(4)
                                .cast::<i32>() as f32)
                                / 2.0f32)
                                + (ffi::sinf(
                                    *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>(),
                                ) * 20.0f32)),
                            (0i32 as f32),
                        ]))
                        .store(dst);
                    }),
                    512.0f32
                        + ((ffi::sinf(
                            *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>() * 2.0f32,
                        ) - 1.0f32)
                            * 20_f32),
                );
            }
        } else {
            if *this.add(ENGINE_LEVEL_HAS_SCREENSHOT).cast::<bool>() {
                // no coloring
                let graphics_2: Ptr = ffi::graphics_instance();
                let shaders: Ptr = ffi::shaders_instance();
                let shader_id: i32 = {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_return_program(
                        shaders,
                        tmp_6.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"simple_2d #TEXTURE #FLIPPED #LEVEL_SCREENSHOT"),
                            );
                        }),
                    )
                };
                ffi::shaders_create_program(shaders, shader_id);
                let uniform_mvp_mat: i32 = {
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_return_shader_variable(
                        shaders,
                        tmp_7.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"mvp_mat"));
                        }),
                        shader_id,
                    )
                };
                let uniform_color: i32 = {
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_return_shader_variable(
                        shaders,
                        tmp_8.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"color"));
                        }),
                        shader_id,
                    )
                };
                ffi::shaders_set_program(shaders, shader_id);
                let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
                let gl_state = gl_state_storage.create(|dst| {
                    ffi::init_gl_state(dst);
                });
                *gl_state.add(GL_STATE_BLEND).cast::<bool>() = true;
                *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
                *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
                *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = false;
                ffi::graphics_set_gl_state(graphics_2, gl_state);
                let proj_mat_storage = std::pin::pin!(Storage::<64>::new(None));
                let proj_mat = proj_mat_storage.create(|dst| {
                    ffi::init_tmat4x4(dst);
                });
                {
                    let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_10 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_11 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_12 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_13 = std::pin::pin!(Storage::<64>::new(None));
                    let tmp_14 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        proj_mat,
                        tmp_14.create(|dst| {
                            ffi::reverse_z(
                                dst,
                                tmp_13.create(|dst| {
                                    ffi::glm_ortho(
                                        dst,
                                        tmp_9.put(0.0f32),
                                        tmp_10.put(
                                            *graphics_2.add(GRAPHICS_WINDOW_DIMS).cast::<i32>()
                                                as f32,
                                        ),
                                        tmp_11.put(0.0f32),
                                        tmp_12.put(
                                            *graphics_2
                                                .add(GRAPHICS_WINDOW_DIMS)
                                                .wrapping_add(4)
                                                .cast::<i32>()
                                                as f32,
                                        ),
                                    );
                                }),
                            );
                        }),
                    );
                }
                let modelview_mat_storage = std::pin::pin!(Storage::<64>::new(None));
                let modelview_mat = {
                    let tmp_15 = std::pin::pin!(Storage::<4>::new(None));
                    modelview_mat_storage.create(|dst| {
                        ffi::init_tmat4x4_3(dst, tmp_15.put(1.0f32));
                    })
                };
                let where_value_storage = std::pin::pin!(Storage::<8>::new(None));
                let where_value = where_value_storage.create(|dst| {
                    (view::Components::<2>::splat(0.0)).store(dst);
                });
                let size_storage = std::pin::pin!(Storage::<8>::new(None));
                let size = {
                    let tmp_16 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    let tmp_17 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    size_storage.create(|dst| {
                        (view::Components::<2>([
                            ffi::textures_get_width(
                                ffi::textures_instance(),
                                tmp_16.create(|dst| {
                                    ffi::texture_asset_get_texture_ref(
                                        dst,
                                        ffi::asset_ref_get(this.add(ENGINE_LEVEL_SCREENSHOT)),
                                    );
                                }),
                            ) as f32,
                            ffi::textures_get_height(
                                ffi::textures_instance(),
                                tmp_17.create(|dst| {
                                    ffi::texture_asset_get_texture_ref(
                                        dst,
                                        ffi::asset_ref_get(this.add(ENGINE_LEVEL_SCREENSHOT)),
                                    );
                                }),
                            ) as f32,
                        ]))
                        .store(dst);
                    })
                };
                {
                    let target = size;
                    view::Components::<2>::load(target)
                        .div(view::Components::<2>::splat(
                            *(size.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>(),
                        ))
                        .store(target)
                };
                {
                    let target = size;
                    view::Components::<2>::load(target)
                        .mul(view::Components::<2>::splat(
                            *graphics_2
                                .add(GRAPHICS_WINDOW_DIMS)
                                .wrapping_add(4)
                                .cast::<i32>() as f32,
                        ))
                        .store(target)
                };
                {
                    let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                    view::Components::<2>::load(tmp_18.create(|dst| {
                        (view::Components::<2>([
                            ((*graphics_2.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() as f32) * 0.5f32),
                            ((*graphics_2
                                .add(GRAPHICS_WINDOW_DIMS)
                                .wrapping_add(4)
                                .cast::<i32>() as f32)
                                * 0.5f32),
                        ]))
                        .store(dst);
                    }))
                    .store(where_value);
                }
                {
                    let tmp_19 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_20 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_21 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_22 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_23 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        modelview_mat,
                        tmp_23.create(|dst| {
                            ffi::glm_translate(
                                dst,
                                modelview_mat,
                                tmp_22.create(|dst| {
                                    ffi::init_tvec3(
                                        dst,
                                        tmp_19.put(
                                            *(where_value
                                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                                - (*(size.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * 0.5f32),
                                        ),
                                        tmp_20.put(
                                            *(where_value
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                                - (*(size.wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * 0.5f32),
                                        ),
                                        tmp_21.put(0i32),
                                    );
                                }),
                            );
                        }),
                    );
                }
                {
                    let tmp_24 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_25 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_26 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        modelview_mat,
                        tmp_26.create(|dst| {
                            ffi::glm_scale(
                                dst,
                                modelview_mat,
                                tmp_25.create(|dst| {
                                    ffi::init_tvec3_2(
                                        dst,
                                        size.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                                        size.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                                        tmp_24.put(1.0f32),
                                    );
                                }),
                            );
                        }),
                    );
                }
                {
                    let tmp_27 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_28 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_29 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_30 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_31 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        modelview_mat,
                        tmp_31.create(|dst| {
                            ffi::glm_translate(
                                dst,
                                modelview_mat,
                                tmp_30.create(|dst| {
                                    ffi::init_tvec3_2(
                                        dst,
                                        tmp_27.put(0.5f32),
                                        tmp_28.put(0.5f32),
                                        tmp_29.put(0.5f32),
                                    );
                                }),
                            );
                        }),
                    );
                }
                {
                    let tmp_32 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_33 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_34 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_35 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_36 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        modelview_mat,
                        tmp_36.create(|dst| {
                            ffi::glm_translate(
                                dst,
                                modelview_mat,
                                tmp_35.create(|dst| {
                                    ffi::init_tvec3_2(
                                        dst,
                                        tmp_32.put(-0.5f32),
                                        tmp_33.put(-0.5f32),
                                        tmp_34.put(-0.5f32),
                                    );
                                }),
                            );
                        }),
                    );
                }
                let mvp_mat_storage = std::pin::pin!(Storage::<64>::new(None));
                let mvp_mat = mvp_mat_storage.create(|dst| {
                    ffi::glm_detail_star(dst, proj_mat, modelview_mat);
                });
                static ONCE_VERTS: OnceValue<64> = OnceValue::new(None);
                let verts = ONCE_VERTS.get(|dst| {
                    {
                        zero_bytes(dst, 64);
                        *dst.add(0).cast::<f32>() = 0i32 as f32;
                        *dst.add(4).cast::<f32>() = 0i32 as f32;
                        *dst.add(8).cast::<f32>() = 0i32 as f32;
                        *dst.add(12).cast::<f32>() = 0i32 as f32;
                        *dst.add(16).cast::<f32>() = 1_f32;
                        *dst.add(20).cast::<f32>() = 0i32 as f32;
                        *dst.add(24).cast::<f32>() = 1_f32;
                        *dst.add(28).cast::<f32>() = 0i32 as f32;
                        *dst.add(32).cast::<f32>() = 1_f32;
                        *dst.add(36).cast::<f32>() = 1_f32;
                        *dst.add(40).cast::<f32>() = 1_f32;
                        *dst.add(44).cast::<f32>() = 1_f32;
                        *dst.add(48).cast::<f32>() = 0i32 as f32;
                        *dst.add(52).cast::<f32>() = 1_f32;
                        *dst.add(56).cast::<f32>() = 0i32 as f32;
                        *dst.add(60).cast::<f32>() = 1_f32;
                    };
                });
                static ONCE_INDICES: OnceValue<24> = OnceValue::new(None);
                let indices = ONCE_INDICES.get(|dst| {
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
                static ONCE_VERT_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
                let vert_vbo = ONCE_VERT_VBO.get(|dst| {
                    ffi::init_vbo_container(dst);
                });
                static ONCE_INDEX_VBO: OnceValue<20> =
                    OnceValue::new(Some(ffi::drop_vbo_container));
                let index_vbo = ONCE_INDEX_VBO.get(|dst| {
                    ffi::init_vbo_container(dst);
                });
                static mut vbo_filled: bool = false;
                if !vbo_filled {
                    ffi::vbo_container_fill(
                        vert_vbo,
                        ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                        64u64 as u32,
                        verts,
                    );
                    ffi::vbo_container_fill(
                        index_vbo,
                        ((K_VBO_ELEMENT as i32) | (K_VBO_STATIC as i32)) as i8,
                        24u64 as u32,
                        indices,
                    );
                    vbo_filled = true;
                }
                ffi::begin_textured_quad(shader_id, vert_vbo, index_vbo);
                let num_indices: i32 = 6i32;
                ffi::shaders_set_uniform_mat4(ffi::shaders_instance(), uniform_mvp_mat, mvp_mat);
                let color_storage = std::pin::pin!(Storage::<16>::new(None));
                let color = color_storage.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(base_color).0;
                        view::Components::<4>([v[0], v[1], v[2], 1.0f32])
                    })
                    .store(dst);
                });
                ffi::shaders_set_uniform_vec4(
                    ffi::shaders_instance(),
                    uniform_color,
                    color.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                );
                ffi::textures_bind_texture_3(
                    ffi::textures_instance(),
                    this.add(ENGINE_LEVEL_SCREENSHOT),
                    0i32,
                );
                ffi::graphics_draw_elements(
                    graphics_2,
                    4i32 as u32,
                    num_indices as u32,
                    5125i32 as u32,
                    NULL,
                );
                ffi::graphics_end_vertex_layout(graphics_2);
                ffi::graphics_bind_element_vbo(graphics_2, 0i32);
                ffi::graphics_bind_array_vbo(graphics_2, 0i32);
                ffi::graphics_reset_vertex_attrib_arrays(graphics_2);
            }
            {
                // no coloring
                let graphics_3: Ptr = ffi::graphics_instance();
                let shaders_2: Ptr = ffi::shaders_instance();
                let shader_id_2: i32 = {
                    let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_return_program(
                        shaders_2,
                        tmp_37.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"simple_2d #TEXTURE #FLIPPED #LOADING_LOGO"),
                            );
                        }),
                    )
                };
                ffi::shaders_create_program(shaders_2, shader_id_2);
                let uniform_mvp_mat_2: i32 = {
                    let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_return_shader_variable(
                        shaders_2,
                        tmp_38.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"mvp_mat"));
                        }),
                        shader_id_2,
                    )
                };
                let uniform_color_2: i32 = {
                    let tmp_39 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_return_shader_variable(
                        shaders_2,
                        tmp_39.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"color"));
                        }),
                        shader_id_2,
                    )
                };
                let uniform_time: i32 = {
                    let tmp_40 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_return_shader_variable(
                        shaders_2,
                        tmp_40.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"time"));
                        }),
                        shader_id_2,
                    )
                };
                ffi::shaders_set_program(shaders_2, shader_id_2);
                let gl_state_2_storage = std::pin::pin!(Storage::<20>::new(None));
                let gl_state_2 = gl_state_2_storage.create(|dst| {
                    ffi::init_gl_state(dst);
                });
                *gl_state_2.add(GL_STATE_BLEND).cast::<bool>() = true;
                *gl_state_2.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
                *gl_state_2.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
                *gl_state_2.add(GL_STATE_DEPTH_TEST).cast::<bool>() = false;
                ffi::graphics_set_gl_state(graphics_3, gl_state_2);
                let proj_mat_2_storage = std::pin::pin!(Storage::<64>::new(None));
                let proj_mat_2 = proj_mat_2_storage.create(|dst| {
                    ffi::init_tmat4x4(dst);
                });
                {
                    let tmp_41 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_42 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_43 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_44 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_45 = std::pin::pin!(Storage::<64>::new(None));
                    let tmp_46 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        proj_mat_2,
                        tmp_46.create(|dst| {
                            ffi::reverse_z(
                                dst,
                                tmp_45.create(|dst| {
                                    ffi::glm_ortho(
                                        dst,
                                        tmp_41.put(0.0f32),
                                        tmp_42.put(
                                            *graphics_3.add(GRAPHICS_WINDOW_DIMS).cast::<i32>()
                                                as f32,
                                        ),
                                        tmp_43.put(0.0f32),
                                        tmp_44.put(
                                            *graphics_3
                                                .add(GRAPHICS_WINDOW_DIMS)
                                                .wrapping_add(4)
                                                .cast::<i32>()
                                                as f32,
                                        ),
                                    );
                                }),
                            );
                        }),
                    );
                }
                let modelview_mat_2_storage = std::pin::pin!(Storage::<64>::new(None));
                let modelview_mat_2 = {
                    let tmp_47 = std::pin::pin!(Storage::<4>::new(None));
                    modelview_mat_2_storage.create(|dst| {
                        ffi::init_tmat4x4_3(dst, tmp_47.put(1.0f32));
                    })
                };
                let where_value_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let where_value_2 = where_value_2_storage.create(|dst| {
                    (view::Components::<2>::splat(0.0)).store(dst);
                });
                let size_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let size_2 = size_2_storage.create(|dst| {
                    (view::Components::<2>::splat(
                        (*graphics_3
                            .add(GRAPHICS_WINDOW_DIMS)
                            .wrapping_add(4)
                            .cast::<i32>() as f32)
                            * 0.1_f32,
                    ))
                    .store(dst);
                });
                {
                    let tmp_48 = std::pin::pin!(Storage::<8>::new(None));
                    view::Components::<2>::load(tmp_48.create(|dst| {
                        (view::Components::<2>([
                            ((*graphics_3.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() as f32) * 0.5f32),
                            ((*graphics_3
                                .add(GRAPHICS_WINDOW_DIMS)
                                .wrapping_add(4)
                                .cast::<i32>() as f32)
                                * 0.1_f32),
                        ]))
                        .store(dst);
                    }))
                    .store(where_value_2);
                }
                {
                    let tmp_49 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_50 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_51 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_52 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_53 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        modelview_mat_2,
                        tmp_53.create(|dst| {
                            ffi::glm_translate(
                                dst,
                                modelview_mat_2,
                                tmp_52.create(|dst| {
                                    ffi::init_tvec3(
                                        dst,
                                        tmp_49.put(
                                            *(where_value_2
                                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                                - (*(size_2.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * 0.5f32),
                                        ),
                                        tmp_50.put(
                                            *(where_value_2
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                                - (*(size_2.wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * 0.5f32),
                                        ),
                                        tmp_51.put(0i32),
                                    );
                                }),
                            );
                        }),
                    );
                }
                {
                    let tmp_54 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_55 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_56 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        modelview_mat_2,
                        tmp_56.create(|dst| {
                            ffi::glm_scale(
                                dst,
                                modelview_mat_2,
                                tmp_55.create(|dst| {
                                    ffi::init_tvec3_2(
                                        dst,
                                        size_2.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                                        size_2.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                                        tmp_54.put(1.0f32),
                                    );
                                }),
                            );
                        }),
                    );
                }
                {
                    let tmp_57 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_58 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_59 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_60 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_61 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        modelview_mat_2,
                        tmp_61.create(|dst| {
                            ffi::glm_translate(
                                dst,
                                modelview_mat_2,
                                tmp_60.create(|dst| {
                                    ffi::init_tvec3_2(
                                        dst,
                                        tmp_57.put(0.5f32),
                                        tmp_58.put(0.5f32),
                                        tmp_59.put(0.5f32),
                                    );
                                }),
                            );
                        }),
                    );
                }
                {
                    let tmp_62 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_63 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_64 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_65 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_66 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        modelview_mat_2,
                        tmp_66.create(|dst| {
                            ffi::glm_translate(
                                dst,
                                modelview_mat_2,
                                tmp_65.create(|dst| {
                                    ffi::init_tvec3_2(
                                        dst,
                                        tmp_62.put(-0.5f32),
                                        tmp_63.put(-0.5f32),
                                        tmp_64.put(-0.5f32),
                                    );
                                }),
                            );
                        }),
                    );
                }
                let mvp_mat_2_storage = std::pin::pin!(Storage::<64>::new(None));
                let mvp_mat_2 = mvp_mat_2_storage.create(|dst| {
                    ffi::glm_detail_star(dst, proj_mat_2, modelview_mat_2);
                });
                static ONCE_VERTS_2: OnceValue<64> = OnceValue::new(None);
                let verts_2 = ONCE_VERTS_2.get(|dst| {
                    {
                        zero_bytes(dst, 64);
                        *dst.add(0).cast::<f32>() = 0i32 as f32;
                        *dst.add(4).cast::<f32>() = 0i32 as f32;
                        *dst.add(8).cast::<f32>() = 0i32 as f32;
                        *dst.add(12).cast::<f32>() = 0i32 as f32;
                        *dst.add(16).cast::<f32>() = 1_f32;
                        *dst.add(20).cast::<f32>() = 0i32 as f32;
                        *dst.add(24).cast::<f32>() = 1_f32;
                        *dst.add(28).cast::<f32>() = 0i32 as f32;
                        *dst.add(32).cast::<f32>() = 1_f32;
                        *dst.add(36).cast::<f32>() = 1_f32;
                        *dst.add(40).cast::<f32>() = 1_f32;
                        *dst.add(44).cast::<f32>() = 1_f32;
                        *dst.add(48).cast::<f32>() = 0i32 as f32;
                        *dst.add(52).cast::<f32>() = 1_f32;
                        *dst.add(56).cast::<f32>() = 0i32 as f32;
                        *dst.add(60).cast::<f32>() = 1_f32;
                    };
                });
                static ONCE_INDICES_2: OnceValue<24> = OnceValue::new(None);
                let indices_2 = ONCE_INDICES_2.get(|dst| {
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
                static ONCE_VERT_VBO_2: OnceValue<20> =
                    OnceValue::new(Some(ffi::drop_vbo_container));
                let vert_vbo_2 = ONCE_VERT_VBO_2.get(|dst| {
                    ffi::init_vbo_container(dst);
                });
                static ONCE_INDEX_VBO_2: OnceValue<20> =
                    OnceValue::new(Some(ffi::drop_vbo_container));
                let index_vbo_2 = ONCE_INDEX_VBO_2.get(|dst| {
                    ffi::init_vbo_container(dst);
                });
                static mut vbo_filled_2: bool = false;
                if !vbo_filled_2 {
                    ffi::vbo_container_fill(
                        vert_vbo_2,
                        ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                        64u64 as u32,
                        verts_2,
                    );
                    ffi::vbo_container_fill(
                        index_vbo_2,
                        ((K_VBO_ELEMENT as i32) | (K_VBO_STATIC as i32)) as i8,
                        24u64 as u32,
                        indices_2,
                    );
                    vbo_filled_2 = true;
                }
                ffi::begin_textured_quad(shader_id_2, vert_vbo_2, index_vbo_2);
                let num_indices_2: i32 = 6i32;
                ffi::shaders_set_uniform_mat4(
                    ffi::shaders_instance(),
                    uniform_mvp_mat_2,
                    mvp_mat_2,
                );
                let color_2_storage = std::pin::pin!(Storage::<16>::new(None));
                let color_2 = color_2_storage.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(base_color).0;
                        view::Components::<4>([v[0], v[1], v[2], 1.0f32])
                    })
                    .store(dst);
                });
                ffi::shaders_set_uniform_vec4(
                    ffi::shaders_instance(),
                    uniform_color_2,
                    color_2.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                );
                {
                    let tmp_67 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::shaders_set_uniform_float_2(
                        ffi::shaders_instance(),
                        uniform_time,
                        tmp_67.put((ffi::sdl_get_ticks() as f32) / 1000.0f32),
                    );
                }
                {
                    let tmp_68 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::textures_bind_texture_2(
                        ffi::textures_instance(),
                        tmp_68.create(|dst| {
                            ffi::texture_asset_get_texture_ref(
                                dst,
                                ffi::asset_ref_get(this.add(ENGINE_LOADING_SCREEN_OG_LOGO)),
                            );
                        }),
                        0i32,
                    );
                }
                ffi::graphics_draw_elements(
                    graphics_3,
                    4i32 as u32,
                    num_indices_2 as u32,
                    5125i32 as u32,
                    NULL,
                );
                ffi::graphics_end_vertex_layout(graphics_3);
                ffi::graphics_bind_element_vbo(graphics_3, 0i32);
                ffi::graphics_bind_array_vbo(graphics_3, 0i32);
                ffi::graphics_reset_vertex_attrib_arrays(graphics_3);
            }
        }
        // Draw technical loading text
        if (!(*this.add(ENGINE_LEVEL_HAS_SCREENSHOT).cast::<bool>())
            && ((*this.add(ENGINE_LOAD_SCREEN_TIP).cast::<i8>() as i32) == (0i8 as i32)))
            || (((*this.add(ENGINE_LOAD_SCREEN_TIP).cast::<i8>() as i32) == (0i8 as i32))
                && ffi::online_is_active(ffi::online_instance()))
        {
            let font_height: i32 = (ffi::font_renderer_get_font_info(
                this.add(ENGINE_FONT_RENDERER),
                0i32,
                INFO_HEIGHT,
            ))
            .wrapping_div(64i32);
            {
                let mut i: i32 = 0i32;
                while i < 20i32 {
                    {
                        let pos_storage = std::pin::pin!(Storage::<8>::new(None));
                        let pos = pos_storage.create(|dst| {
                            {
                                zero_bytes(dst, 8);
                                *dst.add(0).cast::<i32>() = 20i32;
                                *dst.add(4).cast::<i32>() = ((*graphics
                                    .add(GRAPHICS_WINDOW_DIMS)
                                    .wrapping_add(4)
                                    .cast::<i32>())
                                .wrapping_sub(20i32))
                                .wrapping_sub(font_height.wrapping_mul(i));
                            };
                        });
                        *ffi::global_g_text_atlas_renderer()
                            .add(TEXT_ATLAS_RENDERER_NUM_CHARACTERS)
                            .cast::<i32>() = 0i32;
                        ffi::text_atlas_renderer_add_text(
                            ffi::global_g_text_atlas_renderer(),
                            array_element::<40>(
                                ffi::global_g_text_atlas(),
                                K_TEXT_ATLAS_MONO as isize,
                            ),
                            array_element::<1>(
                                ffi::global_native_loading_text().add(NATIVE_LOADING_TEXT_BUF),
                                256i32.wrapping_mul(i) as isize,
                            ),
                            pos,
                            this.add(ENGINE_FONT_RENDERER),
                            u32::MAX,
                        );
                        {
                            let tmp_69 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::text_atlas_renderer_draw(
                                ffi::global_g_text_atlas_renderer(),
                                array_element::<40>(
                                    ffi::global_g_text_atlas(),
                                    K_TEXT_ATLAS_MONO as isize,
                                ),
                                graphics,
                                K_TEXT_SHADOW as i8,
                                tmp_69.create(|dst| {
                                    (view::Components::<4>::splat(1.0f32)).store(dst);
                                }),
                            );
                        }
                        ffi::textures_invalidate_bind_cache(ffi::textures_instance());
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
        {
            let font_size: i32 = {
                crate::math::scalar::maximum::<i32>(
                    18i32,
                    crate::math::scalar::minimum::<i32>(
                        (*ffi::graphics_instance()
                            .add(GRAPHICS_WINDOW_DIMS)
                            .wrapping_add(4)
                            .cast::<i32>())
                        .wrapping_div(30i32),
                        (*ffi::graphics_instance()
                            .add(GRAPHICS_WINDOW_DIMS)
                            .cast::<i32>())
                        .wrapping_div(50i32),
                    ),
                )
            };
            let metrics_storage = std::pin::pin!(Storage::<28>::new(None));
            let metrics = {
                let tmp_73 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_74 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                metrics_storage.create(|dst| {
                    ffi::as_text_context_as_get_text_atlas_metrics(
                        dst,
                        ffi::global_g_as_text_context(),
                        tmp_73.create(|dst| {
                            ffi::init_basic_string(dst, *ffi::global_font_path().cast::<Ptr>());
                        }),
                        font_size,
                        0i32,
                        tmp_74.create(|dst| {
                            ffi::init_basic_string(dst, this.add(ENGINE_LOAD_SCREEN_TIP));
                        }),
                    );
                })
            };
            let pos_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let pos_2 = pos_2_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<i32>() =
                        ((*graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>()).wrapping_div(2i32))
                            .wrapping_sub(
                                (*metrics
                                    .add(TEXT_METRICS_BOUNDS)
                                    .wrapping_add(8)
                                    .cast::<i32>())
                                .wrapping_div(2i32),
                            );
                    *dst.add(4).cast::<i32>() = ((*graphics
                        .add(GRAPHICS_WINDOW_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>())
                    .wrapping_div(2i32))
                    .wrapping_sub(font_size.wrapping_div(2i32));
                };
            });
            {
                let tmp_75 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_76 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_77 = std::pin::pin!(Storage::<16>::new(None));
                ffi::as_text_context_as_draw_text_atlas(
                    ffi::global_g_as_text_context(),
                    tmp_75.create(|dst| {
                        ffi::init_basic_string(dst, *ffi::global_font_path().cast::<Ptr>());
                    }),
                    font_size,
                    0i32,
                    tmp_76.create(|dst| {
                        ffi::init_basic_string(dst, this.add(ENGINE_LOAD_SCREEN_TIP));
                    }),
                    *pos_2.cast::<i32>(),
                    *pos_2.wrapping_add(4).cast::<i32>(),
                    crate::view::Components::<4>::load(tmp_77.create(|dst| {
                        ({
                            let v = view::Components::<3>::load(base_color).0;
                            view::Components::<4>([v[0], v[1], v[2], 1.0f32])
                        })
                        .store(dst);
                    })),
                );
            }
            ffi::textures_invalidate_bind_cache(ffi::textures_instance());
        }
        ffi::textures_invalidate_bind_cache(ffi::textures_instance());
        ffi::graphics_swap_to_screen(graphics);
        ffi::graphics_clear_gl_state(graphics);
    }
}

// Engine::SetViewportForCamera
pub(crate) unsafe extern "C" fn engine_set_viewport_for_camera(
    this: Ptr,
    which_cam: i32,
    num_screens: i32,
    screen_type: u32,
) {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        let rect_storage = std::pin::pin!(Storage::<16>::new(None));
        let rect = rect_storage.create(|dst| {
            ffi::local_viewports_for_player(dst, which_cam, num_screens);
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp.create(|dst| {
                (view::Components::<2>([
                    *rect.add(RECT_LEFT).cast::<f32>(),
                    *rect.add(RECT_BOTTOM).cast::<f32>(),
                ]))
                .store(dst);
            }))
            .store(this.add(ENGINE_ACTIVE_SCREEN_START));
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp_2.create(|dst| {
                (view::Components::<2>([
                    *rect.add(RECT_RIGHT).cast::<f32>(),
                    *rect.add(RECT_TOP).cast::<f32>(),
                ]))
                .store(dst);
            }))
            .store(this.add(ENGINE_ACTIVE_SCREEN_END));
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            ffi::graphics_start_draw(
                graphics,
                crate::view::Components::<2>::load(tmp_3.create(|dst| {
                    copy_bytes(this.add(ENGINE_ACTIVE_SCREEN_START), dst, 8);
                })),
                crate::view::Components::<2>::load(tmp_4.create(|dst| {
                    copy_bytes(this.add(ENGINE_ACTIVE_SCREEN_END), dst, 8);
                })),
                screen_type,
            );
        }
    }
}

// Engine::DrawCubeMap
pub(crate) unsafe extern "C" fn engine_draw_cube_map(
    this: Ptr,
    cube_map: Ptr,
    pos: Ptr,
    _scene_draw_type: u32,
) {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        let previous_camera_id: i32 = ffi::active_cameras_get_id();
        ffi::active_cameras_set_preview();
        // TODO: Why do we have to render the first one twice? Some state is messed up
        {
            let mut temp_i: i32 = 1i32.wrapping_neg();
            while temp_i < 6i32 {
                {
                    let _p3663 = crate::graphics::frame_timers::gpu_zone(c"Draw cubemap face");
                    let i: i32 = { crate::math::scalar::maximum::<i32>(0i32, temp_i) };
                    {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::graphics_start_draw(
                            graphics,
                            crate::view::Components::<2>::load(tmp_2.create(|dst| {
                                (view::Components::<2>([0.0f32, 0.0f32])).store(dst);
                            })),
                            crate::view::Components::<2>::load(tmp_3.create(|dst| {
                                (view::Components::<2>([128.0f32, 128.0f32])).store(dst);
                            })),
                            K_TEXTURE,
                        );
                    }
                    ffi::camera_set_flags(ffi::active_cameras_get(), K_PREVIEW_CAMERA as i32);
                    // Apply camera object settings to camera
                    let camera: Ptr = ffi::active_cameras_get();
                    // Set camera position
                    ffi::camera_set_pos(camera, pos);
                    // Set camera euler angles from rotation matrix
                    let rot_storage = std::pin::pin!(Storage::<64>::new(None));
                    let rot = rot_storage.create(|dst| {
                        ffi::get_cube_map_rotation(dst, i);
                    });
                    let front_storage = std::pin::pin!(Storage::<12>::new(None));
                    let front = {
                        let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                        front_storage.create(|dst| {
                            ffi::mat4_star_2(
                                rot,
                                tmp_4.create(|dst| {
                                    (view::Components::<3>([(0i32 as f32), (0i32 as f32), 1_f32]))
                                        .store(dst);
                                }),
                            )
                            .store(dst);
                        })
                    };
                    let up_storage = std::pin::pin!(Storage::<12>::new(None));
                    let up = {
                        let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                        up_storage.create(|dst| {
                            ffi::mat4_star_2(
                                rot,
                                tmp_5.create(|dst| {
                                    (view::Components::<3>([(0i32 as f32), 1_f32, (0i32 as f32)]))
                                        .store(dst);
                                }),
                            )
                            .store(dst);
                        })
                    };
                    let expected_right_storage = std::pin::pin!(Storage::<12>::new(None));
                    let expected_right = {
                        let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                        expected_right_storage.create(|dst| {
                            ffi::normalize(
                                dst,
                                tmp_7.create(|dst| {
                                    view::Components::<3>::load(front)
                                        .cross(view::Components::<3>::load(tmp_6.create(|dst| {
                                            (view::Components::<3>([
                                                (0i32 as f32),
                                                1_f32,
                                                (0i32 as f32),
                                            ]))
                                            .store(dst);
                                        })))
                                        .store(dst);
                                }),
                            );
                        })
                    };
                    let expected_up_storage = std::pin::pin!(Storage::<12>::new(None));
                    let expected_up = {
                        let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                        expected_up_storage.create(|dst| {
                            ffi::normalize(
                                dst,
                                tmp_8.create(|dst| {
                                    view::Components::<3>::load(expected_right)
                                        .cross(view::Components::<3>::load(front))
                                        .store(dst);
                                }),
                            );
                        })
                    };
                    let cam_storage = std::pin::pin!(Storage::<12>::new(None));
                    let cam = cam_storage.zeroed();
                    *cam.cast::<f32>() = (ffi::asinf(
                        *(front.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>(),
                    ) * -180.0f32)
                        / std::f32::consts::PI;
                    *cam.wrapping_add(4).cast::<f32>() = (ffi::atan2f(
                        *(front.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>(),
                        *(front.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>(),
                    ) * 180.0f32)
                        / std::f32::consts::PI;
                    *cam.wrapping_add(8).cast::<f32>() = (ffi::atan2f(
                        view::Components::<3>::load(up)
                            .dot(view::Components::<3>::load(expected_right)),
                        view::Components::<3>::load(up)
                            .dot(view::Components::<3>::load(expected_up)),
                    ) * 180.0f32)
                        / std::f32::consts::PI;
                    // Set rotation twice so we don't have to worry about interpolation
                    ffi::camera_set_x_rotation(camera, *cam.cast::<f32>());
                    ffi::camera_set_x_rotation(camera, *cam.cast::<f32>());
                    ffi::camera_set_y_rotation(camera, *cam.wrapping_add(4).cast::<f32>());
                    ffi::camera_set_y_rotation(camera, *cam.wrapping_add(4).cast::<f32>());
                    ffi::camera_set_z_rotation(camera, *cam.wrapping_add(8).cast::<f32>());
                    ffi::camera_set_z_rotation(camera, *cam.wrapping_add(8).cast::<f32>());
                    // Force true 90 degree fov
                    *camera.add(CAMERA_FLEXIBLE_FOV).cast::<bool>() = false;
                    ffi::camera_set_fov(camera, 90.0f32);
                    ffi::camera_set_distance(camera, 0.0f32);
                    ffi::engine_draw_scene(this, K_VIEWPORT, K_STRAIGHT, K_STATIC_ONLY);
                    ffi::level_draw(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                            .cast::<Ptr>(),
                    );
                    // (Overgrowth Online stage 5.0: the scene's colour into face i, BlitRenderTarget)
                    let face_storage = std::pin::pin!(Storage::<16>::new(None));
                    let face = face_storage.create(|dst| {
                        ffi::init_pixel_rect(dst, 0i32, 0i32, 128i32, 128i32);
                    });
                    {
                        let tmp_9 =
                            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                        ffi::graphics_blit_render_target_2(
                            graphics,
                            graphics.add(GRAPHICS_SCENE_TARGET),
                            0i32,
                            face,
                            ffi::render_target_color_2(
                                tmp_9.create(|dst| {
                                    ffi::init_render_target(dst);
                                }),
                                cube_map,
                                0i32,
                                i,
                            ),
                            0i32,
                            face,
                        );
                    }
                    *camera.add(CAMERA_FLEXIBLE_FOV).cast::<bool>() = true;
                }
                temp_i = temp_i.wrapping_add(1i32);
            }
        }
        ffi::active_cameras_set(previous_camera_id);
    }
}

// CalculateMulMat4Vec3
pub(crate) unsafe fn calculate_mul_mat4_vec3(
    transform: Ptr,
    vertex: Ptr,
) -> crate::view::Components<2> {
    unsafe {
        view::Components::<2>([
            ((((*(ffi::mat4_at(transform, 0i32.wrapping_add(4i32.wrapping_mul(0i32))))
                .cast::<f32>()
                * *(vertex.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
                + (*(ffi::mat4_at(transform, 0i32.wrapping_add(4i32.wrapping_mul(1i32))))
                    .cast::<f32>()
                    * *(vertex.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()))
                + (*(ffi::mat4_at(transform, 0i32.wrapping_add(4i32.wrapping_mul(2i32))))
                    .cast::<f32>()
                    * *(vertex.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()))
                + (*(ffi::mat4_at(transform, 0i32.wrapping_add(4i32.wrapping_mul(3i32))))
                    .cast::<f32>()
                    * 1.0f32)),
            ((((*(ffi::mat4_at(transform, 1i32.wrapping_add(4i32.wrapping_mul(0i32))))
                .cast::<f32>()
                * *(vertex.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
                + (*(ffi::mat4_at(transform, 1i32.wrapping_add(4i32.wrapping_mul(1i32))))
                    .cast::<f32>()
                    * *(vertex.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()))
                + (*(ffi::mat4_at(transform, 1i32.wrapping_add(4i32.wrapping_mul(2i32))))
                    .cast::<f32>()
                    * *(vertex.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()))
                + (*(ffi::mat4_at(transform, 1i32.wrapping_add(4i32.wrapping_mul(3i32))))
                    .cast::<f32>()
                    * 1.0f32)),
        ])
    }
}

// CalculateMinMax
pub(crate) unsafe extern "C" fn calculate_min_max(
    model_to_light_transform: Ptr,
    model: Ptr,
    out_min_max_bounds: Ptr,
) {
    unsafe {
        let result_min_max_bounds_storage = std::pin::pin!(Storage::<16>::new(None));
        let result_min_max_bounds = result_min_max_bounds_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<f32>() = 3.402_823_5E38_f32;
                *dst.add(4).cast::<f32>() = 3.402_823_5E38_f32;
                *dst.add(8).cast::<f32>() = -3.402_823_5E38_f32;
                *dst.add(12).cast::<f32>() = -3.402_823_5E38_f32;
            };
        });
        let bounding_corners_storage = std::pin::pin!(Storage::<96>::new(None));
        let bounding_corners = bounding_corners_storage.create(|dst| {
            {
                zero_bytes(dst, 96);
                copy_bytes(model.add(MODEL_MIN_COORDS), dst.add(0), 12);
                (view::Components::<3>([
                    *(model
                        .add(MODEL_MAX_COORDS)
                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                    *(model
                        .add(MODEL_MIN_COORDS)
                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                    *(model
                        .add(MODEL_MIN_COORDS)
                        .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                ]))
                .store(dst.add(12));
                (view::Components::<3>([
                    *(model
                        .add(MODEL_MIN_COORDS)
                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                    *(model
                        .add(MODEL_MAX_COORDS)
                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                    *(model
                        .add(MODEL_MIN_COORDS)
                        .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                ]))
                .store(dst.add(24));
                (view::Components::<3>([
                    *(model
                        .add(MODEL_MAX_COORDS)
                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                    *(model
                        .add(MODEL_MAX_COORDS)
                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                    *(model
                        .add(MODEL_MIN_COORDS)
                        .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                ]))
                .store(dst.add(36));
                (view::Components::<3>([
                    *(model
                        .add(MODEL_MIN_COORDS)
                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                    *(model
                        .add(MODEL_MIN_COORDS)
                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                    *(model
                        .add(MODEL_MAX_COORDS)
                        .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                ]))
                .store(dst.add(48));
                (view::Components::<3>([
                    *(model
                        .add(MODEL_MAX_COORDS)
                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                    *(model
                        .add(MODEL_MIN_COORDS)
                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                    *(model
                        .add(MODEL_MAX_COORDS)
                        .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                ]))
                .store(dst.add(60));
                (view::Components::<3>([
                    *(model
                        .add(MODEL_MIN_COORDS)
                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                    *(model
                        .add(MODEL_MAX_COORDS)
                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                    *(model
                        .add(MODEL_MAX_COORDS)
                        .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                ]))
                .store(dst.add(72));
                copy_bytes(model.add(MODEL_MAX_COORDS), dst.add(84), 12);
            };
        });
        {
            let range1: Ptr = bounding_corners;
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((8i64 as isize) * 12);
            while begin1 != end1 {
                {
                    let bounding_corner: Ptr = begin1;
                    {
                        let light_space_vert_storage = std::pin::pin!(Storage::<8>::new(None));
                        let light_space_vert = light_space_vert_storage.create(|dst| {
                            ffi::calculate_mul_mat4_vec3(model_to_light_transform, bounding_corner)
                                .store(dst);
                        });
                        *result_min_max_bounds.cast::<f32>() = crate::math::scalar::minimum::<f32>(
                            (light_space_vert.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                .cast::<f32>()
                                .read(),
                            (result_min_max_bounds).cast::<f32>().read(),
                        );
                        *result_min_max_bounds.wrapping_add(4).cast::<f32>() =
                            crate::math::scalar::minimum::<f32>(
                                (light_space_vert.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                    .read(),
                                (result_min_max_bounds.wrapping_add(4)).cast::<f32>().read(),
                            );
                        *result_min_max_bounds.wrapping_add(8).cast::<f32>() =
                            crate::math::scalar::maximum::<f32>(
                                (light_space_vert.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                    .read(),
                                (result_min_max_bounds.wrapping_add(8)).cast::<f32>().read(),
                            );
                        *result_min_max_bounds.wrapping_add(12).cast::<f32>() =
                            crate::math::scalar::maximum::<f32>(
                                (light_space_vert.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                    .read(),
                                (result_min_max_bounds.wrapping_add(12))
                                    .cast::<f32>()
                                    .read(),
                            );
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 12);
            }
        }
        ffi::memcpy(out_min_max_bounds, result_min_max_bounds, 16u64);
    }
}

// DrawShadowCache
pub(crate) unsafe extern "C" fn draw_shadow_cache(proj_view_matrix: Ptr, special: Ptr) {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
        let gl_state = gl_state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = true;
        *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = true;
        *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = true;
        *gl_state.add(GL_STATE_BLEND).cast::<bool>() = false;
        ffi::graphics_set_gl_state(graphics, gl_state);
        let k_buf_size: i32 = 512i32;
        let shader_name_storage = std::pin::pin!(Storage::<512>::new(None));
        let shader_name = shader_name_storage.zeroed();
        ffi::format_string(shader_name, k_buf_size, c_text(c"shadow%s"), special);
        let shader_id: i32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_program(
                shaders,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, shader_name);
                }),
            )
        };
        ffi::shaders_set_program(shaders, shader_id);
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4_2(
                shaders,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"projection_view_mat"));
                }),
                ffi::mat4_as_const_float(proj_view_matrix),
            );
        }
        // Overgrowth Online (GL 4.6 stage 2.4): the cache's positions
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(layout, c_text(c"vert"), 0i32 as u32, 3i32);
        }
        let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
        let vbos = vbos_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() = ffi::global_shadow_cache_verts_vbo();
            };
        });
        ffi::graphics_begin_vertex_layout(
            graphics,
            layout,
            shader_id,
            vbos,
            ffi::vbo_container_id(ffi::global_shadow_cache_indices_vbo()),
        );
        ffi::graphics_draw_elements(
            graphics,
            4i32 as u32,
            view::elements::<4>(ffi::global_shadow_cache_indices()).len() as u32,
            5125i32 as u32,
            NULL,
        );
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
    }
}

// UpdateShadowCache
pub(crate) unsafe extern "C" fn update_shadow_cache(scenegraph: Ptr) -> bool {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        let textures: Ptr = ffi::textures_instance();
        let shaders: Ptr = ffi::shaders_instance();
        // Get basis from light perspective
        let light_dir_storage = std::pin::pin!(Storage::<12>::new(None));
        let light_dir = light_dir_storage.create(|dst| {
            copy_bytes(
                scenegraph
                    .add(SCENE_GRAPH_PRIMARY_LIGHT)
                    .add(SCENE_LIGHT_POS),
                dst,
                12,
            );
        });
        let light_to_world_basis_storage = std::pin::pin!(Storage::<36>::new(None));
        let light_to_world_basis =
            light_to_world_basis_storage.create(|dst| crate::math::values::clear::<9>(dst));
        view::Components::<3>::load(light_dir).store(light_to_world_basis.wrapping_add(24));
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_3.create(|dst| {
                ffi::normalize(
                    dst,
                    tmp_2.create(|dst| {
                        view::Components::<3>::load(tmp.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), 1_f32, (0i32 as f32)]))
                                .store(dst);
                        }))
                        .cross(view::Components::<3>::load(
                            light_to_world_basis.wrapping_add(24),
                        ))
                        .store(dst);
                    }),
                );
            }))
            .store(light_to_world_basis);
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_5.create(|dst| {
                ffi::normalize(
                    dst,
                    tmp_4.create(|dst| {
                        view::Components::<3>::load(light_to_world_basis)
                            .cross(view::Components::<3>::load(
                                light_to_world_basis.wrapping_add(24),
                            ))
                            .store(dst);
                    }),
                );
            }))
            .store(light_to_world_basis.wrapping_add(12));
        }
        let light_to_world_transform_storage = std::pin::pin!(Storage::<64>::new(None));
        let light_to_world_transform = light_to_world_transform_storage.create(|dst| {
            ffi::init_mat4_3(
                dst,
                *(light_to_world_basis.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                *(light_to_world_basis.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                *(light_to_world_basis.wrapping_offset((2i32 as isize).wrapping_mul(4)))
                    .cast::<f32>(),
                0.0f32,
                *(light_to_world_basis
                    .wrapping_add(12)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>(),
                *(light_to_world_basis
                    .wrapping_add(12)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>(),
                *(light_to_world_basis
                    .wrapping_add(12)
                    .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                .cast::<f32>(),
                0.0f32,
                *(light_to_world_basis
                    .wrapping_add(24)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>(),
                *(light_to_world_basis
                    .wrapping_add(24)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>(),
                *(light_to_world_basis
                    .wrapping_add(24)
                    .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                .cast::<f32>(),
                0.0f32,
                0.0f32,
                0.0f32,
                0.0f32,
                1.0f32,
            );
        });
        let world_to_light_transform_storage = std::pin::pin!(Storage::<64>::new(None));
        let world_to_light_transform = world_to_light_transform_storage.create(|dst| {
            ffi::transpose(dst, light_to_world_transform);
        });
        // Get bounds of scene in light space
        let k_max_updates_per_frame: i32 = 32i32;
        let mut max_updates_hit: bool = false;
        let mut current_update_count: i32 = 0i32;
        if *ffi::global_shadow_cache_dirty_sun_moved().cast::<bool>() {
            // Dirty all objects once, so iterative processing can clean them up
            {
                let range2: Ptr =
                    scenegraph.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES_SHADOW_CACHE_BOUNDS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<20>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<20>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let lb: Ptr = view::cursor(begin2);
                        {
                            if !(*lb
                                .add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_IGNORED)
                                .cast::<bool>())
                            {
                                *lb.add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_CALCULATED)
                                    .cast::<bool>() = false;
                            }
                        }
                    }
                    view::advance_cursor(begin2, 20);
                }
            }
            {
                let range2_2: Ptr = scenegraph.add(SCENE_GRAPH_TERRAIN_OBJECTS_SHADOW_CACHE_BOUNDS);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<20>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<20>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let lb_2: Ptr = view::cursor(begin2_2);
                        {
                            *lb_2
                                .add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_CALCULATED)
                                .cast::<bool>() = false;
                        }
                    }
                    view::advance_cursor(begin2_2, 20);
                }
            }
        }
        let bounds_storage = std::pin::pin!(Storage::<16>::new(None));
        let bounds = bounds_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<f32>() = 3.402_823_5E38_f32;
                *dst.add(4).cast::<f32>() = 3.402_823_5E38_f32;
                *dst.add(8).cast::<f32>() = -3.402_823_5E38_f32;
                *dst.add(12).cast::<f32>() = -3.402_823_5E38_f32;
            };
        });
        {
            let mut i: u64 = 0i32 as u64;
            let len: u64 =
                view::elements::<8>(scenegraph.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES)).len();
            'cycle_3: while (i < len) && !max_updates_hit {
                {
                    let eo: Ptr =
                        *(view::elements::<8>(scenegraph.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES))
                            .get(i))
                        .cast::<Ptr>();
                    let lb_3: Ptr = view::elements::<20>(
                        scenegraph.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES_SHADOW_CACHE_BOUNDS),
                    )
                    .get(i);
                    *lb_3
                        .add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_IGNORED)
                        .cast::<bool>() = *eo.add(ENV_OBJECT_ATTACHED).cast::<Ptr>() != NULL;
                    if !(*lb_3
                        .add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_IGNORED)
                        .cast::<bool>())
                    {
                        if !(*lb_3
                            .add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_CALCULATED)
                            .cast::<bool>())
                            || *ffi::global_shadow_cache_dirty_level_loaded().cast::<bool>()
                        {
                            let env_model: Ptr = ffi::env_object_get_model(eo);
                            let model_to_world_transform: Ptr = ffi::object_get_transform(eo);
                            {
                                let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::calculate_min_max(
                                    tmp_6.create(|dst| {
                                        ffi::mat4_star(
                                            dst,
                                            world_to_light_transform,
                                            model_to_world_transform,
                                        );
                                    }),
                                    env_model,
                                    lb_3.add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MIN_BOUNDS),
                                );
                            }
                            *lb_3
                                .add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_CALCULATED)
                                .cast::<bool>() = true;
                            current_update_count = current_update_count.wrapping_add(1i32);
                        }
                    }
                    if (!(*ffi::global_shadow_cache_dirty_level_loaded().cast::<bool>())
                        && (current_update_count == k_max_updates_per_frame))
                        && (i.wrapping_add(1i32 as u64) < len)
                    {
                        max_updates_hit = true;
                        break 'cycle_3;
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        {
            let mut i_2: u64 = 0i32 as u64;
            let len_2: u64 = view::elements::<8>(scenegraph.add(SCENE_GRAPH_TERRAIN_OBJECTS)).len();
            'cycle_4: while (i_2 < len_2) && !max_updates_hit {
                {
                    let to: Ptr =
                        *(view::elements::<8>(scenegraph.add(SCENE_GRAPH_TERRAIN_OBJECTS))
                            .get(i_2))
                        .cast::<Ptr>();
                    let lb_4: Ptr = view::elements::<20>(
                        scenegraph.add(SCENE_GRAPH_TERRAIN_OBJECTS_SHADOW_CACHE_BOUNDS),
                    )
                    .get(i_2);
                    if !(*lb_4
                        .add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_CALCULATED)
                        .cast::<bool>())
                        || *ffi::global_shadow_cache_dirty_level_loaded().cast::<bool>()
                    {
                        let env_model_2: Ptr = ffi::terrain_object_get_model(to);
                        let model_to_world_transform_2: Ptr = ffi::object_get_transform(to);
                        {
                            let tmp_7 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::calculate_min_max(
                                tmp_7.create(|dst| {
                                    ffi::mat4_star(
                                        dst,
                                        world_to_light_transform,
                                        model_to_world_transform_2,
                                    );
                                }),
                                env_model_2,
                                lb_4.add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MIN_BOUNDS),
                            );
                        }
                        *lb_4
                            .add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_CALCULATED)
                            .cast::<bool>() = true;
                        current_update_count = current_update_count.wrapping_add(1i32);
                    }
                    if (!(*ffi::global_shadow_cache_dirty_level_loaded().cast::<bool>())
                        && (current_update_count == k_max_updates_per_frame))
                        && (i_2.wrapping_add(1i32 as u64) < len_2)
                    {
                        max_updates_hit = true;
                        break 'cycle_4;
                    }
                }
                i_2 = i_2.wrapping_add(1u64);
            }
        }
        if *ffi::global_shadow_cache_dirty_level_loaded().cast::<bool>() || !max_updates_hit {
            {
                let range2_3: Ptr =
                    scenegraph.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES_SHADOW_CACHE_BOUNDS);
                let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_3 = begin2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<20>(range2_3).first);
                });
                let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_3 = end2_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<20>(range2_3).last);
                });
                while view::cursor(begin2_3) != view::cursor(end2_3) {
                    {
                        let lb_5: Ptr = view::cursor(begin2_3);
                        {
                            if !(*lb_5
                                .add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_IS_IGNORED)
                                .cast::<bool>())
                            {
                                *bounds.cast::<f32>() = crate::math::scalar::minimum::<f32>(
                                    (lb_5.add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MIN_BOUNDS))
                                        .cast::<f32>()
                                        .read(),
                                    (bounds).cast::<f32>().read(),
                                );
                                *bounds.wrapping_add(4).cast::<f32>() =
                                    crate::math::scalar::minimum::<f32>(
                                        (lb_5
                                            .add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MIN_BOUNDS)
                                            .wrapping_add(4))
                                        .cast::<f32>()
                                        .read(),
                                        (bounds.wrapping_add(4)).cast::<f32>().read(),
                                    );
                                *bounds.wrapping_add(8).cast::<f32>() =
                                    crate::math::scalar::maximum::<f32>(
                                        (lb_5.add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MAX_BOUNDS))
                                            .cast::<f32>()
                                            .read(),
                                        (bounds.wrapping_add(8)).cast::<f32>().read(),
                                    );
                                *bounds.wrapping_add(12).cast::<f32>() =
                                    crate::math::scalar::maximum::<f32>(
                                        (lb_5
                                            .add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MAX_BOUNDS)
                                            .wrapping_add(4))
                                        .cast::<f32>()
                                        .read(),
                                        (bounds.wrapping_add(12)).cast::<f32>().read(),
                                    );
                            }
                        }
                    }
                    view::advance_cursor(begin2_3, 20);
                }
            }
            {
                let range2_4: Ptr = scenegraph.add(SCENE_GRAPH_TERRAIN_OBJECTS_SHADOW_CACHE_BOUNDS);
                let begin2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_4 = begin2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<20>(range2_4).first);
                });
                let end2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_4 = end2_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<20>(range2_4).last);
                });
                while view::cursor(begin2_4) != view::cursor(end2_4) {
                    {
                        let lb_6: Ptr = view::cursor(begin2_4);
                        {
                            *bounds.cast::<f32>() = crate::math::scalar::minimum::<f32>(
                                (lb_6.add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MIN_BOUNDS))
                                    .cast::<f32>()
                                    .read(),
                                (bounds).cast::<f32>().read(),
                            );
                            *bounds.wrapping_add(4).cast::<f32>() =
                                crate::math::scalar::minimum::<f32>(
                                    (lb_6
                                        .add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MIN_BOUNDS)
                                        .wrapping_add(4))
                                    .cast::<f32>()
                                    .read(),
                                    (bounds.wrapping_add(4)).cast::<f32>().read(),
                                );
                            *bounds.wrapping_add(8).cast::<f32>() =
                                crate::math::scalar::maximum::<f32>(
                                    (lb_6.add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MAX_BOUNDS))
                                        .cast::<f32>()
                                        .read(),
                                    (bounds.wrapping_add(8)).cast::<f32>().read(),
                                );
                            *bounds.wrapping_add(12).cast::<f32>() =
                                crate::math::scalar::maximum::<f32>(
                                    (lb_6
                                        .add(SHADOW_CACHE_OBJECT_LIGHT_BOUNDS_MAX_BOUNDS)
                                        .wrapping_add(4))
                                    .cast::<f32>()
                                    .read(),
                                    (bounds.wrapping_add(12)).cast::<f32>().read(),
                                );
                        }
                    }
                    view::advance_cursor(begin2_4, 20);
                }
            }
        }
        if max_updates_hit {
            return false;
        }
        {
            let camera: Ptr = ffi::active_cameras_get();
            let num_shadow_view_frustum_planes: i32 = 6i32;
            let shadow_view_frustum_planes_storage = std::pin::pin!(Storage::<96>::new(None));
            let shadow_view_frustum_planes =
                shadow_view_frustum_planes_storage.create(|dst| ffi::init_array_vec4(dst));
            ffi::graphics_set_color_mask(ffi::graphics_instance(), false, false, false, false);
            *graphics.add(GRAPHICS_DRAWING_SHADOW).cast::<bool>() = true;
            ffi::graphics_push_render_target(graphics);
            ffi::graphics_bind_render_target_4(
                graphics,
                graphics.add(GRAPHICS_STATIC_SHADOW_TARGET),
            );
            ffi::graphics_push_viewport(graphics);
            ffi::graphics_set_scissor_test(ffi::graphics_instance(), true);
            let shadow_size: f32 = {
                crate::math::scalar::maximum::<f32>(
                    *bounds.wrapping_add(8).cast::<f32>() - *bounds.cast::<f32>(),
                    *bounds.wrapping_add(12).cast::<f32>() - *bounds.wrapping_add(4).cast::<f32>(),
                )
            };
            let shadow_center_storage = std::pin::pin!(Storage::<12>::new(None));
            let shadow_center = {
                let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                shadow_center_storage.create(|dst| {
                    view::Components::<3>::load(tmp_10.create(|dst| {
                        view::Components::<3>::load(light_to_world_basis)
                            .mul(view::Components::<3>::splat(
                                (*bounds.cast::<f32>() + *bounds.wrapping_add(8).cast::<f32>())
                                    * 0.5f32,
                            ))
                            .store(dst);
                    }))
                    .add(view::Components::<3>::load(tmp_11.create(|dst| {
                        view::Components::<3>::load(light_to_world_basis.wrapping_add(12))
                            .mul(view::Components::<3>::splat(
                                (*bounds.wrapping_add(4).cast::<f32>()
                                    + *bounds.wrapping_add(12).cast::<f32>())
                                    * 0.5f32,
                            ))
                            .store(dst);
                    })))
                    .store(dst);
                })
            };
            let light_space_center_storage = std::pin::pin!(Storage::<12>::new(None));
            let light_space_center = light_space_center_storage.create(|dst| {
                (view::Components::<3>([
                    view::Components::<3>::load(shadow_center)
                        .dot(view::Components::<3>::load(light_to_world_basis)),
                    view::Components::<3>::load(shadow_center).dot(view::Components::<3>::load(
                        light_to_world_basis.wrapping_add(12),
                    )),
                    view::Components::<3>::load(shadow_center).dot(view::Components::<3>::load(
                        light_to_world_basis.wrapping_add(24),
                    )),
                ]))
                .store(dst);
            });
            // Snap center to nearest texel to improve frame-to-frame coherency
            let texel_size: f32 =
                (shadow_size * 2.0f32) / (*graphics.add(GRAPHICS_SHADOW_RES).cast::<u32>() as f32);
            {
                let mut j: i32 = 0i32;
                while j < 3i32 {
                    {
                        *(light_space_center.wrapping_offset((j as isize).wrapping_mul(4)))
                            .cast::<f32>() = ffi::std_floor(
                            *(light_space_center.wrapping_offset((j as isize).wrapping_mul(4)))
                                .cast::<f32>()
                                / texel_size,
                        ) * texel_size;
                    }
                    j = j.wrapping_add(1i32);
                }
            }
            // Update shadow center to new texel-snapped position
            {
                let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_14.create(|dst| {
                    view::Components::<3>::load(tmp_12.create(|dst| {
                        view::Components::<3>::load(light_to_world_basis)
                            .mul(view::Components::<3>::splat(
                                *(light_space_center
                                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                .cast::<f32>(),
                            ))
                            .store(dst);
                    }))
                    .add(view::Components::<3>::load(tmp_13.create(|dst| {
                        view::Components::<3>::load(light_to_world_basis.wrapping_add(12))
                            .mul(view::Components::<3>::splat(
                                *(light_space_center
                                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                .cast::<f32>(),
                            ))
                            .store(dst);
                    })))
                    .store(dst);
                }))
                .store(shadow_center);
            }
            ffi::graphics_set_viewport(
                graphics,
                0i32,
                0i32,
                *graphics.add(GRAPHICS_CASCADE_SHADOW_RES).cast::<u32>() as i32,
                *graphics.add(GRAPHICS_CASCADE_SHADOW_RES).cast::<u32>() as i32,
            );
            ffi::graphics_clear(graphics, true);
            let proj_storage = std::pin::pin!(Storage::<64>::new(None));
            let proj = proj_storage.create(|dst| {
                ffi::init_mat4(dst);
            });
            let view_storage = std::pin::pin!(Storage::<64>::new(None));
            let view = view_storage.create(|dst| {
                ffi::init_mat4(dst);
            });
            {
                let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_16 = std::pin::pin!(Storage::<12>::new(None));
                ffi::camera_apply_shadow_viewpoint(
                    camera,
                    tmp_15.create(|dst| {
                        copy_bytes(light_dir, dst, 12);
                    }),
                    tmp_16.create(|dst| {
                        copy_bytes(shadow_center, dst, 12);
                    }),
                    shadow_size,
                    proj,
                    view,
                );
            }
            let proj_view_matrix_storage = std::pin::pin!(Storage::<64>::new(None));
            let proj_view_matrix = proj_view_matrix_storage.create(|dst| {
                ffi::mat4_star(dst, proj, view);
            });
            ffi::mat4_assign(graphics.add(GRAPHICS_SIMPLE_SHADOW_MAT), proj_view_matrix);
            {
                let mut i_3: i32 = 0i32;
                while i_3 < 6i32 {
                    {
                        {
                            let mut j_2: i32 = 0i32;
                            while j_2 < 4i32 {
                                {
                                    *((array_element::<16>(
                                        shadow_view_frustum_planes,
                                        num_shadow_view_frustum_planes
                                            .wrapping_sub(6i32)
                                            .wrapping_add(i_3)
                                            as isize,
                                    ))
                                    .wrapping_offset((j_2 as isize).wrapping_mul(4)))
                                    .cast::<f32>() = *(array_element::<4>(
                                        array_element::<16>(
                                            camera.add(CAMERA_FRUSTUM_PLANES),
                                            i_3 as isize,
                                        ),
                                        j_2 as isize,
                                    ))
                                    .cast::<f32>();
                                }
                                j_2 = j_2.wrapping_add(1i32);
                            }
                        }
                    }
                    i_3 = i_3.wrapping_add(1i32);
                }
            }
            ffi::scene_graph_draw_depth_map(
                scenegraph,
                proj_view_matrix,
                shadow_view_frustum_planes,
                num_shadow_view_frustum_planes,
                K_DEPTH_SHADOW,
                K_STATIC_ONLY,
            );
            ffi::graphics_set_scissor_test(ffi::graphics_instance(), false);
            ffi::graphics_pop_viewport(graphics);
            ffi::graphics_pop_render_target(graphics);
            *graphics.add(GRAPHICS_DRAWING_SHADOW).cast::<bool>() = false;
            ffi::graphics_set_color_mask(
                ffi::graphics_instance(),
                1i32 != 0i32,
                1i32 != 0i32,
                1i32 != 0i32,
                1i32 != 0i32,
            );
        }
        if false {
            ffi::vbo_container_fill(
                ffi::global_shadow_cache_verts_vbo(),
                ((K_VBO_STATIC as i32) | (K_VBO_FLOAT as i32)) as i8,
                (view::elements::<4>(ffi::global_shadow_cache_verts()).len()).wrapping_mul(4u64)
                    as u32,
                view::elements::<4>(ffi::global_shadow_cache_verts()).get(0i32 as u64),
            );
            ffi::vbo_container_fill(
                ffi::global_shadow_cache_indices_vbo(),
                ((K_VBO_STATIC as i32) | (K_VBO_ELEMENT as i32)) as i8,
                (view::elements::<4>(ffi::global_shadow_cache_indices()).len()).wrapping_mul(4u64)
                    as u32,
                view::elements::<4>(ffi::global_shadow_cache_indices()).get(0i32 as u64),
            );
            let mut render_size: i32 = 2048i32;
            ffi::graphics_push_render_target(graphics);
            ffi::graphics_push_viewport(graphics);
            ffi::graphics_set_blend_func(graphics, 775i32, 774i32);
            let visible_gpu_storage = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_vector_11)));
            let visible_gpu = {
                let tmp_17 = std::pin::pin!(Storage::<1>::new(None));
                visible_gpu_storage.create(|dst| {
                    ffi::init_vector_12(
                        dst,
                        (view::elements::<4>(ffi::global_shadow_cache_indices()).len())
                            .wrapping_div(3i32 as u64),
                        tmp_17.put(false),
                    );
                })
            };
            let tri_visible_shader_id: i32 = {
                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_return_program(
                    shaders,
                    tmp_18.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"tri_visible"));
                    }),
                )
            };
            static ONCE_CASCADE_TRI_VISIBLE_TEXTURE_REF: OnceValue<4> =
                OnceValue::new(Some(ffi::drop_texture_ref));
            let cascade_tri_visible_texture_ref = ONCE_CASCADE_TRI_VISIBLE_TEXTURE_REF.get(|dst| {
                ffi::init_texture_ref_2(dst);
            });
            // Make sure the target exists for accumulating visible triangle ids
            if !ffi::texture_ref_valid(cascade_tri_visible_texture_ref) {
                {
                    let tmp_19 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::texture_ref_assign(
                        cascade_tri_visible_texture_ref,
                        tmp_19.create(|dst| {
                            ffi::textures_make_texture_color(
                                dst,
                                textures,
                                render_size,
                                render_size,
                            );
                        }),
                    );
                }
                ffi::textures_set_texture_name(
                    ffi::textures_instance(),
                    cascade_tri_visible_texture_ref,
                    c_text(c"Cascade Triangle Visible"),
                );
            }
            {
                let tmp_20 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::graphics_bind_render_target(
                    graphics,
                    tmp_20.create(|dst| {
                        ffi::init_texture_ref(dst, cascade_tri_visible_texture_ref);
                    }),
                );
            }
            ffi::graphics_set_viewport(graphics, 0i32, 0i32, render_size, render_size);
            {
                let tmp_21 = std::pin::pin!(Storage::<16>::new(None));
                ffi::graphics_set_clear_color(
                    graphics,
                    tmp_21.create(|dst| {
                        (view::Components::<4>::splat(0.0f32)).store(dst);
                    }),
                );
            }
            ffi::graphics_clear(graphics, true);
            // Create VBO that just sends one vec2 for each texel in a render_size*render_size image
            static ONCE_PIXEL_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
            let pixel_vbo = ONCE_PIXEL_VBO.get(|dst| {
                ffi::init_vbo_container(dst);
            });
            if !ffi::vbo_container_valid(pixel_vbo) {
                let pixel_data_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
                let pixel_data = pixel_data_storage.create(|dst| {
                    ffi::init_vector_11(dst);
                });
                ffi::vector_resize_5(
                    pixel_data,
                    render_size.wrapping_mul(render_size).wrapping_mul(2i32) as u64,
                );
                {
                    let mut i_4: i32 = 0i32;
                    let mut index: i32 = 0i32;
                    while i_4 < render_size {
                        {
                            {
                                let mut j_3: i32 = 0i32;
                                while j_3 < render_size {
                                    {
                                        *(view::elements::<4>(pixel_data)
                                            .get(index.wrapping_add(0i32) as u64))
                                        .cast::<f32>() =
                                            ((j_3 as f32) + 0.5f32) / (render_size as f32);
                                        *(view::elements::<4>(pixel_data)
                                            .get(index.wrapping_add(1i32) as u64))
                                        .cast::<f32>() =
                                            ((i_4 as f32) + 0.5f32) / (render_size as f32);
                                        index = index.wrapping_add(2i32);
                                    }
                                    j_3 = j_3.wrapping_add(1i32);
                                }
                            }
                        }
                        i_4 = i_4.wrapping_add(1i32);
                    }
                }
                ffi::vbo_container_fill(
                    pixel_vbo,
                    ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                    (view::elements::<4>(pixel_data).len()).wrapping_mul(4u64) as u32,
                    view::elements::<4>(pixel_data).get(0i32 as u64),
                );
            }
            ffi::graphics_set_point_size(graphics, 1.0f32);
            let size_storage = std::pin::pin!(Storage::<8>::new(None));
            let size = size_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<f32>() =
                        *bounds.wrapping_add(8).cast::<f32>() - *bounds.cast::<f32>();
                    *dst.add(4).cast::<f32>() = *bounds.wrapping_add(12).cast::<f32>()
                        - *bounds.wrapping_add(4).cast::<f32>();
                };
            });
            {
                let mut cascade: i32 = 0i32;
                while cascade < 1i32 {
                    {
                        // Convert light-space bounds to texels
                        let texel_dim_storage = std::pin::pin!(Storage::<8>::new(None));
                        let texel_dim = texel_dim_storage.zeroed();
                        {
                            let mut j_4: i32 = 0i32;
                            while j_4 < 2i32 {
                                {
                                    *(array_element::<4>(texel_dim, j_4 as isize)).cast::<i32>() =
                                        f32::ceil(
                                            (*(array_element::<4>(size, j_4 as isize))
                                                .cast::<f32>()
                                                / *(array_element::<4>(
                                                    ffi::global_shadow_sizes(),
                                                    cascade as isize,
                                                ))
                                                .cast::<f32>())
                                                * (*graphics.add(GRAPHICS_SHADOW_RES).cast::<u32>()
                                                    as f32),
                                        ) as i32;
                                }
                                j_4 = j_4.wrapping_add(1i32);
                            }
                        }
                        // How many tiles we need to render in each direction
                        let render_dim_storage = std::pin::pin!(Storage::<8>::new(None));
                        let render_dim = render_dim_storage.zeroed();
                        {
                            let mut j_5: i32 = 0i32;
                            while j_5 < 2i32 {
                                {
                                    *(array_element::<4>(render_dim, j_5 as isize)).cast::<i32>() =
                                        (((*(array_element::<4>(texel_dim, j_5 as isize))
                                            .cast::<i32>())
                                        .wrapping_add(render_size))
                                        .wrapping_sub(1i32))
                                        .wrapping_div(render_size);
                                }
                                j_5 = j_5.wrapping_add(1i32);
                            }
                        }
                        let camera_2: Ptr = ffi::active_cameras_get();
                        {
                            let mut x: i32 = 0i32;
                            while x < *render_dim.cast::<i32>() {
                                {
                                    {
                                        let mut y: i32 = 0i32;
                                        while y < *render_dim.wrapping_add(4).cast::<i32>() {
                                            {
                                                ffi::graphics_bind_render_target_4(
                                                    graphics,
                                                    graphics
                                                        .add(GRAPHICS_CASCADE_SHADOW_COLOR_TARGET),
                                                );
                                                ffi::graphics_set_viewport(
                                                    graphics,
                                                    0i32,
                                                    0i32,
                                                    render_size,
                                                    render_size,
                                                );
                                                let _p3996 =
                                                    crate::graphics::frame_timers::gpu_zone(
                                                        c"Cascade tile",
                                                    );
                                                ffi::graphics_clear(graphics, true);
                                                let light_space_center_2_storage =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let light_space_center_2 =
                                                    light_space_center_2_storage.create(|dst| {
                                                        (view::Components::<3>([
                                                            (*bounds.cast::<f32>()
                                                                + (((x as f32) + 0.5f32)
                                                                    * *(array_element::<4>(
                                                                        ffi::global_shadow_sizes(),
                                                                        cascade as isize,
                                                                    ))
                                                                    .cast::<f32>())),
                                                            (*bounds.wrapping_add(4).cast::<f32>()
                                                                + (((y as f32) + 0.5f32)
                                                                    * *(array_element::<4>(
                                                                        ffi::global_shadow_sizes(),
                                                                        cascade as isize,
                                                                    ))
                                                                    .cast::<f32>())),
                                                            0.0f32,
                                                        ]))
                                                        .store(dst);
                                                    });
                                                // Snap center to nearest texel to improve frame-to-frame coherency
                                                let texel_size_2: f32 = (*(array_element::<4>(
                                                    ffi::global_shadow_sizes(),
                                                    cascade as isize,
                                                ))
                                                .cast::<f32>()
                                                    * 2.0f32)
                                                    / (*graphics
                                                        .add(GRAPHICS_SHADOW_RES)
                                                        .cast::<u32>()
                                                        as f32);
                                                {
                                                    let mut j_6: i32 = 0i32;
                                                    while j_6 < 2i32 {
                                                        {
                                                            *(light_space_center_2
                                                                .wrapping_offset(
                                                                    (j_6 as isize).wrapping_mul(4),
                                                                ))
                                                            .cast::<f32>() = ffi::std_floor(
                                                                *(light_space_center_2
                                                                    .wrapping_offset(
                                                                        (j_6 as isize)
                                                                            .wrapping_mul(4),
                                                                    ))
                                                                .cast::<f32>()
                                                                    / texel_size_2,
                                                            ) * texel_size_2;
                                                        }
                                                        j_6 = j_6.wrapping_add(1i32);
                                                    }
                                                }
                                                // Update shadow center to new texel-snapped position
                                                let shadow_center_2_storage =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let shadow_center_2 = {
                                                    let tmp_22 =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    let tmp_23 =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    shadow_center_2_storage.create(|dst| {
                                                        view::Components::<3>::load(tmp_22.create(
                                                            |dst| {
                                                                view::Components::<3>::load(
                                                                    light_to_world_basis,
                                                                )
                                                                .mul(view::Components::<3>::splat(
                                                                    *(light_space_center_2
                                                                        .wrapping_offset(
                                                                            (0i32 as isize)
                                                                                .wrapping_mul(4),
                                                                        ))
                                                                    .cast::<f32>(),
                                                                ))
                                                                .store(dst);
                                                            },
                                                        ))
                                                        .add(view::Components::<3>::load(
                                                            tmp_23.create(|dst| {
                                                                view::Components::<3>::load(
                                                                    light_to_world_basis
                                                                        .wrapping_add(12),
                                                                )
                                                                .mul(view::Components::<3>::splat(
                                                                    *(light_space_center_2
                                                                        .wrapping_offset(
                                                                            (1i32 as isize)
                                                                                .wrapping_mul(4),
                                                                        ))
                                                                    .cast::<f32>(),
                                                                ))
                                                                .store(dst);
                                                            }),
                                                        ))
                                                        .store(dst);
                                                    })
                                                };
                                                let proj_2_storage =
                                                    std::pin::pin!(Storage::<64>::new(None));
                                                let proj_2 = proj_2_storage.create(|dst| {
                                                    ffi::init_mat4(dst);
                                                });
                                                let view_2_storage =
                                                    std::pin::pin!(Storage::<64>::new(None));
                                                let view_2 = view_2_storage.create(|dst| {
                                                    ffi::init_mat4(dst);
                                                });
                                                {
                                                    let tmp_24 =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    let tmp_25 =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    ffi::camera_apply_shadow_viewpoint(
                                                        camera_2,
                                                        tmp_24.create(|dst| {
                                                            copy_bytes(light_dir, dst, 12);
                                                        }),
                                                        tmp_25.create(|dst| {
                                                            copy_bytes(shadow_center_2, dst, 12);
                                                        }),
                                                        *(array_element::<4>(
                                                            ffi::global_shadow_sizes(),
                                                            cascade as isize,
                                                        ))
                                                        .cast::<f32>(),
                                                        proj_2,
                                                        view_2,
                                                    );
                                                }
                                                let proj_view_matrix_2_storage =
                                                    std::pin::pin!(Storage::<64>::new(None));
                                                let proj_view_matrix_2 = proj_view_matrix_2_storage
                                                    .create(|dst| {
                                                        ffi::mat4_star(dst, proj_2, view_2);
                                                    });
                                                // Draw triangle ids as color to RGB channels
                                                ffi::graphics_set_color_mask(
                                                    ffi::graphics_instance(),
                                                    1i32 != 0i32,
                                                    1i32 != 0i32,
                                                    1i32 != 0i32,
                                                    false,
                                                );
                                                ffi::graphics_set_depth_func(graphics, 513i32);
                                                ffi::draw_shadow_cache(
                                                    proj_view_matrix_2,
                                                    c_text(c" #TRI_COLOR"),
                                                );
                                                // Draw to alpha channel if there is another fragment behind the front one
                                                ffi::graphics_set_color_mask(
                                                    ffi::graphics_instance(),
                                                    false,
                                                    false,
                                                    false,
                                                    1i32 != 0i32,
                                                );
                                                ffi::graphics_set_depth_func(graphics, 516i32);
                                                ffi::draw_shadow_cache(
                                                    proj_view_matrix_2,
                                                    c_text(c""),
                                                );
                                                // Calculate visible tris on GPU
                                                ffi::graphics_set_color_mask(
                                                    ffi::graphics_instance(),
                                                    1i32 != 0i32,
                                                    1i32 != 0i32,
                                                    1i32 != 0i32,
                                                    1i32 != 0i32,
                                                );
                                                ffi::graphics_set_blend(graphics, true);
                                                {
                                                    let tmp_26 = std::pin::pin!(Storage::<4>::new(
                                                        Some(ffi::drop_texture_ref,)
                                                    ));
                                                    ffi::graphics_bind_render_target(
                                                        graphics,
                                                        tmp_26.create(|dst| {
                                                            ffi::init_texture_ref(
                                                                dst,
                                                                cascade_tri_visible_texture_ref,
                                                            );
                                                        }),
                                                    );
                                                }
                                                ffi::graphics_set_viewport(
                                                    graphics,
                                                    0i32,
                                                    0i32,
                                                    render_size,
                                                    render_size,
                                                );
                                                ffi::shaders_set_program(
                                                    shaders,
                                                    tri_visible_shader_id,
                                                );
                                                {
                                                    let tmp_27 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    ffi::shaders_set_uniform_int_2(
                                                        shaders,
                                                        tmp_27.create(|dst| {
                                                            ffi::init_basic_string(
                                                                dst,
                                                                c_text(c"output_width"),
                                                            );
                                                        }),
                                                        (&raw mut render_size).cast::<u8>(),
                                                    );
                                                }
                                                {
                                                    let tmp_28 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    ffi::shaders_set_uniform_int_2(
                                                        shaders,
                                                        tmp_28.create(|dst| {
                                                            ffi::init_basic_string(
                                                                dst,
                                                                c_text(c"output_height"),
                                                            );
                                                        }),
                                                        (&raw mut render_size).cast::<u8>(),
                                                    );
                                                }
                                                ffi::textures_bind_texture(
                                                    textures,
                                                    graphics.add(GRAPHICS_CASCADE_SHADOW_COLOR_REF),
                                                );
                                                // Overgrowth Online (GL 4.6 stage 2.4): one texel uv per point
                                                static ONCE_LAYOUT: OnceValue<96> =
                                                    OnceValue::new(Some(ffi::drop_vertex_layout));
                                                let layout = ONCE_LAYOUT.get(|dst| {
                                                    ffi::init_vertex_layout(dst);
                                                });
                                                if ffi::vertex_layout_count(layout) == 0i32 {
                                                    ffi::vertex_layout_add(
                                                        layout,
                                                        c_text(c"pixel_uv"),
                                                        0i32 as u32,
                                                        2i32,
                                                    );
                                                }
                                                let vbos_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let vbos = vbos_storage.create(|dst| {
                                                    {
                                                        zero_bytes(dst, 8);
                                                        *dst.add(0).cast::<Ptr>() = pixel_vbo;
                                                    };
                                                });
                                                ffi::graphics_begin_vertex_layout(
                                                    graphics,
                                                    layout,
                                                    tri_visible_shader_id,
                                                    vbos,
                                                    0i32 as u32,
                                                );
                                                ffi::graphics_draw_arrays(
                                                    graphics,
                                                    0i32 as u32,
                                                    0i32,
                                                    render_size.wrapping_mul(render_size) as u32,
                                                );
                                                ffi::graphics_end_vertex_layout(graphics);
                                                ffi::graphics_reset_vertex_attrib_arrays(graphics);
                                            }
                                            y = y.wrapping_add(1i32);
                                        }
                                    }
                                }
                                x = x.wrapping_add(1i32);
                            }
                        }
                        {
                            let mut size_2: i32 = render_size.wrapping_mul(render_size);
                            let pixels: Ptr =
                                ffi::new_array_unsigned_char(size_2.wrapping_mul(4i32) as u64);
                            ffi::memset(pixels, 0i32, size_2.wrapping_mul(4i32) as u64);
                            {
                                {
                                    let tmp_29 = std::pin::pin!(Storage::<16>::new(None));
                                    ffi::graphics_read_pixels(
                                        graphics,
                                        tmp_29.create(|dst| {
                                            ffi::init_pixel_rect(
                                                dst,
                                                0i32,
                                                0i32,
                                                render_size,
                                                render_size,
                                            );
                                        }),
                                        32993i32 as u32,
                                        33639i32 as u32,
                                        pixels,
                                    );
                                }
                            }
                            let check_size: i32 = {
                                let tmp_30 = std::pin::pin!(Storage::<4>::new(None));
                                *(ffi::std_min_2(
                                    (&raw mut size_2).cast::<u8>(),
                                    tmp_30.put(ffi::vector_size(visible_gpu) as i32),
                                ))
                                .cast::<i32>()
                            };
                            let mut num_tris: i32 = 0i32;
                            {
                                let mut pixel: i32 = 0i32;
                                let mut index_2: i32 = 0i32;
                                while pixel < check_size {
                                    {
                                        if (*(array_element::<1>(
                                            pixels,
                                            index_2.wrapping_add(0i32) as isize,
                                        ))
                                        .cast::<u8>()
                                            as i32)
                                            != 0i32
                                        {
                                            num_tris = num_tris.wrapping_add(1i32);
                                            let id: i32 = index_2.wrapping_div(4i32);
                                            {
                                                let tmp_31 =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                ffi::bit_reference_assign(
                                                    tmp_31.create(|dst| {
                                                        ffi::vector_at_3(
                                                            dst,
                                                            visible_gpu,
                                                            id as u64,
                                                        );
                                                    }),
                                                    true,
                                                );
                                            }
                                        }
                                    }
                                    {
                                        {
                                            pixel = pixel.wrapping_add(1i32);
                                            pixel
                                        };
                                        {
                                            index_2 = index_2.wrapping_add(4i32);
                                            index_2
                                        }
                                    };
                                }
                            }
                            ffi::delete_unsigned_char(pixels);
                            {
                                crate::logging::Line::new(INFO, b"__", b"engine.cpp", 4062)
                                    .bytes(b"NUM GPU TRIS: ")
                                    .number((num_tris) as i32)
                                    .newline();
                            }
                        }
                        ffi::graphics_set_color_mask(
                            ffi::graphics_instance(),
                            1i32 != 0i32,
                            1i32 != 0i32,
                            1i32 != 0i32,
                            1i32 != 0i32,
                        );
                        let new_shadow_cache_indices_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
                        let new_shadow_cache_indices =
                            new_shadow_cache_indices_storage.create(|dst| {
                                ffi::init_vector_13(dst);
                            });
                        {
                            let mut i_5: u64 = 0i32 as u64;
                            let mut index_3: u64 = 0i32 as u64;
                            let len_3: u64 = ffi::vector_size(visible_gpu);
                            while i_5 < len_3 {
                                {
                                    if {
                                        let tmp_33 = std::pin::pin!(Storage::<16>::new(None));
                                        ffi::bit_reference_as_bool(tmp_33.create(|dst| {
                                            ffi::vector_at_3(dst, visible_gpu, i_5);
                                        }))
                                    } {
                                        {
                                            let mut j_7: u64 = 0i32 as u64;
                                            while j_7 < (3i32 as u64) {
                                                {
                                                    ffi::vector_push_back_7(
                                                        new_shadow_cache_indices,
                                                        view::elements::<4>(
                                                            ffi::global_shadow_cache_indices(),
                                                        )
                                                        .get(index_3.wrapping_add(j_7)),
                                                    );
                                                }
                                                j_7 = j_7.wrapping_add(1u64);
                                            }
                                        }
                                    }
                                }
                                {
                                    {
                                        i_5 = i_5.wrapping_add(1u64);
                                        i_5
                                    };
                                    {
                                        index_3 = index_3.wrapping_add(3i32 as u64);
                                        index_3
                                    }
                                };
                            }
                        }
                        if false {
                            let line_indices_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
                            let line_indices = line_indices_storage.create(|dst| {
                                ffi::init_vector_13(dst);
                            });
                            {
                                let mut i_6: u64 = 0i32 as u64;
                                let len_4: u64 =
                                    view::elements::<4>(new_shadow_cache_indices).len();
                                while i_6 < len_4 {
                                    {
                                        {
                                            let mut j_8: u64 = 0i32 as u64;
                                            while j_8 < (3i32 as u64) {
                                                {
                                                    ffi::vector_push_back_7(
                                                        line_indices,
                                                        view::elements::<4>(
                                                            new_shadow_cache_indices,
                                                        )
                                                        .get(i_6.wrapping_add(j_8)),
                                                    );
                                                    ffi::vector_push_back_7(
                                                        line_indices,
                                                        view::elements::<4>(
                                                            new_shadow_cache_indices,
                                                        )
                                                        .get(
                                                            i_6.wrapping_add(
                                                                (j_8.wrapping_add(1i32 as u64))
                                                                    .wrapping_rem(3i32 as u64),
                                                            ),
                                                        ),
                                                    );
                                                }
                                                j_8 = j_8.wrapping_add(1u64);
                                            }
                                        }
                                    }
                                    i_6 = i_6.wrapping_add(3i32 as u64);
                                }
                            }
                            {
                                let tmp_34 = std::pin::pin!(Storage::<16>::new(None));
                                let tmp_35 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::debug_draw_add_lines(
                                    ffi::debug_draw_instance(),
                                    ffi::global_shadow_cache_verts(),
                                    line_indices,
                                    tmp_34.create(|dst| {
                                        (view::Components::<4>::splat(1.0f64 as f32)).store(dst);
                                    }),
                                    PERSISTENT,
                                    tmp_35.put(DD_XRAY),
                                );
                            }
                        }
                        ffi::vector_assign_3(
                            ffi::global_shadow_cache_indices(),
                            new_shadow_cache_indices,
                        );
                    }
                    cascade = cascade.wrapping_add(1i32);
                }
            }
            ffi::graphics_set_depth_func(graphics, 515i32);
            ffi::graphics_pop_viewport(graphics);
            ffi::graphics_pop_render_target(graphics);
            if view::elements::<4>(ffi::global_shadow_cache_indices()).is_empty() {
                // Add degenerate triangle if shadow cache is empty, so
                // that we don't need a separate branch to deal with this
                {
                    let mut i_7: i32 = 0i32;
                    while i_7 < 3i32 {
                        {
                            {
                                let tmp_36 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::vector_push_back_8(
                                    ffi::global_shadow_cache_indices(),
                                    tmp_36.put(0i32 as u32),
                                );
                            }
                        }
                        i_7 = i_7.wrapping_add(1i32);
                    }
                }
            }
            ffi::vbo_container_fill(
                ffi::global_shadow_cache_verts_vbo(),
                ((K_VBO_STATIC as i32) | (K_VBO_FLOAT as i32)) as i8,
                (view::elements::<4>(ffi::global_shadow_cache_verts()).len()).wrapping_mul(4u64)
                    as u32,
                view::elements::<4>(ffi::global_shadow_cache_verts()).get(0i32 as u64),
            );
            ffi::vbo_container_fill(
                ffi::global_shadow_cache_indices_vbo(),
                ((K_VBO_STATIC as i32) | (K_VBO_ELEMENT as i32)) as i8,
                (view::elements::<4>(ffi::global_shadow_cache_indices()).len()).wrapping_mul(4u64)
                    as u32,
                view::elements::<4>(ffi::global_shadow_cache_indices()).get(0i32 as u64),
            );
            {
                crate::logging::Line::new(INFO, b"__", b"engine.cpp", 4103)
                    .bytes(b"Shadow cache verts: ")
                    .number(
                        ((view::elements::<4>(ffi::global_shadow_cache_verts()).len())
                            .wrapping_div(3i32 as u64)) as u64,
                    )
                    .newline();
            }
            {
                crate::logging::Line::new(INFO, b"__", b"engine.cpp", 4104)
                    .bytes(b"Shadow cache tris: ")
                    .number(
                        ((view::elements::<4>(ffi::global_shadow_cache_indices()).len())
                            .wrapping_div(3i32 as u64)) as u64,
                    )
                    .newline();
            }
        }
        true
    }
}

// ShadowCascadeParams value initialization. Four mat4 constructors
// produce identity transforms even before the first cascade is updated.
unsafe fn init_shadow_cascade_params(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 704);
        for offset in (0..SHADOW_CASCADE_PARAMS_FRUSTUM_PLANES).step_by(64) {
            ffi::init_mat4(dst.add(offset));
        }
    }
}

// UpdateShadowCascades
pub(crate) unsafe extern "C" fn update_shadow_cascades(scenegraph: Ptr) {
    unsafe {
        let _p4239 = crate::graphics::frame_timers::gpu_zone(c"Draw shadow cascades");
        let mut update_all: bool = false;
        if *ffi::global_last_shadow_update_time().cast::<f32>()
            > (*ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>() - 1.0f32)
        {
        } else {
            update_all = true;
            *ffi::global_last_shadow_update_time().cast::<f32>() =
                *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>();
        }
        let graphics: Ptr = ffi::graphics_instance();
        let camera: Ptr = ffi::active_cameras_get();
        // Get orthographic basis from perspective of directional light source
        let light_dir_storage = std::pin::pin!(Storage::<12>::new(None));
        let light_dir = light_dir_storage.create(|dst| {
            copy_bytes(
                scenegraph
                    .add(SCENE_GRAPH_PRIMARY_LIGHT)
                    .add(SCENE_LIGHT_POS),
                dst,
                12,
            );
        });
        let basis_storage = std::pin::pin!(Storage::<36>::new(None));
        let basis = basis_storage.create(|dst| crate::math::values::clear::<9>(dst));
        view::Components::<3>::load(light_dir).store(basis.wrapping_add(24));
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_3.create(|dst| {
                ffi::normalize(
                    dst,
                    tmp_2.create(|dst| {
                        view::Components::<3>::load(tmp.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), 1_f32, (0i32 as f32)]))
                                .store(dst);
                        }))
                        .cross(view::Components::<3>::load(basis.wrapping_add(24)))
                        .store(dst);
                    }),
                );
            }))
            .store(basis);
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_5.create(|dst| {
                ffi::normalize(
                    dst,
                    tmp_4.create(|dst| {
                        view::Components::<3>::load(basis)
                            .cross(view::Components::<3>::load(basis.wrapping_add(24)))
                            .store(dst);
                    }),
                );
            }))
            .store(basis.wrapping_add(12));
        }
        // Get player view camera information
        ffi::camera_apply_viewpoint(camera);
        let camera_facing_storage = std::pin::pin!(Storage::<12>::new(None));
        let camera_facing = camera_facing_storage.create(|dst| {
            copy_bytes(ffi::camera_get_facing(camera), dst, 12);
        });
        let camera_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let camera_pos = camera_pos_storage.create(|dst| {
            ffi::camera_get_pos(camera).store(dst);
        });
        let camera_proj_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let camera_proj_mat = camera_proj_mat_storage.create(|dst| {
            ffi::camera_get_proj_matrix(dst, camera);
        });
        let camera_view_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let camera_view_mat = camera_view_mat_storage.create(|dst| {
            ffi::camera_get_view_matrix(dst, camera);
        });
        let inv_camera_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let inv_camera_mat = {
            let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
            inv_camera_mat_storage.create(|dst| {
                ffi::invert(
                    dst,
                    tmp_6.create(|dst| {
                        ffi::mat4_star(dst, camera_proj_mat, camera_view_mat);
                    }),
                );
            })
        };
        let camera_corner_dir_storage = std::pin::pin!(Storage::<48>::new(None));
        let camera_corner_dir =
            camera_corner_dir_storage.create(|dst| crate::math::values::clear::<12>(dst));
        // (reversed-Z: depth 0 is infinitely far, where the corners are directions)
        {
            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_8.create(|dst| {
                ffi::mat4_star_2(
                    inv_camera_mat,
                    tmp_7.create(|dst| {
                        (view::Components::<3>([-1.0f32, -1.0f32, 0.0f32])).store(dst);
                    }),
                )
                .store(dst);
            }))
            .store(camera_corner_dir);
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_10.create(|dst| {
                ffi::mat4_star_2(
                    inv_camera_mat,
                    tmp_9.create(|dst| {
                        (view::Components::<3>([1.0f32, -1.0f32, 0.0f32])).store(dst);
                    }),
                )
                .store(dst);
            }))
            .store(camera_corner_dir.wrapping_add(12));
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_12.create(|dst| {
                ffi::mat4_star_2(
                    inv_camera_mat,
                    tmp_11.create(|dst| {
                        (view::Components::<3>([1.0f32, 1.0f32, 0.0f32])).store(dst);
                    }),
                )
                .store(dst);
            }))
            .store(camera_corner_dir.wrapping_add(24));
        }
        {
            let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_14.create(|dst| {
                ffi::mat4_star_2(
                    inv_camera_mat,
                    tmp_13.create(|dst| {
                        (view::Components::<3>([-1.0f32, 1.0f32, 0.0f32])).store(dst);
                    }),
                )
                .store(dst);
            }))
            .store(camera_corner_dir.wrapping_add(36));
        }
        let view_frustum_planes_storage = std::pin::pin!(Storage::<96>::new(None));
        let view_frustum_planes =
            view_frustum_planes_storage.create(|dst| ffi::init_array_vec4(dst));
        {
            let mut i: i32 = 0i32;
            while i < 6i32 {
                {
                    {
                        let mut j: i32 = 0i32;
                        while j < 4i32 {
                            {
                                *((array_element::<16>(view_frustum_planes, i as isize))
                                    .wrapping_offset((j as isize).wrapping_mul(4)))
                                .cast::<f32>() = *(array_element::<4>(
                                    array_element::<16>(
                                        camera.add(CAMERA_FRUSTUM_PLANES),
                                        i as isize,
                                    ),
                                    j as isize,
                                ))
                                .cast::<f32>();
                            }
                            j = j.wrapping_add(1i32);
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        let mut num_shadow_view_frustum_planes: i32 = 0i32;
        let shadow_view_frustum_planes_storage = std::pin::pin!(Storage::<480>::new(None));
        let shadow_view_frustum_planes =
            shadow_view_frustum_planes_storage.create(|dst| ffi::init_array_vec4_2(dst));
        // Add camera frustum panes if they are facing the direction the light is coming from
        {
            let range1: Ptr = view_frustum_planes;
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((6i64 as isize) * 16);
            while begin1 != end1 {
                {
                    let view_frustum_plane: Ptr = begin1;
                    {
                        if {
                            let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(light_dir).dot(view::Components::<3>::load(
                                tmp_15.create(|dst| {
                                    ffi::vec4_xyz(dst, view_frustum_plane);
                                }),
                            )) >= 0.0f32
                        } {
                            view::Components::<4>::load(view_frustum_plane).store(array_element::<
                                16,
                            >(
                                shadow_view_frustum_planes,
                                num_shadow_view_frustum_planes as isize,
                            ));
                            num_shadow_view_frustum_planes =
                                num_shadow_view_frustum_planes.wrapping_add(1i32);
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 16);
            }
        }
        // Get convex hull of camera frustum in light space
        {
            let _p4285 = crate::graphics::frame_timers::gpu_zone(c"Convex hull");
            let light_space_points_storage = std::pin::pin!(Storage::<40>::new(None));
            let light_space_points =
                light_space_points_storage.create(|dst| crate::math::values::clear::<10>(dst));
            {
                let mut i_2: i32 = 0i32;
                while i_2 < 2i32 {
                    {
                        *(light_space_points.wrapping_offset((i_2 as isize).wrapping_mul(4)))
                            .cast::<f32>() = view::Components::<3>::load(camera_pos).dot(
                            view::Components::<3>::load(array_element::<12>(basis, i_2 as isize)),
                        );
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
            let k_dist: f32 = 1.0E+4f32;
            {
                let mut point: i32 = 0i32;
                while point < 4i32 {
                    {
                        {
                            let mut i_3: i32 = 0i32;
                            while i_3 < 2i32 {
                                {
                                    {
                                        let tmp_16 = std::pin::pin!(Storage::<12>::new(None));
                                        let tmp_17 = std::pin::pin!(Storage::<12>::new(None));
                                        let tmp_18 = std::pin::pin!(Storage::<12>::new(None));
                                        *((array_element::<8>(
                                            light_space_points,
                                            point.wrapping_add(1i32) as isize,
                                        ))
                                        .wrapping_offset((i_3 as isize).wrapping_mul(4)))
                                        .cast::<f32>() =
                                            view::Components::<3>::load(tmp_18.create(|dst| {
                                                view::Components::<3>::load(camera_pos)
                                                    .add(view::Components::<3>::load(
                                                        tmp_17.create(|dst| {
                                                            ffi::star(
                                                                dst,
                                                                tmp_16.create(|dst| {
                                                                    ffi::normalize(
                                                                        dst,
                                                                        array_element::<12>(
                                                                            camera_corner_dir,
                                                                            point as isize,
                                                                        ),
                                                                    );
                                                                }),
                                                                k_dist,
                                                            );
                                                        }),
                                                    ))
                                                    .store(dst);
                                            }))
                                            .dot(
                                                view::Components::<3>::load(array_element::<12>(
                                                    basis,
                                                    i_3 as isize,
                                                )),
                                            );
                                    }
                                }
                                i_3 = i_3.wrapping_add(1i32);
                            }
                        }
                    }
                    point = point.wrapping_add(1i32);
                }
            }
            // Get convex hull using 'string wrapping' counter-clockwise
            let hull_points_storage = std::pin::pin!(Storage::<20>::new(None));
            let hull_points = hull_points_storage.zeroed();
            let mut num_hull_points: i32 = 1i32;
            // Start with leftmost point
            let mut lowest_x: f32 = 3.402_823_5E38_f32;
            {
                let mut i_4: i32 = 0i32;
                while i_4 < 5i32 {
                    {
                        if *((array_element::<8>(light_space_points, i_4 as isize))
                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                            < lowest_x
                        {
                            lowest_x = *((array_element::<8>(light_space_points, i_4 as isize))
                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                            .cast::<f32>();
                            *hull_points.cast::<i32>() = i_4;
                        }
                    }
                    i_4 = i_4.wrapping_add(1i32);
                }
            }
            let mut last_angle: f32 = -(std::f32::consts::PI) * 0.5f32;
            let mut done: bool = false;
            while !done {
                let mut best_angle: f32 = 0.0f32;
                let mut last_point: i32 =
                    *(array_element::<4>(hull_points, num_hull_points.wrapping_sub(1i32) as isize))
                        .cast::<i32>();
                let mut lowest_diff: f32 = 3.402_823_5E38_f32;
                let mut best_guess: i32 = 1i32.wrapping_neg();
                {
                    let mut i_5: i32 = 0i32;
                    while i_5 < 5i32 {
                        {
                            if i_5 != last_point {
                                let vec_storage = std::pin::pin!(Storage::<8>::new(None));
                                let vec = vec_storage.create(|dst| {
                                    ffi::vec2_sub(
                                        dst,
                                        array_element::<8>(light_space_points, i_5 as isize),
                                        array_element::<8>(light_space_points, last_point as isize),
                                    );
                                });
                                let mut angle: f32 = ffi::std_atan2(
                                    *(vec.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>(),
                                    *(vec.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>(),
                                );
                                while angle < last_angle {
                                    angle = angle + (std::f32::consts::PI * 2.0f32);
                                }
                                let diff: f32 = angle - last_angle;
                                if diff < lowest_diff {
                                    best_guess = i_5;
                                    lowest_diff = diff;
                                    best_angle = angle;
                                }
                            }
                        }
                        i_5 = i_5.wrapping_add(1i32);
                    }
                }
                if best_guess == *hull_points.cast::<i32>() {
                    done = true;
                } else {
                    if !(num_hull_points < 5i32) {
                        {
                            crate::logging::Line::new(FATAL, b"__", b"engine.cpp", 4334)
                                .bytes(b"Failed assert \x22num_hull_points < 5\x22")
                                .newline();
                        }
                    }
                    *(array_element::<4>(hull_points, num_hull_points as isize)).cast::<i32>() =
                        best_guess;
                    num_hull_points = num_hull_points.wrapping_add(1i32);
                    last_angle = best_angle;
                    last_point = best_guess;
                }
            }
            // Extrude convex hull lines into 3D planes
            {
                let mut i_6: i32 = 0i32;
                while i_6 < num_hull_points {
                    {
                        let points_storage = std::pin::pin!(Storage::<8>::new(None));
                        let points = points_storage.create(|dst| {
                            {
                                zero_bytes(dst, 8);
                                *dst.add(0).cast::<i32>() =
                                    *(array_element::<4>(hull_points, i_6 as isize)).cast::<i32>();
                                *dst.add(4).cast::<i32>() = *(array_element::<4>(
                                    hull_points,
                                    i_6.wrapping_add(1i32).wrapping_rem(num_hull_points) as isize,
                                ))
                                .cast::<i32>();
                            };
                        });
                        let dir_storage = std::pin::pin!(Storage::<8>::new(None));
                        let dir = dir_storage.create(|dst| {
                            ffi::vec2_sub(
                                dst,
                                array_element::<8>(
                                    light_space_points,
                                    *points.wrapping_add(4).cast::<i32>() as isize,
                                ),
                                array_element::<8>(
                                    light_space_points,
                                    *points.cast::<i32>() as isize,
                                ),
                            );
                        });
                        let normal_storage = std::pin::pin!(Storage::<8>::new(None));
                        let normal = normal_storage.create(|dst| {
                            (view::Components::<2>([
                                -(*(dir.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()),
                                *(dir.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>(),
                            ]))
                            .store(dst);
                        });
                        let world_normal_storage = std::pin::pin!(Storage::<12>::new(None));
                        let world_normal = {
                            let tmp_20 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_21 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_22 = std::pin::pin!(Storage::<12>::new(None));
                            world_normal_storage.create(|dst| {
                                ffi::normalize(
                                    dst,
                                    tmp_22.create(|dst| {
                                        view::Components::<3>::load(tmp_20.create(|dst| {
                                            ffi::star(
                                                dst,
                                                basis,
                                                *(normal.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>(),
                                            );
                                        }))
                                        .add(view::Components::<3>::load(tmp_21.create(|dst| {
                                            ffi::star(
                                                dst,
                                                basis.wrapping_add(12),
                                                *(normal.wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>(),
                                            );
                                        })))
                                        .store(dst);
                                    }),
                                );
                            })
                        };
                        let pos_storage = std::pin::pin!(Storage::<12>::new(None));
                        let pos = {
                            let tmp_23 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_24 = std::pin::pin!(Storage::<12>::new(None));
                            pos_storage.create(|dst| {
                                view::Components::<3>::load(tmp_23.create(|dst| {
                                    ffi::star(
                                        dst,
                                        basis,
                                        *((array_element::<8>(
                                            light_space_points,
                                            *points.cast::<i32>() as isize,
                                        ))
                                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>(),
                                    );
                                }))
                                .add(view::Components::<3>::load(tmp_24.create(|dst| {
                                    ffi::star(
                                        dst,
                                        basis.wrapping_add(12),
                                        *((array_element::<8>(
                                            light_space_points,
                                            *points.cast::<i32>() as isize,
                                        ))
                                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>(),
                                    );
                                })))
                                .store(dst);
                            })
                        };
                        let d: f32 = -(view::Components::<3>::load(world_normal)
                            .dot(view::Components::<3>::load(pos)));
                        {
                            let tmp_25 = std::pin::pin!(Storage::<16>::new(None));
                            view::Components::<4>::load(tmp_25.create(|dst| {
                                ({
                                    let v = view::Components::<3>::load(world_normal).0;
                                    view::Components::<4>([v[0], v[1], v[2], d])
                                })
                                .store(dst);
                            }))
                            .store(array_element::<16>(
                                shadow_view_frustum_planes,
                                num_shadow_view_frustum_planes as isize,
                            ));
                        }
                        num_shadow_view_frustum_planes =
                            num_shadow_view_frustum_planes.wrapping_add(1i32);
                    }
                    i_6 = i_6.wrapping_add(1i32);
                }
            }
        }
        let shadow_params_storage =
            std::pin::pin!(Storage::<704>::new(Some(ffi::drop_shadow_cascade_params)));
        let shadow_params = shadow_params_storage.create(|dst| {
            ffi::init_shadow_cascade_params(dst);
        });
        {
            let mut i_7: i32 = 0i32;
            while i_7 < 4i32 {
                'body_12: {
                    if (i_7 != 0i32) && !update_all {
                        break 'body_12;
                    }
                    let _p4359 =
                        crate::graphics::frame_timers::gpu_zone(c"Get shadow cascade params");
                    let shadow_size: f32 =
                        *(array_element::<4>(ffi::global_shadow_sizes(), i_7 as isize))
                            .cast::<f32>();
                    let shadow_radius: f32 = (shadow_size / 1.414_213_5_f32) / 2.0f32;
                    let shadow_center_storage = std::pin::pin!(Storage::<12>::new(None));
                    let shadow_center = shadow_center_storage.create(|dst| {
                        copy_bytes(camera_pos, dst, 12);
                    });
                    if i_7 == 0i32 {
                        {
                            let tmp_26 = std::pin::pin!(Storage::<12>::new(None));
                            {
                                let target = shadow_center;
                                view::Components::<3>::load(target)
                                    .add(view::Components::<3>::load(tmp_26.create(|dst| {
                                        ffi::star(dst, camera_facing, shadow_radius);
                                    })))
                                    .store(target)
                            };
                        }
                    }
                    let light_space_center_storage = std::pin::pin!(Storage::<12>::new(None));
                    let light_space_center = light_space_center_storage.create(|dst| {
                        (view::Components::<3>([
                            view::Components::<3>::load(shadow_center)
                                .dot(view::Components::<3>::load(basis)),
                            view::Components::<3>::load(shadow_center)
                                .dot(view::Components::<3>::load(basis.wrapping_add(12))),
                            view::Components::<3>::load(shadow_center)
                                .dot(view::Components::<3>::load(basis.wrapping_add(24))),
                        ]))
                        .store(dst);
                    });
                    // Snap center to nearest texel to improve frame-to-frame coherency
                    let texel_size: f32 = (shadow_size * 2.0f32)
                        / (*graphics.add(GRAPHICS_SHADOW_RES).cast::<u32>() as f32);
                    {
                        let mut j_2: i32 = 0i32;
                        while j_2 < 3i32 {
                            {
                                *(light_space_center
                                    .wrapping_offset((j_2 as isize).wrapping_mul(4)))
                                .cast::<f32>() = ffi::std_floor(
                                    *(light_space_center
                                        .wrapping_offset((j_2 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        / texel_size,
                                ) * texel_size;
                            }
                            j_2 = j_2.wrapping_add(1i32);
                        }
                    }
                    // Update shadow center to new texel-snapped position
                    {
                        let tmp_27 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_28 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_29 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_29.create(|dst| {
                            view::Components::<3>::load(tmp_27.create(|dst| {
                                view::Components::<3>::load(basis)
                                    .mul(view::Components::<3>::splat(
                                        *(light_space_center
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>(),
                                    ))
                                    .store(dst);
                            }))
                            .add(view::Components::<3>::load(tmp_28.create(|dst| {
                                view::Components::<3>::load(basis.wrapping_add(12))
                                    .mul(view::Components::<3>::splat(
                                        *(light_space_center
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>(),
                                    ))
                                    .store(dst);
                            })))
                            .store(dst);
                        }))
                        .store(shadow_center);
                    }
                    let res: u32 = (*graphics.add(GRAPHICS_CASCADE_SHADOW_RES).cast::<u32>())
                        .wrapping_div(2i32 as u32);
                    let viewport: Ptr = array_element::<16>(
                        shadow_params.add(SHADOW_CASCADE_PARAMS_VIEWPORT),
                        i_7 as isize,
                    );
                    {
                        match i_7 {
                            0i32 => {
                                let tmp_30 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::uvec4_assign(
                                    viewport,
                                    tmp_30.create(|dst| {
                                        ffi::init_uvec4(dst, 0i32 as u32, 0i32 as u32, res, res);
                                    }),
                                );
                            }
                            1i32 => {
                                let tmp_31 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::uvec4_assign(
                                    viewport,
                                    tmp_31.create(|dst| {
                                        ffi::init_uvec4(
                                            dst,
                                            res,
                                            0i32 as u32,
                                            res.wrapping_mul(2i32 as u32),
                                            res,
                                        );
                                    }),
                                );
                            }
                            2i32 => {
                                let tmp_32 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::uvec4_assign(
                                    viewport,
                                    tmp_32.create(|dst| {
                                        ffi::init_uvec4(
                                            dst,
                                            0i32 as u32,
                                            res,
                                            res,
                                            res.wrapping_mul(2i32 as u32),
                                        );
                                    }),
                                );
                            }
                            3i32 => {
                                let tmp_33 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::uvec4_assign(
                                    viewport,
                                    tmp_33.create(|dst| {
                                        ffi::init_uvec4(
                                            dst,
                                            res,
                                            res,
                                            res.wrapping_mul(2i32 as u32),
                                            res.wrapping_mul(2i32 as u32),
                                        );
                                    }),
                                );
                            }
                            _ => {}
                        }
                    }
                    let proj_storage = std::pin::pin!(Storage::<64>::new(None));
                    let proj = proj_storage.create(|dst| {
                        ffi::init_mat4(dst);
                    });
                    let view_storage = std::pin::pin!(Storage::<64>::new(None));
                    let view = view_storage.create(|dst| {
                        ffi::init_mat4(dst);
                    });
                    {
                        let tmp_34 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_35 = std::pin::pin!(Storage::<12>::new(None));
                        ffi::camera_apply_shadow_viewpoint(
                            camera,
                            tmp_34.create(|dst| {
                                copy_bytes(light_dir, dst, 12);
                            }),
                            tmp_35.create(|dst| {
                                copy_bytes(shadow_center, dst, 12);
                            }),
                            shadow_size,
                            proj,
                            view,
                        );
                    }
                    let proj_view_matrix_storage = std::pin::pin!(Storage::<64>::new(None));
                    let proj_view_matrix = proj_view_matrix_storage.create(|dst| {
                        ffi::mat4_star(dst, proj, view);
                    });
                    ffi::mat4_assign(
                        array_element::<64>(
                            graphics.add(GRAPHICS_CASCADE_SHADOW_MAT),
                            i_7 as isize,
                        ),
                        proj_view_matrix,
                    );
                    ffi::mat4_assign(
                        array_element::<64>(
                            shadow_params.add(SHADOW_CASCADE_PARAMS_PROJ_VIEW_MATRIX),
                            i_7 as isize,
                        ),
                        proj_view_matrix,
                    );
                    {
                        let mut j_3: i32 = 0i32;
                        while j_3 < 6i32 {
                            {
                                ffi::memcpy(
                                    array_element::<16>(
                                        array_element::<96>(
                                            shadow_params.add(SHADOW_CASCADE_PARAMS_FRUSTUM_PLANES),
                                            i_7 as isize,
                                        ),
                                        j_3 as isize,
                                    ),
                                    array_element::<16>(
                                        camera.add(CAMERA_FRUSTUM_PLANES),
                                        j_3 as isize,
                                    ),
                                    (4i32 as u64).wrapping_mul(4u64),
                                );
                            }
                            j_3 = j_3.wrapping_add(1i32);
                        }
                    }
                }
                i_7 = i_7.wrapping_add(1i32);
            }
        }
        // Make room for the shadow frustum planes for each cascade
        num_shadow_view_frustum_planes = num_shadow_view_frustum_planes.wrapping_add(6i32);
        ffi::graphics_set_color_mask(ffi::graphics_instance(), false, false, false, false);
        *graphics.add(GRAPHICS_DRAWING_SHADOW).cast::<bool>() = true;
        ffi::graphics_push_render_target(graphics);
        ffi::graphics_bind_render_target_4(graphics, graphics.add(GRAPHICS_CASCADE_SHADOW_TARGET));
        ffi::graphics_push_viewport(graphics);
        ffi::graphics_set_viewport(
            graphics,
            0i32,
            0i32,
            *graphics.add(GRAPHICS_CASCADE_SHADOW_RES).cast::<u32>() as i32,
            *graphics.add(GRAPHICS_CASCADE_SHADOW_RES).cast::<u32>() as i32,
        );
        ffi::graphics_set_scissor_test(ffi::graphics_instance(), true);
        if *ffi::global_g_single_pass_shadow_cascade().cast::<bool>() {
            ffi::graphics_bind_uniform_data(graphics, 2i32, shadow_params, 704u64);
            {
                let _p4419 = crate::graphics::frame_timers::gpu_zone(c"Pre-draw camera");
                let predraw_time: f32 = ffi::timer_get_render_time(ffi::global_game_timer());
                {
                    let range2: Ptr = scenegraph.add(SCENE_GRAPH_OBJECTS);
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
                            let obj: Ptr = *view::cursor(begin2).cast::<Ptr>();
                            {
                                if (*obj.add(OBJECT_PARENT).cast::<Ptr>()).is_null() {
                                    ffi::object_pre_draw_camera(obj, predraw_time);
                                }
                            }
                        }
                        view::advance_cursor(begin2, 8);
                    }
                }
            }
            {
                let viewport_2: Ptr = shadow_params.add(SHADOW_CASCADE_PARAMS_VIEWPORT);
                ffi::graphics_set_viewport(
                    graphics,
                    *viewport_2.add(0).add(0).add(X).cast::<u32>() as i32,
                    *viewport_2.add(0).add(0).add(Y).cast::<u32>() as i32,
                    *viewport_2.add(0).add(0).add(Z).cast::<u32>() as i32,
                    *viewport_2.add(0).add(0).add(W).cast::<u32>() as i32,
                );
            }
            let viewport_dim_storage = std::pin::pin!(Storage::<16>::new(None));
            let viewport_dim = viewport_dim_storage.zeroed();
            {
                let mut i_8: i32 = 1i32;
                while i_8 < 4i32 {
                    {
                        let viewport_3: Ptr = array_element::<16>(
                            shadow_params.add(SHADOW_CASCADE_PARAMS_VIEWPORT),
                            i_8 as isize,
                        );
                        *viewport_dim.cast::<i32>() =
                            *viewport_3.add(0).add(0).add(X).cast::<u32>() as i32;
                        *viewport_dim.wrapping_add(4).cast::<i32>() =
                            *viewport_3.add(0).add(0).add(Y).cast::<u32>() as i32;
                        *viewport_dim.wrapping_add(8).cast::<i32>() =
                            (*viewport_3.add(0).add(0).add(Z).cast::<u32>())
                                .wrapping_sub(*viewport_3.add(0).add(0).add(X).cast::<u32>())
                                as i32;
                        *viewport_dim.wrapping_add(12).cast::<i32>() =
                            (*viewport_3.add(0).add(0).add(W).cast::<u32>())
                                .wrapping_sub(*viewport_3.add(0).add(0).add(Y).cast::<u32>())
                                as i32;
                        ffi::graphics_set_viewport_indexed(
                            graphics,
                            i_8,
                            *viewport_dim.cast::<i32>(),
                            *viewport_dim.wrapping_add(4).cast::<i32>(),
                            *viewport_dim.wrapping_add(8).cast::<i32>(),
                            *viewport_dim.wrapping_add(12).cast::<i32>(),
                        );
                    }
                    i_8 = i_8.wrapping_add(1i32);
                }
            }
            let proj_view_matrix_2_storage = std::pin::pin!(Storage::<64>::new(None));
            let proj_view_matrix_2 = proj_view_matrix_2_storage.create(|dst| {
                ffi::init_mat4_2(
                    dst,
                    shadow_params.add(SHADOW_CASCADE_PARAMS_PROJ_VIEW_MATRIX),
                );
            });
            if false {
                ffi::draw_shadow_cache(proj_view_matrix_2, c_text(c""));
            }
            ffi::scene_graph_draw_depth_map(
                scenegraph,
                proj_view_matrix_2,
                NULL,
                0i32,
                K_DEPTH_ALL_SHADOW_CASCADES,
                K_STATIC_AND_DYNAMIC,
            );
        } else {
            {
                let _p4452 = crate::graphics::frame_timers::gpu_zone(c"Pre-draw camera");
                let predraw_time_2: f32 = ffi::timer_get_render_time(ffi::global_game_timer());
                {
                    let mut i_9: i32 = 0i32;
                    while (i_9 as u64)
                        < view::elements::<8>(scenegraph.add(SCENE_GRAPH_OBJECTS)).len()
                    {
                        {
                            let obj_2: Ptr =
                                *(view::elements::<8>(scenegraph.add(SCENE_GRAPH_OBJECTS))
                                    .get(i_9 as u64))
                                .cast::<Ptr>();
                            if (*obj_2.add(OBJECT_PARENT).cast::<Ptr>()).is_null() {
                                ffi::object_pre_draw_camera(obj_2, predraw_time_2);
                            }
                        }
                        i_9 = i_9.wrapping_add(1i32);
                    }
                }
            }
            {
                let mut i_10: i32 = 0i32;
                while i_10 < 4i32 {
                    'body_19: {
                        if (i_10 != 0i32) && !update_all {
                            break 'body_19;
                        }
                        let _p4465 =
                            crate::graphics::frame_timers::gpu_zone(c"Draw shadow cascade");
                        let viewport_4: Ptr = array_element::<16>(
                            shadow_params.add(SHADOW_CASCADE_PARAMS_VIEWPORT),
                            i_10 as isize,
                        );
                        ffi::graphics_set_viewport(
                            graphics,
                            *viewport_4.add(0).add(0).add(X).cast::<u32>() as i32,
                            *viewport_4.add(0).add(0).add(Y).cast::<u32>() as i32,
                            *viewport_4.add(0).add(0).add(Z).cast::<u32>() as i32,
                            *viewport_4.add(0).add(0).add(W).cast::<u32>() as i32,
                        );
                        ffi::graphics_clear(graphics, true);
                        let proj_view_matrix_3_storage = std::pin::pin!(Storage::<64>::new(None));
                        let proj_view_matrix_3 = proj_view_matrix_3_storage.create(|dst| {
                            ffi::init_mat4_2(
                                dst,
                                array_element::<64>(
                                    shadow_params.add(SHADOW_CASCADE_PARAMS_PROJ_VIEW_MATRIX),
                                    i_10 as isize,
                                ),
                            );
                        });
                        if false {
                            ffi::draw_shadow_cache(proj_view_matrix_3, c_text(c""));
                        }
                        let cascade: i32 = i_10;
                        {
                            let mut i_11: i32 = 0i32;
                            while i_11 < 6i32 {
                                {
                                    {
                                        let mut j_4: i32 = 0i32;
                                        while j_4 < 4i32 {
                                            {
                                                *((array_element::<16>(
                                                    shadow_view_frustum_planes,
                                                    num_shadow_view_frustum_planes
                                                        .wrapping_sub(6i32)
                                                        .wrapping_add(i_11)
                                                        as isize,
                                                ))
                                                .wrapping_offset((j_4 as isize).wrapping_mul(4)))
                                                .cast::<f32>() = *((array_element::<16>(
                                                    array_element::<96>(
                                                        shadow_params.add(
                                                            SHADOW_CASCADE_PARAMS_FRUSTUM_PLANES,
                                                        ),
                                                        cascade as isize,
                                                    ),
                                                    i_11 as isize,
                                                ))
                                                .wrapping_offset((j_4 as isize).wrapping_mul(4)))
                                                .cast::<f32>();
                                            }
                                            j_4 = j_4.wrapping_add(1i32);
                                        }
                                    }
                                }
                                i_11 = i_11.wrapping_add(1i32);
                            }
                        }
                        if i_10 == 0i32 {
                            ffi::scene_graph_draw_depth_map(
                                scenegraph,
                                proj_view_matrix_3,
                                shadow_view_frustum_planes,
                                num_shadow_view_frustum_planes,
                                K_DEPTH_SHADOW,
                                K_STATIC_AND_DYNAMIC,
                            );
                        } else {
                            ffi::scene_graph_draw_depth_map(
                                scenegraph,
                                proj_view_matrix_3,
                                array_element::<16>(
                                    shadow_view_frustum_planes,
                                    num_shadow_view_frustum_planes.wrapping_sub(6i32) as isize,
                                ),
                                6i32,
                                K_DEPTH_SHADOW,
                                K_STATIC_ONLY,
                            );
                        }
                    }
                    i_10 = i_10.wrapping_add(1i32);
                }
            }
        }
        ffi::graphics_set_scissor_test(ffi::graphics_instance(), false);
        ffi::graphics_pop_viewport(graphics);
        ffi::graphics_pop_render_target(graphics);
        *graphics.add(GRAPHICS_DRAWING_SHADOW).cast::<bool>() = false;
        ffi::graphics_set_color_mask(
            ffi::graphics_instance(),
            1i32 != 0i32,
            1i32 != 0i32,
            1i32 != 0i32,
            1i32 != 0i32,
        );
    }
}

// ReadAverageColorsFromCubemap
pub(crate) unsafe extern "C" fn read_average_colors_from_cubemap(avg_color: Ptr, cubemap: Ptr) {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        {
            let mut i: i32 = 0i32;
            while i < 6i32 {
                {
                    // (Overgrowth Online stage 5.0: face i at mip 5 bound as a target, ReadPixels)
                    ffi::graphics_push_render_target(graphics);
                    {
                        let tmp =
                            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                        ffi::graphics_bind_render_target_4(
                            graphics,
                            ffi::render_target_color_2(
                                tmp.create(|dst| {
                                    ffi::init_render_target(dst);
                                }),
                                cubemap,
                                5i32,
                                i,
                            ),
                        );
                    }
                    let pixels_storage = std::pin::pin!(Storage::<192>::new(None));
                    let pixels = pixels_storage.zeroed();
                    {
                        {
                            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::graphics_read_pixels(
                                graphics,
                                tmp_2.create(|dst| {
                                    ffi::init_pixel_rect(dst, 0i32, 0i32, 4i32, 4i32);
                                }),
                                6407i32 as u32,
                                5126i32 as u32,
                                pixels,
                            );
                        }
                    }
                    if *pixels.cast::<f32>() != *pixels.cast::<f32>() {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 4507)
                                .bytes(b"Light probe read fail")
                                .newline();
                        }
                        {
                            crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 4508)
                                .bytes(b"scenegraph_->light_probe_collection.cube_map.id: ")
                                .number((cubemap.add(TEXTURE_REF_ID)).cast::<i32>().read())
                                .newline();
                        }
                        {
                            crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 4509)
                                .bytes(b"pixels[0]: ")
                                .float((pixels).cast::<f32>().read())
                                .newline();
                        }
                        {
                            {
                                let tmp_6 = std::pin::pin!(Storage::<112>::new(Some(
                                    ffi::drop_render_target
                                )));
                                ffi::graphics_bind_render_target_4(
                                    graphics,
                                    ffi::render_target_color_2(
                                        tmp_6.create(|dst| {
                                            ffi::init_render_target(dst);
                                        }),
                                        cubemap,
                                        4i32,
                                        i,
                                    ),
                                );
                            }
                            {
                                let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::graphics_read_pixels(
                                    graphics,
                                    tmp_7.create(|dst| {
                                        ffi::init_pixel_rect(dst, 0i32, 0i32, 4i32, 4i32);
                                    }),
                                    6407i32 as u32,
                                    5126i32 as u32,
                                    pixels,
                                );
                            }
                        }
                        {
                            crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 4515)
                                .bytes(b"pixels[0]: ")
                                .float((pixels).cast::<f32>().read())
                                .newline();
                        }
                    }
                    if !(!(*pixels.cast::<f32>() != *pixels.cast::<f32>())) {
                        {
                            crate::logging::Line::new(FATAL, b"__", b"engine.cpp", 4517)
                                .bytes(b"Failed assert \x22!ISNAN(pixels[0])\x22")
                                .newline();
                        }
                    }
                    // Get average of centermost pixels
                    {
                        let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_10.create(|dst| {
                            (view::Components::<3>::splat(0.0f32)).store(dst);
                        }))
                        .store(array_element::<12>(avg_color, i as isize));
                    }
                    {
                        let mut j: i32 = 0i32;
                        let mut index: i32 = 0i32;
                        while j < 16i32 {
                            {
                                if (((j.wrapping_div(4i32) > 0i32)
                                    && (j.wrapping_div(4i32) < 3i32))
                                    && (j.wrapping_rem(4i32) > 0i32))
                                    && (j.wrapping_rem(4i32) < 3i32)
                                {
                                    {
                                        let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                                        let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                                        {
                                            let target = array_element::<12>(avg_color, i as isize);
                                            view::Components::<3>::load(target)
                                                .add(view::Components::<3>::load(tmp_12.create(
                                                    |dst| {
                                                        ffi::div(
                                                            dst,
                                                            tmp_11.create(|dst| {
                                                                (view::Components::<3>([
                                                                    *(array_element::<4>(
                                                                        pixels,
                                                                        index.wrapping_add(0i32)
                                                                            as isize,
                                                                    ))
                                                                    .cast::<f32>(),
                                                                    *(array_element::<4>(
                                                                        pixels,
                                                                        index.wrapping_add(1i32)
                                                                            as isize,
                                                                    ))
                                                                    .cast::<f32>(),
                                                                    *(array_element::<4>(
                                                                        pixels,
                                                                        index.wrapping_add(2i32)
                                                                            as isize,
                                                                    ))
                                                                    .cast::<f32>(),
                                                                ]))
                                                                .store(dst);
                                                            }),
                                                            4.0f32,
                                                        );
                                                    },
                                                )))
                                                .store(target)
                                        };
                                    }
                                }
                            }
                            {
                                {
                                    j = j.wrapping_add(1i32);
                                    j
                                };
                                {
                                    index = index.wrapping_add(3i32);
                                    index
                                }
                            };
                        }
                    }
                    ffi::graphics_pop_render_target(graphics);
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// Engine::NewLevel
pub(crate) unsafe extern "C" fn engine_new_level() {
    unsafe {
        let p_storage = std::pin::pin!(Storage::<4108>::new(None));
        let p = p_storage.create(|dst| {
            ffi::find_file_path_4(
                dst,
                *ffi::global_new_empty_level_path().cast::<Ptr>(),
                K_ANY_PATH as i32,
            );
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<4108>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<4168>::new(Some(ffi::drop_engine_state)));
            ffi::engine_queue_state_2(
                ffi::engine_instance(),
                tmp_3.create(|dst| {
                    ffi::init_engine_state_3(
                        dst,
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c""));
                        }),
                        K_ENGINE_EDITOR_LEVEL_STATE,
                        tmp_2.create(|dst| {
                            copy_bytes(p, dst, 4108);
                        }),
                    );
                }),
            );
        }
    }
}

// Engine::GetSplitScreen
pub(crate) unsafe extern "C" fn engine_get_split_screen(this: Ptr) -> bool {
    if let Some(local) = crate::timeline::views::display() {
        return local.count > 1;
    }
    unsafe {
        (((ffi::online_is_active(ffi::online_instance())
            && (ffi::online_local_lobby_player_count(ffi::online_instance()) > (1i32 as u32)))
            || (*this.add(ENGINE_DEBUG_LOCAL_SPLIT_SCREEN).cast::<bool>()
                && !(ffi::online_is_active(ffi::online_instance()))))
            || ((*this.add(ENGINE_FORCED_SPLIT_SCREEN_MODE).cast::<u32>() as i32)
                == (K_FORCED_MODE_SPLIT as i32)))
            || (((*this.add(ENGINE_FORCED_SPLIT_SCREEN_MODE).cast::<u32>() as i32)
                == (K_FORCED_MODE_NONE as i32))
                && ffi::graphics_config_split_screen(ffi::graphics_instance().add(GRAPHICS_CONFIG)))
    }
}

// Engine::DebugLocalPlayerCount
pub(crate) unsafe extern "C" fn engine_debug_local_player_count(this: Ptr) -> i32 {
    unsafe {
        if !(*this.add(ENGINE_LEVEL_LOADED).cast::<bool>())
            || (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>() == NULL)
        {
            return 0i32;
        }
        if ffi::online_is_active(ffi::online_instance()) {
            return ffi::online_local_lobby_player_count(ffi::online_instance()) as i32;
        }
        let players_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let players = players_storage.create(|dst| {
            ffi::init_vector_6(dst);
        });
        ffi::scene_graph_get_player_character_i_ds(
            *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
            players,
        );
        view::elements::<4>(players).len() as i32
    }
}

// Engine::DebugAddLocalPlayer
pub(crate) unsafe extern "C" fn engine_debug_add_local_player(this: Ptr) -> i32 {
    unsafe {
        if ((!(*this.add(ENGINE_LEVEL_LOADED).cast::<bool>())
            || (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>() == NULL))
            || (*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                .cast::<Ptr>()
                == NULL))
            || ((*((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>())
            .add(MAP_EDITOR_STATE))
            .cast::<u32>() as i32)
                != (K_IN_GAME as i32))
        {
            return 1i32.wrapping_neg();
        }
        // Debug seats use the same persistent party, device profiles and avatar
        // assignment as controller joins. Offline play is promoted to a local-only
        // session by AddLocalLobbyPlayer; no listen socket is opened implicitly.
        let online: Ptr = ffi::online_instance();
        let index: u32 = {
            if ffi::online_is_active(online) {
                ffi::online_local_lobby_player_count(online)
            } else {
                crate::math::scalar::maximum::<u32>(
                    1u32,
                    ffi::input_get_num_local_players(ffi::input_instance()),
                )
            }
        };
        let added: u32 = {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_add_local_lobby_player(
                online,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c""));
                }),
            )
        };
        if added == 4294967295u32 {
            return 1i32.wrapping_neg();
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_13)));
            let range1: Ptr = tmp_4.create(|dst| {
                ffi::online_get_local_player_states(dst, online);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let player: Ptr = view::cursor(begin1);
                    {
                        if (*player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() == index)
                            && (*player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>()
                                != 1i32.wrapping_neg())
                        {
                            return *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
                        }
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        // A client or a player added during loading may not have its new world
        // object yet; the accepted roster identity still signals a successful join.
        added as i32
    }
}

// SaveCollisionNormals
pub(crate) unsafe extern "C" fn save_collision_normals(scenegraph: Ptr) {
    unsafe {
        let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            path_storage.create(|dst| {
                ffi::std_add_4(
                    dst,
                    tmp.create(|dst| {
                        ffi::path_get_original_path_str(
                            dst,
                            scenegraph.add(SCENE_GRAPH_LEVEL_PATH),
                        );
                    }),
                    c_text(c".col_norm"),
                );
            })
        };
        if (*scenegraph
            .add(SCENE_GRAPH_LEVEL_PATH)
            .add(PATH_SOURCE)
            .cast::<u32>() as i32)
            != (K_ABS_PATH as i32)
        {
            if !(crate::internal::config::lookup::boolean("allow_game_dir_save")) {
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        path,
                        tmp_4.create(|dst| {
                            ffi::std_add_5(
                                dst,
                                tmp_3.create(|dst| {
                                    ffi::get_write_path(
                                        dst,
                                        scenegraph.add(SCENE_GRAPH_LEVEL_PATH).add(PATH_MOD_SOURCE),
                                    );
                                }),
                                path,
                            );
                        }),
                    );
                }
            }
        }
        let temp_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let temp_path = {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            temp_path_storage.create(|dst| {
                ffi::init_basic_string(
                    dst,
                    view::characters(tmp_5.create(|dst| {
                        ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                    }))
                    .first,
                );
            })
        };
        ffi::basic_string_add_assign_2(temp_path, c_text(c"temp_collision_normals"));
        let file: Ptr = ffi::my_fopen(view::characters(temp_path).first, c_text(c"wb"));
        if !file.is_null() {
            ffi::fwrite(
                *ffi::global_k_collision_normal_identifier().cast::<Ptr>(),
                ffi::strlen(*ffi::global_k_collision_normal_identifier().cast::<Ptr>()),
                1i32 as u64,
                file,
            );
            ffi::fwrite(
                {
                    static CONSTANT: i32 = 2i32;
                    (&raw const CONSTANT).cast_mut().cast::<u8>()
                },
                4u64,
                1i32 as u64,
                file,
            );
            let mut num_objects: i32 = 0i32;
            {
                let range2: Ptr = scenegraph.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES);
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
                        let eo: Ptr = *view::cursor(begin2).cast::<Ptr>();
                        {
                            if ffi::env_object_get_collision_model_id(eo) != 1i32.wrapping_neg() {
                                num_objects = num_objects.wrapping_add(1i32);
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            ffi::fwrite((&raw mut num_objects).cast::<u8>(), 4u64, 1i32 as u64, file);
            {
                let range2_2: Ptr = scenegraph.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES);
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
                        let eo_2: Ptr = *view::cursor(begin2_2).cast::<Ptr>();
                        {
                            if ffi::env_object_get_collision_model_id(eo_2) != 1i32.wrapping_neg() {
                                let mut id: i32 = ffi::object_get_id(eo_2);
                                ffi::fwrite((&raw mut id).cast::<u8>(), 4u64, 1i32 as u64, file);
                                let mut num_normals: i32 = view::elements::<16>(
                                    eo_2.add(ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM),
                                )
                                .len()
                                    as i32;
                                ffi::fwrite(
                                    (&raw mut num_normals).cast::<u8>(),
                                    4u64,
                                    1i32 as u64,
                                    file,
                                );
                                if num_normals > 0i32 {
                                    ffi::fwrite(
                                        view::elements::<16>(
                                            eo_2.add(ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM),
                                        )
                                        .get(0i32 as u64),
                                        16u64.wrapping_mul(num_normals as u64),
                                        1i32 as u64,
                                        file,
                                    );
                                }
                                let mut num_ledge_lines: i32 =
                                    view::elements::<4>(eo_2.add(ENV_OBJECT_LEDGE_LINES)).len()
                                        as i32;
                                ffi::fwrite(
                                    (&raw mut num_ledge_lines).cast::<u8>(),
                                    4u64,
                                    1i32 as u64,
                                    file,
                                );
                                if num_ledge_lines > 0i32 {
                                    ffi::fwrite(
                                        view::elements::<4>(eo_2.add(ENV_OBJECT_LEDGE_LINES))
                                            .get(0i32 as u64),
                                        4u64.wrapping_mul(num_ledge_lines as u64),
                                        1i32 as u64,
                                        file,
                                    );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2_2, 8);
                }
            }
            ffi::fclose(file);
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::zip(
                    temp_path,
                    tmp_6.create(|dst| {
                        ffi::std_add_2(dst, temp_path, c_text(c".zip"));
                    }),
                    tmp_7.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"data"));
                    }),
                    YES_OVERWRITE,
                );
            }
            let src_value_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let src_value = src_value_storage.create(|dst| {
                ffi::std_add_2(dst, temp_path, c_text(c".zip"));
            });
            let dst_value_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let dst_value = dst_value_storage.create(|dst| {
                ffi::std_add_2(dst, path, c_text(c".zip"));
            });
            if ffi::movefile(
                view::characters(src_value).first,
                view::characters(dst_value).first,
            ) != 0i32
            {
                {
                    crate::logging::Line::new(INFO, b"__", b"engine.cpp", 4621)
                        .bytes(b"Creating parent dirs before trying to move file again")
                        .newline();
                }
                ffi::create_parent_dirs(dst_value);
                if ffi::movefile(
                    view::characters(src_value).first,
                    view::characters(dst_value).first,
                ) != 0i32
                {
                    {
                        let tmp_9 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_10 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_11 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_12 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_13 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_14 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::display_error(
                            c_text(c"Error"),
                             view::characters(
                                tmp_14.create(|dst|{
                                    ffi::std_add_5(
                                        dst,
                                         tmp_13.create(|dst|{
                                            ffi::std_add_4(
                                                dst,
                                                 tmp_12.create(|dst|{
                                                    ffi::std_add_5(
                                                        dst,
                                                         tmp_11.create(|dst|{
                                                            ffi::std_add_4(
                                                                dst,
                                                                 tmp_10.create(|dst|{
                                                                    ffi::std_add_4(
                                                                        dst,
                                                                         tmp_9.create(|dst|{
                                                                            ffi::init_basic_string(dst, c_text(c"Problem moving file \x22"));
                                                                        }),
                                                                         ffi::strerror(*ffi::errno_location().cast::<i32>())
                                                                    );
                                                                }),
                                                                 c_text(c"\x22. From ")
                                                            );
                                                        }),
                                                         src_value
                                                    );
                                                }),
                                                 c_text(c" to ")
                                            );
                                        }),
                                         dst_value
                                    );
                                })
                            ).first
                        );
                    }
                }
            }
        }
    }
}

// ParseCollisionNormalsFile
pub(crate) unsafe extern "C" fn parse_collision_normals_file(scenegraph: Ptr, file: Ptr) -> i32 {
    unsafe {
        let _p4637 = crate::graphics::frame_timers::zone(c"ParseCollisionNormalsFile");
        let header_buf_storage = std::pin::pin!(Storage::<64>::new(None));
        let header_buf = header_buf_storage.create(|dst| {
            {
                zero_bytes(dst, 64);
                *dst.add(0).cast::<i8>() = 0i8;
            };
        });
        let mut index: i32 = 0i32;
        ffi::memread(
            header_buf,
            ffi::strlen(*ffi::global_k_collision_normal_identifier().cast::<Ptr>()),
            1i32 as u64,
            file,
            (&raw mut index).cast::<u8>(),
        );
        if ffi::strcmp(
            header_buf,
            *ffi::global_k_collision_normal_identifier().cast::<Ptr>(),
        ) != 0i32
        {
            let k_buf_size: i32 = 512i32;
            let buf_storage = std::pin::pin!(Storage::<512>::new(None));
            let buf = buf_storage.zeroed();
            ffi::format_string_2(
                buf,
                k_buf_size,
                c_text(c"Collision normal header '%s' does not match expected '%s'"),
                header_buf,
                *ffi::global_k_collision_normal_identifier().cast::<Ptr>(),
            );
            ffi::display_error(c_text(c"Error"), buf);
            return 1i32.wrapping_neg();
        }
        let mut version: i32 = 0i32;
        ffi::memread(
            (&raw mut version).cast::<u8>(),
            4u64,
            1i32 as u64,
            file,
            (&raw mut index).cast::<u8>(),
        );
        if (version <= 0i32) || (version > 2i32) {
            let k_buf_size_2: i32 = 512i32;
            let buf_2_storage = std::pin::pin!(Storage::<512>::new(None));
            let buf_2 = buf_2_storage.zeroed();
            ffi::format_string_3(
                buf_2,
                k_buf_size_2,
                c_text(c"Collision normal version '%d' does not match expected '%d'"),
                version,
                2i32,
            );
            ffi::display_error(c_text(c"Error"), buf_2);
            return 2i32.wrapping_neg();
        }
        let mut num_objects: i32 = 0i32;
        ffi::memread(
            (&raw mut num_objects).cast::<u8>(),
            4u64,
            1i32 as u64,
            file,
            (&raw mut index).cast::<u8>(),
        );
        let normal_buf_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_14)));
        let normal_buf = normal_buf_storage.create(|dst| {
            ffi::init_vector_14(dst);
        });
        let ledge_line_buf_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let ledge_line_buf = ledge_line_buf_storage.create(|dst| {
            ffi::init_vector_6(dst);
        });
        {
            let mut i: i32 = 0i32;
            while i < num_objects {
                {
                    let mut id: i32 = 0i32;
                    ffi::memread(
                        (&raw mut id).cast::<u8>(),
                        4u64,
                        1i32 as u64,
                        file,
                        (&raw mut index).cast::<u8>(),
                    );
                    let obj: Ptr = ffi::scene_graph_get_object_from_id(scenegraph, id);
                    let mut num_normals: i32 = 0i32;
                    ffi::memread(
                        (&raw mut num_normals).cast::<u8>(),
                        4u64,
                        1i32 as u64,
                        file,
                        (&raw mut index).cast::<u8>(),
                    );
                    ffi::vector_resize_6(normal_buf, num_normals as u64);
                    if num_normals > 0i32 {
                        ffi::memread(
                            view::elements::<16>(normal_buf).get(0i32 as u64),
                            16u64.wrapping_mul(num_normals as u64),
                            1i32 as u64,
                            file,
                            (&raw mut index).cast::<u8>(),
                        );
                    }
                    if version >= 2i32 {
                        let mut num_ledge_lines: i32 = 0i32;
                        ffi::memread(
                            (&raw mut num_ledge_lines).cast::<u8>(),
                            4u64,
                            1i32 as u64,
                            file,
                            (&raw mut index).cast::<u8>(),
                        );
                        if num_ledge_lines > 0i32 {
                            ffi::vector_resize_2(ledge_line_buf, num_ledge_lines as u64);
                            ffi::memread(
                                view::elements::<4>(ledge_line_buf).get(0i32 as u64),
                                4u64.wrapping_mul(num_ledge_lines as u64),
                                1i32 as u64,
                                file,
                                (&raw mut index).cast::<u8>(),
                            );
                        }
                    }
                    if !obj.is_null() && ((ffi::object_get_type(obj) as i32) == (ENV_OBJECT as i32))
                    {
                        let eo: Ptr = obj;
                        ffi::vector_assign_4(eo.add(ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM), normal_buf);
                        *eo.add(ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY)
                            .cast::<bool>() = true;
                        if version >= 2i32 {
                            ffi::vector_assign_5(eo.add(ENV_OBJECT_LEDGE_LINES), ledge_line_buf);
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        0i32
    }
}

// LoadCollisionNormals
pub(crate) unsafe extern "C" fn load_collision_normals(scenegraph: Ptr) {
    unsafe {
        let _p4692 = crate::graphics::frame_timers::zone(c"LoadCollisionNormals");
        let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            path_storage.create(|dst| {
                ffi::std_add_4(
                    dst,
                    tmp.create(|dst| {
                        ffi::path_get_original_path_str(
                            dst,
                            scenegraph.add(SCENE_GRAPH_LEVEL_PATH),
                        );
                    }),
                    c_text(c".col_norm.zip"),
                );
            })
        };
        if ffi::file_exists(path, K_ANY_PATH as i32) {
            let temp_path_storage = std::pin::pin!(Storage::<2048>::new(None));
            let temp_path = temp_path_storage.zeroed();
            ffi::find_file_path_5(
                view::characters(path).first,
                temp_path,
                2048i32,
                K_ANY_PATH as i32,
            );
            let expanded_zip_file_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_expanded_zip_file)));
            let expanded_zip_file = expanded_zip_file_storage.create(|dst| {
                ffi::init_expanded_zip_file(dst);
            });
            {
                let _p4699 = crate::graphics::frame_timers::zone(c"Unzipping file");
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::un_zip(
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, temp_path);
                        }),
                        expanded_zip_file,
                    );
                }
            }
            let buffer_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_15)));
            let buffer = buffer_storage.create(|dst| {
                ffi::init_vector_15(dst);
            });
            let mut data: Ptr = NULL;
            let mut filename: Ptr = NULL;
            let mut size: u32 = 0u32;
            ffi::expanded_zip_file_get_entry(
                expanded_zip_file,
                0i32 as u32,
                (&raw mut filename).cast::<u8>(),
                (&raw mut data).cast::<u8>(),
                (&raw mut size).cast::<u8>(),
            );
            ffi::vector_resize_7(buffer, size as u64);
            ffi::memcpy(
                view::elements::<1>(buffer).get(0i32 as u64),
                data,
                size as u64,
            );
            ffi::parse_collision_normals_file(scenegraph, buffer);
        }
    }
}

// DrawShaderNotice

// Overgrowth Online: while the menus compile shaders (Vulkan's warm-up), a
// notice in the top right corner with its progress, then "ready" a moment
pub(crate) unsafe extern "C" fn draw_shader_notice(graphics: Ptr) {
    unsafe {
        static ONCE_READY_UNTIL: OnceValue<4> = OnceValue::new(None);
        let ready_until = ONCE_READY_UNTIL.get(|dst| {
            *dst.cast::<u32>() = 0i32 as u32;
        });
        static ONCE_LAST_MENU_FRAME: OnceValue<4> = OnceValue::new(None);
        let last_menu_frame = ONCE_LAST_MENU_FRAME.get(|dst| {
            *dst.cast::<u32>() = 0i32 as u32;
        });
        static mut was_busy: bool = false;
        let mut done: i32 = 0i32;
        let mut total: i32 = 0i32;
        let mut pipelines: bool = false;
        let busy: bool = ffi::graphics_vulkan_warm_up_progress(
            graphics,
            (&raw mut done).cast::<u8>(),
            (&raw mut total).cast::<u8>(),
            (&raw mut pipelines).cast::<u8>(),
        );
        let now: u32 = ffi::sdl_get_ticks();
        if now.wrapping_sub(*last_menu_frame.cast::<u32>()) > (1000i32 as u32) {
            was_busy = false;
        }
        *last_menu_frame.cast::<u32>() = now;
        if was_busy && !busy {
            *ready_until.cast::<u32>() = now.wrapping_add(2000i32 as u32);
        }
        was_busy = busy;
        if !busy && (now >= *ready_until.cast::<u32>()) {
            return;
        }
        let scale: f32 = crate::gui::controls::with(|ui| ui.state.io.font_global_scale);
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_gui_set_next_window_pos(
                tmp.create(|dst| {
                    ffi::init_im_vec2(
                        dst,
                        crate::gui::controls::display()[0] - (16.0f32 * scale),
                        16.0f32 * scale,
                    );
                }),
                IM_GUI_COND_ALWAYS as i32,
                tmp_2.create(|dst| {
                    ffi::init_im_vec2(dst, 1.0f32, 0.0f32);
                }),
            );
        }
        ffi::im_gui_set_next_window_bg_alpha(0.7_f32);
        let flags: i32 = (((((IM_GUI_WINDOW_FLAGS_NO_DECORATION as i32)
            | (IM_GUI_WINDOW_FLAGS_NO_INPUTS as i32))
            | (IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE as i32))
            | (IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS as i32))
            | (IM_GUI_WINDOW_FLAGS_NO_FOCUS_ON_APPEARING as i32))
            | (IM_GUI_WINDOW_FLAGS_NO_NAV as i32);
        if ffi::im_gui_begin(c_text(c"##shader_notice"), NULL, flags) {
            if busy {
                crate::gui::dimgui::format::text("Compiling shaders");
                let overlay_storage = std::pin::pin!(Storage::<64>::new(None));
                let overlay = overlay_storage.zeroed();
                ffi::snprintf(
                    overlay,
                    64u64,
                    if total > 0i32 {
                        c_text(c"%s %d / %d")
                    } else {
                        c_text(c"%s")
                    },
                    if pipelines {
                        c_text(c"pipelines")
                    } else {
                        c_text(c"programs")
                    },
                    done,
                    total,
                );
                {
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_gui_progress_bar(
                        if total > 0i32 {
                            (done as f32) / (total as f32)
                        } else {
                            0.0f32
                        },
                        tmp_3.create(|dst| {
                            ffi::init_im_vec2(dst, 280.0f32 * scale, 0.0f32);
                        }),
                        overlay,
                    );
                }
            } else {
                crate::gui::dimgui::format::text("Shaders ready");
            }
        }
        ffi::im_gui_end();
    }
}

pub(crate) mod render;

// Engine::LoadConfigFile
pub(crate) unsafe extern "C" fn engine_load_config_file(this: Ptr) {
    unsafe {
        static mut k_buf_size: i32 = 512i32;
        let defaults_path_storage = std::pin::pin!(Storage::<512>::new(None));
        let defaults_path = defaults_path_storage.zeroed();
        if ffi::find_file_path_5(
            c_text(c"Data/defaults.txt"),
            defaults_path,
            k_buf_size,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        ) == 1i32.wrapping_neg()
        {
            ffi::fatal_error(
                c_text(c"Error"),
                 c_text(
                    c"Working directory is probably not set correctly -- could not find defaults.txt in Data folder"
                )
            );
        }
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::config_load(
                ffi::global_default_config(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, defaults_path);
                }),
            );
        }
        let config_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let config_path = config_path_storage.create(|dst| {
            ffi::get_config_path(dst);
        });
        if !(ffi::config_load(ffi::global_config(), config_path)) {
            // If no config file, then load defaults file, and create config file from that
            if {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                !(ffi::config_load(
                    ffi::global_config(),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, defaults_path);
                    }),
                ))
            } {
                let abs_path_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let abs_path = {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    abs_path_storage.create(|dst| {
                        ffi::abs_path_from_rel(
                            dst,
                            tmp_3.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"/Data"));
                            }),
                        );
                    })
                };
                ffi::fatal_error_2(
                    c_text(c"Error"),
                     c_text(
                        c"Working directory is probably not set correctly -- could not find config.txt or defaults.txt in Data folder: %s"
                    ),
                     view::characters(abs_path).first
                );
            }
            ffi::config_save(ffi::global_config(), config_path);
        } else {
            // If config file is found, then fill in missing values with the defaults
            let old_config_storage = std::pin::pin!(Storage::<168>::new(Some(ffi::drop_config)));
            let old_config = old_config_storage.create(|dst| {
                ffi::init_config(dst, ffi::global_config());
            });
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::config_load_2(
                    ffi::global_config(),
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, defaults_path);
                    }),
                    true,
                );
            }
            // Preserve existing scaling choices when introducing the top-level mode.
            if !(ffi::config_has_key(old_config, c_text(c"difficulty_scaling"))) {
                {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::string_variant_assign(
                        ffi::config_get_ref(ffi::global_config(), c_text(c"difficulty_scaling")),
                        (ffi::config_has_key(old_config, c_text(c"campaign_mp_scaling"))
                            && ffi::string_variant_to_bool(ffi::config_at(
                                old_config,
                                tmp_5.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"campaign_mp_scaling"));
                                }),
                            )))
                            || (ffi::config_has_key(old_config, c_text(c"campaign_mp_nightmare"))
                                && ffi::string_variant_to_bool(ffi::config_at(
                                    old_config,
                                    tmp_6.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"campaign_mp_nightmare"),
                                        );
                                    }),
                                ))),
                    );
                }
            }
            if {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                (!(ffi::config_has_key(old_config, c_text(c"campaign_ai_scaling")))
                    && ffi::config_has_key(old_config, c_text(c"campaign_mp_nightmare")))
                    && ffi::string_variant_to_bool(ffi::config_at(
                        old_config,
                        tmp_7.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"campaign_mp_nightmare"));
                        }),
                    ))
            } {
                ffi::string_variant_assign(
                    ffi::config_get_ref(ffi::global_config(), c_text(c"campaign_ai_scaling")),
                    true,
                );
            }
            if ffi::config_different(old_config, ffi::global_config()) {
                ffi::config_save(ffi::global_config(), config_path);
            }
        }
        ffi::string_variant_assign_2(
            ffi::config_get_ref(ffi::global_config(), c_text(c"menu_player_config")),
            0i32,
        );
        ffi::graphics_set_from_config_2(ffi::graphics_instance(), ffi::global_config());
        ffi::input_set_from_config(ffi::input_instance(), ffi::global_config());
        {
            ffi::camera_set_auto_camera(
                ffi::active_cameras_get(),
                crate::internal::config::lookup::boolean("auto_camera"),
            );
        }
        {
            *ffi::debug_draw_aux_instance()
                .add(DEBUG_DRAW_AUX_VISIBLE_SOUND_SPHERES)
                .cast::<bool>() = crate::internal::config::lookup::boolean("visible_sound_spheres");
        }
        {
            *ffi::global_g_albedo_only().cast::<bool>() =
                crate::internal::config::lookup::boolean("albedo_only");
        }
        {
            *ffi::global_g_disable_fog().cast::<bool>() =
                crate::internal::config::lookup::integer("disable_fog") != 0i32;
        }
        {
            *ffi::global_g_no_reflection_capture().cast::<bool>() =
                crate::internal::config::lookup::boolean("no_reflection_capture");
        }
        {
            *ffi::global_g_no_decals().cast::<bool>() =
                crate::internal::config::lookup::boolean("no_decals");
        }
        {
            *ffi::global_g_no_decal_elements().cast::<bool>() =
                crate::internal::config::lookup::boolean("no_decal_elements");
        }
        {
            *ffi::global_g_no_detailmaps().cast::<bool>() =
                crate::internal::config::lookup::boolean("no_detailmaps");
        }
        {
            *ffi::global_g_single_pass_shadow_cascade().cast::<bool>() =
                crate::internal::config::lookup::boolean("single_pass_shadow_cascade");
        }
        {
            ffi::threaded_sound_set_music_volume(
                this.add(ENGINE_SOUND),
                crate::internal::config::lookup::float("music_volume"),
            );
        }
        {
            ffi::threaded_sound_set_master_volume(
                this.add(ENGINE_SOUND),
                crate::internal::config::lookup::float("master_volume"),
            );
        }
        let extra_data_path_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let extra_data_path = {
            extra_data_path_storage.create(|dst| {
                ffi::string_variant_str(
                    dst,
                    crate::internal::config::lookup::global_value("extra_data_path"),
                );
            })
        };
        // Only care about data path if it's specified.
        if view::characters(extra_data_path).len() > (0i32 as u64) {
            if ffi::check_file_access(view::characters(extra_data_path).first) {
                ffi::add_path(view::characters(extra_data_path).first, K_DATA_PATHS);
            } else {
                let ss_storage =
                    std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
                let ss = ss_storage.create(|dst| {
                    ffi::init_basic_stringstream(dst);
                });
                ffi::std_append(
                    ffi::basic_ostream_append_2(
                        ffi::std_append_2(
                            ffi::std_append(ss.add(16), c_text(c"Could not find: ")),
                            extra_data_path,
                        ),
                        ffi::pointer_std_endl(),
                    ),
                    c_text(c" Check extra_data_path in config file"),
                );
                {
                    let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::display_error_2(
                        c_text(c"Warning"),
                        view::characters(tmp_20.create(|dst| {
                            ffi::basic_stringstream_str(dst, ss);
                        }))
                        .first,
                        OK,
                        false,
                    );
                }
            }
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 5896)
                    .bytes(b"No extra_data_path was specified.")
                    .newline();
            }
        }
        ffi::basic_string_assign_2(
            ffi::shaders_instance().add(SHADERS_SHADER_DIR_PATH),
            c_text(c"Data/GLSL/"),
        );
        ffi::basic_string_assign_2(ffi::global_script_dir_path(), c_text(c"Data/Scripts/"));
        let mod_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let mod_path = {
            mod_path_storage.create(|dst| {
                ffi::string_variant_str(
                    dst,
                    crate::internal::config::lookup::global_value("mod_path0"),
                );
            })
        };
        if !view::characters(mod_path).is_empty() {
            if ffi::check_file_access(view::characters(mod_path).first) {
                ffi::add_path(view::characters(mod_path).first, K_MOD_PATHS);
            } else {
                let k_buf_size_2: i32 = 512i32;
                let err_storage = std::pin::pin!(Storage::<512>::new(None));
                let err = err_storage.zeroed();
                ffi::format_string(
                    err,
                    k_buf_size_2,
                    c_text(c"Could not open path: %s\x0a"),
                    view::characters(mod_path).first,
                );
                ffi::display_error(c_text(c"Error"), err);
            }
        }
    }
}

// Engine::PreloadAssets
pub(crate) unsafe extern "C" fn engine_preload_assets(this: Ptr, level_path: Ptr) {
    unsafe {
        // Release currently hold preloaded from previous level so they may get retagged.
        ffi::asset_manager_release_asset_hold_load(
            this.add(ENGINE_ASSET_MANAGER),
            1u64.wrapping_shr(0i32 as u32) as u32,
        );
        let preload_files: Ptr =
            ffi::asset_preload_get_preload_files(ffi::asset_preload_instance());
        {
            crate::logging::Line::new(INFO, b"__", b"engine.cpp", 5919)
                .bytes(b"Starting Preloading for: ")
                .path(&*(level_path).cast::<crate::AssetPath>())
                .newline();
        }
        {
            let range1: Ptr = preload_files;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<80>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<80>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let preload_file: Ptr = view::cursor(begin1);
                    {
                        if {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            *preload_file.add(ASSET_ALL_LEVELS).cast::<bool>()
                                || ffi::std_equal_2(
                                    preload_file.add(ASSET_LEVEL_NAME),
                                    tmp_2.create(|dst| {
                                        ffi::path_get_original_path_str(dst, level_path);
                                    }),
                                )
                        } {
                            let p_storage = std::pin::pin!(Storage::<4108>::new(None));
                            let p = p_storage.create(|dst| {
                                ffi::find_file_path_6(
                                    dst,
                                    preload_file.add(ASSET_PATH),
                                    K_ANY_PATH as i32,
                                    false,
                                );
                            });
                            if ffi::path_is_valid(p) {
                                ffi::asset_manager_load_sync(
                                    ffi::engine_get_asset_manager(this),
                                    *preload_file.add(ASSET_ASSET_TYPE).cast::<u32>(),
                                    preload_file.add(ASSET_PATH),
                                    *preload_file.add(ASSET_LOAD_FLAGS).cast::<u32>(),
                                    1u64.wrapping_shr(0i32 as u32) as u32,
                                );
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 80);
            }
        }
    }
}

mod loading;

// Engine::LoadLevelData. Only the loading loop publishes readiness.
unsafe fn load_level_data(this: Ptr, level_path: Ptr) -> loading::Finished {
    unsafe {
        let _level_stream = crate::random::loading(1);
        {
            crate::logging::Line::new(INFO, b"__", b"engine.cpp", 5933)
                .bytes(b"Load Level: \x22")
                .path(&*(level_path).cast::<crate::AssetPath>())
                .bytes(b"\x22")
                .newline();
        }
        ffi::name_current_thread(c_text(c"Level loading thread"));
        let _p5938 = crate::graphics::frame_timers::zone(c"Loading level");
        if !(*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
            .cast::<Ptr>()
            == NULL)
        {
            {
                crate::logging::Line::new(FATAL, b"__", b"engine.cpp", 5940)
                    .bytes(b"Failed assert \x22scenegraph_->bullet_world_ == NULL\x22")
                    .newline();
            }
        }
        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
            .cast::<Ptr>() = ffi::new_bullet_world();
        ffi::bullet_world_init(
            *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                .cast::<Ptr>(),
            true,
        );
        ffi::bullet_world_set_gravity(
            *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                .cast::<Ptr>(),
            ffi::physics_instance().add(PHYSICS_GRAVITY),
        );
        {
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            ffi::bullet_world_create_plane(
                *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                    .cast::<Ptr>(),
                tmp_3.create(|dst| {
                    (view::Components::<3>([0.0f32, 1.0f32, 0.0f32])).store(dst);
                }),
                -100.0f32,
            );
        }
        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD))
            .cast::<Ptr>() = ffi::new_bullet_world();
        ffi::bullet_world_init_2(
            *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD))
                .cast::<Ptr>(),
        );
        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_PLANT_BULLET_WORLD))
            .cast::<Ptr>() = ffi::new_bullet_world();
        ffi::bullet_world_init_2(
            *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_PLANT_BULLET_WORLD))
                .cast::<Ptr>(),
        );
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::add_loading_text(tmp_4.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"Loading level..."));
            }));
        }
        if !ffi::level_loader_load_level(level_path, *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()) {
            return loading::Finished {
                at: ffi::sdl_ts_get_ticks() as f32,
                ready: false,
            };
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::add_loading_text(tmp_5.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"Preloading assets..."));
            }));
        }
        ffi::engine_preload_assets(this, level_path);
        // Clear all unused assets, after loading new level.
        while ffi::asset_manager_unload_unreferenced(
            this.add(ENGINE_ASSET_MANAGER),
            0i32,
            0i32 as u32,
        ) {}
        ffi::mutex_lock(this.add(ENGINE_LOADING_MUTEX));
        ffi::load_collision_normals(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>());
        {
            let _p5978 = crate::graphics::frame_timers::zone(c"UpdateControlledModule");
            ffi::avatar_control_manager_update(this.add(ENGINE_AVATAR_CONTROL_MANAGER));
        }
        let at = ffi::sdl_ts_get_ticks() as f32;
        ffi::map_editor_queue_save_history_state(
            *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>(),
        );
        ffi::mutex_unlock(this.add(ENGINE_LOADING_MUTEX));
        loading::Finished { at, ready: true }
    }
}

// Engine::ClearLoadedLevel
pub(crate) unsafe extern "C" fn engine_clear_loaded_level(this: Ptr) {
    unsafe {
        clear_for_transition(this, false);
    }
}

unsafe fn clear_for_transition(this: Ptr, advance: bool) {
    crate::timeline::local_world(false);
    unsafe {
        crate::graphics::temporal::shutdown();
        ffi::raytrace_release_targets();
        ffi::session_saves_scene_closed();
        if ffi::unique_ptr_as_bool(this.add(ENGINE_PLAYER_MENUS)) {
            ffi::local_player_menus_clear(ffi::unique_ptr_get(this.add(ENGINE_PLAYER_MENUS)));
        }
        *this.add(ENGINE_TRACKED_LEVEL_FOCUS).cast::<bool>() = false;
        *this.add(ENGINE_CURRENT_MENU_PLAYER).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(ENGINE_DEBUG_LOCAL_SPLIT_SCREEN).cast::<bool>() = false;
        ffi::vector_clear_2(this.add(ENGINE_AVATAR_IDS));
        ffi::vector_clear_2(this.add(ENGINE_NPC_AVATAR_IDS));
        *this.add(ENGINE_NUM_AVATARS).cast::<i32>() = {
            let place = this.add(ENGINE_NUM_NPC_AVATARS);
            *place.cast::<i32>() = 0i32;
            *place.cast::<i32>()
        };
        // We want music in menues now, levels have to clear their own sounds.
        ffi::threaded_sound_clear_transient(this.add(ENGINE_SOUND));
        ffi::threaded_sound_update_game_timestep(
            this.add(ENGINE_SOUND),
            *ffi::global_game_timer().add(TIMER_TIMESTEP).cast::<f32>(),
        );
        ffi::threaded_sound_update_game_timescale(this.add(ENGINE_SOUND), 1.0f32);
        ffi::threaded_sound_update(this.add(ENGINE_SOUND));
        if !(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).is_null() {
            ffi::scene_graph_dispose(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>());
            ffi::delete_scene_graph(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>());
            *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>() = NULL;
        }
        ffi::models_dispose(ffi::models_instance());
        ffi::online_clear_id_translations(ffi::online_instance());
        ffi::asset_manager_update(this.add(ENGINE_ASSET_MANAGER));
        ffi::asset_manager_dump_load_warning_data(
            this.add(ENGINE_ASSET_MANAGER),
            c_text(c"asset_manager_warnings.xml"),
        );
        ffi::active_cameras_reset_local_cameras(ffi::active_cameras_instance());
        if *this.add(ENGINE_LEVEL_LOADED).cast::<bool>() {
            // The scene has been disposed. Roster restoration correctly
            // rejects changes while a level still owns its controllers.
            *this.add(ENGINE_LEVEL_LOADED).cast::<bool>() = false;
            if (!advance || !lich_chain_film()) && ffi::lich_finish_film() {
                ffi::input_request_quit(ffi::input_instance());
            }
        }
        ffi::debug_draw_dispose(ffi::debug_draw_instance());
        if crate::internal::config::lookup::boolean("full_level_unload") {
            {
                crate::logging::Line::new(INFO, b"__", b"engine.cpp", 6021)
                    .bytes(b"Unloading all unreferenced assets after clearing level [full_level_unload: true]...")
                    .newline();
            }
            let pre_count: u64 =
                ffi::asset_manager_get_loaded_asset_count(this.add(ENGINE_ASSET_MANAGER));
            let tex_pre_count: u64 = ffi::asset_manager_get_asset_type_count(
                this.add(ENGINE_ASSET_MANAGER),
                TEXTURE_ASSET,
            ) as u64;
            while ffi::asset_manager_unload_unreferenced(
                this.add(ENGINE_ASSET_MANAGER),
                0i32,
                0i32 as u32,
            ) {}
            ffi::textures_delete_unused_textures(ffi::textures_instance());
            {
                crate::logging::Line::new(INFO, b"__", b"engine.cpp", 6027)
                    .number(
                        (pre_count.wrapping_sub(ffi::asset_manager_get_loaded_asset_count(
                            this.add(ENGINE_ASSET_MANAGER),
                        ))) as u64,
                    )
                    .bytes(b" Assets were unloaded")
                    .newline();
            }
            {
                crate::logging::Line::new(INFO, b"__", b"engine.cpp", 6028)
                    .number(
                        (tex_pre_count.wrapping_sub(ffi::asset_manager_get_asset_type_count(
                            this.add(ENGINE_ASSET_MANAGER),
                            TEXTURE_ASSET,
                        ) as u64)) as u64,
                    )
                    .bytes(b" Texture assets were unloaded")
                    .newline();
            }
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 6030)
                    .bytes(b"Skipping post-clear level unload (Increases peak memory usage)[full_level_unload: false]")
                    .newline();
            }
        }
    }
}

// Engine::LoadLevel
pub(crate) unsafe extern "C" fn engine_load_level(this: Ptr, mut queued_level: crate::AssetPath) {
    let queued_level = (&raw mut queued_level).cast::<u8>();
    unsafe {
        let _level_stream = crate::random::loading(0);
        ffi::asset_manager_set_load_warning_mode(
            ffi::engine_get_asset_manager(this),
            false,
            c_text(c""),
            c_text(c""),
        );
        ffi::path_assign(
            ffi::shaders_instance().add(SHADERS_LEVEL_PATH),
            queued_level,
        );
        *ffi::shaders_instance()
            .add(SHADERS_CREATE_PROGRAM_WARNING)
            .cast::<bool>() = false;
        let _p6040 = crate::graphics::frame_timers::zone(c"Loading queued level");
        let level_path_storage = std::pin::pin!(Storage::<4108>::new(None));
        let level_path = level_path_storage.create(|dst| {
            copy_bytes(queued_level, dst, 4108);
        });
        ffi::path_assign(this.add(ENGINE_LATEST_LEVEL_PATH), level_path);
        let difficulty_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let difficulty = difficulty_storage.create(|dst| {
            ffi::config_get_closest_difficulty(dst, ffi::global_config());
        });
        if ffi::std_equal(difficulty, c_text(c"Casual")) {
            ffi::asset_ref_assign(
                this.add(ENGINE_LOADING_SCREEN_OG_LOGO),
                this.add(ENGINE_LOADING_SCREEN_OG_LOGO_CASUAL),
            );
        } else {
            if ffi::std_equal(difficulty, c_text(c"Hardcore")) {
                ffi::asset_ref_assign(
                    this.add(ENGINE_LOADING_SCREEN_OG_LOGO),
                    this.add(ENGINE_LOADING_SCREEN_OG_LOGO_HARDCORE),
                );
            } else {
                if ffi::std_equal(difficulty, c_text(c"Expert"))
                    || ffi::std_equal(difficulty, c_text(c"Nightmare"))
                {
                    ffi::asset_ref_assign(
                        this.add(ENGINE_LOADING_SCREEN_OG_LOGO),
                        this.add(ENGINE_LOADING_SCREEN_OG_LOGO_EXPERT),
                    );
                }
            }
        }
        if ffi::path_is_valid(level_path) {
            let lia_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            let lia = {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                lia_storage.create(|dst| {
                    ffi::asset_manager_load_sync_2(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, ffi::path_get_original_path(level_path));
                        }),
                    );
                })
            };
            if ffi::asset_ref_valid(lia) {
                let shortest_path_storage = std::pin::pin!(Storage::<4108>::new(None));
                let shortest_path = {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    shortest_path_storage.create(|dst| {
                        ffi::find_shortest_path2(
                            dst,
                            tmp_2.create(|dst| {
                                ffi::init_basic_string(dst, ffi::path_get_full_path(level_path));
                            }),
                        );
                    })
                };
                let mut shortest_path_orig_folder: Ptr = ffi::path_get_original_path(shortest_path);
                if ffi::beginswith(shortest_path_orig_folder, c_text(c"Data/Levels/")) {
                    shortest_path_orig_folder = array_element::<1>(
                        shortest_path_orig_folder,
                        ffi::strlen(c_text(c"Data/Levels/")) as isize,
                    );
                }
                *this.add(ENGINE_LEVEL_HAS_SCREENSHOT).cast::<bool>() = false;
                crate::asset::assetref::clear(this.add(ENGINE_LEVEL_SCREENSHOT));
                let screenshot_path_storage = std::pin::pin!(Storage::<2048>::new(None));
                let screenshot_path = screenshot_path_storage.zeroed();
                if (view::characters(ffi::level_info_asset_get_loading_screen_image(
                    ffi::asset_ref_get_2(lia),
                ))
                .is_empty() as i32)
                    == (false as i32)
                {
                    ffi::strscpy(
                        screenshot_path,
                        view::characters(ffi::level_info_asset_get_loading_screen_image(
                            ffi::asset_ref_get_2(lia),
                        ))
                        .first,
                        2048i32 as u64,
                    );
                } else {
                    {
                        crate::logging::Line::new(INFO, b"__", b"engine.cpp", 6074)
                            .bytes(b"No loading screen image, loading normal.")
                            .newline();
                    }
                    ffi::format_string(
                        screenshot_path,
                        2048i32,
                        c_text(c"Data/LevelLoading/%s_loading.jpg"),
                        shortest_path_orig_folder,
                    );
                }
                if ffi::file_exists_2(
                    screenshot_path,
                    (K_MOD_PATHS as i32) | (K_DATA_PATHS as i32),
                ) {
                    {
                        let tmp_4 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_5 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                        ffi::asset_ref_assign(
                            this.add(ENGINE_LEVEL_SCREENSHOT),
                            tmp_5.create(|dst| {
                                ffi::asset_manager_load_sync_3(
                                    dst,
                                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                                    tmp_4.create(|dst| {
                                        ffi::init_basic_string(dst, screenshot_path);
                                    }),
                                    (((PX_NOCONVERT as i32) | (PX_NOREDUCE as i32))
                                        | (PX_NOMIPMAP as i32))
                                        as u32,
                                    0i32 as u32,
                                );
                            }),
                        );
                    }
                } else {
                    if ffi::online_is_active(ffi::online_instance()) {
                        // Multiplayer needs an image for the "waiting for all clients" dialogue!
                        ffi::strscpy(
                            screenshot_path,
                            c_text(c"Data/Images/full_fallback.png"),
                            2048i32 as u64,
                        );
                        if ffi::file_exists_2(
                            screenshot_path,
                            (K_MOD_PATHS as i32) | (K_DATA_PATHS as i32),
                        ) {
                            {
                                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_7 =
                                    std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                                ffi::asset_ref_assign(
                                    this.add(ENGINE_LEVEL_SCREENSHOT),
                                    tmp_7.create(|dst| {
                                        ffi::asset_manager_load_sync_3(
                                            dst,
                                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                                            tmp_6.create(|dst| {
                                                ffi::init_basic_string(dst, screenshot_path);
                                            }),
                                            (((PX_NOCONVERT as i32) | (PX_NOREDUCE as i32))
                                                | (PX_NOMIPMAP as i32))
                                                as u32,
                                            0i32 as u32,
                                        );
                                    }),
                                );
                            }
                        } else {
                            ffi::asset_ref_assign(
                                this.add(ENGINE_LEVEL_SCREENSHOT),
                                this.add(ENGINE_LOADING_SCREEN_LOGO),
                            );
                        }
                    }
                }
                if ffi::asset_ref_valid_2(this.add(ENGINE_LEVEL_SCREENSHOT)) {
                    *this.add(ENGINE_LEVEL_HAS_SCREENSHOT).cast::<bool>() = true;
                    *this.add(ENGINE_FIRST_LEVEL_DRAWN).cast::<u32>() =
                        ((2147483647i32 as u32).wrapping_mul(2u32)).wrapping_add(1u32);
                }
                ffi::engine_add_level_path_to_recent_levels(this, level_path);
                clear_for_transition(this, true);
                let session = ffi::online_instance();
                let fixed_lobby = crate::timeline::active()
                    && ffi::online_is_local_only_session(session)
                    && !ffi::online_lobby_waiting(session)
                    && !ffi::online_lobby_build(session);
                crate::timeline::local_world(fixed_lobby);
                crate::timeline::stage();
                if crate::timeline::active() {
                    let map = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let level = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    lich_chapter_begin(
                        map.create(|p| ffi::path_get_original_path_str(p, level_path)),
                        level.create(|p| engine_get_current_level_id(p, this)),
                    );
                }
                if fixed_lobby && crate::timeline::views::linked() {
                    let name = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let map = name.create(|p| ffi::path_get_original_path_str(p, level_path));
                    if !lich_chain_start(map) {
                        crate::timeline::home();
                        ffi::lich_finish_film();
                        return;
                    }
                }
                if fixed_lobby || (crate::timeline::active() && !ffi::online_is_active(session)) {
                    *ffi::global_game_timer()
                        .add(TIMER_FRAME_COUNT)
                        .cast::<u64>() = 0i32 as u64;
                    *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>() = 0i32 as f32;
                    ffi::timer_cancel_timed_slow_motion(ffi::global_game_timer());
                }
                *this.add(ENGINE_FORCED_SPLIT_SCREEN_MODE).cast::<u32>() = K_FORCED_MODE_NONE;
                *this.add(ENGINE_PAUSED).cast::<bool>() = false;
                *this.add(ENGINE_MENU_PAUSED).cast::<bool>() = false;
                *this.add(ENGINE_USER_PAUSED).cast::<bool>() = false;
                *this.add(ENGINE_SLOW_MOTION).cast::<bool>() = false;
                ffi::engine_commit_pause(this);
                *this
                    .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING)
                    .cast::<bool>() = false;
                *this
                    .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_QUIT_IF_NOT_CANCELLED)
                    .cast::<bool>() = false;
                *this
                    .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED)
                    .cast::<bool>() = false;
                *this
                    .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_LAST_RESULT)
                    .cast::<bool>() = false;
                *ffi::global_shadow_cache_dirty().cast::<bool>() = true;
                *ffi::global_shadow_cache_dirty_sun_moved().cast::<bool>() = true;
                *ffi::global_shadow_cache_dirty_level_loaded().cast::<bool>() = true;
                if !(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>() == NULL) {
                    {
                        crate::logging::Line::new(FATAL, b"__", b"engine.cpp", 6116)
                            .bytes(b"Failed assert \x22scenegraph_ == NULL\x22")
                            .newline();
                    }
                }
                *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>() = ffi::new_scene_graph();
                *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_CUBEMAPS_NEED_REFRESH))
                .cast::<bool>() = true;
                {
                    *(((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                    .add(LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED))
                    .cast::<bool>() = crate::internal::config::lookup::boolean("tet_mesh_lighting");
                }
                {
                    *(((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                    .add(LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED))
                    .cast::<bool>() =
                        crate::internal::config::lookup::boolean("light_volume_lighting");
                }
                let as_data_storage = std::pin::pin!(Storage::<16>::new(None));
                let as_data = as_data_storage.create(|dst| {
                    ffi::init_as_data(dst);
                });
                *as_data.add(AS_DATA_SCENEGRAPH).cast::<Ptr>() =
                    *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>();
                *as_data.add(AS_DATA_GUI).cast::<Ptr>() = this.add(ENGINE_GUI);
                *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_PARTICLE_SYSTEM))
                    .cast::<Ptr>() = ffi::new_particle_system(as_data);
                *((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_PARTICLE_SYSTEM))
                .cast::<Ptr>())
                .add(PARTICLE_SYSTEM_PARTICLE_TYPES))
                .cast::<Ptr>() = this.add(ENGINE_PARTICLE_TYPES);
                *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY))
                    .cast::<Ptr>() = ffi::new_sky();
                *(((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_FLARES))
                    .add(FLARES_SCENEGRAPH))
                .cast::<Ptr>() = *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>();
                *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                    .cast::<Ptr>() = ffi::new_map_editor();
                *((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                    .cast::<Ptr>())
                .add(MAP_EDITOR_GUI))
                .cast::<Ptr>() = this.add(ENGINE_GUI);
                ffi::map_editor_initialize(
                    *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                        .cast::<Ptr>(),
                    *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                );
                *((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                    .cast::<Ptr>())
                .add(MAP_EDITOR_STATE))
                .cast::<u32>() = K_IDLE;
                ffi::map_editor_set_type_enabled(
                    *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                        .cast::<Ptr>(),
                    LIGHT_PROBE_OBJECT,
                    *(((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                    .add(LIGHT_PROBE_COLLECTION_SHOW_PROBES))
                    .cast::<bool>(),
                );
                *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                    .cast::<Ptr>() = ffi::new_level();
                ffi::level_initialize(
                    *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                        .cast::<Ptr>(),
                    *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                    this.add(ENGINE_GUI),
                );
                ffi::script_params_set_object_id(
                    ffi::level_script_params(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                            .cast::<Ptr>(),
                    ),
                    u32::MAX,
                );
                *ffi::global_primary_light().cast::<Ptr>() =
                    (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_PRIMARY_LIGHT);
                {
                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::add_loading_text(tmp_13.create(|dst| {
                        ffi::std_add_4(
                            dst,
                            tmp_12.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    c_text(c"Starting to load \x22"),
                                    tmp_11.create(|dst| {
                                        ffi::path_get_full_path_str(dst, level_path);
                                    }),
                                );
                            }),
                            c_text(c"\x22"),
                        );
                    }));
                }
                ffi::input_set_grab_mouse(ffi::input_instance(), false);
                ffi::ui_show_cursor(true);
                *this.add(ENGINE_STARTED_LOADING_TIME).cast::<i32>() =
                    ffi::sdl_ts_get_ticks() as i32;
                *this.add(ENGINE_LOAD_SCREEN_TIP).cast::<i8>() = 0i8;
                ffi::clear_file_lookups();
                ffi::engine_load_screen_loop(this, true);
                *ffi::global_interrupt_loading().cast::<bool>() = false;
                loading::drive(this, level_path);
                {
                    ffi::graphics_set_simple_shadows(
                        ffi::graphics_instance(),
                        crate::internal::config::lookup::boolean("simple_shadows"),
                    );
                }
                if *ffi::global_interrupt_loading().cast::<bool>() {
                    ffi::engine_clear_loaded_level(this);
                    return;
                }
                if (*ffi::global_g_no_reflection_capture().cast::<bool>() as i32) == (false as i32)
                {
                    ffi::scene_graph_load_reflection_capture_cubemaps(
                        *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                    );
                }
                if true {
                    let _p6178 =
                        crate::graphics::frame_timers::zone(c"Init light probe collection");
                    ffi::light_probe_collection_init(
                        (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                    );
                }
                {
                    let _p6182 =
                        crate::graphics::frame_timers::zone(c"Init dynamic light collection");
                    ffi::dynamic_light_collection_init(
                        (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION),
                    );
                }
                {
                    let _p6186 = crate::graphics::frame_timers::zone(c"Initialize level");
                    ffi::level_initialize(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                            .cast::<Ptr>(),
                        *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                        this.add(ENGINE_GUI),
                    );
                }
                {
                    let _p6191 =
                        crate::graphics::frame_timers::zone(c"Send 'added_object' messages");
                    {
                        let range3: Ptr =
                            (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                                    static mut k_buf_size: i32 = 256i32;
                                    let msg_storage = std::pin::pin!(Storage::<256>::new(None));
                                    let msg = msg_storage.zeroed();
                                    ffi::format_string_6(
                                        msg,
                                        k_buf_size,
                                        c_text(c"added_object %d"),
                                        ffi::object_get_id(obj),
                                    );
                                    {
                                        let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::level_message(
                                            *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                                .add(SCENE_GRAPH_LEVEL))
                                            .cast::<Ptr>(),
                                            tmp_17.create(|dst| {
                                                ffi::init_basic_string(dst, msg);
                                            }),
                                        );
                                    }
                                }
                            }
                            view::advance_cursor(begin3, 8);
                        }
                    }
                }
                {
                    let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::add_loading_text(tmp_18.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Loading sky..."));
                    }));
                }
                ffi::engine_draw_load_screen(this, true);
                {
                    let _p6204 = crate::graphics::frame_timers::zone(c"Load sky");
                    ffi::sky_queue_load_resources(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY))
                            .cast::<Ptr>(),
                    );
                    ffi::sky_bake_first_pass(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY))
                            .cast::<Ptr>(),
                    );
                    if (*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_TERRAIN_OBJECT))
                    .cast::<Ptr>())
                    .is_null()
                    {
                        ffi::sky_bake_second_pass(
                            *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY))
                                .cast::<Ptr>(),
                            NULL,
                        );
                    }
                }
                {
                    let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::add_loading_text(tmp_19.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Reinitializing prefabs..."));
                    }));
                }
                ffi::map_editor_reload_all_prefabs(
                    *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                        .cast::<Ptr>(),
                );
                ffi::map_editor_queue_save_history_state(
                    *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                        .cast::<Ptr>(),
                );
                {
                    let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::add_loading_text(tmp_20.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            c_text(c"Level load completed, initiating game..."),
                        );
                    }));
                }
                {
                    let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::add_loading_text(tmp_21.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Preloading shaders..."));
                    }));
                }
                {
                    let _p6220 = crate::graphics::frame_timers::zone(c"Preload shaders");
                    ffi::scene_graph_preload_shaders(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>());
                }
                if ffi::use_vulkan() {
                    let _p6224 = crate::graphics::frame_timers::zone(c"Vulkan pipelines");
                    ffi::vk_draw_precreate_pipelines();
                }
                ffi::engine_draw_load_screen(this, true);
                if true {
                    let _p6231 =
                        crate::graphics::frame_timers::zone(c"Update light probe texture buffer");
                    ffi::light_probe_collection_update_texture_buffer(
                        (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_BULLET_WORLD))
                        .cast::<Ptr>(),
                    );
                }
                // Overgrowth Online: a machine that is building keeps its editor across a level change (it
                // played, paused: frozen); a level that starts in play mode puts the engine there too, or
                // closing the editor it still thought open asserted (SendInRabbot in play mode)
                let keep_editor: bool = (((*this
                    .add(ENGINE_CURRENT_ENGINE_STATE)
                    .add(ENGINE_STATE_TYPE)
                    .cast::<u32>() as i32)
                    == (K_ENGINE_EDITOR_LEVEL_STATE as i32))
                    && (ffi::online_build_session(ffi::online_instance())
                        || (ffi::online_single_player_run(ffi::online_instance())
                            && ffi::online_lobby_build(ffi::online_instance()))))
                    && ffi::online_may_use_editor(ffi::online_instance());
                if {
                    !keep_editor
                        && ((((crate::internal::config::lookup::boolean("editor_mode") as i32)
                            == (false as i32))
                            && !(view::elements::<8>(
                                (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_MOVEMENT_OBJECTS),
                            )
                            .is_empty()))
                            || ((*this
                                .add(ENGINE_CURRENT_ENGINE_STATE)
                                .add(ENGINE_STATE_TYPE)
                                .cast::<u32>() as i32)
                                != (K_ENGINE_EDITOR_LEVEL_STATE as i32)))
                } {
                    ffi::map_editor_send_in_rabbot(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                            .cast::<Ptr>(),
                    );
                    if (*this
                        .add(ENGINE_CURRENT_ENGINE_STATE)
                        .add(ENGINE_STATE_TYPE)
                        .cast::<u32>() as i32)
                        == (K_ENGINE_EDITOR_LEVEL_STATE as i32)
                    {
                        *this
                            .add(ENGINE_CURRENT_ENGINE_STATE)
                            .add(ENGINE_STATE_TYPE)
                            .cast::<u32>() = K_ENGINE_LEVEL_STATE;
                    }
                }
                ffi::native_loading_text_clear(ffi::global_native_loading_text());
                ffi::edit_sync_reset(
                    ffi::online_instance().add(ONLINE_EDIT_SYNC),
                    *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                );
                ffi::online_note_level_loaded(
                    ffi::online_instance(),
                    *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                );
                *this.add(ENGINE_LEVEL_LOADED).cast::<bool>() = true;
                ffi::session_saves_scene_loaded();
                if {
                    let net = ffi::online_instance();
                    let offline =
                        !ffi::online_is_active(net) || ffi::online_is_local_only_session(net);
                    let editor = *(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_MAP_EDITOR)
                        .cast::<Ptr>();
                    let testing = || {
                        [c"load_all_levels", c"quit_after_load", c"level_load_stress"]
                            .iter()
                            .any(|key| {
                                let name = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let field =
                                    name.create(|dst| ffi::init_basic_string(dst, c_text(key)));
                                ffi::string_variant_to_bool(ffi::config_at(
                                    ffi::global_config(),
                                    field,
                                ))
                            })
                    };
                    offline
                        && !ffi::online_lobby_honour_mode(net)
                        && !ffi::session_saves_loading()
                        && *editor.add(MAP_EDITOR_STATE).cast::<u32>() == K_IN_GAME
                        && !testing()
                } {
                    {
                        let tmp_26 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::lich_auto_film(
                            tmp_26.create(|dst| {
                                ffi::path_get_original_path_str(dst, level_path);
                            }),
                            crate::internal::config::lookup::boolean("no_dialogues"),
                        );
                    }
                }
                ffi::ui_show_cursor(false);
                *this.add(ENGINE_LEVEL_UPDATED).cast::<i32>() = 0i32;
                if {
                    let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::std_equal(
                        tmp_28.create(|dst| {
                            ffi::path_get_original_path_str(dst, level_path);
                        }),
                        *ffi::global_new_empty_level_path().cast::<Ptr>(),
                    )
                } {
                    {
                        let tmp_29 = std::pin::pin!(Storage::<4108>::new(None));
                        ffi::path_assign_2(
                            (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_LEVEL_PATH),
                            tmp_29.create(|dst| {
                                ffi::init_path(dst);
                            }),
                        );
                    }
                }
                if *this.add(ENGINE_LEVEL_HAS_SCREENSHOT).cast::<bool>()
                    && view::characters(
                        ((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                            .cast::<Ptr>())
                        .add(LEVEL_LOADING_SCREEN))
                        .add(LOADING_SCREEN_IMAGE),
                    )
                    .is_empty()
                {
                    ffi::basic_string_assign_2(
                        ((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                            .cast::<Ptr>())
                        .add(LEVEL_LOADING_SCREEN))
                        .add(LOADING_SCREEN_IMAGE),
                        screenshot_path,
                    );
                }
                ffi::map_editor_update_enabled_objects(
                    *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                        .cast::<Ptr>(),
                );
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 6273)
                        .bytes(b"Unable to load LevelInfoAsset for ")
                        .path(&*(level_path).cast::<crate::AssetPath>())
                        .bytes(b". Level file is likely corrupt or missing in some way.")
                        .newline();
                }
            }
        }
        // Overgrowth Online, tests only: this machine finishes its load late (a slow
        // host, so a guest that loaded first has to wait for it)
        if ffi::config_has_key(ffi::global_config(), c_text(c"test_load_delay_ms")) {
            {
                ffi::sdl_delay(crate::math::scalar::maximum::<i32>(
                    0i32,
                    crate::math::scalar::minimum::<i32>(
                        60000i32,
                        crate::internal::config::lookup::integer("test_load_delay_ms"),
                    ),
                ) as u32);
            }
        }
        ffi::online_set_level_loaded(ffi::online_instance());
        *ffi::shaders_instance()
            .add(SHADERS_CREATE_PROGRAM_WARNING)
            .cast::<bool>() = true;
        ffi::graphics_log_gpu_memory(ffi::graphics_instance(), c_text(c"level loaded"));
    }
}

// Engine::AddLevelPathToRecentLevels
pub(crate) unsafe extern "C" fn engine_add_level_path_to_recent_levels(
    _this: Ptr,
    level_path: Ptr,
) {
    unsafe {
        let level_history_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_17)));
        let level_history = level_history_storage.create(|dst| {
            ffi::init_vector_17(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::vector_push_back_13(
                level_history,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, ffi::path_get_full_path(level_path));
                }),
            );
        }
        {
            let mut i: i32 = 0i32;
            while i < 10i32 {
                {
                    let k_config_key_name_size: i32 = 128i32;
                    let config_key_name_storage = std::pin::pin!(Storage::<128>::new(None));
                    let config_key_name = config_key_name_storage.zeroed();
                    ffi::format_string_6(
                        config_key_name,
                        k_config_key_name_size,
                        c_text(c"level_history%d"),
                        i.wrapping_add(1i32),
                    );
                    if {
                        let tmp_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_4 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_5 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_6 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        (ffi::config_has_key(ffi::global_config(), config_key_name)
                            && ffi::std_different_6(
                                tmp_3.create(|dst| {
                                    ffi::string_variant_str(
                                        dst,
                                        ffi::config_at(
                                            ffi::global_config(),
                                            tmp_2.create(|dst| {
                                                ffi::init_basic_string(dst, config_key_name);
                                            }),
                                        ),
                                    );
                                }),
                                tmp_4.create(|dst| {
                                    ffi::path_get_full_path_str(dst, level_path);
                                }),
                            ))
                            && ffi::std_different_7(
                                tmp_6.create(|dst| {
                                    ffi::string_variant_str(
                                        dst,
                                        ffi::config_at(
                                            ffi::global_config(),
                                            tmp_5.create(|dst| {
                                                ffi::init_basic_string(dst, config_key_name);
                                            }),
                                        ),
                                    );
                                }),
                                c_text(c""),
                            )
                    } {
                        {
                            let tmp_7 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_8 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::vector_push_back_13(
                                level_history,
                                tmp_8.create(|dst| {
                                    ffi::string_variant_str(
                                        dst,
                                        ffi::config_at(
                                            ffi::global_config(),
                                            tmp_7.create(|dst| {
                                                ffi::init_basic_string(dst, config_key_name);
                                            }),
                                        ),
                                    );
                                }),
                            );
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let mut i_2: i32 = 0i32;
            while i_2 < 10i32 {
                {
                    let k_config_key_name_size_2: i32 = 128i32;
                    let config_key_name_2_storage = std::pin::pin!(Storage::<128>::new(None));
                    let config_key_name_2 = config_key_name_2_storage.zeroed();
                    ffi::format_string_6(
                        config_key_name_2,
                        k_config_key_name_size_2,
                        c_text(c"level_history%d"),
                        i_2.wrapping_add(1i32),
                    );
                    if i_2 < (view::elements::<32>(level_history).len() as i32) {
                        {
                            let tmp_9 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::string_variant_assign_3(
                                ffi::config_get_ref_2(ffi::global_config(), config_key_name_2),
                                tmp_9.create(|dst| {
                                    ffi::init_basic_string_2(
                                        dst,
                                        view::elements::<32>(level_history).get(i_2 as u64),
                                    );
                                }),
                            );
                        }
                    } else {
                        ffi::string_variant_assign_4(
                            ffi::config_get_ref_2(ffi::global_config(), config_key_name_2),
                            c_text(c""),
                        );
                    }
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::config_save(
                ffi::global_config(),
                tmp_10.create(|dst| {
                    ffi::get_config_path(dst);
                }),
            );
        }
    }
}

// Engine::GetAvatarIds
pub(crate) unsafe extern "C" fn engine_get_avatar_ids(this: Ptr, avatars: Ptr) {
    unsafe {
        ffi::scene_graph_get_player_character_i_ds(
            *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
            this.add(ENGINE_AVATAR_IDS),
        );
        *this.add(ENGINE_NUM_AVATARS).cast::<i32>() =
            view::elements::<4>(this.add(ENGINE_AVATAR_IDS)).len() as i32;
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::vector_assign_7(
                avatars,
                tmp.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(this.add(ENGINE_AVATAR_IDS)).first);
                }),
                tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(this.add(ENGINE_AVATAR_IDS)).last);
                }),
            );
        }
    }
}

// Engine::QueueLevelToLoad
pub(crate) unsafe extern "C" fn engine_queue_level_to_load(this: Ptr, level: Ptr) {
    unsafe {
        if ffi::online_is_hosting(ffi::online_instance()) {
            ffi::online_perform_level_change_clean_up(ffi::online_instance());
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::online_change_level(
                    ffi::online_instance(),
                    tmp.create(|dst| {
                        ffi::path_get_original_path_str(dst, level);
                    }),
                );
            }
        }
        ffi::path_assign(this.add(ENGINE_QUEUED_LEVEL), level);
        ffi::ui_show_cursor(1i32 != 0i32);
        ffi::game_cursor_set_visible(this.add(ENGINE_CURSOR), false);
    }
}

// Engine::QueueLevelCacheGeneration
pub(crate) unsafe extern "C" fn engine_queue_level_cache_generation(this: Ptr, path: Ptr) {
    unsafe {
        ffi::vector_push_back_14(this.add(ENGINE_CACHE_GENERATION_PATHS), path);
    }
}

// Engine::GenerateLevelCache
pub(crate) unsafe extern "C" fn engine_generate_level_cache(this: Ptr, mod_instance: Ptr) {
    unsafe {
        {
            let range1: Ptr = mod_instance.add(MOD_INSTANCE_LEVELS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<824>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<824>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let level: Ptr = view::cursor(begin1);
                    {
                        let path_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let path = path_storage.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Data/levels/"));
                        });
                        ffi::basic_string_add_assign_2(
                            path,
                            ffi::fixed_string_as_const_char_2(level.add(LEVEL_PATH)),
                        );
                        {
                            let tmp = std::pin::pin!(Storage::<4108>::new(None));
                            ffi::engine_queue_level_cache_generation(
                                this,
                                tmp.create(|dst| {
                                    ffi::find_file_path_2(dst, path, K_ANY_PATH as i32);
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 824);
            }
        }
        {
            let range1_2: Ptr = mod_instance.add(MOD_INSTANCE_CAMPAIGNS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<1168>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<1168>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let campaign: Ptr = view::cursor(begin1_2);
                    {
                        {
                            let mut j: u64 = 0i32 as u64;
                            while j < view::elements::<824>(campaign.add(CAMPAIGN_LEVELS)).len() {
                                {
                                    let path_2_storage = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let path_2 = path_2_storage.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"Data/levels/"));
                                    });
                                    ffi::basic_string_add_assign_2(
                                        path_2,
                                        ffi::fixed_string_as_const_char_2(
                                            (view::elements::<824>(campaign.add(CAMPAIGN_LEVELS))
                                                .get(j))
                                            .add(LEVEL_PATH),
                                        ),
                                    );
                                    {
                                        let tmp_2 = std::pin::pin!(Storage::<4108>::new(None));
                                        ffi::engine_queue_level_cache_generation(
                                            this,
                                            tmp_2.create(|dst| {
                                                ffi::find_file_path_2(
                                                    dst,
                                                    path_2,
                                                    K_ANY_PATH as i32,
                                                );
                                            }),
                                        );
                                    }
                                }
                                j = j.wrapping_add(1u64);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_2, 1168);
            }
        }
    }
}

// Engine::Initialize
pub(crate) unsafe extern "C" fn engine_initialize(this: Ptr) {
    unsafe {
        *this.add(ENGINE_CURRENT_MENU_PLAYER).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>() = false;
        *this.add(ENGINE_BACK_TO_MENU).cast::<bool>() = false;
        ffi::asset_preload_initialize(ffi::asset_preload_instance());
        if *ffi::global_instance().cast::<Ptr>() != NULL {
            {
                crate::logging::Line::new(FATAL, b"__", b"engine.cpp", 6426)
                    .bytes(b"Engine only supports one instance at any time, if this need changes, refactoring will be needed for all situations that refer to Engine::Instance()")
                    .newline();
            }
        } else {
            *ffi::global_instance().cast::<Ptr>() = this;
        }
        if !(*ffi::global_instance().cast::<Ptr>() != NULL) {
            {
                crate::logging::Line::new(FATAL, b"__", b"engine.cpp", 6431)
                    .bytes(b"Failed assert \x22Engine::instance_ != NULL\x22")
                    .newline();
            }
        }
        *this.add(ENGINE_PAUSED).cast::<bool>() = false;
        *this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>() = NULL;
        *this.add(ENGINE_LEVEL_LOADED).cast::<bool>() = false;
        *this.add(ENGINE_QUITTING).cast::<bool>() = false;
        *this.add(ENGINE_DRAW_FRAME).cast::<u64>() = 0i32 as u64;
        *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>() = NULL;
        *this.add(ENGINE_RESIZE_EVENT_FRAME_COUNTER).cast::<i32>() = 1i32.wrapping_neg();
        *this
            .add(ENGINE_PRINTED_RENDERING_ERROR_MESSAGE)
            .cast::<bool>() = false;
        *this.add(ENGINE_FORCED_SPLIT_SCREEN_MODE).cast::<u32>() = K_FORCED_MODE_NONE;
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp_3.create(|dst| {
                (view::Components::<2>([0.0f32, 0.0f32])).store(dst);
            }))
            .store(this.add(ENGINE_ACTIVE_SCREEN_START));
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp_4.create(|dst| {
                (view::Components::<2>([1.0f32, 1.0f32])).store(dst);
            }))
            .store(this.add(ENGINE_ACTIVE_SCREEN_END));
        }
        // Check if we can find Data folder
        let data_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let data_path = data_path_storage.zeroed();
        if ffi::find_file_path_5(c_text(c"Data"), data_path, 2048i32, K_DATA_PATHS as i32) != 0i32 {
            ffi::fatal_error(
                c_text(c"Error"),
                 c_text(
                    c"Could not find Data folder; please make sure working directory is set correctly."
                )
            );
        }
        // Create native display services only when a display is available.
        // Headless recording and verification need no graphics context.
        #[cfg(target_os = "linux")]
        let display =
            std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some();
        #[cfg(not(target_os = "linux"))]
        let display = true;
        if display {
            lichenthrope_platform::window::initialize();
        }
        ffi::as_network_initialize(this.add(ENGINE_AS_NETWORK));
        ffi::asset_manager_initialize(this.add(ENGINE_ASSET_MANAGER));
        ffi::key_command_initialize();
        ffi::active_cameras_set(0i32);
        ffi::input_initialize(ffi::input_instance());
        *ffi::input_instance().add(INPUT_CURSOR).cast::<Ptr>() = this.add(ENGINE_CURSOR);
        ffi::engine_load_config_file(this);
        ffi::animation_retargeter_load(
            ffi::animation_retargeter_instance(),
            c_text(c"Data/Animations/retarget.xml"),
        );
        ffi::mod_loading_initialize(ffi::mod_loading_instance());
        ffi::mod_loading_init_mods(ffi::mod_loading_instance());
        ffi::lich_rules_ready();
        let preferred_audio_device_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let preferred_audio_device = {
            preferred_audio_device_storage.create(|dst| {
                ffi::string_variant_str(
                    dst,
                    crate::internal::config::lookup::global_value("preferred_audio_device"),
                );
            })
        };
        ffi::threaded_sound_initialize(
            this.add(ENGINE_SOUND),
            view::characters(preferred_audio_device).first,
        );
        {
            ffi::threaded_sound_enable_layered_soundtrack_limiter(
                this.add(ENGINE_SOUND),
                crate::internal::config::lookup::boolean("use_soundtrack_limiter"),
            );
        }
        ffi::graphics_initialize(ffi::graphics_instance());
        ffi::graphics_init_screen(ffi::graphics_instance());
        if {
            (crate::internal::config::lookup::boolean("has_detected_settings") as i32)
                == (false as i32)
        } {
            ffi::detect_and_set_settings();
            ffi::string_variant_assign(
                ffi::config_get_ref(ffi::global_config(), c_text(c"has_detected_settings")),
                true,
            );
        }
        // Set initial default playername
        if {
            let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::config_has_key(ffi::global_config(), c_text(c"playername")))
                || !(ffi::online_utility_is_valid_player_name(tmp_15.create(|dst| {
                    ffi::string_variant_str(
                        dst,
                        ffi::config_get_ref(ffi::global_config(), c_text(c"playername")),
                    );
                })))
        } {
            {
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::string_variant_assign_3(
                    ffi::config_get_ref(ffi::global_config(), c_text(c"playername")),
                    tmp_16.create(|dst| {
                        ffi::online_utility_get_default_player_name(dst);
                    }),
                );
            }
        }
        {
            *ffi::global_show_state().cast::<bool>() =
                crate::internal::config::lookup::boolean("menu_show_state");
        }
        {
            *ffi::global_show_performance().cast::<bool>() =
                crate::internal::config::lookup::boolean("menu_show_performance");
        }
        {
            *ffi::global_show_log().cast::<bool>() =
                crate::internal::config::lookup::boolean("menu_show_log");
        }
        {
            *ffi::global_show_warnings().cast::<bool>() =
                crate::internal::config::lookup::boolean("menu_show_warnings");
        }
        {
            *ffi::global_show_save().cast::<bool>() =
                crate::internal::config::lookup::boolean("menu_show_save");
        }
        {
            *ffi::global_show_sound().cast::<bool>() =
                crate::internal::config::lookup::boolean("menu_show_sound");
        }
        {
            *ffi::global_show_mod_menu().cast::<bool>() =
                crate::internal::config::lookup::boolean("menu_show_mod_menu");
        }
        {
            *ffi::global_asdebugger_enabled().cast::<bool>() =
                crate::internal::config::lookup::boolean("asdebugger_enabled");
        }
        {
            *ffi::global_asprofiler_enabled().cast::<bool>() =
                crate::internal::config::lookup::boolean("asprofiler_enabled");
        }
        {
            *ffi::global_show_asdebugger_contexts().cast::<bool>() =
                crate::internal::config::lookup::boolean("menu_show_asdebugger_contexts");
        }
        {
            *ffi::global_show_asprofiler().cast::<bool>() =
                crate::internal::config::lookup::boolean("menu_show_asprofiler");
        }
        {
            *ffi::global_show_mp_debug().cast::<bool>() =
                crate::internal::config::lookup::boolean("menu_show_mp_debug");
        }
        {
            *ffi::global_show_input_debug().cast::<bool>() =
                crate::internal::config::lookup::boolean("menu_show_input_debug");
        }
        {
            *ffi::global_show_mp_info().cast::<bool>() =
                crate::internal::config::lookup::boolean("menu_show_mp_info");
        }
        {
            *ffi::global_show_mp_settings().cast::<bool>() =
                crate::internal::config::lookup::boolean("menu_show_mp_settings");
        }
        {
            *ffi::global_break_on_script_change().cast::<bool>() =
                crate::internal::config::lookup::boolean("asdebugger_break_on_script_change");
        }
        if !(ffi::global_gl_version_4_0())
            && *ffi::global_g_single_pass_shadow_cascade().cast::<bool>()
        {
            {
                crate::logging::Line::new(WARNING, b"__", b"engine.cpp", 6564)
                    .bytes(b"OpenGL 4.0 not found, disabling single-pass shadow cascade")
                    .newline();
            }
            *ffi::global_g_single_pass_shadow_cascade().cast::<bool>() = false;
            ffi::string_variant_assign(
                ffi::config_get_ref(ffi::global_config(), c_text(c"single_pass_shadow_cascade")),
                false,
            );
        }
        ffi::timer_set_step_frequency(ffi::global_game_timer(), 120i32);
        ffi::timer_set_step_frequency(ffi::global_ui_timer(), 120i32);
        {
            let save_storage = std::pin::pin!(Storage::<2048>::new(None));
            let save = save_storage.zeroed();
            {
                let mut i: i32 = *ffi::global_k_current_version().cast::<u16>() as i32;
                'cycle_1: while i >= 1i32 {
                    {
                        if i == 1i32 {
                            {
                                let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::format_string(
                                    save,
                                    2048i32,
                                    c_text(c"%ssavefile.sav"),
                                    view::characters(tmp_34.create(|dst| {
                                        ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                                    }))
                                    .first,
                                );
                            }
                        } else {
                            {
                                let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::format_string_7(
                                    save,
                                    2048i32,
                                    c_text(c"%ssavefile.sav%d"),
                                    view::characters(tmp_35.create(|dst| {
                                        ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                                    }))
                                    .first,
                                    i,
                                );
                            }
                        }
                        if ffi::file_exists_2(save, K_ABS_PATH as i32) {
                            if {
                                let tmp_36 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::save_file_read_from_file(
                                    this.add(ENGINE_SAVE_FILE),
                                    tmp_36.create(|dst| {
                                        ffi::init_basic_string(dst, save);
                                    }),
                                )
                            } {
                                {
                                    crate::logging::Line::new(INFO, b"__", b"engine.cpp", 6582)
                                        .bytes(b"Successfully loaded v")
                                        .number((i) as i32)
                                        .bytes(b" save file")
                                        .newline();
                                }
                                break 'cycle_1;
                            } else {
                                {
                                    crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 6585)
                                        .bytes(b"Failed to load v")
                                        .number((i) as i32)
                                        .bytes(b" save file")
                                        .newline();
                                }
                            }
                        }
                    }
                    i = i.wrapping_sub(1i32);
                }
            }
            {
                let tmp_39 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string_7(
                    save,
                    2048i32,
                    c_text(c"%ssavefile.sav%d"),
                    view::characters(tmp_39.create(|dst| {
                        ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                    }))
                    .first,
                    *ffi::global_k_current_version().cast::<u16>() as i32,
                );
            }
            {
                let tmp_40 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::save_file_set_write_file(
                    this.add(ENGINE_SAVE_FILE),
                    tmp_40.create(|dst| {
                        ffi::init_basic_string(dst, save);
                    }),
                );
            }
        }
        ffi::game_cursor_set_cursor(this.add(ENGINE_CURSOR), DEFAULT_CURSOR);
        ffi::print_specs();
        ffi::font_renderer_instance(this.add(ENGINE_FONT_RENDERER));
        if crate::internal::config::lookup::boolean("load_all_levels") {
            let mp_storage =
                std::pin::pin!(Storage::<56>::new(Some(ffi::drop_manifest_xml_parser)));
            let mp = mp_storage.create(|dst| {
                ffi::init_manifest_xml_parser(dst);
            });
            if {
                let tmp_42 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_43 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_44 = std::pin::pin!(Storage::<4108>::new(None));
                let tmp_45 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                !(ffi::manifest_xml_parser_load(
                    mp,
                    tmp_45.create(|dst| {
                        ffi::path_get_full_path_str(
                            dst,
                            tmp_44.create(|dst| {
                                ffi::find_file_path_2(
                                    dst,
                                    tmp_43.create(|dst| {
                                        ffi::string_variant_str(
                                            dst,
                                            ffi::config_at(
                                                ffi::global_config(),
                                                tmp_42.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        c_text(c"ogda_manifest"),
                                                    );
                                                }),
                                            ),
                                        );
                                    }),
                                    K_ANY_PATH as i32,
                                );
                            }),
                        );
                    }),
                ))
            } {
                {
                    crate::logging::Line::new(FATAL, b"__", b"engine.cpp", 6609)
                        .bytes(b"Unable to parse ogda manifest for load-all-levels")
                        .newline();
                }
            }
            let resultit_storage = std::pin::pin!(Storage::<8>::new(None));
            let resultit = resultit_storage.create(|dst| {
                ffi::init_normal_iterator_2(dst);
            });
            {
                {
                    let tmp_47 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::normal_iterator_assign(
                        resultit,
                        tmp_47.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::elements::<192>(
                                    mp.add(MANIFEST_XML_PARSER_MANIFEST)
                                        .add(MANIFEST_BUILDER_RESULTS),
                                )
                                .first,
                            );
                        }),
                    );
                }
                while {
                    let tmp_49 = std::pin::pin!(Storage::<8>::new(None));
                    view::cursor(resultit)
                        != view::cursor(tmp_49.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::elements::<192>(
                                    mp.add(MANIFEST_XML_PARSER_MANIFEST)
                                        .add(MANIFEST_BUILDER_RESULTS),
                                )
                                .last,
                            );
                        }))
                } {
                    {
                        if ffi::std_equal(
                            view::cursor(resultit).add(BUILDER_RESULT_TYPE),
                            c_text(c"level"),
                        ) {
                            let levelinfo_storage =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            let levelinfo = {
                                let tmp_50 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_51 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                levelinfo_storage.create(|dst| {
                                    ffi::asset_manager_load_sync_2(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        tmp_51.create(|dst| {
                                            ffi::std_add_5(
                                                dst,
                                                tmp_50.create(|dst| {
                                                    ffi::init_basic_string(dst, c_text(c"Data/"));
                                                }),
                                                view::cursor(resultit).add(BUILDER_RESULT_DEST),
                                            );
                                        }),
                                    );
                                })
                            };
                            let level_path_storage = std::pin::pin!(Storage::<4108>::new(None));
                            let level_path = {
                                let tmp_52 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_53 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                level_path_storage.create(|dst| {
                                    ffi::find_file_path_2(
                                        dst,
                                        tmp_53.create(|dst| {
                                            ffi::std_add_5(
                                                dst,
                                                tmp_52.create(|dst| {
                                                    ffi::init_basic_string(dst, c_text(c"Data/"));
                                                }),
                                                view::cursor(resultit).add(BUILDER_RESULT_DEST),
                                            );
                                        }),
                                        K_ANY_PATH as i32,
                                    );
                                })
                            };
                            {
                                let tmp_54 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let mut tmp_55 = Box::pin(Storage::<4108>::new(None));
                                let tmp_55 = tmp_55.as_mut();
                                let mut tmp_56 =
                                    Box::pin(Storage::<4168>::new(Some(ffi::drop_engine_state)));
                                let tmp_56 = tmp_56.as_mut();
                                ffi::engine_queue_state_2(
                                    this,
                                    tmp_56.create(|dst| {
                                        ffi::init_engine_state_3(
                                            dst,
                                            tmp_54.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    ffi::asset_get_name(ffi::asset_ref_get_2(
                                                        levelinfo,
                                                    )),
                                                );
                                            }),
                                            K_ENGINE_EDITOR_LEVEL_STATE,
                                            tmp_55.create(|dst| {
                                                copy_bytes(level_path, dst, 4108);
                                            }),
                                        );
                                    }),
                                );
                            }
                        }
                    }
                    {
                        let tmp_48 = std::pin::pin!(Storage::<8>::new(None));
                        tmp_48.create(|dst| {
                            ffi::normal_iterator_next(dst, resultit, 0i32);
                        });
                    }
                }
            }
        } else {
            if crate::internal::config::lookup::boolean("main_menu") {
                let mut path_storage = Box::pin(Storage::<4108>::new(None));
                let path_storage = path_storage.as_mut();
                let path = {
                    let tmp_58 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_59 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    path_storage.create(|dst| {
                        ffi::find_file_path_2(
                            dst,
                            tmp_59.create(|dst| {
                                ffi::std_add_6(
                                    dst,
                                    ffi::global_script_dir_path(),
                                    tmp_58.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"mainmenu.as"));
                                    }),
                                );
                            }),
                            K_ANY_PATH as i32,
                        );
                    })
                };
                {
                    let tmp_60 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let mut tmp_61 = Box::pin(Storage::<4108>::new(None));
                    let tmp_61 = tmp_61.as_mut();
                    let mut tmp_62 = Box::pin(Storage::<4168>::new(Some(ffi::drop_engine_state)));
                    let tmp_62 = tmp_62.as_mut();
                    ffi::engine_queue_state_2(
                        this,
                        tmp_62.create(|dst| {
                            ffi::init_engine_state_3(
                                dst,
                                tmp_60.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"main_menu"));
                                }),
                                K_ENGINE_SCRIPTABLE_UI_STATE,
                                tmp_61.create(|dst| {
                                    copy_bytes(path, dst, 4108);
                                }),
                            );
                        }),
                    );
                }
            } else {
                let mut path_2_storage = Box::pin(Storage::<4108>::new(None));
                let path_2_storage = path_2_storage.as_mut();
                let path_2 = {
                    let tmp_63 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_64 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    path_2_storage.create(|dst| {
                        ffi::find_file_path_2(
                            dst,
                            tmp_64.create(|dst| {
                                ffi::std_add_6(
                                    dst,
                                    ffi::global_script_dir_path(),
                                    tmp_63.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"mainmenu.as"));
                                    }),
                                );
                            }),
                            K_ANY_PATH as i32,
                        );
                    })
                };
                {
                    let tmp_65 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let mut tmp_66 = Box::pin(Storage::<4108>::new(None));
                    let tmp_66 = tmp_66.as_mut();
                    let mut tmp_67 = Box::pin(Storage::<4168>::new(Some(ffi::drop_engine_state)));
                    let tmp_67 = tmp_67.as_mut();
                    ffi::engine_state_assign_2(
                        this.add(ENGINE_CURRENT_ENGINE_STATE),
                        tmp_67.create(|dst| {
                            ffi::init_engine_state_3(
                                dst,
                                tmp_65.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"main_menu"));
                                }),
                                K_ENGINE_SCRIPTABLE_UI_STATE,
                                tmp_66.create(|dst| {
                                    copy_bytes(path_2, dst, 4108);
                                }),
                            );
                        }),
                    );
                }
                if crate::timeline::launch(None) {
                    // A campaign transition was queued in place of the direct level.
                } else if {
                    let tmp_68 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::file_exists(
                        tmp_68.create(|dst| {
                            ffi::debug_load_level(dst);
                        }),
                        K_ANY_PATH as i32,
                    )
                } {
                    let mut path_3_storage = Box::pin(Storage::<4108>::new(None));
                    let path_3_storage = path_3_storage.as_mut();
                    let path_3 = {
                        let tmp_69 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        path_3_storage.create(|dst| {
                            ffi::find_file_path_2(
                                dst,
                                tmp_69.create(|dst| {
                                    ffi::debug_load_level(dst);
                                }),
                                K_ANY_PATH as i32,
                            );
                        })
                    };
                    let levelinfo_2_storage =
                        std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                    let levelinfo_2 = {
                        let tmp_70 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        levelinfo_2_storage.create(|dst| {
                            ffi::asset_manager_load_sync_2(
                                dst,
                                ffi::engine_get_asset_manager(ffi::engine_instance()),
                                tmp_70.create(|dst| {
                                    ffi::init_basic_string(dst, ffi::path_get_full_path(path_3));
                                }),
                            );
                        })
                    };
                    {
                        let tmp_71 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let mut tmp_72 = Box::pin(Storage::<4108>::new(None));
                        let tmp_72 = tmp_72.as_mut();
                        let mut tmp_73 =
                            Box::pin(Storage::<4168>::new(Some(ffi::drop_engine_state)));
                        let tmp_73 = tmp_73.as_mut();
                        ffi::engine_queue_state_2(
                            this,
                            tmp_73.create(|dst| {
                                ffi::init_engine_state_3(
                                    dst,
                                    tmp_71.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            ffi::asset_get_name(ffi::asset_ref_get_2(levelinfo_2)),
                                        );
                                    }),
                                    K_ENGINE_EDITOR_LEVEL_STATE,
                                    tmp_72.create(|dst| {
                                        copy_bytes(path_3, dst, 4108);
                                    }),
                                );
                            }),
                        );
                    }
                } else {
                    if {
                        let tmp_74 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_75 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_76 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::file_exists(
                            tmp_76.create(|dst| {
                                ffi::std_add_7(
                                    dst,
                                    tmp_74.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"Data/"));
                                    }),
                                    tmp_75.create(|dst| {
                                        ffi::debug_load_level(dst);
                                    }),
                                );
                            }),
                            K_ANY_PATH as i32,
                        )
                    } {
                        let mut path_4_storage = Box::pin(Storage::<4108>::new(None));
                        let path_4_storage = path_4_storage.as_mut();
                        let path_4 = {
                            let tmp_77 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_78 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_79 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            path_4_storage.create(|dst| {
                                ffi::find_file_path_2(
                                    dst,
                                    tmp_79.create(|dst| {
                                        ffi::std_add_7(
                                            dst,
                                            tmp_77.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"Data/"));
                                            }),
                                            tmp_78.create(|dst| {
                                                ffi::debug_load_level(dst);
                                            }),
                                        );
                                    }),
                                    K_ANY_PATH as i32,
                                );
                            })
                        };
                        let levelinfo_3_storage =
                            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                        let levelinfo_3 = {
                            let tmp_80 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            levelinfo_3_storage.create(|dst| {
                                ffi::asset_manager_load_sync_2(
                                    dst,
                                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                                    tmp_80.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            ffi::path_get_full_path(path_4),
                                        );
                                    }),
                                );
                            })
                        };
                        {
                            let tmp_81 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let mut tmp_82 = Box::pin(Storage::<4108>::new(None));
                            let tmp_82 = tmp_82.as_mut();
                            let mut tmp_83 =
                                Box::pin(Storage::<4168>::new(Some(ffi::drop_engine_state)));
                            let tmp_83 = tmp_83.as_mut();
                            ffi::engine_queue_state_2(
                                this,
                                tmp_83.create(|dst| {
                                    ffi::init_engine_state_3(
                                        dst,
                                        tmp_81.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                ffi::asset_get_name(ffi::asset_ref_get_2(
                                                    levelinfo_3,
                                                )),
                                            );
                                        }),
                                        K_ENGINE_EDITOR_LEVEL_STATE,
                                        tmp_82.create(|dst| {
                                            copy_bytes(path_4, dst, 4108);
                                        }),
                                    );
                                }),
                            );
                        }
                    } else {
                        let mut path_5_storage = Box::pin(Storage::<4108>::new(None));
                        let path_5_storage = path_5_storage.as_mut();
                        let path_5 = {
                            let tmp_84 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_85 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_86 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            path_5_storage.create(|dst| {
                                ffi::find_file_path_2(
                                    dst,
                                    tmp_86.create(|dst| {
                                        ffi::std_add_7(
                                            dst,
                                            tmp_84.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"Data/Levels/"),
                                                );
                                            }),
                                            tmp_85.create(|dst| {
                                                ffi::debug_load_level(dst);
                                            }),
                                        );
                                    }),
                                    K_ANY_PATH as i32,
                                );
                            })
                        };
                        let levelinfo_4_storage =
                            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                        let levelinfo_4 = {
                            let tmp_87 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            levelinfo_4_storage.create(|dst| {
                                ffi::asset_manager_load_sync_2(
                                    dst,
                                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                                    tmp_87.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            ffi::path_get_full_path(path_5),
                                        );
                                    }),
                                );
                            })
                        };
                        {
                            let tmp_88 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let mut tmp_89 = Box::pin(Storage::<4108>::new(None));
                            let tmp_89 = tmp_89.as_mut();
                            let mut tmp_90 =
                                Box::pin(Storage::<4168>::new(Some(ffi::drop_engine_state)));
                            let tmp_90 = tmp_90.as_mut();
                            ffi::engine_queue_state_2(
                                this,
                                tmp_90.create(|dst| {
                                    ffi::init_engine_state_3(
                                        dst,
                                        tmp_88.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                ffi::asset_get_name(ffi::asset_ref_get_2(
                                                    levelinfo_4,
                                                )),
                                            );
                                        }),
                                        K_ENGINE_EDITOR_LEVEL_STATE,
                                        tmp_89.create(|dst| {
                                            copy_bytes(path_5, dst, 4108);
                                        }),
                                    );
                                }),
                            );
                        }
                    }
                }
            }
        }
        if crate::internal::config::lookup::float("global_time_scale_mult") < 0.1_f32 {
            ffi::string_variant_assign_5(
                ffi::config_get_ref(ffi::global_config(), c_text(c"global_time_scale_mult")),
                0.1_f32,
            );
        }
        {
            *ffi::global_game_timer()
                .add(TIMER_TARGET_TIME_SCALE)
                .cast::<f32>() = crate::internal::config::lookup::float("global_time_scale_mult");
        }
        {
            *this.add(ENGINE_CURRENT_GLOBAL_SCALE_MULT).cast::<f32>() =
                crate::internal::config::lookup::float("global_time_scale_mult");
        }
        ffi::text_atlas_create(
            array_element::<40>(ffi::global_g_text_atlas(), K_TEXT_ATLAS_MONO as isize),
            crate::globals::asset_path(K_MONO_FONT_PATH),
            18i32,
            this.add(ENGINE_FONT_RENDERER),
            0i32,
        );
        ffi::text_atlas_create(
            array_element::<40>(ffi::global_g_text_atlas(), K_TEXT_ATLAS_DYNAMIC as isize),
            crate::globals::asset_path(K_DYNAMIC_FONT_PATH),
            18i32,
            this.add(ENGINE_FONT_RENDERER),
            0i32,
        );
        ffi::text_atlas_renderer_init(ffi::global_g_text_atlas_renderer());
        static ONCE_QUAD_DATA: OnceValue<32> = OnceValue::new(None);
        let quad_data = ONCE_QUAD_DATA.get(|dst| {
            {
                zero_bytes(dst, 32);
                *dst.add(0).cast::<f32>() = 0.0f32;
                *dst.add(4).cast::<f32>() = 0.0f32;
                *dst.add(8).cast::<f32>() = 1.0f32;
                *dst.add(12).cast::<f32>() = 0.0f32;
                *dst.add(16).cast::<f32>() = 1.0f32;
                *dst.add(20).cast::<f32>() = 1.0f32;
                *dst.add(24).cast::<f32>() = 0.0f32;
                *dst.add(28).cast::<f32>() = 1.0f32;
            };
        });
        static ONCE_QUAD_INDEX: OnceValue<24> = OnceValue::new(None);
        let quad_index = ONCE_QUAD_INDEX.get(|dst| {
            {
                zero_bytes(dst, 24);
                *dst.add(0).cast::<u32>() = 0i32 as u32;
                *dst.add(4).cast::<u32>() = 1i32 as u32;
                *dst.add(8).cast::<u32>() = 2i32 as u32;
                *dst.add(12).cast::<u32>() = 0i32 as u32;
                *dst.add(16).cast::<u32>() = 3i32 as u32;
                *dst.add(20).cast::<u32>() = 2i32 as u32;
            };
        });
        ffi::vbo_container_fill(
            ffi::global_quad_vert_vbo(),
            ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
            32u64 as u32,
            quad_data,
        );
        ffi::vbo_container_fill(
            ffi::global_quad_index_vbo(),
            ((K_VBO_ELEMENT as i32) | (K_VBO_STATIC as i32)) as i8,
            24u64 as u32,
            quad_index,
        );
        ffi::init_im_gui();
        ffi::mod_loading_register_callback(ffi::mod_loading_instance(), this);
        {
            let tmp_94 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_95 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
            ffi::asset_ref_assign(
                this.add(ENGINE_LOADING_SCREEN_LOGO),
                tmp_95.create(|dst| {
                    ffi::asset_manager_load_sync_3(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        tmp_94.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Data/Textures/logo.tga"));
                        }),
                        ((PX_SRGB as i32) | (PX_NOREDUCE as i32)) as u32,
                        0i32 as u32,
                    );
                }),
            );
        }
        {
            let tmp_96 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_97 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
            ffi::asset_ref_assign(
                this.add(ENGINE_LOADING_SCREEN_OG_LOGO_CASUAL),
                tmp_97.create(|dst| {
                    ffi::asset_manager_load_sync_3(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        tmp_96.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"Data/Textures/ui/ogicon_casual.png"),
                            );
                        }),
                        ((PX_SRGB as i32) | (PX_NOREDUCE as i32)) as u32,
                        0i32 as u32,
                    );
                }),
            );
        }
        ffi::asset_ref_assign(
            this.add(ENGINE_LOADING_SCREEN_OG_LOGO_HARDCORE),
            this.add(ENGINE_LOADING_SCREEN_OG_LOGO_CASUAL),
        );
        ffi::asset_ref_assign(
            this.add(ENGINE_LOADING_SCREEN_OG_LOGO_EXPERT),
            this.add(ENGINE_LOADING_SCREEN_OG_LOGO_CASUAL),
        );
        ffi::asset_ref_assign(
            this.add(ENGINE_LOADING_SCREEN_OG_LOGO),
            this.add(ENGINE_LOADING_SCREEN_OG_LOGO_CASUAL),
        );
    }
}

// Engine::GetShaderNames
pub(crate) unsafe extern "C" fn engine_get_shader_names(this: Ptr, preload_shaders: Ptr) {
    unsafe {
        let post_shader_name_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let post_shader_name = post_shader_name_storage.create(|dst| {
            ffi::init_basic_string_2(dst, ffi::graphics_instance().add(GRAPHICS_POST_SHADER_NAME));
        });
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_has_param(
                ffi::level_script_params(
                    *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                        .cast::<Ptr>(),
                ),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Custom Shader"));
                }),
            ) && ffi::string_variant_to_number_2(ffi::config_get_ref(
                ffi::global_config(),
                c_text(c"custom_level_shaders"),
            ))
        } {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let custom_shader: Ptr = ffi::script_params_get_string_val(
                ffi::level_script_params(
                    *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                        .cast::<Ptr>(),
                ),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Custom Shader"));
                }),
            );
            if !view::characters(custom_shader).is_empty() {
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_add_assign(
                        post_shader_name,
                        tmp_3.create(|dst| {
                            ffi::std_add_3(dst, c_text(c" "), custom_shader);
                        }),
                    );
                }
            }
        }
        *ffi::map_at_4(preload_shaders, post_shader_name).cast::<i32>() = 0i32;
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at_5(
                preload_shaders,
                tmp_4.create(|dst| {
                    ffi::std_add_2(dst, post_shader_name, c_text(c" #TONE_MAP"));
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at_5(
                preload_shaders,
                tmp_5.create(|dst| {
                    ffi::std_add_2(dst, post_shader_name, c_text(c" #CALC_MOTION_BLUR"));
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at_5(
                preload_shaders,
                tmp_6.create(|dst| {
                    ffi::std_add_2(dst, post_shader_name, c_text(c" #DOWNSAMPLE"));
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at_5(
                preload_shaders,
                tmp_7.create(|dst| {
                    ffi::std_add_2(dst, post_shader_name, c_text(c" #BLUR_HORZ"));
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at_5(
                preload_shaders,
                tmp_8.create(|dst| {
                    ffi::std_add_2(dst, post_shader_name, c_text(c" #BLUR_VERT"));
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at_5(
                preload_shaders,
                tmp_9.create(|dst| {
                    ffi::std_add_2(dst, post_shader_name, c_text(c" #APPLY_MOTION_BLUR"));
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at_5(
                preload_shaders,
                tmp_10.create(|dst| {
                    ffi::std_add_2(dst, post_shader_name, c_text(c" #DOF"));
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at_5(
                preload_shaders,
                tmp_11.create(|dst| {
                    ffi::std_add_2(dst, post_shader_name, c_text(c" #COPY"));
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at_5(
                preload_shaders,
                tmp_12.create(|dst| {
                    ffi::std_add_2(dst, post_shader_name, c_text(c" #DOWNSAMPLE #OVERBRIGHT"));
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at_5(
                preload_shaders,
                tmp_13.create(|dst| {
                    ffi::std_add_2(dst, post_shader_name, c_text(c" #BLUR_DIR"));
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at_5(
                preload_shaders,
                tmp_14.create(|dst| {
                    ffi::std_add_2(dst, post_shader_name, c_text(c" #ADD"));
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at_5(
                preload_shaders,
                tmp_15.create(|dst| {
                    ffi::std_add_2(dst, post_shader_name, c_text(c" #DOWNSAMPLE_DEPTH"));
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        if *ffi::global_g_gamma_correct_final_output().cast::<bool>() {
            {
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *(ffi::map_at_5(
                    preload_shaders,
                    tmp_16.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            post_shader_name,
                            c_text(c" #BRIGHTNESS #GAMMA_CORRECT_OUTPUT"),
                        );
                    }),
                ))
                .cast::<i32>() = 0i32;
            }
        } else {
            {
                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *(ffi::map_at_5(
                    preload_shaders,
                    tmp_17.create(|dst| {
                        ffi::std_add_2(dst, post_shader_name, c_text(c" #BRIGHTNESS"));
                    }),
                ))
                .cast::<i32>() = 0i32;
            }
        }
    }
}

// Engine::ExecuteMenuCode
pub(crate) unsafe extern "C" fn engine_execute_menu_code(this: Ptr, code: Ptr) -> bool {
    unsafe {
        if (*this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>() == NULL)
            || (*((*this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>()).add(SCRIPTABLE_UI_AS_CONTEXT))
                .cast::<Ptr>()
                == NULL)
        {
            return false;
        }
        ffi::as_context_execute(
            *((*this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>()).add(SCRIPTABLE_UI_AS_CONTEXT))
                .cast::<Ptr>(),
            code,
        );
        true
    }
}

// Engine::ExecutePlayerMenuCode
pub(crate) unsafe extern "C" fn engine_execute_player_menu_code(
    this: Ptr,
    local_index: i32,
    code: Ptr,
) -> bool {
    unsafe {
        ((local_index >= 0i32) && ffi::unique_ptr_as_bool(this.add(ENGINE_PLAYER_MENUS)))
            && ffi::local_player_menus_execute(
                ffi::unique_ptr_get(this.add(ENGINE_PLAYER_MENUS)),
                local_index as u32,
                code,
            )
    }
}

// Engine::PlayerHasMenu
pub(crate) unsafe extern "C" fn engine_player_has_menu(this: Ptr, input_id: i32) -> bool {
    unsafe {
        (ffi::match_score_results()
            || (ffi::friendly_progression_shop_open()
                && (ffi::input_local_player_index_for_input_id(ffi::input_instance(), input_id)
                    >= 0i32)))
            || crate::timeline::views::simulated_focus(ffi::input_local_player_index_for_input_id(
                ffi::input_instance(),
                input_id,
            ))
            .unwrap_or_else(|| {
                ffi::unique_ptr_as_bool(this.add(ENGINE_PLAYER_MENUS))
                    && ffi::local_player_menus_is_open(
                        ffi::unique_ptr_get(this.add(ENGINE_PLAYER_MENUS)),
                        input_id,
                    )
            })
    }
}

// Engine::HasPlayerMenus
pub(crate) unsafe extern "C" fn engine_has_player_menus(this: Ptr) -> bool {
    unsafe {
        ffi::unique_ptr_as_bool(this.add(ENGINE_PLAYER_MENUS))
            && ffi::local_player_menus_any_open(ffi::unique_ptr_get(this.add(ENGINE_PLAYER_MENUS)))
    }
}

// Engine::GameplayOwnsMouse
pub(crate) unsafe extern "C" fn engine_gameplay_owns_mouse(this: Ptr) -> bool {
    unsafe {
        if (((((((!(*this.add(ENGINE_LEVEL_LOADED).cast::<bool>())
            || *this.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>())
            || *this
                .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING)
                .cast::<bool>())
            || ((*this
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_SCRIPTABLE_UI_STATE as i32)))
            || (ffi::online_is_active(ffi::online_instance())
                && ffi::online_lobby_waiting(ffi::online_instance())))
            || (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).is_null())
            || (*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>())
            .is_null())
            || ((*((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>())
            .add(MAP_EDITOR_STATE))
            .cast::<u32>() as i32)
                != (K_IN_GAME as i32)))
            || ffi::friendly_progression_shop_open()
        {
            return false;
        }
        let input: Ptr = ffi::input_instance();
        let keyboard: i32 = ffi::input_local_keyboard_player_index(input);
        if (keyboard < 0i32) && ffi::engine_has_player_menus(this) {
            return false;
        }
        if ((keyboard >= 0i32) && ffi::unique_ptr_as_bool(this.add(ENGINE_PLAYER_MENUS)))
            && ffi::local_player_menus_is_open(
                ffi::unique_ptr_get(this.add(ENGINE_PLAYER_MENUS)),
                ffi::input_get_local_player_input_id(input, keyboard as u32),
            )
        {
            return false;
        }
        !(*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL)).cast::<Ptr>())
            .is_null()
            && !(ffi::level_has_script_focus(
                *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                    .cast::<Ptr>(),
            ))
    }
}

// Engine::ReturnToLobby
pub(crate) unsafe extern "C" fn engine_return_to_lobby(this: Ptr) {
    unsafe {
        if !crate::screening::isolated() && !ffi::online_is_active(ffi::online_instance()) {
            return;
        }
        // Queue destruction after the current script/message returns. Reuse the
        // main-menu history anchor so successive matches do not grow the stack.
        {
            let tmp = std::pin::pin!(Storage::<4108>::new(None));
            ffi::path_assign_2(
                this.add(ENGINE_QUEUED_LEVEL),
                tmp.create(|dst| {
                    ffi::init_path(dst);
                }),
            );
        }
        ffi::deque_clear(this.add(ENGINE_QUEUED_ENGINE_STATE));
        let pop_storage = std::pin::pin!(Storage::<4184>::new(Some(ffi::drop_engine_state_action)));
        let pop = pop_storage.create(|dst| {
            ffi::init_engine_state_action_2(dst);
        });
        *pop.add(ENGINE_STATE_ACTION_TYPE).cast::<u32>() = K_ENGINE_STATE_ACTION_POP_UNTIL_ID;
        *pop.add(ENGINE_STATE_ACTION_ALLOW_GAME_EXIT).cast::<bool>() = false;
        ffi::basic_string_assign_2(
            pop.add(ENGINE_STATE_ACTION_STATE).add(ENGINE_STATE_ID),
            c_text(c"main_menu"),
        );
        ffi::deque_push_back(this.add(ENGINE_QUEUED_ENGINE_STATE), pop);
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<4108>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<4168>::new(Some(ffi::drop_engine_state)));
            ffi::engine_queue_state_2(
                this,
                tmp_4.create(|dst| {
                    ffi::init_engine_state_3(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"multiplayer_lobby"));
                        }),
                        K_ENGINE_SCRIPTABLE_UI_STATE,
                        tmp_3.create(|dst| {
                            ffi::find_file_path_4(
                                dst,
                                c_text(c"Data/Scripts/multiplayer_lobby.as"),
                                K_ANY_PATH as i32,
                            );
                        }),
                    );
                }),
            );
        }
        // Ending a match discards its transient world, just as loading the next
        // match does. No guest should become stuck at a local save prompt.
        *this
            .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING)
            .cast::<bool>() = false;
        *this
            .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED)
            .cast::<bool>() = true;
        *this
            .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_LAST_RESULT)
            .cast::<bool>() = true;
        *this.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>() = false;
        *this.add(ENGINE_USER_PAUSED).cast::<bool>() = {
            let place = this.add(ENGINE_MENU_PAUSED);
            *place.cast::<bool>() = {
                let place = this.add(ENGINE_SLOW_MOTION);
                *place.cast::<bool>() = false;
                *place.cast::<bool>()
            };
            *place.cast::<bool>()
        };
        *this.add(ENGINE_CURRENT_MENU_PLAYER).cast::<i32>() = 1i32.wrapping_neg();
        ffi::string_variant_assign_2(
            ffi::config_get_ref(ffi::global_config(), c_text(c"controller_menu_owner")),
            0i32,
        );
        ffi::input_set_grab_mouse(ffi::input_instance(), false);
        ffi::engine_commit_pause(this);
    }
}

// Engine::ScriptableUICallback
pub(crate) unsafe extern "C" fn engine_scriptable_ui_callback(this: Ptr, level: Ptr) {
    unsafe {
        if crate::timeline::launch(Some(level)) {
            return;
        }
        {
            crate::logging::Line::new(WARNING, b"__", b"engine.cpp", 6783)
                .bytes(b"Got a callback to switch to: ")
                .text(level)
                .newline();
        }
        // Overgrowth Online: a mod asked for the next level to be hosted. Mods
        // can't call Online_Host (their scripts must compile on stock 1.4), so
        // they set "ohl_host_on_load" before loading a map (Large Battles)
        if {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            crate::internal::config::lookup::boolean("ohl_host_on_load")
                && (ffi::has_ending(
                    level,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c".xml"));
                    }),
                ) || ffi::has_beginning(
                    level,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"load_campaign_level"));
                    }),
                ))
        } {
            ffi::string_variant_assign(
                ffi::config_get_ref(ffi::global_config(), c_text(c"ohl_host_on_load")),
                false,
            );
            if !(ffi::online_single_player_run(ffi::online_instance())) {
                {
                    crate::logging::Line::new(INFO, b"__", b"engine.cpp", 6791)
                        .bytes(b"Hosting the next level online (ohl_host_on_load)")
                        .newline();
                }
                ffi::online_start_hosting_multiplayer(ffi::online_instance());
            }
        }
        if crate::internal::config::lookup::float("global_time_scale_mult") < 0.1_f32 {
            ffi::string_variant_assign_5(
                ffi::config_get_ref(ffi::global_config(), c_text(c"global_time_scale_mult")),
                0.1_f32,
            );
        }
        {
            *ffi::global_game_timer()
                .add(TIMER_TARGET_TIME_SCALE)
                .cast::<f32>() = crate::internal::config::lookup::float("global_time_scale_mult");
        }
        {
            *this.add(ENGINE_CURRENT_GLOBAL_SCALE_MULT).cast::<f32>() =
                crate::internal::config::lookup::float("global_time_scale_mult");
        }
        if ffi::std_equal(level, c_text(c"return_to_lobby")) {
            ffi::engine_return_to_lobby(this);
        } else {
            if {
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::has_ending(
                    level,
                    tmp_9.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c".as"));
                    }),
                )
            } {
                let short_path_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let short_path = short_path_storage.create(|dst| {
                    ffi::std_add_8(dst, ffi::global_script_dir_path(), level);
                });
                let long_path: Ptr = level;
                // First check if a full path was entered.
                if ffi::file_exists(long_path, K_ANY_PATH as i32) {
                    {
                        crate::logging::Line::new(INFO, b"__", b"engine.cpp", 6810)
                            .bytes(b"L ")
                            .text(long_path)
                            .newline();
                    }
                    let path_storage = std::pin::pin!(Storage::<4108>::new(None));
                    let path = path_storage.create(|dst| {
                        ffi::find_file_path_2(dst, long_path, K_ANY_PATH as i32);
                    });
                    {
                        let tmp_11 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_12 = std::pin::pin!(Storage::<4108>::new(None));
                        let tmp_13 =
                            std::pin::pin!(Storage::<4168>::new(Some(ffi::drop_engine_state)));
                        ffi::engine_queue_state_2(
                            this,
                            tmp_13.create(|dst| {
                                ffi::init_engine_state_3(
                                    dst,
                                    tmp_11.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c""));
                                    }),
                                    K_ENGINE_SCRIPTABLE_UI_STATE,
                                    tmp_12.create(|dst| {
                                        copy_bytes(path, dst, 4108);
                                    }),
                                );
                            }),
                        );
                    }
                } else {
                    if ffi::file_exists(short_path, K_ANY_PATH as i32) {
                        {
                            crate::logging::Line::new(INFO, b"__", b"engine.cpp", 6816)
                                .bytes(b"S ")
                                .text(long_path)
                                .newline();
                        }
                        let path_2_storage = std::pin::pin!(Storage::<4108>::new(None));
                        let path_2 = path_2_storage.create(|dst| {
                            ffi::find_file_path_2(dst, short_path, K_ANY_PATH as i32);
                        });
                        {
                            let tmp_15 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_16 = std::pin::pin!(Storage::<4108>::new(None));
                            let tmp_17 =
                                std::pin::pin!(Storage::<4168>::new(Some(ffi::drop_engine_state)));
                            ffi::engine_queue_state_2(
                                this,
                                tmp_17.create(|dst| {
                                    ffi::init_engine_state_3(
                                        dst,
                                        tmp_15.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c""));
                                        }),
                                        K_ENGINE_SCRIPTABLE_UI_STATE,
                                        tmp_16.create(|dst| {
                                            copy_bytes(path_2, dst, 4108);
                                        }),
                                    );
                                }),
                            );
                        }
                    } else {
                        let message_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let message = {
                            let tmp_18 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_19 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_20 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            message_storage.create(|dst| {
                                ffi::std_add_4(
                                    dst,
                                    tmp_20.create(|dst| {
                                        ffi::std_add_5(
                                            dst,
                                            tmp_19.create(|dst| {
                                                ffi::std_add_4(
                                                    dst,
                                                    tmp_18.create(|dst| {
                                                        ffi::std_add_3(
                                                            dst,
                                                            c_text(c"Unable to find script: "),
                                                            short_path,
                                                        );
                                                    }),
                                                    c_text(c" or "),
                                                );
                                            }),
                                            long_path,
                                        );
                                    }),
                                    c_text(c". Will not change state"),
                                );
                            })
                        };
                        ffi::display_error_2(
                            c_text(c"Unable to find script"),
                            view::characters(message).first,
                            OK,
                            true,
                        );
                    }
                }
            } else {
                if {
                    let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::has_ending(
                        level,
                        tmp_21.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c".xml"));
                        }),
                    )
                } {
                    let short_path_2_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let short_path_2 = short_path_2_storage.create(|dst| {
                        ffi::std_add_3(dst, c_text(c"Data/Levels/"), level);
                    });
                    let long_path_2: Ptr = level;
                    let mut target_state_type: u32 = K_ENGINE_LEVEL_STATE;
                    if ((*this
                        .add(ENGINE_CURRENT_ENGINE_STATE)
                        .add(ENGINE_STATE_TYPE)
                        .cast::<u32>() as i32)
                        == (K_ENGINE_EDITOR_LEVEL_STATE as i32))
                        || (ffi::online_single_player_run(ffi::online_instance())
                            && ffi::online_lobby_build(ffi::online_instance()))
                    {
                        target_state_type = K_ENGINE_EDITOR_LEVEL_STATE;
                    }
                    let level_path_storage = std::pin::pin!(Storage::<4108>::new(None));
                    let level_path = level_path_storage.create(|dst| {
                        ffi::init_path(dst);
                    });
                    // First check if a full path was entered.
                    if ffi::file_exists(long_path_2, K_ANY_PATH as i32) {
                        {
                            let tmp_22 = std::pin::pin!(Storage::<4108>::new(None));
                            ffi::path_assign_2(
                                level_path,
                                tmp_22.create(|dst| {
                                    ffi::find_file_path_2(dst, long_path_2, K_ANY_PATH as i32);
                                }),
                            );
                        }
                    } else {
                        if ffi::file_exists(short_path_2, K_ANY_PATH as i32) {
                            {
                                let tmp_23 = std::pin::pin!(Storage::<4108>::new(None));
                                ffi::path_assign_2(
                                    level_path,
                                    tmp_23.create(|dst| {
                                        ffi::find_file_path_2(dst, short_path_2, K_ANY_PATH as i32);
                                    }),
                                );
                            }
                        }
                    }
                    if ffi::path_is_valid(level_path) {
                        let levelinfo_storage =
                            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                        let levelinfo = {
                            let tmp_24 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            levelinfo_storage.create(|dst| {
                                ffi::asset_manager_load_sync_2(
                                    dst,
                                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                                    tmp_24.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            ffi::path_get_full_path(level_path),
                                        );
                                    }),
                                );
                            })
                        };
                        let level_id_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let level_id = level_id_storage.create(|dst| {
                            ffi::init_basic_string_3(dst);
                        });
                        if ffi::asset_ref_valid(levelinfo) {
                            ffi::basic_string_assign_2(
                                level_id,
                                ffi::asset_get_name(ffi::asset_ref_get_2(levelinfo)),
                            );
                        }
                        let sc: Ptr = ffi::engine_get_current_campaign(this);
                        if !sc.is_null() {
                            let campaign_id_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let campaign_id = campaign_id_storage.create(|dst| {
                                ffi::scriptable_campaign_get_campaign_id(dst, sc);
                            });
                            let campaign_storage =
                                std::pin::pin!(Storage::<1168>::new(Some(ffi::drop_campaign)));
                            let campaign = campaign_storage.create(|dst| {
                                ffi::mod_loading_get_campaign(
                                    dst,
                                    ffi::mod_loading_instance(),
                                    campaign_id,
                                );
                            });
                            {
                                let range6: Ptr = campaign.add(CAMPAIGN_LEVELS);
                                let begin6_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin6 = begin6_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<824>(range6).first);
                                });
                                let end6_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end6 = end6_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<824>(range6).last);
                                });
                                while view::cursor(begin6) != view::cursor(end6) {
                                    {
                                        let level_2: Ptr = view::cursor(begin6);
                                        {
                                            if ffi::fixed_string_equal(
                                                level_2.add(LEVEL_PATH),
                                                long_path_2,
                                            ) || ffi::fixed_string_equal(
                                                level_2.add(LEVEL_PATH),
                                                short_path_2,
                                            ) {
                                                ffi::basic_string_assign_2(
                                                    level_id,
                                                    ffi::fixed_string_as_const_char(
                                                        level_2.add(LEVEL_ID),
                                                    ),
                                                );
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin6, 824);
                                }
                            }
                        }
                        {
                            let tmp_25 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_26 = std::pin::pin!(Storage::<4108>::new(None));
                            let tmp_27 =
                                std::pin::pin!(Storage::<4168>::new(Some(ffi::drop_engine_state)));
                            ffi::engine_queue_state_2(
                                this,
                                tmp_27.create(|dst| {
                                    ffi::init_engine_state_3(
                                        dst,
                                        tmp_25.create(|dst| {
                                            ffi::init_basic_string_2(dst, level_id);
                                        }),
                                        target_state_type,
                                        tmp_26.create(|dst| {
                                            copy_bytes(level_path, dst, 4108);
                                        }),
                                    );
                                }),
                            );
                        }
                    } else {
                        let message_2_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let message_2 = {
                            let tmp_28 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            message_2_storage.create(|dst| {
                                ffi::std_add_4(
                                    dst,
                                    tmp_28.create(|dst| {
                                        ffi::std_add_3(
                                            dst,
                                            c_text(c"Unable to find level: "),
                                            level,
                                        );
                                    }),
                                    c_text(c". Will not change state"),
                                );
                            })
                        };
                        ffi::display_error_2(
                            c_text(c"Unable to find level"),
                            view::characters(message_2).first,
                            OK,
                            true,
                        );
                    }
                } else {
                    if {
                        let tmp_29 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::has_beginning(
                            level,
                            tmp_29.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"set_campaign"));
                            }),
                        )
                    } {
                        {
                            crate::logging::Line::new(INFO, b"__", b"engine.cpp", 6869)
                                .bytes(b"Setting campaign ")
                                .newline();
                        }
                        {
                            crate::logging::Line::new(INFO, b"__", b"engine.cpp", 6870)
                                .text(level)
                                .newline();
                        }
                        if view::characters(level).len() > ffi::strlen(c_text(c"set_campaign ")) {
                            let campaign_id_2_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let campaign_id_2 = campaign_id_2_storage.create(|dst| {
                                ffi::basic_string_substr(
                                    dst,
                                    level,
                                    ffi::strlen(c_text(c"set_campaign ")),
                                );
                            });
                            if {
                                let tmp_32 =
                                    std::pin::pin!(Storage::<1168>::new(Some(ffi::drop_campaign)));
                                ffi::strlen(ffi::fixed_string_as_const_char_3(
                                    (tmp_32.create(|dst| {
                                        ffi::mod_loading_get_campaign(
                                            dst,
                                            ffi::mod_loading_instance(),
                                            campaign_id_2,
                                        );
                                    }))
                                    .add(CAMPAIGN_ID),
                                )) > (0i32 as u64)
                            } {
                                let mi_campaign_storage =
                                    std::pin::pin!(Storage::<1168>::new(Some(ffi::drop_campaign)));
                                let mi_campaign = mi_campaign_storage.create(|dst| {
                                    ffi::mod_loading_get_campaign(
                                        dst,
                                        ffi::mod_loading_instance(),
                                        campaign_id_2,
                                    );
                                });
                                let campaign_2: Ptr = ffi::new_scriptable_campaign();
                                let campaign_path_storage =
                                    std::pin::pin!(Storage::<4108>::new(None));
                                let campaign_path = {
                                    let tmp_33 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    campaign_path_storage.create(|dst| {
                                        ffi::find_file_path_7(
                                            dst,
                                            tmp_35.create(|dst| {
                                                ffi::std_add_7(
                                                    dst,
                                                    tmp_33.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"Data/Scripts/campaign/"),
                                                        );
                                                    }),
                                                    tmp_34.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            ffi::fixed_string_as_const_char_2(
                                                                mi_campaign
                                                                    .add(CAMPAIGN_MAIN_SCRIPT),
                                                            ),
                                                        );
                                                    }),
                                                );
                                            }),
                                        );
                                    })
                                };
                                if (ffi::path_is_valid(campaign_path) as i32) == (false as i32) {
                                    if ffi::strlen(ffi::fixed_string_as_const_char_2(
                                        mi_campaign.add(CAMPAIGN_MAIN_SCRIPT),
                                    )) > (0i32 as u64)
                                    {
                                        {
                                            crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 6880)
                                                .bytes(b"Given campaign script path \x22")
                                                .c_string(mi_campaign.add(CAMPAIGN_MAIN_SCRIPT))
                                                .bytes(b"\x22is invalid, using fallback default_campaign.as")
                                                .newline();
                                        }
                                    }
                                    {
                                        let tmp_37 = std::pin::pin!(Storage::<4108>::new(None));
                                        ffi::path_assign_2(
                                            campaign_path,
                                             tmp_37.create(|dst|{
                                                ffi::find_file_path_3(dst, c_text(c"Data/Scripts/campaign/default_campaign.as"));
                                            })
                                        );
                                    }
                                }
                                if ffi::path_is_valid(campaign_path) {
                                    {
                                        crate::logging::Line::new(INFO, b"__", b"engine.cpp", 6886)
                                            .bytes(b"Initializing campaign state with script ")
                                            .path(&*(campaign_path).cast::<crate::AssetPath>())
                                            .newline();
                                    }
                                    {
                                        let mut tmp_39 = Box::pin(Storage::<4108>::new(None));
                                        let tmp_39 = tmp_39.as_mut();
                                        let tmp_40 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::scriptable_campaign_initialize(
                                            campaign_2,
                                            tmp_39.create(|dst| {
                                                copy_bytes(campaign_path, dst, 4108);
                                            }),
                                            tmp_40.create(|dst| {
                                                ffi::init_basic_string_2(dst, campaign_id_2);
                                            }),
                                        );
                                    }
                                    {
                                        crate::logging::Line::new(INFO, b"__", b"engine.cpp", 6888)
                                            .bytes(b"Campaign accepted, loading as state")
                                            .newline();
                                    }
                                    {
                                        let tmp_42 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let mut tmp_43 = Box::pin(Storage::<4108>::new(None));
                                        let tmp_43 = tmp_43.as_mut();
                                        let mut tmp_44 = Box::pin(Storage::<4168>::new(Some(
                                            ffi::drop_engine_state,
                                        )));
                                        let tmp_44 = tmp_44.as_mut();
                                        ffi::engine_queue_state_2(
                                            this,
                                            tmp_44.create(|dst| {
                                                ffi::init_engine_state_4(
                                                    dst,
                                                    tmp_42.create(|dst| {
                                                        ffi::init_basic_string(dst, c_text(c""));
                                                    }),
                                                    campaign_2,
                                                    tmp_43.create(|dst| {
                                                        copy_bytes(campaign_path, dst, 4108);
                                                    }),
                                                );
                                            }),
                                        );
                                    }
                                } else {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"engine.cpp",
                                            6891,
                                        )
                                        .bytes(b"Path to campaign script \x22")
                                        .path(&*(campaign_path).cast::<crate::AssetPath>())
                                        .bytes(b"\x22")
                                        .bytes(b" for campaign_id: ")
                                        .text(campaign_id_2)
                                        .newline();
                                    }
                                }
                            } else {
                                {
                                    crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 6895)
                                        .bytes(b"Campaign id: ")
                                        .text(campaign_id_2)
                                        .bytes(b" does not belong to any existing (or active) campaign ")
                                        .newline();
                                }
                            }
                        }
                    } else {
                        if {
                            let tmp_47 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::has_beginning(
                                level,
                                tmp_47.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"load_campaign_level"));
                                }),
                            )
                        } {
                            let level_id_2_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let level_id_2 = level_id_2_storage.create(|dst| {
                                ffi::basic_string_substr(
                                    dst,
                                    level,
                                    ffi::strlen(c_text(c"load_campaign_level ")),
                                );
                            });
                            {
                                let tmp_48 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let mut tmp_49 =
                                    Box::pin(Storage::<4168>::new(Some(ffi::drop_engine_state)));
                                let tmp_49 = tmp_49.as_mut();
                                ffi::engine_queue_state_2(
                                    this,
                                    tmp_49.create(|dst| {
                                        ffi::init_engine_state_5(
                                            dst,
                                            tmp_48.create(|dst| {
                                                ffi::init_basic_string_2(dst, level_id_2);
                                            }),
                                            K_ENGINE_LEVEL_STATE,
                                        );
                                    }),
                                );
                            }
                        } else {
                            if ffi::std_equal(level, c_text(c"back")) {
                                // These rules should probably be removed from here and moved into scripts.
                                let mut perform_exit: bool = false;
                                {
                                    match *this
                                        .add(ENGINE_CURRENT_ENGINE_STATE)
                                        .add(ENGINE_STATE_TYPE)
                                        .cast::<u32>()
                                        as i32
                                    {
                                        key if key == (K_ENGINE_NO_STATE as i32) => {
                                            {
                                                crate::logging::Line::new(
                                                    WARNING,
                                                    b"__",
                                                    b"engine.cpp",
                                                    6906,
                                                )
                                                .bytes(b"Current state is no state, invalid state")
                                                .newline();
                                            }
                                            perform_exit = false;
                                        }
                                        key if key == (K_ENGINE_LEVEL_STATE as i32)
                                            || key == (K_ENGINE_EDITOR_LEVEL_STATE as i32) =>
                                        {
                                            perform_exit = false;
                                        }
                                        key if key == (K_ENGINE_SCRIPTABLE_UI_STATE as i32) => {
                                            if !(*this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>())
                                                .is_null()
                                            {
                                                perform_exit = ffi::scriptable_ui_can_go_back(
                                                    *this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>(),
                                                );
                                            } else {
                                                {
                                                    crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 6921)
                                                        .bytes(b"No current scriptable_ui_ when there should be.")
                                                        .newline();
                                                }
                                                perform_exit = true;
                                            }
                                        }
                                        key if key == (K_ENGINE_CAMPAIGN_STATE as i32) => {
                                            perform_exit = true;
                                        }
                                        _ => {
                                            crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 6929)
                                                .bytes(b"Unknown current state in ask pop queue state stack")
                                                .newline();
                                        }
                                    }
                                }
                                if perform_exit {
                                    let mut esa_storage = Box::pin(Storage::<4184>::new(Some(
                                        ffi::drop_engine_state_action,
                                    )));
                                    let esa_storage = esa_storage.as_mut();
                                    let esa = esa_storage.create(|dst| {
                                        ffi::init_engine_state_action_2(dst);
                                    });
                                    *esa.add(ENGINE_STATE_ACTION_TYPE).cast::<u32>() =
                                        K_ENGINE_STATE_ACTION_POP_STATE;
                                    *esa.add(ENGINE_STATE_ACTION_ALLOW_GAME_EXIT).cast::<bool>() =
                                        false;
                                    ffi::deque_push_back(this.add(ENGINE_QUEUED_ENGINE_STATE), esa);
                                } else {
                                    {
                                        crate::logging::Line::new(INFO, b"__", b"engine.cpp", 6939)
                                            .bytes(b"Ignoring request to back")
                                            .newline();
                                    }
                                }
                            } else {
                                if ffi::std_equal(level, c_text(c"back_to_menu")) {
                                    let mut esa_2_storage = Box::pin(Storage::<4184>::new(Some(
                                        ffi::drop_engine_state_action,
                                    )));
                                    let esa_2_storage = esa_2_storage.as_mut();
                                    let esa_2 = esa_2_storage.create(|dst| {
                                        ffi::init_engine_state_action_2(dst);
                                    });
                                    *esa_2.add(ENGINE_STATE_ACTION_TYPE).cast::<u32>() =
                                        K_ENGINE_STATE_ACTION_POP_UNTIL_TYPE;
                                    *esa_2
                                        .add(ENGINE_STATE_ACTION_ALLOW_GAME_EXIT)
                                        .cast::<bool>() = false;
                                    *esa_2
                                        .add(ENGINE_STATE_ACTION_STATE)
                                        .add(ENGINE_STATE_TYPE)
                                        .cast::<u32>() = K_ENGINE_SCRIPTABLE_UI_STATE;
                                    ffi::deque_push_back(
                                        this.add(ENGINE_QUEUED_ENGINE_STATE),
                                        esa_2,
                                    );
                                    ffi::online_stop_multiplayer(ffi::online_instance());
                                } else {
                                    if ffi::std_equal(level, c_text(c"back_to_main_menu")) {
                                        let mut esa_3_storage = Box::pin(Storage::<4184>::new(
                                            Some(ffi::drop_engine_state_action),
                                        ));
                                        let esa_3_storage = esa_3_storage.as_mut();
                                        let esa_3 = esa_3_storage.create(|dst| {
                                            ffi::init_engine_state_action_2(dst);
                                        });
                                        *esa_3.add(ENGINE_STATE_ACTION_TYPE).cast::<u32>() =
                                            K_ENGINE_STATE_ACTION_POP_UNTIL_ID;
                                        *esa_3
                                            .add(ENGINE_STATE_ACTION_ALLOW_GAME_EXIT)
                                            .cast::<bool>() = false;
                                        ffi::basic_string_assign_2(
                                            esa_3
                                                .add(ENGINE_STATE_ACTION_STATE)
                                                .add(ENGINE_STATE_ID),
                                            c_text(c"main_menu"),
                                        );
                                        ffi::deque_push_back(
                                            this.add(ENGINE_QUEUED_ENGINE_STATE),
                                            esa_3,
                                        );
                                        ffi::online_stop_multiplayer(ffi::online_instance());
                                    } else {
                                        if ffi::std_equal(level, c_text(c"exit")) {
                                            let mut esa_4_storage = Box::pin(Storage::<4184>::new(
                                                Some(ffi::drop_engine_state_action),
                                            ));
                                            let esa_4_storage = esa_4_storage.as_mut();
                                            let esa_4 = esa_4_storage.create(|dst| {
                                                ffi::init_engine_state_action_2(dst);
                                            });
                                            *esa_4.add(ENGINE_STATE_ACTION_TYPE).cast::<u32>() =
                                                K_ENGINE_STATE_ACTION_POP_STATE;
                                            *esa_4
                                                .add(ENGINE_STATE_ACTION_ALLOW_GAME_EXIT)
                                                .cast::<bool>() = true;
                                            ffi::deque_push_back(
                                                this.add(ENGINE_QUEUED_ENGINE_STATE),
                                                esa_4,
                                            );
                                        } else {
                                            if ffi::std_equal(level, c_text(c"mods")) {
                                                let mut path_3_storage =
                                                    Box::pin(Storage::<4108>::new(None));
                                                let path_3_storage = path_3_storage.as_mut();
                                                let path_3 = {
                                                    let tmp_54 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    let tmp_55 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    path_3_storage.create(|dst| {
                                                        ffi::find_file_path_2(
                                                            dst,
                                                            tmp_55.create(|dst| {
                                                                ffi::std_add_6(
                                                                    dst,
                                                                    ffi::global_script_dir_path(),
                                                                    tmp_54.create(|dst| {
                                                                        ffi::init_basic_string(
                                                                            dst,
                                                                            c_text(
                                                                                c"modmenu/main.as",
                                                                            ),
                                                                        );
                                                                    }),
                                                                );
                                                            }),
                                                            K_ANY_PATH as i32,
                                                        );
                                                    })
                                                };
                                                {
                                                    let tmp_56 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    let mut tmp_57 =
                                                        Box::pin(Storage::<4108>::new(None));
                                                    let tmp_57 = tmp_57.as_mut();
                                                    let mut tmp_58 =
                                                        Box::pin(Storage::<4168>::new(Some(
                                                            ffi::drop_engine_state,
                                                        )));
                                                    let tmp_58 = tmp_58.as_mut();
                                                    ffi::engine_queue_state_2(
                                                        this,
                                                        tmp_58.create(|dst| {
                                                            ffi::init_engine_state_3(
                                                                dst,
                                                                tmp_56.create(|dst| {
                                                                    ffi::init_basic_string(
                                                                        dst,
                                                                        c_text(c""),
                                                                    );
                                                                }),
                                                                K_ENGINE_SCRIPTABLE_UI_STATE,
                                                                tmp_57.create(|dst| {
                                                                    copy_bytes(path_3, dst, 4108);
                                                                }),
                                                            );
                                                        }),
                                                    );
                                                }
                                            } else {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"engine.cpp",
                                                        6966,
                                                    )
                                                    .bytes(b"Unknown message: ")
                                                    .text(level)
                                                    .newline();
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// Engine::IsStateQueued
pub(crate) unsafe extern "C" fn engine_is_state_queued(this: Ptr) -> bool {
    unsafe { ffi::deque_size(this.add(ENGINE_QUEUED_ENGINE_STATE)) > (0i32 as u64) }
}

// Engine::QueueState
pub(crate) unsafe extern "C" fn engine_queue_state(this: Ptr, state: Ptr) {
    unsafe {
        let esa_storage = std::pin::pin!(Storage::<4184>::new(Some(ffi::drop_engine_state_action)));
        let esa = esa_storage.create(|dst| {
            ffi::init_engine_state_action_2(dst);
        });
        *esa.add(ENGINE_STATE_ACTION_TYPE).cast::<u32>() = K_ENGINE_STATE_ACTION_PUSH_STATE;
        ffi::engine_state_assign(esa.add(ENGINE_STATE_ACTION_STATE), state);
        ffi::deque_push_back(this.add(ENGINE_QUEUED_ENGINE_STATE), esa);
    }
}

// Engine::QueueState
pub(crate) unsafe extern "C" fn engine_queue_state_2(this: Ptr, action: Ptr) {
    unsafe {
        ffi::deque_push_back(this.add(ENGINE_QUEUED_ENGINE_STATE), action);
    }
}

// Engine::QueueErrorMessage
pub(crate) unsafe extern "C" fn engine_queue_error_message(this: Ptr, title: Ptr, message: Ptr) {
    unsafe {
        // Transport callbacks can arrive while the main thread replaces a menu.
        let lock_storage = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        let _lock = lock_storage.create(|dst| {
            ffi::init_lock_guard(dst, this.add(ENGINE_POPUP_MUTEX));
        });
        ffi::vector_emplace_back(this.add(ENGINE_PENDING_POPUPS), title, message);
    }
}

// Engine::StaticScriptableUICallback
pub(crate) unsafe extern "C" fn engine_static_scriptable_ui_callback(instance: Ptr, level: Ptr) {
    unsafe {
        ffi::engine_scriptable_ui_callback(instance, level);
    }
}

// Engine::ModActivationChange
pub(crate) unsafe extern "C" fn engine_mod_activation_change(_this: Ptr, _mod_value: Ptr) {
    unsafe {
        // An unchanged includer can now resolve to a different mod's script.
        // Keep existing ASModule source pointers valid until the next compile.
        {
            let range1: Ptr = ffi::script_file_cache_instance().add(SCRIPT_FILE_CACHE_FILES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_2(dst, range1);
            });
            while ffi::std_different_8(begin1, end1) {
                {
                    let entry: Ptr = ffi::rb_tree_iterator_star_2(begin1);
                    {
                        *entry
                            .add(PAIR_SECOND_3)
                            .add(SCRIPT_FILE_LATEST_MODIFICATION)
                            .cast::<i64>() = i64::MIN;
                    }
                }
                ffi::rb_tree_iterator_next_2(begin1);
            }
        }
        ffi::reload_im_gui();
    }
}

// Engine::GetLatestMenuPath
pub(crate) unsafe extern "C" fn engine_get_latest_menu_path(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        copy_bytes(this.add(ENGINE_LATEST_MENU_PATH), output, 4108);
        output
    }
}

// Engine::GetLatestLevelPath
pub(crate) unsafe extern "C" fn engine_get_latest_level_path(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        copy_bytes(this.add(ENGINE_LATEST_LEVEL_PATH), output, 4108);
        output
    }
}

// Engine::CommitPause
pub(crate) unsafe extern "C" fn engine_commit_pause(this: Ptr) {
    unsafe {
        // Pauses in command rooms take no game time. Do not retime slow
        // motion, change camera focus or write to the rollback clock here.
        if crate::timeline::views::linked() {
            *this.add(ENGINE_PAUSED).cast::<bool>() = crate::timeline::views::held();
            return;
        }
        let was_paused: bool = *this.add(ENGINE_PAUSED).cast::<bool>();
        let online: Ptr = ffi::online_instance();
        let solo_party: bool = ffi::online_is_local_only_session(online)
            && (ffi::online_local_lobby_player_count(online) <= (1i32 as u32));
        if !ffi::online_is_active(online) || solo_party {
            *this.add(ENGINE_PAUSED).cast::<bool>() =
                ((*this.add(ENGINE_USER_PAUSED).cast::<bool>()
                    || *this.add(ENGINE_MENU_PAUSED).cast::<bool>())
                    || (ffi::unique_ptr_as_bool(this.add(ENGINE_PLAYER_MENUS))
                        && ffi::local_player_menus_pauses_world(ffi::unique_ptr_get(
                            this.add(ENGINE_PLAYER_MENUS),
                        ))))
                    || (solo_party && ffi::online_time_frozen(online));
        } else {
            *this.add(ENGINE_PAUSED).cast::<bool>() = ffi::online_time_frozen(online)
                || (ffi::unique_ptr_as_bool(this.add(ENGINE_PLAYER_MENUS))
                    && ffi::local_player_menus_pauses_world(ffi::unique_ptr_get(
                        this.add(ENGINE_PLAYER_MENUS),
                    )));
        }
        *ffi::global_game_timer()
            .add(TIMER_TARGET_TIME_SCALE)
            .cast::<f32>() = if *this.add(ENGINE_PAUSED).cast::<bool>()
            || *this.add(ENGINE_SLOW_MOTION).cast::<bool>()
        {
            0.1_f32
        } else {
            *this.add(ENGINE_CURRENT_GLOBAL_SCALE_MULT).cast::<f32>()
        };
        if (was_paused as i32) != (*this.add(ENGINE_PAUSED).cast::<bool>() as i32) {
            *ffi::global_game_timer().add(TIMER_TIME_SCALE).cast::<f32>() =
                if *this.add(ENGINE_PAUSED).cast::<bool>() {
                    *this.add(ENGINE_CURRENT_GLOBAL_SCALE_MULT).cast::<f32>()
                } else {
                    0.1_f32
                };
        }
        let has_level_focus: bool = ((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>() != NULL)
            && (*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                .cast::<Ptr>()
                != NULL))
            && ffi::level_has_script_focus(
                *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                    .cast::<Ptr>(),
            );
        if has_level_focus {
            *this.add(ENGINE_TRACKED_LEVEL_FOCUS).cast::<bool>() = true;
        } else {
            if *this.add(ENGINE_TRACKED_LEVEL_FOCUS).cast::<bool>() {
                *this.add(ENGINE_CURRENT_MENU_PLAYER).cast::<i32>() = 1i32.wrapping_neg();
                *this.add(ENGINE_TRACKED_LEVEL_FOCUS).cast::<bool>() = false;
            }
        }
    }
}

// Engine::GetCurrentCampaign
pub(crate) unsafe extern "C" fn engine_get_current_campaign(this: Ptr) -> Ptr {
    unsafe {
        if (*this
            .add(ENGINE_CURRENT_ENGINE_STATE)
            .add(ENGINE_STATE_TYPE)
            .cast::<u32>() as i32)
            == (K_ENGINE_CAMPAIGN_STATE as i32)
        {
            if ffi::reference_counter_valid(
                this.add(ENGINE_CURRENT_ENGINE_STATE)
                    .add(ENGINE_STATE_CAMPAIGN),
            ) {
                return ffi::reference_counter_get_ptr(
                    this.add(ENGINE_CURRENT_ENGINE_STATE)
                        .add(ENGINE_STATE_CAMPAIGN),
                );
            }
        } else {
            {
                let range2: Ptr = this.add(ENGINE_STATE_HISTORY);
                let begin2_storage = std::pin::pin!(Storage::<32>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::deque_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<32>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::deque_end(dst, range2);
                });
                while ffi::std_different_5(begin2, end2) {
                    {
                        let i: Ptr = ffi::deque_iterator_star(begin2);
                        {
                            if (*i.add(ENGINE_STATE_TYPE).cast::<u32>() as i32)
                                == (K_ENGINE_CAMPAIGN_STATE as i32)
                            {
                                if ffi::reference_counter_valid(i.add(ENGINE_STATE_CAMPAIGN)) {
                                    return ffi::reference_counter_get_ptr(
                                        i.add(ENGINE_STATE_CAMPAIGN),
                                    );
                                }
                            }
                        }
                    }
                    ffi::deque_iterator_next(begin2);
                }
            }
        }
        NULL
    }
}

// Engine::GetCurrentLevelID
pub(crate) unsafe extern "C" fn engine_get_current_level_id(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        if ((*this
            .add(ENGINE_CURRENT_ENGINE_STATE)
            .add(ENGINE_STATE_TYPE)
            .cast::<u32>() as i32)
            == (K_ENGINE_LEVEL_STATE as i32))
            || ((*this
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_EDITOR_LEVEL_STATE as i32))
        {
            ffi::init_basic_string_2(
                output,
                this.add(ENGINE_CURRENT_ENGINE_STATE).add(ENGINE_STATE_ID),
            );
            return output;
        } else {
            {
                let range2: Ptr = this.add(ENGINE_STATE_HISTORY);
                let begin2_storage = std::pin::pin!(Storage::<32>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::deque_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<32>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::deque_end(dst, range2);
                });
                while ffi::std_different_5(begin2, end2) {
                    {
                        let i: Ptr = ffi::deque_iterator_star(begin2);
                        {
                            if ((*i.add(ENGINE_STATE_TYPE).cast::<u32>() as i32)
                                == (K_ENGINE_LEVEL_STATE as i32))
                                || ((*i.add(ENGINE_STATE_TYPE).cast::<u32>() as i32)
                                    == (K_ENGINE_EDITOR_LEVEL_STATE as i32))
                            {
                                ffi::init_basic_string_2(output, i.add(ENGINE_STATE_ID));
                                return output;
                            }
                        }
                    }
                    ffi::deque_iterator_next(begin2);
                }
            }
        }
        ffi::init_basic_string(output, c_text(c""));
        output
    }
}

// Engine::InjectWindowResizeEvent
pub(crate) unsafe extern "C" fn engine_inject_window_resize_event(
    this: Ptr,
    mut size: crate::view::WindowSize,
) {
    let size = (&raw mut size).cast::<u8>();
    unsafe {
        *this.add(ENGINE_RESIZE_EVENT_FRAME_COUNTER).cast::<i32>() = 10i32;
        ffi::ivec2_assign(this.add(ENGINE_RESIZE_VALUE), size);
    }
}

// Engine::FollowGameSpeed
pub(crate) unsafe extern "C" fn engine_follow_game_speed(this: Ptr, val: f32) {
    unsafe {
        if (val >= 0.1_f32) && (val != *this.add(ENGINE_CURRENT_GLOBAL_SCALE_MULT).cast::<f32>()) {
            {
                let place = ffi::global_game_timer().add(TIMER_TARGET_TIME_SCALE);
                *place.cast::<f32>() = *place.cast::<f32>()
                    / *this.add(ENGINE_CURRENT_GLOBAL_SCALE_MULT).cast::<f32>();
            };
            *this.add(ENGINE_CURRENT_GLOBAL_SCALE_MULT).cast::<f32>() = val;
            {
                let place = ffi::global_game_timer().add(TIMER_TARGET_TIME_SCALE);
                *place.cast::<f32>() = *place.cast::<f32>() * val;
            };
        }
    }
}

// Engine::SetGameSpeed
pub(crate) unsafe extern "C" fn engine_set_game_speed(this: Ptr, val: f32, hard: bool) {
    unsafe {
        if val >= 0.1_f32 {
            if hard {
                {
                    let place = ffi::global_game_timer().add(TIMER_TIME_SCALE);
                    *place.cast::<f32>() = *place.cast::<f32>()
                        / *this.add(ENGINE_CURRENT_GLOBAL_SCALE_MULT).cast::<f32>();
                };
            }
            {
                let place = ffi::global_game_timer().add(TIMER_TARGET_TIME_SCALE);
                *place.cast::<f32>() = *place.cast::<f32>()
                    / *this.add(ENGINE_CURRENT_GLOBAL_SCALE_MULT).cast::<f32>();
            };
            ffi::string_variant_assign_5(
                ffi::config_get_ref(ffi::global_config(), c_text(c"global_time_scale_mult")),
                val,
            );
            *this.add(ENGINE_CURRENT_GLOBAL_SCALE_MULT).cast::<f32>() = val;
            {
                let place = ffi::global_game_timer().add(TIMER_TARGET_TIME_SCALE);
                *place.cast::<f32>() = *place.cast::<f32>() * val;
            };
            if hard {
                {
                    let place = ffi::global_game_timer().add(TIMER_TIME_SCALE);
                    *place.cast::<f32>() = *place.cast::<f32>() * val;
                };
            }
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"engine.cpp", 7128)
                    .bytes(b"Disallowing setting gamespeed below 0.1")
                    .newline();
            }
        }
    }
}

// Engine::RequestedInterruptLoading
pub(crate) unsafe extern "C" fn engine_requested_interrupt_loading(this: Ptr) -> bool {
    unsafe {
        ffi::mutex_lock(this.add(ENGINE_LOADING_MUTEX));
        let val: bool = *ffi::global_interrupt_loading().cast::<bool>();
        ffi::mutex_unlock(this.add(ENGINE_LOADING_MUTEX));
        val
    }
}

const HISTORY_FLAGS: view::element::Ops = view::element::Ops::plain(3);
const LEVEL_PATHS: view::element::Ops = view::element::Ops::plain(4108);
