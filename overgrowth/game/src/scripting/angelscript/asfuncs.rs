//! Scripting/angelscript/asfuncs from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/asfuncs.rs"]
mod ffi;
mod parsed;
mod settings;
mod ui;
use crate::scripting::angelscript::callable::HostCall;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};
pub(crate) use settings::policy::{match_setting, scaling_setting};

const AS_S_MESSAGE_INFO_TYPE: usize = 16;
const AS_S_MESSAGE_INFO_SECTION: usize = 0;
const AS_S_MESSAGE_INFO_ROW: usize = 8;
const AS_S_MESSAGE_INFO_COL: usize = 12;
const AS_S_MESSAGE_INFO_MESSAGE: usize = 24;
const ALLOCATION_STACK: usize = 0;
const PLAYER_STATE_PING: usize = 60;
const PLAYER_STATE_PLAYERNAME: usize = 24;
const PLAYER_STATE_OBJECT_ID: usize = 56;
const PLAYER_STATE_TEAM: usize = 12;
const PLAYER_STATE_PLAYER_ID: usize = 0;
const PLAYER_STATE_LOCAL_INDEX: usize = 8;
const PLAYER_STATE_SCREEN: usize = 16;
const PLAYER_STATE_IS_BOT: usize = 21;
const SCENE_GRAPH_LEVEL: usize = 40;
const ENGINE_CURRENT_MENU_PLAYER: usize = 88;
const PLAYER_INPUT_KEY_DOWN: usize = 8;
const KEY_STATE_DEPTH: usize = 8;
const CONTEXT_INPUT_ID: usize = 0;
const PAIR_SECOND: usize = 32;
const KEY_STATE_DEPTH_COUNT: usize = 4;
const KEY_STATE_COUNT: usize = 0;
const MOUSE_MOUSE_DOWN: usize = 180;
const MOUSE_WHEEL_DELTA_Y: usize = 164;
const MOUSE_WHEEL_DELTA_X: usize = 160;
const INPUT_DEBUG_KEYS: usize = 1;
const ENGINE_CURRENT_ENGINE_STATE: usize = 368;
const ENGINE_STATE_TYPE: usize = 0;
const PAIR_SECOND_2: usize = 8;
const JOYSTICK_STRUCT_PLAYER_INPUT: usize = 432;
const KEYBOARD_PRESS_S_ID: usize = 0;
const KEYBOARD_PRESS_KEYCODE: usize = 4;
const KEYBOARD_PRESS_SCANCODE: usize = 8;
const KEYBOARD_PRESS_MOD: usize = 12;
const INPUT_LAST_KEYBOARD_EVENT_TIME: usize = 12;
const INPUT_LAST_MOUSE_EVENT_TIME: usize = 8;
const INPUT_LAST_CONTROLLER_EVENT_TIME: usize = 4;
const MOUSE_PRESS_S_ID: usize = 0;
const MOUSE_PRESS_BUTTON: usize = 4;
const JOYSTICK_PRESS_S_ID: usize = 0;
const JOYSTICK_PRESS_INPUT: usize = 4;
const JOYSTICK_PRESS_DEPTH: usize = 8;
const QUATERNION_ENTRIES: usize = 0;
const SCENE_GRAPH_PRIMARY_LIGHT: usize = 0;
const SCENE_LIGHT_POS: usize = 0;
const SCENE_GRAPH_FLARES: usize = 56;
const FLARES_FLARES: usize = 8;
const FLARE_POSITION: usize = 24;
const SCENE_LIGHT_COLOR: usize = 12;
const FLARE_COLOR: usize = 68;
const SCENE_LIGHT_INTENSITY: usize = 24;
const SCENE_GRAPH_SKY: usize = 48;
const SKY_SKY_TINT: usize = 2980;
const SKY_SKY_BASE_TINT: usize = 2992;
const FLARE_DIFFUSE: usize = 52;
const GRAPHICS_HDR_WHITE_POINT: usize = 988;
const GRAPHICS_HDR_BLACK_POINT: usize = 992;
const GRAPHICS_HDR_BLOOM_MULT: usize = 996;
const BONE_TRANSFORM_ROTATION: usize = 0;
const BONE_TRANSFORM_ORIGIN: usize = 16;
const MAT4_ENTRIES: usize = 0;
const MAT3_ENTRIES: usize = 0;
const VEC3_ENTRIES: usize = 0;
const VEC2_ENTRIES: usize = 0;
const VEC4_ENTRIES: usize = 0;
const IVEC2_ENTRIES: usize = 0;
const IVEC3_ENTRIES: usize = 0;
const IVEC4_ENTRIES: usize = 0;
const CAMERA_NEAR_BLUR_AMOUNT: usize = 660;
const CAMERA_NEAR_SHARP_DIST: usize = 668;
const CAMERA_NEAR_BLUR_TRANSITION_SIZE: usize = 676;
const CAMERA_FAR_BLUR_AMOUNT: usize = 664;
const CAMERA_FAR_SHARP_DIST: usize = 672;
const CAMERA_FAR_BLUR_TRANSITION_SIZE: usize = 680;
const CAMERA_TINT: usize = 572;
const CAMERA_VIGNETTE_TINT: usize = 584;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const RECT_LEFT: usize = 0;
const RECT_RIGHT: usize = 8;
const RECT_BOTTOM: usize = 4;
const RECT_TOP: usize = 12;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const GRAPHICS_CONFIG: usize = 100;
const MOVEMENT_OBJECT_CAMERA_ID: usize = 1212;
const ENGINE_MENU_PAUSED: usize = 81;
const TIMER_TIMESTEP: usize = 8;
const TIMER_GAME_TIME: usize = 16;
const PHYSICS_GRAVITY: usize = 0;
const SOUND_PLAY_INFO_PATH: usize = 48;
const SOUND_PLAY_INFO_FLAGS: usize = 45;
const SOUND_PLAY_INFO_LOOPING: usize = 44;
const SOUND_PLAY_INFO_VOLUME: usize = 28;
const SOUND_PLAY_INFO_POSITION: usize = 0;
const SOUND_GROUP_PLAY_INFO_FLAGS: usize = 148;
const SOUND_GROUP_PLAY_INFO_GAIN: usize = 24;
const SOUND_GROUP_PLAY_INFO_PRIORITY: usize = 149;
const ONLINE_ONLINE_SESSION: usize = 2736;
const ONLINE_SESSION_PLAYER_STATES: usize = 448;
const PAIR_SECOND_3: usize = 8;
const PAIR_FIRST: usize = 0;
const PEER_CONN_ID: usize = 1;
const PATH_VALID: usize = 4104;
const PAIR_FIRST_2: usize = 0;
const PAIR_SECOND_4: usize = 32;
const SCENE_GRAPH_PARTICLE_SYSTEM: usize = 256;
const AS_CONTEXT_PROFILER: usize = 4392;
const AS_CONTEXT_GUI: usize = 8880;
const OBJECT_PERMISSION_FLAGS: usize = 40;
const OBJECT_ENABLED: usize = 45;
const SCENE_GRAPH_OBJECTS: usize = 13120;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const SCENE_GRAPH_OBJECT_IDS_TO_DELETE: usize = 13552;
const OBJECT_EXCLUDE_FROM_UNDO: usize = 227;
const OBJECT_EXCLUDE_FROM_SAVE: usize = 228;
const OBJECT_ONLINE_LOCAL: usize = 229;
const MOVEMENT_OBJECT_IS_PLAYER: usize = 1488;
const LABELED_COLOR_COLOR: usize = 32;
const DECAL_OBJECT_COLOR_TINT_COMPONENT: usize = 648;
const COLOR_TINT_COMPONENT_TINT: usize = 12;
const ATTACHMENT_SLOT_MIRRORED: usize = 32;
const ATTACHMENT_SLOT_TYPE: usize = 12;
const ATTACHMENT_SLOT_ATTACHMENT_REF: usize = 16;
const OBJECT_EDITOR_LABEL: usize = 176;
const OBJECT_EDITOR_LABEL_OFFSET: usize = 208;
const OBJECT_EDITOR_LABEL_SCALE: usize = 220;
const OBJECT_PARENT: usize = 240;
const GROUP_CHILDREN: usize = 648;
const CHILD_DIRECT_PTR: usize = 0;
const PLACEHOLDER_OBJECT_EDITOR_DISPLAY_NAME: usize = 648;
const PLACEHOLDER_OBJECT_UNSAVED_CHANGES: usize = 680;
const SCENE_GRAPH_DYNAMIC_DECALS: usize = 33320;
const SCENE_GRAPH_MOVEMENT_OBJECTS: usize = 13336;
const SCENE_GRAPH_HOTSPOTS: usize = 13432;
const SCENE_GRAPH_ITEM_OBJECTS: usize = 13408;
const SCENE_GRAPH_ABSTRACT_BULLET_WORLD: usize = 33408;
const CONTACT_INFO_CALLBACK_CONTACT_INFO: usize = 24;
const CONTACT_INFO_OBJECT: usize = 0;
const BULLET_OBJECT_OWNER_OBJECT: usize = 208;
const MOVEMENT_OBJECT_VISIBLE: usize = 1216;
const ASSET_PATH: usize = 16;
const ENGINE_INTERLEVEL_DATA: usize = 4536;
const IM_VEC2_X: usize = 0;
const IM_VEC2_Y: usize = 4;
const IM_VEC4_X: usize = 0;
const IM_VEC4_Y: usize = 4;
const IM_VEC4_Z: usize = 8;
const IM_VEC4_W: usize = 12;
const INPUT_IGNORE_MOUSE_FRAME: usize = 16;
const NAV_PATH_WAYPOINTS: usize = 0;
const NAV_PATH_SUCCESS: usize = 48;
const SCENE_GRAPH_LEVEL_PATH: usize = 712;
const MAP_EDITOR_STATE: usize = 0;
const CONTEXT_LOCAL_INDEX: usize = 4;
const ENGINE_PAUSED: usize = 47;
const MOVEMENT_OBJECT_CONTROLLER_ID: usize = 1208;
const PLAYER_INPUT_ENABLED: usize = 0;
const SAMPLE_PRESSURE: usize = 8;
const SAMPLE_AI_RATE: usize = 20;
const SAMPLE_HUMANS: usize = 0;
const SAMPLE_AI: usize = 17;
const OBJECT_OBJ_FILE: usize = 144;
const SAVED_CHUNK_DESC: usize = 16;
const PAIR_FIRST_3: usize = 0;
const PAIR_SECOND_5: usize = 4108;
const RESOLUTION_W: usize = 0;
const RESOLUTION_H: usize = 4;
const PARAMETER_TYPE: usize = 33;
const PARAMETER_PARAMETERS: usize = 184;
const PARAMETER_NAME: usize = 0;
const PARAMETER_VALUE: usize = 50;
const AS_LEVEL_DETAILS_NAME: usize = 0;
const MENU_ITEM_TITLE: usize = 0;
const MENU_ITEM_CATEGORY: usize = 65;
const MENU_ITEM_PATH: usize = 98;
const MENU_ITEM_THUMBNAIL: usize = 355;
const ITEM_TITLE: usize = 0;
const ITEM_CATEGORY: usize = 129;
const ITEM_PATH: usize = 258;
const ITEM_THUMBNAIL: usize = 515;
const MOD_INSTANCE_MODSOURCE: usize = 256;
const MOD_INSTANCE_ID: usize = 296;
const MOD_INSTANCE_NAME: usize = 361;
const MOD_INSTANCE_AUTHOR: usize = 588;
const MOD_INSTANCE_DESCRIPTION: usize = 717;
const MOD_INSTANCE_VERSION: usize = 555;
const MOD_INSTANCE_PATH: usize = 264;
const MOD_INSTANCE_THUMBNAIL: usize = 8717;
const MOD_INSTANCE_MAIN_MENU_ITEMS: usize = 8992;
const MOD_INSTANCE_ITEMS: usize = 9016;
const MOD_INSTANCE_CAMPAIGNS: usize = 9064;
const LEVEL_TITLE: usize = 33;
const LEVEL_ID: usize = 0;
const LEVEL_SUPPORTS_ONLINE: usize = 613;
const LEVEL_REQUIRES_ONLINE: usize = 614;
const LEVEL_THUMBNAIL: usize = 98;
const LEVEL_PATH: usize = 355;
const LEVEL_COMPLETION_OPTIONAL: usize = 612;
const LEVEL_PARAMETER: usize = 616;
const CAMPAIGN_PARAMETER: usize = 952;
const CAMPAIGN_ID: usize = 0;
const CAMPAIGN_TITLE: usize = 65;
const CAMPAIGN_SUPPORTS_ONLINE: usize = 1160;
const CAMPAIGN_REQUIRES_ONLINE: usize = 1161;
const CAMPAIGN_THUMBNAIL: usize = 130;
const CAMPAIGN_MAIN_SCRIPT: usize = 644;
const CAMPAIGN_MENU_SCRIPT: usize = 387;
const CAMPAIGN_ATTRIBUTES: usize = 904;
const ATTRIBUTE_ID: usize = 0;
const ATTRIBUTE_VALUE: usize = 33;
const CAMPAIGN_LEVELS: usize = 928;
const MOD_INSTANCE_LEVELS: usize = 9040;
const AS_MSGTYPE_WARNING: u32 = 1u32;
const AS_MSGTYPE_INFORMATION: u32 = 2u32;
const AS_OBJ_VALUE: u32 = 2u32;
const AS_BEHAVE_CONSTRUCT: u32 = 0u32;
const AS_BEHAVE_DESTRUCT: u32 = 2u32;
const AS_CALL_CDECL: u32 = 0u32;
const KIMF_PLAYING: u32 = 2u32;
const LEFT: u32 = 0u32;
const SDL_SCANCODE_SYSREQ: u32 = 154u32;
const K_ENGINE_EDITOR_LEVEL_STATE: u32 = 2u32;
const MOUSE: i32 = 0i32;
const KEYBOARD: i32 = 1i32;
const CONTROLLER: i32 = 2i32;
const KIMF_NO: u32 = 0u32;
const KIMF_MENU: u32 = 1u32;
const KIMF_LEVEL_EDITOR_GENERAL: u32 = 4u32;
const KIMF_LEVEL_EDITOR_DIALOGUE_EDITOR: u32 = 8u32;
const KIMF_GUI_GENERAL: u32 = 16u32;
const KIMF_ANY: u32 = 268435455u32;
const SDLK_ESCAPE: u32 = 27u32;
const SDLK_RETURN: u32 = 13u32;
const SDLK_KP_ENTER: u32 = 1073741912u32;
const SDLK_BACKSPACE: u32 = 8u32;
const SDLK_TAB: u32 = 9u32;
const SDLK_0: u32 = 48u32;
const SDLK_1: u32 = 49u32;
const SDLK_2: u32 = 50u32;
const SDLK_3: u32 = 51u32;
const SDLK_4: u32 = 52u32;
const SDLK_5: u32 = 53u32;
const SDLK_6: u32 = 54u32;
const SDLK_7: u32 = 55u32;
const SDLK_8: u32 = 56u32;
const SDLK_9: u32 = 57u32;
const SDLK_KP_0: u32 = 1073741922u32;
const SDLK_KP_1: u32 = 1073741913u32;
const SDLK_KP_2: u32 = 1073741914u32;
const SDLK_KP_3: u32 = 1073741915u32;
const SDLK_KP_4: u32 = 1073741916u32;
const SDLK_KP_5: u32 = 1073741917u32;
const SDLK_KP_6: u32 = 1073741918u32;
const SDLK_KP_7: u32 = 1073741919u32;
const SDLK_KP_8: u32 = 1073741920u32;
const SDLK_KP_9: u32 = 1073741921u32;
const AS_OBJ_POD: u32 = 8u32;
const MIDDLE: u32 = 1u32;
const RIGHT: u32 = 2u32;
const FOURTH: u32 = 3u32;
const FIFTH: u32 = 4u32;
const SIXTH: u32 = 5u32;
const SEVENTH: u32 = 6u32;
const EIGHT: u32 = 7u32;
const NINTH: u32 = 8u32;
const TENTH: u32 = 9u32;
const TWELFTH: u32 = 10u32;
const A: u32 = 0u32;
const B: u32 = 1u32;
const X: u32 = 2u32;
const Y: u32 = 3u32;
const D_UP: u32 = 4u32;
const D_RIGHT: u32 = 5u32;
const D_DOWN: u32 = 6u32;
const D_LEFT: u32 = 7u32;
const START: u32 = 8u32;
const BACK: u32 = 9u32;
const GUIDE: u32 = 10u32;
const L_STICK_PRESSED: u32 = 11u32;
const R_STICK_PRESSED: u32 = 12u32;
const LB: u32 = 13u32;
const RB: u32 = 14u32;
const L_STICK_XN: u32 = 22u32;
const L_STICK_XP: u32 = 23u32;
const L_STICK_YN: u32 = 24u32;
const L_STICK_YP: u32 = 25u32;
const R_STICK_XN: u32 = 26u32;
const R_STICK_XP: u32 = 27u32;
const R_STICK_YN: u32 = 28u32;
const R_STICK_YP: u32 = 29u32;
const L_TRIGGER: u32 = 19u32;
const R_TRIGGER: u32 = 20u32;
const OK: u32 = 2u32;
use super::registration::CLASS_CDAK as AS_OBJ_APP_CLASS_CDAK;
const K_MOD_PATHS: u32 = 4u32;
const K_DATA_PATHS: u32 = 1u32;
const K_ABS_PATH: u32 = 8u32;
const K_WRITE_DIR: u32 = 2u32;
const K_MOD_WRITE_DIRS: u32 = 16u32;
const K_ANY_PATH: u32 = 31u32;
const AS_OBJ_APP_CLASS: u32 = 256u32;
const AS_OBJ_APP_CLASS_CDA: u32 = 3840u32;
const AS_OBJ_APP_CLASS_ALLFLOATS: u32 = 131072u32;
const AS_OBJ_APP_CLASS_CA: u32 = 2816u32;
const AS_OBJ_APP_CLASS_ALLINTS: u32 = 65536u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOHANDLE: u32 = 16u32;
const K_EDITOR_CAMERA: u32 = 1u32;
const K_PREVIEW_CAMERA: u32 = 2u32;
const K_RELATIVE: u32 = 2u32;
const WARNING: u32 = 8u32;
const ERROR: u32 = 16u32;
const AS_CALL_THISCALL_ASGLOBAL: u32 = 2u32;
const K_STRAIGHT_BLEND: u32 = 2u32;
const DD_COLOR: u32 = 4u32;
const DD_NO_FLAG: u32 = 0u32;
const DD_SCREEN_SPACE: u32 = 8u32;
const ENV_OBJECT: u32 = 20u32;
const GROUP: u32 = 29u32;
const PREFAB: u32 = 43u32;
const DECAL_OBJECT: u32 = 24u32;
const MOVEMENT_OBJECT: u32 = 21u32;
const CAN_SELECT: u32 = 8u32;
const ITEM_OBJECT: u32 = 32u32;
const DYNAMIC_LIGHT_OBJECT: u32 = 37u32;
const SET_COLOR: u32 = 4u32;
const CAN_COPY: u32 = 32u32;
const CAN_DELETE: u32 = 16u32;
const CAN_ROTATE: u32 = 1u32;
const CAN_TRANSLATE: u32 = 2u32;
const CAN_SCALE: u32 = 4u32;
const ANY_TYPE: u32 = 0u32;
const NO_TYPE: u32 = 1u32;
const CAMERA_TYPE: u32 = 2u32;
const TERRAIN_TYPE: u32 = 11u32;
const SPAWN_POINT: u32 = 23u32;
const HOTSPOT_OBJECT: u32 = 26u32;
const RIGGED_OBJECT: u32 = 30u32;
const PATH_POINT_OBJECT: u32 = 33u32;
const AMBIENT_SOUND_OBJECT: u32 = 34u32;
const PLACEHOLDER_OBJECT: u32 = 35u32;
const LIGHT_PROBE_OBJECT: u32 = 36u32;
const NAVMESH_HINT_OBJECT: u32 = 38u32;
const NAVMESH_REGION_OBJECT: u32 = 39u32;
const NAVMESH_CONNECTION_OBJECT: u32 = 40u32;
const REFLECTION_CAPTURE_OBJECT: u32 = 41u32;
const LIGHT_VOLUME_OBJECT: u32 = 42u32;
const AT_ATTACHMENT: u32 = 2u32;
const AT_GRIP: u32 = 0u32;
const AT_SHEATHE: u32 = 1u32;
const AT_UNSPECIFIED: u32 = 3u32;
const K_CT_NONE: u32 = 0u32;
const K_CT_MOVEMENT_OBJECTS: u32 = 1u32;
const K_CT_ITEM_OBJECTS: u32 = 2u32;
const K_CT_ENV_OBJECTS_AND_GROUPS: u32 = 3u32;
const K_CT_PATH_POINTS: u32 = 4u32;
const K_CT_PLACEHOLDER_OBJECTS: u32 = 5u32;
const K_CT_NAVMESH_CONNECTIONS: u32 = 6u32;
const K_CT_HOTSPOTS: u32 = 7u32;
const K_CAM_PREVIEW: u32 = 1u32;
const K_PLAYER_CONNECT: u32 = 2u32;
const K_SPAWN: u32 = 0u32;
const AS_OBJ_NOCOUNT: u32 = 262144u32;
const INFO: u32 = 4u32;
const IM_GUI_COLOR_EDIT_FLAGS_NO_ALPHA: u32 = 2u32;
const IM_GUI_COLOR_EDIT_FLAGS_RGB: u32 = 1048576u32;
const IM_GUI_COLOR_EDIT_FLAGS_HSV: u32 = 2097152u32;
const IM_GUI_COLOR_EDIT_FLAGS_HEX: u32 = 4194304u32;
const IM_GUI_POPUP_FLAGS_ANY_POPUP_ID: u32 = 128u32;
const IM_GUI_HOVERED_FLAGS_RECT_ONLY: u32 = 416u32;
const IM_GUI_FOCUSED_FLAGS_ROOT_WINDOW: u32 = 2u32;
const IM_GUI_FOCUSED_FLAGS_ROOT_AND_CHILD_WINDOWS: u32 = 3u32;
const IM_GUI_HOVERED_FLAGS_ALLOW_WHEN_BLOCKED_BY_POPUP: u32 = 32u32;
const IM_GUI_HOVERED_FLAGS_ALLOW_WHEN_BLOCKED_BY_ACTIVE_ITEM: u32 = 128u32;
const IM_GUI_HOVERED_FLAGS_ANY_WINDOW: u32 = 4u32;
const IMGST_WINDOW: u32 = 1u32;
const NO_ERR: u32 = 0u32;
const PX_SRGB: u32 = 1u32;
const PX_NOMIPMAP: u32 = 2u32;
const PX_NOCONVERT: u32 = 4u32;
const PX_NOLIVEUPDATE: u32 = 8u32;
const PX_NOREDUCE: u32 = 16u32;
const IM_GUI_WINDOW_FLAGS_NO_TITLE_BAR: u32 = 1u32;
const IM_GUI_WINDOW_FLAGS_NO_RESIZE: u32 = 2u32;
const IM_GUI_WINDOW_FLAGS_NO_MOVE: u32 = 4u32;
const IM_GUI_WINDOW_FLAGS_NO_SCROLLBAR: u32 = 8u32;
const IM_GUI_WINDOW_FLAGS_NO_SCROLL_WITH_MOUSE: u32 = 16u32;
const IM_GUI_WINDOW_FLAGS_NO_COLLAPSE: u32 = 32u32;
const IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE: u32 = 64u32;
const IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS: u32 = 256u32;
const IM_GUI_WINDOW_FLAGS_NO_INPUTS: u32 = 786944u32;
const IM_GUI_WINDOW_FLAGS_MENU_BAR: u32 = 1024u32;
const IM_GUI_WINDOW_FLAGS_HORIZONTAL_SCROLLBAR: u32 = 2048u32;
const IM_GUI_WINDOW_FLAGS_LINK_NAVIGATION: u32 = 131072u32;
const IM_GUI_WINDOW_FLAGS_NAV_FLATTENED: u32 = 8388608u32;
const IM_GUI_WINDOW_FLAGS_NO_FOCUS_ON_APPEARING: u32 = 4096u32;
const IM_GUI_WINDOW_FLAGS_NO_BRING_TO_FRONT_ON_FOCUS: u32 = 8192u32;
const IM_GUI_WINDOW_FLAGS_ALWAYS_VERTICAL_SCROLLBAR: u32 = 16384u32;
const IM_GUI_WINDOW_FLAGS_ALWAYS_HORIZONTAL_SCROLLBAR: u32 = 32768u32;
const IM_GUI_WINDOW_FLAGS_ALWAYS_USE_WINDOW_PADDING: u32 = 65536u32;
const IM_GUI_INPUT_TEXT_FLAGS_CHARS_DECIMAL: u32 = 1u32;
const IM_GUI_INPUT_TEXT_FLAGS_CHARS_HEXADECIMAL: u32 = 2u32;
const IM_GUI_INPUT_TEXT_FLAGS_CHARS_UPPERCASE: u32 = 4u32;
const IM_GUI_INPUT_TEXT_FLAGS_CHARS_NO_BLANK: u32 = 8u32;
const IM_GUI_INPUT_TEXT_FLAGS_AUTO_SELECT_ALL: u32 = 16u32;
const IM_GUI_INPUT_TEXT_FLAGS_ENTER_RETURNS_TRUE: u32 = 32u32;
const IM_GUI_INPUT_TEXT_FLAGS_CALLBACK_COMPLETION: u32 = 64u32;
const IM_GUI_INPUT_TEXT_FLAGS_CALLBACK_HISTORY: u32 = 128u32;
const IM_GUI_INPUT_TEXT_FLAGS_CALLBACK_ALWAYS: u32 = 256;
const IM_GUI_INPUT_TEXT_FLAGS_CALLBACK_CHAR_FILTER: u32 = 512u32;
const IM_GUI_INPUT_TEXT_FLAGS_ALLOW_TAB_INPUT: u32 = 1024u32;
const IM_GUI_INPUT_TEXT_FLAGS_CTRL_ENTER_FOR_NEW_LINE: u32 = 2048u32;
const IM_GUI_INPUT_TEXT_FLAGS_NO_HORIZONTAL_SCROLL: u32 = 4096u32;
const IM_GUI_INPUT_TEXT_FLAGS_ALWAYS_INSERT_MODE: u32 = 8192u32;
const IM_GUI_INPUT_TEXT_FLAGS_READ_ONLY: u32 = 16384u32;
const IM_GUI_INPUT_TEXT_FLAGS_PASSWORD: u32 = 32768u32;
const IM_GUI_INPUT_TEXT_FLAGS_NO_UNDO_REDO: u32 = 65536u32;
const IM_GUI_TREE_NODE_FLAGS_SELECTED: u32 = 1u32;
const IM_GUI_TREE_NODE_FLAGS_FRAMED: u32 = 2u32;
const IM_GUI_TREE_NODE_FLAGS_ALLOW_ITEM_OVERLAP: u32 = 4u32;
const IM_GUI_TREE_NODE_FLAGS_NO_TREE_PUSH_ON_OPEN: u32 = 8u32;
const IM_GUI_TREE_NODE_FLAGS_NO_AUTO_OPEN_ON_LOG: u32 = 16u32;
const IM_GUI_TREE_NODE_FLAGS_DEFAULT_OPEN: u32 = 32u32;
const IM_GUI_TREE_NODE_FLAGS_OPEN_ON_DOUBLE_CLICK: u32 = 64u32;
const IM_GUI_TREE_NODE_FLAGS_OPEN_ON_ARROW: u32 = 128u32;
const IM_GUI_TREE_NODE_FLAGS_LEAF: u32 = 256u32;
const IM_GUI_TREE_NODE_FLAGS_BULLET: u32 = 512u32;
const IM_GUI_TREE_NODE_FLAGS_FRAME_PADDING: u32 = 1024u32;
const IM_GUI_TREE_NODE_FLAGS_COLLAPSING_HEADER: u32 = 26u32;
const IM_GUI_SELECTABLE_FLAGS_DONT_CLOSE_POPUPS: u32 = 1u32;
const IM_GUI_SELECTABLE_FLAGS_SPAN_ALL_COLUMNS: u32 = 2u32;
const IM_GUI_SELECTABLE_FLAGS_ALLOW_DOUBLE_CLICK: u32 = 4u32;
const IM_GUI_COMBO_FLAGS_POPUP_ALIGN_LEFT: u32 = 1u32;
const IM_GUI_COMBO_FLAGS_HEIGHT_SMALL: u32 = 2u32;
const IM_GUI_COMBO_FLAGS_HEIGHT_REGULAR: u32 = 4u32;
const IM_GUI_COMBO_FLAGS_HEIGHT_LARGE: u32 = 8u32;
const IM_GUI_COMBO_FLAGS_HEIGHT_LARGEST: u32 = 16u32;
const IM_GUI_KEY_TAB: u32 = 0u32;
const IM_GUI_KEY_LEFT_ARROW: u32 = 1u32;
const IM_GUI_KEY_RIGHT_ARROW: u32 = 2u32;
const IM_GUI_KEY_UP_ARROW: u32 = 3u32;
const IM_GUI_KEY_DOWN_ARROW: u32 = 4u32;
const IM_GUI_KEY_PAGE_UP: u32 = 5u32;
const IM_GUI_KEY_PAGE_DOWN: u32 = 6u32;
const IM_GUI_KEY_HOME: u32 = 7u32;
const IM_GUI_KEY_END: u32 = 8u32;
const IM_GUI_KEY_DELETE: u32 = 10u32;
const IM_GUI_KEY_BACKSPACE: u32 = 11u32;
const IM_GUI_KEY_ENTER: u32 = 13u32;
const IM_GUI_KEY_ESCAPE: u32 = 14u32;
const IM_GUI_KEY_A: u32 = 16u32;
const IM_GUI_KEY_C: u32 = 17u32;
const IM_GUI_KEY_V: u32 = 18u32;
const IM_GUI_KEY_X: u32 = 19u32;
const IM_GUI_KEY_Y: u32 = 20u32;
const IM_GUI_KEY_Z: u32 = 21u32;
const IM_GUI_KEY_COUNT: u32 = 25u32;
const IM_GUI_COL_TEXT: u32 = 0u32;
const IM_GUI_COL_TEXT_DISABLED: u32 = 1u32;
const IM_GUI_COL_WINDOW_BG: u32 = 2u32;
const IM_GUI_COL_CHILD_BG: u32 = 3u32;
const IM_GUI_COL_POPUP_BG: u32 = 4u32;
const IM_GUI_COL_BORDER: u32 = 5u32;
const IM_GUI_COL_BORDER_SHADOW: u32 = 6u32;
const IM_GUI_COL_FRAME_BG: u32 = 7u32;
const IM_GUI_COL_FRAME_BG_HOVERED: u32 = 8u32;
const IM_GUI_COL_FRAME_BG_ACTIVE: u32 = 9u32;
const IM_GUI_COL_TITLE_BG: u32 = 10u32;
const IM_GUI_COL_TITLE_BG_COLLAPSED: u32 = 12u32;
const IM_GUI_COL_TITLE_BG_ACTIVE: u32 = 11u32;
const IM_GUI_COL_MENU_BAR_BG: u32 = 13u32;
const IM_GUI_COL_SCROLLBAR_BG: u32 = 14u32;
const IM_GUI_COL_SCROLLBAR_GRAB: u32 = 15u32;
const IM_GUI_COL_SCROLLBAR_GRAB_HOVERED: u32 = 16u32;
const IM_GUI_COL_SCROLLBAR_GRAB_ACTIVE: u32 = 17u32;
const IM_GUI_COL_CHECK_MARK: u32 = 18u32;
const IM_GUI_COL_SLIDER_GRAB: u32 = 19u32;
const IM_GUI_COL_SLIDER_GRAB_ACTIVE: u32 = 20u32;
const IM_GUI_COL_BUTTON: u32 = 21u32;
const IM_GUI_COL_BUTTON_HOVERED: u32 = 22u32;
const IM_GUI_COL_BUTTON_ACTIVE: u32 = 23u32;
const IM_GUI_COL_HEADER: u32 = 24u32;
const IM_GUI_COL_HEADER_HOVERED: u32 = 25u32;
const IM_GUI_COL_HEADER_ACTIVE: u32 = 26u32;
const IM_GUI_COL_SEPARATOR: u32 = 27u32;
const IM_GUI_COL_SEPARATOR_HOVERED: u32 = 28u32;
const IM_GUI_COL_SEPARATOR_ACTIVE: u32 = 29u32;
const IM_GUI_COL_RESIZE_GRIP: u32 = 30u32;
const IM_GUI_COL_RESIZE_GRIP_HOVERED: u32 = 31u32;
const IM_GUI_COL_RESIZE_GRIP_ACTIVE: u32 = 32u32;
const IM_GUI_COL_PLOT_LINES: u32 = 38u32;
const IM_GUI_COL_PLOT_LINES_HOVERED: u32 = 39u32;
const IM_GUI_COL_PLOT_HISTOGRAM: u32 = 40u32;
const IM_GUI_COL_PLOT_HISTOGRAM_HOVERED: u32 = 41u32;
const IM_GUI_COL_TEXT_SELECTED_BG: u32 = 47u32;
const IM_GUI_COL_NAV_HIGHLIGHT: u32 = 49u32;
const IM_GUI_COL_MODAL_WINDOW_DIM_BG: u32 = 52u32;
const IM_GUI_COL_COUNT: u32 = 53u32;
const IM_GUI_STYLE_VAR_ALPHA: u32 = 0u32;
const IM_GUI_STYLE_VAR_WINDOW_PADDING: u32 = 2u32;
const IM_GUI_STYLE_VAR_WINDOW_ROUNDING: u32 = 3u32;
const IM_GUI_STYLE_VAR_WINDOW_MIN_SIZE: u32 = 5u32;
const IM_GUI_STYLE_VAR_CHILD_ROUNDING: u32 = 7u32;
const IM_GUI_STYLE_VAR_FRAME_PADDING: u32 = 11u32;
const IM_GUI_STYLE_VAR_FRAME_ROUNDING: u32 = 12u32;
const IM_GUI_STYLE_VAR_ITEM_SPACING: u32 = 14u32;
const IM_GUI_STYLE_VAR_ITEM_INNER_SPACING: u32 = 15u32;
const IM_GUI_STYLE_VAR_INDENT_SPACING: u32 = 16u32;
const IM_GUI_STYLE_VAR_GRAB_MIN_SIZE: u32 = 20u32;
const IM_GUI_STYLE_VAR_SCROLLBAR_SIZE: u32 = 18u32;
const IM_GUI_STYLE_VAR_BUTTON_TEXT_ALIGN: u32 = 23u32;
const IM_GUI_STYLE_VAR_COUNT: u32 = 25u32;
const IM_GUI_COLOR_EDIT_FLAGS_NO_PICKER: u32 = 4u32;
const IM_GUI_COLOR_EDIT_FLAGS_NO_OPTIONS: u32 = 8u32;
const IM_GUI_COLOR_EDIT_FLAGS_NO_SMALL_PREVIEW: u32 = 16u32;
const IM_GUI_COLOR_EDIT_FLAGS_NO_INPUTS: u32 = 32u32;
const IM_GUI_COLOR_EDIT_FLAGS_NO_TOOLTIP: u32 = 64u32;
const IM_GUI_COLOR_EDIT_FLAGS_NO_LABEL: u32 = 128u32;
const IM_GUI_COLOR_EDIT_FLAGS_NO_SIDE_PREVIEW: u32 = 256u32;
const IM_GUI_COLOR_EDIT_FLAGS_ALPHA_BAR: u32 = 65536u32;
const IM_GUI_COLOR_EDIT_FLAGS_ALPHA_PREVIEW: u32 = 131072u32;
const IM_GUI_COLOR_EDIT_FLAGS_ALPHA_PREVIEW_HALF: u32 = 262144u32;
const IM_GUI_COLOR_EDIT_FLAGS_HDR: u32 = 524288u32;
const IM_GUI_COLOR_EDIT_FLAGS_UINT8: u32 = 8388608u32;
const IM_GUI_COLOR_EDIT_FLAGS_FLOAT: u32 = 16777216u32;
const IM_GUI_COLOR_EDIT_FLAGS_PICKER_HUE_BAR: u32 = 33554432u32;
const IM_GUI_COLOR_EDIT_FLAGS_PICKER_HUE_WHEEL: u32 = 67108864u32;
const IM_GUI_COND_ALWAYS: u32 = 1u32;
const IM_GUI_COND_ONCE: u32 = 2u32;
const IM_GUI_COND_FIRST_USE_EVER: u32 = 4u32;
const IM_GUI_COND_APPEARING: u32 = 8u32;
const IM_DRAW_CORNER_FLAGS_TOP_LEFT: u32 = 16u32;
const IM_DRAW_CORNER_FLAGS_TOP_RIGHT: u32 = 32u32;
const IM_DRAW_CORNER_FLAGS_BOT_LEFT: u32 = 64u32;
const IM_DRAW_CORNER_FLAGS_BOT_RIGHT: u32 = 128u32;
const IM_DRAW_CORNER_FLAGS_TOP: u32 = 48u32;
const IM_DRAW_CORNER_FLAGS_BOT: u32 = 192u32;
const IM_DRAW_CORNER_FLAGS_LEFT: u32 = 80u32;
const IM_DRAW_CORNER_FLAGS_RIGHT: u32 = 160u32;
const IM_DRAW_CORNER_FLAGS_ALL: u32 = 240u32;
const SAMPLE_POLYFLAGS_ALL: u32 = 255u32;
const SAMPLE_POLYFLAGS_NONE: u32 = 0u32;
const SAMPLE_POLYFLAGS_WALK: u32 = 1u32;
const SAMPLE_POLYFLAGS_SWIM: u32 = 2u32;
const SAMPLE_POLYFLAGS_DOOR: u32 = 4u32;
const SAMPLE_POLYFLAGS_JUMP1: u32 = 8u32;
const SAMPLE_POLYFLAGS_JUMP2: u32 = 16u32;
const SAMPLE_POLYFLAGS_JUMP3: u32 = 32u32;
const SAMPLE_POLYFLAGS_JUMP4: u32 = 64u32;
const SAMPLE_POLYFLAGS_JUMP5: u32 = 128u32;
const SAMPLE_POLYFLAGS_JUMP_ALL: u32 = 248u32;
const SAMPLE_POLYFLAGS_DISABLED: u32 = 256u32;
const DT_STRAIGHTPATH_START: u32 = 1u32;
const DT_STRAIGHTPATH_END: u32 = 2u32;
const DT_STRAIGHTPATH_OFFMESH_CONNECTION: u32 = 4u32;
const K_IN_GAME: u32 = 0u32;
const K_ENGINE_NO_STATE: u32 = 0u32;
const K_ENGINE_LEVEL_STATE: u32 = 1u32;
const K_ENGINE_SCRIPTABLE_UI_STATE: u32 = 3u32;
const K_ENGINE_CAMPAIGN_STATE: u32 = 4u32;
const K_FORCED_MODE_NONE: u32 = 0u32;
const K_FORCED_MODE_FULL: u32 = 1u32;
const K_FORCED_MODE_SPLIT: u32 = 2u32;
const EDF_SCRIPT_PARAMS: u32 = 21u32;
const FATAL: u32 = 32u32;
const DEBUG: u32 = 2u32;
const SPAM: u32 = 1u32;
const NULL_VALUE: u32 = 0u32;
const INT_VALUE: u32 = 1u32;
const UINT_VALUE: u32 = 2u32;
const REAL_VALUE: u32 = 3u32;
const STRING_VALUE: u32 = 4u32;
const BOOLEAN_VALUE: u32 = 5u32;
const ARRAY_VALUE: u32 = 6u32;
const OBJECT_VALUE: u32 = 7u32;
const AS_OBJ_APP_CLASS_C: u32 = 768u32;
const K_VOTE_UNKNOWN: u32 = 0u32;
const MOD_SOURCE_STEAMWORKS: u32 = 2u32;
const K_VOTE_NONE: u32 = 1u32;
const K_VOTE_UP: u32 = 2u32;
const K_VOTE_DOWN: u32 = 3u32;
const AS_OBJ_APP_CLASS_CD: u32 = 1792u32;

// GetActiveASContext
pub(crate) unsafe extern "C" fn get_active_as_context() -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        if !ctx.is_null() {
            ffi::as_i_script_context_get_user_data(ctx, 0i32 as u64)
        } else {
            NULL
        }
    }
}

// MessageCallback
pub(crate) unsafe extern "C" fn message_callback(msg: Ptr, param: Ptr) {
    unsafe {
        let mut type_value: Ptr = c_text(c"ERR ");
        if (*msg.add(AS_S_MESSAGE_INFO_TYPE).cast::<u32>() as i32) == (AS_MSGTYPE_WARNING as i32) {
            type_value = c_text(c"WARN");
        } else {
            if (*msg.add(AS_S_MESSAGE_INFO_TYPE).cast::<u32>() as i32)
                == (AS_MSGTYPE_INFORMATION as i32)
            {
                type_value = c_text(c"INFO");
            }
        }
        let oss_storage = std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
        let oss = oss_storage.create(|dst| {
            ffi::init_basic_ostringstream(dst);
        });
        ffi::std_append(
            ffi::basic_ostream_append(
                ffi::std_append(
                    ffi::basic_ostream_append(
                        ffi::std_append(
                            ffi::std_append(oss, *msg.add(AS_S_MESSAGE_INFO_SECTION).cast::<Ptr>()),
                            c_text(c" ("),
                        ),
                        *msg.add(AS_S_MESSAGE_INFO_ROW).cast::<i32>(),
                    ),
                    c_text(c", "),
                ),
                *msg.add(AS_S_MESSAGE_INFO_COL).cast::<i32>(),
            ),
            c_text(c") : "),
        );
        ffi::std_append(
            ffi::std_append(
                ffi::std_append(ffi::std_append(oss, type_value), c_text(c" : ")),
                *msg.add(AS_S_MESSAGE_INFO_MESSAGE).cast::<Ptr>(),
            ),
            c_text(c"\x0a"),
        );
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_add_assign(
                param,
                tmp.create(|dst| {
                    ffi::basic_ostringstream_str(dst, oss);
                }),
            );
        }
    }
}

// AS_CreateSocketTCP
pub(crate) unsafe extern "C" fn as_create_socket_tcp(host: Ptr, port: u16) -> u32 {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::as_network_create_socket_tcp(
                ffi::engine_get_as_network(ffi::engine_instance()),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, host);
                }),
                port,
            )
        }
    }
}

// AS_DestroySocketTCP
pub(crate) unsafe extern "C" fn as_destroy_socket_tcp(socket: u32) {
    unsafe {
        ffi::as_network_destroy_socket_tcp(
            ffi::engine_get_as_network(ffi::engine_instance()),
            socket,
        )
    }
}

// AS_SocketTCPSend
pub(crate) unsafe extern "C" fn as_socket_tcp_send(socket: u32, array: Ptr) -> i32 {
    unsafe {
        let datc: Ptr = ffi::stack_allocator_alloc(
            ffi::global_alloc().add(ALLOCATION_STACK),
            ffi::c_script_array_get_size(array) as u64,
        );
        {
            let mut i: u32 = 0i32 as u32;
            while i < ffi::c_script_array_get_size(array) {
                {
                    *(array_element::<1>(datc, i as isize)).cast::<u8>() =
                        *ffi::c_script_array_at(array, i).cast::<u8>();
                }
                i = i.wrapping_add(1u32);
            }
        }
        let ret: i32 = ffi::as_network_socket_tcp_send(
            ffi::engine_get_as_network(ffi::engine_instance()),
            socket,
            datc,
            ffi::c_script_array_get_size(array) as u64,
        );
        ffi::stack_allocator_free(ffi::global_alloc().add(ALLOCATION_STACK), datc);
        ret
    }
}

// AS_IsValidSocketTCP
pub(crate) unsafe extern "C" fn as_is_valid_socket_tcp(socket: u32) -> bool {
    unsafe {
        ffi::as_network_is_valid_socket_tcp(
            ffi::engine_get_as_network(ffi::engine_instance()),
            socket,
        )
    }
}

// AS_GetPlayerStates
pub(crate) unsafe extern "C" fn as_get_player_states() -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<PlayerState>@")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let vals_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let vals = vals_storage.create(|dst| {
            ffi::online_get_player_states(dst, ffi::online_instance());
        });
        ffi::c_script_array_reserve(array, view::elements::<72>(vals).len() as u32);
        {
            let range1: Ptr = vals;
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
                    let val: Ptr = view::cursor(begin1);
                    {
                        ffi::c_script_array_insert_last(array, val);
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        array
    }
}

// PlayerStateDefaultConstructor
pub(crate) unsafe extern "C" fn player_state_default_constructor(self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_player_state(placement);
            placement
        };
    }
}

// PlayerStateCopyConstructor
pub(crate) unsafe extern "C" fn player_state_copy_constructor(other: Ptr, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_player_state_2(placement, other);
            placement
        };
    }
}

// PlayerStateDestructor
pub(crate) unsafe extern "C" fn player_state_destructor(self_value: Ptr) {
    unsafe {
        ffi::player_state_player_state(self_value);
    }
}

// PlayerStateAssign
pub(crate) unsafe extern "C" fn player_state_assign(other: Ptr, self_value: Ptr) -> Ptr {
    unsafe { ffi::player_state_assign(self_value, other) }
}

// PlayerStatePing
pub(crate) unsafe extern "C" fn player_state_ping(self_value: Ptr) -> i32 {
    unsafe { *self_value.add(PLAYER_STATE_PING).cast::<u16>() as i32 }
}

// AttachASNetwork
pub(crate) unsafe extern "C" fn attach_as_network(context: Ptr) {
    unsafe {
        ffi::as_context_register_object_type(
            context,
            c_text(c"PlayerState"),
            72u64 as i32,
            AS_OBJ_VALUE | AS_OBJ_APP_CLASS_CDAK,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"PlayerState"),
            c_text(c"string playername"),
            PLAYER_STATE_PLAYERNAME as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"PlayerState"),
            c_text(c"int avatar_id"),
            PLAYER_STATE_OBJECT_ID as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"PlayerState"),
            c_text(c"int team"),
            PLAYER_STATE_TEAM as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"PlayerState"),
            c_text(c"uint id"),
            PLAYER_STATE_PLAYER_ID as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"PlayerState"),
            c_text(c"uint local_index"),
            PLAYER_STATE_LOCAL_INDEX as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"PlayerState"),
            c_text(c"int screen"),
            PLAYER_STATE_SCREEN as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"PlayerState"),
            c_text(c"bool is_bot"),
            PLAYER_STATE_IS_BOT as i32,
        );
        HostCall::ObjectLast(self::player_state_ping as *const ()).method(
            context,
            c"PlayerState",
            c"int get_ping() const",
            None,
        );
        HostCall::ObjectLast(self::player_state_default_constructor as *const ()).behaviour(
            context,
            c"PlayerState",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::player_state_copy_constructor as *const ()).behaviour(
            context,
            c"PlayerState",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const PlayerState &in)",
            None,
        );
        HostCall::ObjectLast(self::player_state_destructor as *const ()).behaviour(
            context,
            c"PlayerState",
            AS_BEHAVE_DESTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::player_state_assign as *const ()).method(
            context,
            c"PlayerState",
            c"PlayerState &opAssign(const PlayerState &in)",
            None,
        );
        HostCall::Cdecl(self::as_get_player_states as *const ()).function(
            context,
            c"array<PlayerState>@ GetPlayerStates()",
            None,
        );
        ffi::as_context_register_global_property(
            context,
            c_text(c"uint SOCKET_ID_INVALID"),
            ffi::global_socket_id_invalid(),
        );
        HostCall::Cdecl(self::as_create_socket_tcp as *const ()).function(
            context,
            c"uint CreateSocketTCP(string& host, uint16 port)",
            None,
        );
        HostCall::Cdecl(self::as_destroy_socket_tcp as *const ()).function(
            context,
            c"void DestroySocketTCP(uint socket)",
            None,
        );
        HostCall::Cdecl(self::as_socket_tcp_send as *const ()).function(
            context,
            c"int SocketTCPSend(uint socket, const array<uint8>& data)",
            None,
        );
        HostCall::Cdecl(self::as_is_valid_socket_tcp as *const ()).function(
            context,
            c"bool IsValidSocketTCP(uint socket)",
            None,
        );
    }
}

// PrintString

// Function implementation with native calling convention
pub(crate) unsafe extern "C" fn print_string(str_value: Ptr) {
    unsafe {
        ffi::printf(c_text(c"%s"), view::characters(str_value).first);
    }
}

// AS_PlayerMenuHasFocus
pub(crate) unsafe extern "C" fn as_player_menu_has_focus(controller_id: i32) -> bool {
    unsafe {
        let engine: Ptr = ffi::engine_instance();
        if ffi::engine_player_has_menu(engine, controller_id) {
            return true;
        }
        let scene: Ptr = ffi::engine_get_scene_graph(engine);
        (((scene != NULL) && (*scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>() != NULL))
            && ffi::level_has_script_focus(*scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()))
            && ((*engine.add(ENGINE_CURRENT_MENU_PLAYER).cast::<i32>() < 0i32)
                || (*engine.add(ENGINE_CURRENT_MENU_PLAYER).cast::<i32>() == controller_id))
    }
}

// AS_CutsceneCharacterInputBlocked
pub(crate) unsafe extern "C" fn as_cutscene_character_input_blocked() -> bool {
    unsafe {
        if !ffi::player_menu_ui_current().is_null()
            || !(ffi::online_coop_cutscene(ffi::online_instance()))
        {
            return false;
        }
        let active: Ptr = ffi::as_get_active_context();
        let context: Ptr = if !active.is_null() {
            ffi::as_i_script_context_get_user_data(active, 0i32 as u64)
        } else {
            NULL
        };
        // Character scripts consume gameplay bindings; the level's dialogue
        // controller must still receive attack/skip to advance the scene.
        (context != NULL)
            && (ffi::as_context_get_var_ptr(context, c_text(c"dialogue_control")) != NULL)
    }
}

// AS_GetMoveXAxis
pub(crate) unsafe extern "C" fn as_get_move_x_axis(controller_id: i32) -> f32 {
    unsafe {
        let controller: Ptr = ffi::input_get_controller(ffi::input_instance(), controller_id);
        if ((controller == NULL) || ffi::as_player_menu_has_focus(controller_id))
            || ffi::as_cutscene_character_input_blocked()
        {
            return 0.0f32;
        }
        let left_depth: f32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *((ffi::map_at(
                controller.add(PLAYER_INPUT_KEY_DOWN),
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"left"));
                }),
            ))
            .add(KEY_STATE_DEPTH))
            .cast::<f32>()
        };
        let right_depth: f32 = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *((ffi::map_at(
                controller.add(PLAYER_INPUT_KEY_DOWN),
                tmp_2.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"right"));
                }),
            ))
            .add(KEY_STATE_DEPTH))
            .cast::<f32>()
        };
        right_depth - left_depth
    }
}

// AS_GetMoveYAxis
pub(crate) unsafe extern "C" fn as_get_move_y_axis(controller_id: i32) -> f32 {
    unsafe {
        let controller: Ptr = ffi::input_get_controller(ffi::input_instance(), controller_id);
        if ((controller == NULL) || ffi::as_player_menu_has_focus(controller_id))
            || ffi::as_cutscene_character_input_blocked()
        {
            return 0.0f32;
        }
        let up_depth: f32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *((ffi::map_at(
                controller.add(PLAYER_INPUT_KEY_DOWN),
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"up"));
                }),
            ))
            .add(KEY_STATE_DEPTH))
            .cast::<f32>()
        };
        let down_depth: f32 = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *((ffi::map_at(
                controller.add(PLAYER_INPUT_KEY_DOWN),
                tmp_2.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"down"));
                }),
            ))
            .add(KEY_STATE_DEPTH))
            .cast::<f32>()
        };
        down_depth - up_depth
    }
}

// AS_GetInputDownFiltered
pub(crate) unsafe extern "C" fn as_get_input_down_filtered(
    controller_id: i32,
    which_key: Ptr,
    filter: u32,
) -> bool {
    unsafe {
        {
            let menu: Ptr = ffi::player_menu_ui_current();
            if !menu.is_null() {
                if *menu.add(CONTEXT_INPUT_ID).cast::<i32>() != controller_id {
                    return false;
                }
            }
        }
        let controller: Ptr = ffi::input_get_controller(ffi::input_instance(), controller_id);
        if (controller == NULL)
            || ((((filter == KIMF_PLAYING) && ffi::std_different(which_key, c_text(c"quit")))
                && (ffi::basic_string_compare(
                    which_key,
                    0i32 as u64,
                    5i32 as u64,
                    c_text(c"menu_"),
                ) != 0i32))
                && (ffi::as_player_menu_has_focus(controller_id)
                    || ffi::as_cutscene_character_input_blocked()))
        {
            return false;
        }
        let mut key_down: bool = false;
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find(dst, controller.add(PLAYER_INPUT_KEY_DOWN), which_key);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, controller.add(PLAYER_INPUT_KEY_DOWN));
                }),
            )
        } {
            return *ffi::rb_tree_iterator_get(iter)
                .add(PAIR_SECOND)
                .add(KEY_STATE_DEPTH_COUNT)
                .cast::<i32>()
                != 0i32;
        } else {
            if ffi::std_equal(which_key, c_text(c"move_left")) {
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    key_down = *((ffi::map_at(
                        controller.add(PLAYER_INPUT_KEY_DOWN),
                        tmp_2.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"left"));
                        }),
                    ))
                    .add(KEY_STATE_COUNT))
                    .cast::<i32>()
                        != 0i32;
                }
            } else {
                if ffi::std_equal(which_key, c_text(c"move_right")) {
                    {
                        let tmp_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        key_down = *((ffi::map_at(
                            controller.add(PLAYER_INPUT_KEY_DOWN),
                            tmp_3.create(|dst| {
                                ffi::init_basic_string_2(dst, c_text(c"right"));
                            }),
                        ))
                        .add(KEY_STATE_COUNT))
                        .cast::<i32>()
                            != 0i32;
                    }
                } else {
                    if ffi::std_equal(which_key, c_text(c"move_up")) {
                        {
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            key_down = *((ffi::map_at(
                                controller.add(PLAYER_INPUT_KEY_DOWN),
                                tmp_4.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"up"));
                                }),
                            ))
                            .add(KEY_STATE_COUNT))
                            .cast::<i32>()
                                != 0i32;
                        }
                    } else {
                        if ffi::std_equal(which_key, c_text(c"move_down")) {
                            {
                                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                key_down = *((ffi::map_at(
                                    controller.add(PLAYER_INPUT_KEY_DOWN),
                                    tmp_5.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"down"));
                                    }),
                                ))
                                .add(KEY_STATE_COUNT))
                                .cast::<i32>()
                                    != 0i32;
                            }
                        } else {
                            if ffi::std_equal(which_key, c_text(c"skip_dialogue")) {
                                {
                                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    key_down = *((ffi::map_at(
                                        controller.add(PLAYER_INPUT_KEY_DOWN),
                                        tmp_6.create(|dst| {
                                            ffi::init_basic_string_2(dst, c_text(c"skip_dialogue"));
                                        }),
                                    ))
                                    .add(KEY_STATE_COUNT))
                                    .cast::<i32>()
                                        != 0i32;
                                }
                            } else {
                                if ffi::std_equal(which_key, c_text(c"mouse0")) {
                                    key_down = *(array_element::<4>(
                                        (ffi::input_get_mouse(ffi::input_instance()))
                                            .add(MOUSE_MOUSE_DOWN),
                                        LEFT as isize,
                                    ))
                                    .cast::<i32>()
                                        != 0i32;
                                } else {
                                    if ffi::std_equal(which_key, c_text(c"mousescrollup")) {
                                        key_down = *((ffi::input_get_mouse(ffi::input_instance()))
                                            .add(MOUSE_WHEEL_DELTA_Y))
                                        .cast::<i32>()
                                            > 0i32;
                                    } else {
                                        if ffi::std_equal(which_key, c_text(c"mousescrolldown")) {
                                            key_down =
                                                *((ffi::input_get_mouse(ffi::input_instance()))
                                                    .add(MOUSE_WHEEL_DELTA_Y))
                                                .cast::<i32>()
                                                    < 0i32;
                                        } else {
                                            if ffi::std_equal(which_key, c_text(c"mousescrollleft"))
                                            {
                                                key_down =
                                                    *((ffi::input_get_mouse(ffi::input_instance()))
                                                        .add(MOUSE_WHEEL_DELTA_X))
                                                    .cast::<i32>()
                                                        < 0i32;
                                            } else {
                                                if ffi::std_equal(
                                                    which_key,
                                                    c_text(c"mousescrollright"),
                                                ) {
                                                    key_down = *((ffi::input_get_mouse(
                                                        ffi::input_instance(),
                                                    ))
                                                    .add(MOUSE_WHEEL_DELTA_X))
                                                    .cast::<i32>()
                                                        > 0i32;
                                                } else {
                                                    let key_value: u32 =
                                                        ffi::string_to_sdl_scancode(which_key);
                                                    if (key_value as i32)
                                                        != (SDL_SCANCODE_SYSREQ as i32)
                                                    {
                                                        key_down = ffi::keyboard_is_scancode_down(
                                                            ffi::input_get_keyboard(
                                                                ffi::input_instance(),
                                                            ),
                                                            key_value,
                                                            filter,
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
                }
            }
        }
        key_down
    }
}

// AS_GetInputDown
pub(crate) unsafe extern "C" fn as_get_input_down(controller_id: i32, which_key: Ptr) -> bool {
    unsafe { ffi::as_get_input_down_filtered(controller_id, which_key, KIMF_PLAYING) }
}

// AS_GetInputPressedFiltered
pub(crate) unsafe extern "C" fn as_get_input_pressed_filtered(
    controller_id: i32,
    which_key: Ptr,
    filter: u32,
) -> bool {
    unsafe {
        {
            let menu: Ptr = ffi::player_menu_ui_current();
            if !menu.is_null() {
                if *menu.add(CONTEXT_INPUT_ID).cast::<i32>() != controller_id {
                    return false;
                }
            }
        }
        let controller: Ptr = ffi::input_get_controller(ffi::input_instance(), controller_id);
        if (controller == NULL)
            || ((((filter == KIMF_PLAYING) && ffi::std_different(which_key, c_text(c"quit")))
                && (ffi::basic_string_compare(
                    which_key,
                    0i32 as u64,
                    5i32 as u64,
                    c_text(c"menu_"),
                ) != 0i32))
                && (ffi::as_player_menu_has_focus(controller_id)
                    || ffi::as_cutscene_character_input_blocked()))
        {
            return false;
        }
        let mut key_down: bool = false;
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find(dst, controller.add(PLAYER_INPUT_KEY_DOWN), which_key);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, controller.add(PLAYER_INPUT_KEY_DOWN));
                }),
            )
        } {
            return *ffi::rb_tree_iterator_get(iter)
                .add(PAIR_SECOND)
                .add(KEY_STATE_DEPTH_COUNT)
                .cast::<i32>()
                == 1i32;
        } else {
            if ffi::std_equal(which_key, c_text(c"move_left")) {
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    key_down = *((ffi::map_at(
                        controller.add(PLAYER_INPUT_KEY_DOWN),
                        tmp_2.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"left"));
                        }),
                    ))
                    .add(KEY_STATE_COUNT))
                    .cast::<i32>()
                        == 1i32;
                }
            } else {
                if ffi::std_equal(which_key, c_text(c"move_right")) {
                    {
                        let tmp_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        key_down = *((ffi::map_at(
                            controller.add(PLAYER_INPUT_KEY_DOWN),
                            tmp_3.create(|dst| {
                                ffi::init_basic_string_2(dst, c_text(c"right"));
                            }),
                        ))
                        .add(KEY_STATE_COUNT))
                        .cast::<i32>()
                            == 1i32;
                    }
                } else {
                    if ffi::std_equal(which_key, c_text(c"move_up")) {
                        {
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            key_down = *((ffi::map_at(
                                controller.add(PLAYER_INPUT_KEY_DOWN),
                                tmp_4.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"up"));
                                }),
                            ))
                            .add(KEY_STATE_COUNT))
                            .cast::<i32>()
                                == 1i32;
                        }
                    } else {
                        if ffi::std_equal(which_key, c_text(c"move_down")) {
                            {
                                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                key_down = *((ffi::map_at(
                                    controller.add(PLAYER_INPUT_KEY_DOWN),
                                    tmp_5.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c"down"));
                                    }),
                                ))
                                .add(KEY_STATE_COUNT))
                                .cast::<i32>()
                                    == 1i32;
                            }
                        } else {
                            if ffi::std_equal(which_key, c_text(c"mouse0")) {
                                key_down = *(array_element::<4>(
                                    (ffi::input_get_mouse(ffi::input_instance()))
                                        .add(MOUSE_MOUSE_DOWN),
                                    LEFT as isize,
                                ))
                                .cast::<i32>()
                                    == 1i32;
                            } else {
                                let key_value: u32 = ffi::string_to_sdl_scancode(which_key);
                                if (key_value as i32) != (SDL_SCANCODE_SYSREQ as i32) {
                                    key_down = ffi::keyboard_was_scancode_pressed(
                                        ffi::input_get_keyboard(ffi::input_instance()),
                                        key_value,
                                        filter,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        key_down
    }
}

// AS_GetInputPressed
pub(crate) unsafe extern "C" fn as_get_input_pressed(controller_id: i32, which_key: Ptr) -> bool {
    unsafe { ffi::as_get_input_pressed_filtered(controller_id, which_key, KIMF_PLAYING) }
}

// AS_ActivateKeyboardEvents
pub(crate) unsafe extern "C" fn as_activate_keyboard_events() {
    unsafe {
        if !ffi::player_menu_ui_allows_keyboard() {
            return;
        }
        let ctx: Ptr = ffi::get_active_as_context();
        if !ctx.is_null() {
            ffi::as_context_activate_keyboard_events(ctx);
        }
    }
}

// AS_DeactivateKeyboardEvents
pub(crate) unsafe extern "C" fn as_deactivate_keyboard_events() {
    unsafe {
        if !ffi::player_menu_ui_allows_keyboard() {
            return;
        }
        let ctx: Ptr = ffi::get_active_as_context();
        if !ctx.is_null() {
            ffi::as_context_deactivate_keyboard_events(ctx);
        }
    }
}

// AS_GetClipboard
pub(crate) unsafe extern "C" fn as_get_clipboard(output: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, ffi::sdl_get_clipboard_text());
        output
    }
}

// AS_SetClipboard
pub(crate) unsafe extern "C" fn as_set_clipboard(text: Ptr) {
    unsafe {
        ffi::sdl_set_clipboard_text(view::characters(text).first);
    }
}

// AS_StartTextInput
pub(crate) unsafe extern "C" fn as_start_text_input() {
    unsafe {
        if !ffi::player_menu_ui_allows_keyboard() {
            return;
        }
        ffi::input_start_text_input(ffi::input_instance());
    }
}

// AS_StopTextInput
pub(crate) unsafe extern "C" fn as_stop_text_input() {
    unsafe {
        if !ffi::player_menu_ui_allows_keyboard() {
            return;
        }
        ffi::input_stop_text_input(ffi::input_instance());
    }
}

// AS_GetCodeForKey
pub(crate) unsafe extern "C" fn as_get_code_for_key(name: Ptr) -> i32 {
    unsafe { ffi::string_to_sdl_scancode(name) as i32 }
}

// AS_GetLocaleStringForScancode
pub(crate) unsafe extern "C" fn as_get_locale_string_for_scancode(
    output: Ptr,
    scancode: i32,
) -> Ptr {
    unsafe {
        ffi::sdl_locale_adjusted_string_from_scancode(output, scancode as u32);
        output
    }
}

// AS_GetStringForMouseButton
pub(crate) unsafe extern "C" fn as_get_string_for_mouse_button(output: Ptr, button: i32) -> Ptr {
    unsafe {
        ffi::string_from_mouse_button(output, button);
        output
    }
}

// AS_GetStringForControllerInput
pub(crate) unsafe extern "C" fn as_get_string_for_controller_input(output: Ptr, input: i32) -> Ptr {
    unsafe {
        ffi::string_from_controller_input(output, input as u32);
        output
    }
}

// AS_GetStringForMouseString
pub(crate) unsafe extern "C" fn as_get_string_for_mouse_string(output: Ptr, text: Ptr) -> Ptr {
    unsafe {
        ffi::string_from_mouse_string(output, text);
        output
    }
}

// AS_GetMenuInputSource
pub(crate) unsafe extern "C" fn as_get_menu_input_source(input_id: i32) -> i32 {
    unsafe { ffi::input_get_menu_input_source(ffi::input_instance(), input_id) }
}

// AS_GetInputMode
pub(crate) unsafe extern "C" fn as_get_input_mode() -> u32 {
    unsafe { ffi::keyboard_get_modes(ffi::input_get_keyboard(ffi::input_instance())) }
}

// AS_IsKeyDown
pub(crate) unsafe extern "C" fn as_is_key_down(which_key: i32) -> bool {
    unsafe {
        if !ffi::player_menu_ui_allows_keyboard() {
            return false;
        }
        ffi::keyboard_is_scancode_down(
            ffi::input_get_keyboard(ffi::input_instance()),
            which_key as u32,
            KIMF_PLAYING,
        )
    }
}

// AS_GetLookXAxis
pub(crate) unsafe extern "C" fn as_get_look_x_axis(controller_id: i32) -> f32 {
    unsafe {
        let controller: Ptr = ffi::input_get_controller(ffi::input_instance(), controller_id);
        if (controller == NULL) || ffi::as_player_menu_has_focus(controller_id) {
            return 0.0f32;
        }
        let left_depth: f32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *((ffi::map_at(
                controller.add(PLAYER_INPUT_KEY_DOWN),
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"look_left"));
                }),
            ))
            .add(KEY_STATE_DEPTH))
            .cast::<f32>()
        };
        let right_depth: f32 = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *((ffi::map_at(
                controller.add(PLAYER_INPUT_KEY_DOWN),
                tmp_2.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"look_right"));
                }),
            ))
            .add(KEY_STATE_DEPTH))
            .cast::<f32>()
        };
        right_depth - left_depth
    }
}

// AS_GetLookYAxis
pub(crate) unsafe extern "C" fn as_get_look_y_axis(controller_id: i32) -> f32 {
    unsafe {
        let controller: Ptr = ffi::input_get_controller(ffi::input_instance(), controller_id);
        if (controller == NULL) || ffi::as_player_menu_has_focus(controller_id) {
            return 0.0f32;
        }
        let up_depth: f32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *((ffi::map_at(
                controller.add(PLAYER_INPUT_KEY_DOWN),
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"look_up"));
                }),
            ))
            .add(KEY_STATE_DEPTH))
            .cast::<f32>()
        };
        let down_depth: f32 = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *((ffi::map_at(
                controller.add(PLAYER_INPUT_KEY_DOWN),
                tmp_2.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"look_down"));
                }),
            ))
            .add(KEY_STATE_DEPTH))
            .cast::<f32>()
        };
        down_depth - up_depth
    }
}

// AS_SetGrabMouse
pub(crate) unsafe extern "C" fn as_set_grab_mouse(grab: bool) {
    unsafe {
        if !ffi::player_menu_ui_allows_mouse() {
            return;
        }
        let input: Ptr = ffi::input_instance();
        let engine: Ptr = ffi::engine_instance();
        if grab {
            // Character and dialogue updates also run behind menus. Only change
            // capture when the keyboard player's gameplay actually owns the pointer.
            if (ffi::input_get_grab_mouse(input) || !ffi::player_menu_ui_current().is_null())
                || !ffi::engine_gameplay_owns_mouse(engine)
            {
                return;
            }
        } else {
            if ((ffi::input_get_grab_mouse(input) && ffi::player_menu_ui_current().is_null())
                && ffi::engine_has_player_menus(engine))
                && ffi::engine_gameplay_owns_mouse(engine)
            {
                // Level scripts release when any seat has focus. A pad-only menu must
                // leave the mouse captured for the keyboard player who is still moving.
                return;
            }
        }
        ffi::input_set_grab_mouse(input, grab);
    }
}

// AS_GetDebugKeysEnabled
pub(crate) unsafe extern "C" fn as_get_debug_keys_enabled() -> bool {
    unsafe {
        *ffi::input_instance().add(INPUT_DEBUG_KEYS).cast::<bool>()
            && ((*ffi::engine_instance()
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_EDITOR_LEVEL_STATE as i32))
    }
}

// AS_EditorEnabled
pub(crate) unsafe extern "C" fn as_editor_enabled() -> bool {
    unsafe {
        (*ffi::engine_instance()
            .add(ENGINE_CURRENT_ENGINE_STATE)
            .add(ENGINE_STATE_TYPE)
            .cast::<u32>() as i32)
            == (K_ENGINE_EDITOR_LEVEL_STATE as i32)
    }
}

// AS_LoadEditorLevel
pub(crate) unsafe extern "C" fn as_load_editor_level() {
    unsafe {
        let _engine: Ptr = ffi::engine_instance();
        ffi::engine_new_level();
    }
}

// AS_GetStringDescriptionForBinding
pub(crate) unsafe extern "C" fn as_get_string_description_for_binding(
    output: Ptr,
    type_value: Ptr,
    name: Ptr,
) -> Ptr {
    unsafe {
        if ffi::std_equal(type_value, c_text(c"xbox")) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::input_get_string_description_for_binding(
                    output,
                    ffi::input_instance(),
                    tmp.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"controller"));
                    }),
                    name,
                );
                output
            }
        } else {
            ffi::input_get_string_description_for_binding(
                output,
                ffi::input_instance(),
                type_value,
                name,
            );
            output
        }
    }
}

// AS_GetRawKeyboardInputs
pub(crate) unsafe extern "C" fn as_get_raw_keyboard_inputs() -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<KeyboardPress>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let vals_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let vals = vals_storage.create(|dst| {
            (if ffi::player_menu_ui_allows_keyboard() {
                {
                    ffi::input_get_keyboard_inputs(dst, ffi::input_instance());
                }
            } else {
                ffi::init_vector(dst)
            });
        });
        ffi::c_script_array_reserve(array, view::elements::<16>(vals).len() as u32);
        {
            let range1: Ptr = vals;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<16>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<16>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let val: Ptr = view::cursor(begin1);
                    {
                        ffi::c_script_array_insert_last(array, val);
                    }
                }
                view::advance_cursor(begin1, 16);
            }
        }
        array
    }
}

// AS_GetRawMouseInputs
pub(crate) unsafe extern "C" fn as_get_raw_mouse_inputs() -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<MousePress>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let vals_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let vals = vals_storage.create(|dst| {
            (if ffi::player_menu_ui_allows_mouse() {
                {
                    ffi::input_get_mouse_inputs(dst, ffi::input_instance());
                }
            } else {
                ffi::init_vector_2(dst)
            });
        });
        ffi::c_script_array_reserve(array, view::elements::<8>(vals).len() as u32);
        {
            let range1: Ptr = vals;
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
                    let val: Ptr = view::cursor(begin1);
                    {
                        ffi::c_script_array_insert_last(array, val);
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        array
    }
}

// AS_GetRawJoystickInputs
pub(crate) unsafe extern "C" fn as_get_raw_joystick_inputs(which: i32) -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<ControllerPress>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let logical: i32 = ffi::input_local_player_index_for_input_id(ffi::input_instance(), which);
        let menu: Ptr = ffi::player_menu_ui_current();
        let vals_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let vals = vals_storage.create(|dst| {
            (if (logical >= 0i32)
                && (menu.is_null() || (*menu.add(CONTEXT_INPUT_ID).cast::<i32>() == which))
            {
                {
                    ffi::input_get_joystick_inputs(dst, ffi::input_instance(), logical);
                }
            } else {
                ffi::init_vector_3(dst)
            });
        });
        ffi::c_script_array_reserve(array, view::elements::<12>(vals).len() as u32);
        {
            let range1: Ptr = vals;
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
                    let val: Ptr = view::cursor(begin1);
                    {
                        ffi::c_script_array_insert_last(array, val);
                    }
                }
                view::advance_cursor(begin1, 12);
            }
        }
        array
    }
}

// AS_IsControllerConnected
pub(crate) unsafe extern "C" fn as_is_controller_connected() -> bool {
    unsafe {
        {
            let menu: Ptr = ffi::player_menu_ui_current();
            if !menu.is_null() {
                {
                    let range2: Ptr = ffi::input_get_open_joysticks(ffi::input_instance());
                    let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin2 = begin2_storage.create(|dst| {
                        ffi::map_begin(dst, range2);
                    });
                    let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end2 = end2_storage.create(|dst| {
                        ffi::map_end_2(dst, range2);
                    });
                    while ffi::std_different_3(begin2, end2) {
                        {
                            let entry: Ptr = ffi::rb_tree_iterator_star(begin2);
                            {
                                if *((ffi::reference_counter_get_const(entry.add(PAIR_SECOND_2)))
                                    .add(JOYSTICK_STRUCT_PLAYER_INPUT))
                                .cast::<i32>()
                                    == *menu.add(CONTEXT_INPUT_ID).cast::<i32>()
                                {
                                    return true;
                                }
                            }
                        }
                        ffi::rb_tree_iterator_next(begin2);
                    }
                }
                return false;
            }
        }
        ffi::input_is_controller_connected(ffi::input_instance())
    }
}

// AttachUIQueries
pub(crate) unsafe extern "C" fn attach_ui_queries(context: Ptr) {
    unsafe {
        ffi::as_context_register_enum(context, c_text(c"MenuInputSource"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"MenuInputSource"),
            c_text(c"MenuMouse"),
            MOUSE,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"MenuInputSource"),
            c_text(c"MenuKeyboard"),
            KEYBOARD,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"MenuInputSource"),
            c_text(c"MenuController"),
            CONTROLLER,
        );
        HostCall::Cdecl(self::as_get_menu_input_source as *const ()).function(
            context,
            c"MenuInputSource GetMenuInputSource(int input_id)",
            None,
        );
        HostCall::Cdecl(self::as_get_input_down as *const ()).function(
            context,
            c"bool GetInputDown(int controller_id, const string &in input_label)",
            None,
        );
        HostCall::Cdecl(self::as_get_input_down_filtered as *const ()).function(
            context,
            c"bool GetInputDownFiltered(int controller_id, const string &in input_label, uint filter)",
            None,
        );
        HostCall::Cdecl(self::as_get_input_pressed as *const ()).function(
            context,
            c"bool GetInputPressed(int controller_id, const string &in input_label)",
            None,
        );
        HostCall::Cdecl(self::as_get_input_pressed_filtered as *const ()).function(
            context,
            c"bool GetInputPressedFiltered(int controller_id, const string &in input_label, uint filter)",
            None,
        );
        HostCall::Cdecl(self::as_activate_keyboard_events as *const ()).function(
            context,
            c"void ActivateKeyboardEvents()",
            None,
        );
        HostCall::Cdecl(self::as_deactivate_keyboard_events as *const ()).function(
            context,
            c"void DeactivateKeyboardEvents()",
            None,
        );
        HostCall::Cdecl(self::as_get_clipboard as *const ()).function(
            context,
            c"string GetClipboard()",
            None,
        );
        HostCall::Cdecl(self::as_set_clipboard as *const ()).function(
            context,
            c"void SetClipboard(string text)",
            None,
        );
        HostCall::Cdecl(self::as_start_text_input as *const ()).function(
            context,
            c"void StartTextInput()",
            None,
        );
        HostCall::Cdecl(self::as_stop_text_input as *const ()).function(
            context,
            c"void StopTextInput()",
            None,
        );
        HostCall::Cdecl(self::as_get_look_x_axis as *const ()).function(
            context,
            c"float GetLookXAxis(int controller_id)",
            None,
        );
        HostCall::Cdecl(self::as_get_look_y_axis as *const ()).function(
            context,
            c"float GetLookYAxis(int controller_id)",
            None,
        );
        HostCall::Cdecl(self::as_get_move_x_axis as *const ()).function(
            context,
            c"float GetMoveXAxis(int controller_id)",
            None,
        );
        HostCall::Cdecl(self::as_get_move_y_axis as *const ()).function(
            context,
            c"float GetMoveYAxis(int controller_id)",
            None,
        );
        HostCall::Cdecl(self::as_set_grab_mouse as *const ()).function(
            context,
            c"void SetGrabMouse(bool)",
            None,
        );
        HostCall::Cdecl(self::as_get_debug_keys_enabled as *const ()).function(
            context,
            c"bool DebugKeysEnabled()",
            None,
        );
        HostCall::Cdecl(self::as_editor_enabled as *const ()).function(
            context,
            c"bool EditorEnabled()",
            None,
        );
        HostCall::Cdecl(self::as_load_editor_level as *const ()).function(
            context,
            c"void LoadEditorLevel()",
            None,
        );
        HostCall::Cdecl(self::as_is_key_down as *const ()).function(
            context,
            c"bool IsKeyDown(int key_code)",
            None,
        );
        HostCall::Cdecl(self::as_get_code_for_key as *const ()).function(
            context,
            c"int GetCodeForKey(string key_name)",
            None,
        );
        HostCall::Cdecl(self::as_get_string_description_for_binding as *const ()).function(
            context,
            c"string GetStringDescriptionForBinding( const string& in, const string& in )",
            None,
        );
        HostCall::Cdecl(self::as_get_locale_string_for_scancode as *const ()).function(
            context,
            c"string GetLocaleStringForScancode(int scancode)",
            None,
        );
        HostCall::Cdecl(self::as_get_string_for_mouse_button as *const ()).function(
            context,
            c"string GetStringForMouseButton(int button)",
            None,
        );
        HostCall::Cdecl(self::as_get_string_for_controller_input as *const ()).function(
            context,
            c"string GetStringForControllerInput(int input)",
            None,
        );
        HostCall::Cdecl(self::as_get_string_for_mouse_string as *const ()).function(
            context,
            c"string GetStringForMouseString(const string& text)",
            None,
        );
        ffi::as_context_register_enum(context, c_text(c"KeyboardInputModeFlag"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"KeyboardInputModeFlag"),
            c_text(c"KIMF_NO"),
            KIMF_NO as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"KeyboardInputModeFlag"),
            c_text(c"KIMF_MENU"),
            KIMF_MENU as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"KeyboardInputModeFlag"),
            c_text(c"KIMF_PLAYING"),
            KIMF_PLAYING as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"KeyboardInputModeFlag"),
            c_text(c"KIMF_LEVEL_EDITOR_GENERAL"),
            KIMF_LEVEL_EDITOR_GENERAL as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"KeyboardInputModeFlag"),
            c_text(c"KIMF_LEVEL_EDITOR_DIALOGUE_EDITOR"),
            KIMF_LEVEL_EDITOR_DIALOGUE_EDITOR as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"KeyboardInputModeFlag"),
            c_text(c"KIMF_GUI_GENERAL"),
            KIMF_GUI_GENERAL as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"KeyboardInputModeFlag"),
            c_text(c"KIMF_ANY"),
            KIMF_ANY as i32,
        );
        ffi::as_context_register_enum(context, c_text(c"SDLNumeric"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"K_ESCAPE"),
            SDLK_ESCAPE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"K_ENTER"),
            SDLK_RETURN as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"KP_ENTER"),
            SDLK_KP_ENTER as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"K_BACKSPACE"),
            SDLK_BACKSPACE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"K_TAB"),
            SDLK_TAB as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"K_0"),
            SDLK_0 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"K_1"),
            SDLK_1 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"K_2"),
            SDLK_2 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"K_3"),
            SDLK_3 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"K_4"),
            SDLK_4 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"K_5"),
            SDLK_5 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"K_6"),
            SDLK_6 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"K_7"),
            SDLK_7 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"K_8"),
            SDLK_8 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"K_9"),
            SDLK_9 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"KP_0"),
            SDLK_KP_0 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"KP_1"),
            SDLK_KP_1 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"KP_2"),
            SDLK_KP_2 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"KP_3"),
            SDLK_KP_3 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"KP_4"),
            SDLK_KP_4 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"KP_5"),
            SDLK_KP_5 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"KP_6"),
            SDLK_KP_6 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"KP_7"),
            SDLK_KP_7 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"KP_8"),
            SDLK_KP_8 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SDLNumeric"),
            c_text(c"KP_9"),
            SDLK_KP_9 as i32,
        );
        HostCall::Cdecl(self::as_get_input_mode as *const ()).function(
            context,
            c"uint GetInputMode()",
            None,
        );
        ffi::as_context_register_object_type(
            context,
            c_text(c"KeyboardPress"),
            16u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_POD as i32)) as u32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"KeyboardPress"),
            c_text(c"uint16 s_id"),
            KEYBOARD_PRESS_S_ID as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"KeyboardPress"),
            c_text(c"uint32 keycode"),
            KEYBOARD_PRESS_KEYCODE as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"KeyboardPress"),
            c_text(c"uint32 scancode"),
            KEYBOARD_PRESS_SCANCODE as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"KeyboardPress"),
            c_text(c"uint16 mod"),
            KEYBOARD_PRESS_MOD as i32,
        );
        ffi::as_context_register_global_property(
            context,
            c_text(c"float last_keyboard_event_time"),
            ffi::input_instance().add(INPUT_LAST_KEYBOARD_EVENT_TIME),
        );
        ffi::as_context_register_global_property(
            context,
            c_text(c"float last_mouse_event_time"),
            ffi::input_instance().add(INPUT_LAST_MOUSE_EVENT_TIME),
        );
        ffi::as_context_register_global_property(
            context,
            c_text(c"float last_controller_event_time"),
            ffi::input_instance().add(INPUT_LAST_CONTROLLER_EVENT_TIME),
        );
        HostCall::Cdecl(self::as_get_raw_keyboard_inputs as *const ()).function(
            context,
            c"array<KeyboardPress>@ GetRawKeyboardInputs()",
            None,
        );
        ffi::as_context_register_enum(context, c_text(c"MouseButton"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"MouseButton"),
            c_text(c"LEFT"),
            LEFT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"MouseButton"),
            c_text(c"MIDDLE"),
            MIDDLE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"MouseButton"),
            c_text(c"RIGHT"),
            RIGHT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"MouseButton"),
            c_text(c"FOURTH"),
            FOURTH as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"MouseButton"),
            c_text(c"FIFTH"),
            FIFTH as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"MouseButton"),
            c_text(c"SIXTH"),
            SIXTH as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"MouseButton"),
            c_text(c"SEVENTH"),
            SEVENTH as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"MouseButton"),
            c_text(c"EIGHT"),
            EIGHT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"MouseButton"),
            c_text(c"NINTH"),
            NINTH as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"MouseButton"),
            c_text(c"TENTH"),
            TENTH as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"MouseButton"),
            c_text(c"TWELFTH"),
            TWELFTH as i32,
        );
        ffi::as_context_register_object_type(
            context,
            c_text(c"MousePress"),
            8u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_POD as i32)) as u32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"MousePress"),
            c_text(c"uint16 s_id"),
            MOUSE_PRESS_S_ID as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"MousePress"),
            c_text(c"MouseButton button"),
            MOUSE_PRESS_BUTTON as i32,
        );
        HostCall::Cdecl(self::as_get_raw_mouse_inputs as *const ()).function(
            context,
            c"array<MousePress>@ GetRawMouseInputs()",
            None,
        );
        ffi::as_context_register_enum(context, c_text(c"ControllerInput"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"A"),
            A as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"B"),
            B as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"X"),
            X as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"Y"),
            Y as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"D_UP"),
            D_UP as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"D_RIGHT"),
            D_RIGHT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"D_DOWN"),
            D_DOWN as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"D_LEFT"),
            D_LEFT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"START"),
            START as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"BACK"),
            BACK as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"GUIDE"),
            GUIDE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"L_STICK_PRESSED"),
            L_STICK_PRESSED as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"R_STICK_PRESSED"),
            R_STICK_PRESSED as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"LB"),
            LB as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"RB"),
            RB as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"L_STICK_XN"),
            L_STICK_XN as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"L_STICK_XP"),
            L_STICK_XP as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"L_STICK_YN"),
            L_STICK_YN as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"L_STICK_YP"),
            L_STICK_YP as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"R_STICK_XN"),
            R_STICK_XN as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"R_STICK_XP"),
            R_STICK_XP as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"R_STICK_YN"),
            R_STICK_YN as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"R_STICK_YP"),
            R_STICK_YP as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"L_TRIGGER"),
            L_TRIGGER as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ControllerInput"),
            c_text(c"R_TRIGGER"),
            R_TRIGGER as i32,
        );
        ffi::as_context_register_object_type(
            context,
            c_text(c"ControllerPress"),
            12u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_POD as i32)) as u32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"ControllerPress"),
            c_text(c"uint32 s_id"),
            JOYSTICK_PRESS_S_ID as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"ControllerPress"),
            c_text(c"ControllerInput input"),
            JOYSTICK_PRESS_INPUT as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"ControllerPress"),
            c_text(c"float depth"),
            JOYSTICK_PRESS_DEPTH as i32,
        );
        HostCall::Cdecl(self::as_get_raw_joystick_inputs as *const ()).function(
            context,
            c"array<ControllerPress>@ GetRawControllerInputs(int which)",
            None,
        );
        HostCall::Cdecl(self::as_is_controller_connected as *const ()).function(
            context,
            c"bool IsControllerConnected()",
            None,
        );
    }
}

// ASDisplayError
pub(crate) unsafe extern "C" fn as_display_error(title: Ptr, contents: Ptr) {
    unsafe {
        ffi::display_error(
            view::characters(title).first,
            view::characters(contents).first,
            OK,
        );
    }
}

// AttachError
pub(crate) unsafe extern "C" fn attach_error(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::as_display_error as *const ()).function(
            context,
            c"void DisplayError(const string &in title, const string &in contents)",
            None,
        );
    }
}

// as_min
pub(crate) unsafe extern "C" fn as_min(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

// as_max
pub(crate) unsafe extern "C" fn as_max(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

// as_min_int
pub(crate) unsafe extern "C" fn as_min_int(a: i32, b: i32) -> i32 {
    if a < b { a } else { b }
}

// as_max_int
pub(crate) unsafe extern "C" fn as_max_int(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

// fpFromIEEE

// As AngelScript doesn't allow bitwise manipulation of float types we'll provide a couple of
// functions for converting float values to IEEE 754 formatted values etc. This also allow us to
// provide a platform agnostic representation to the script so the scripts don't have to worry
// about whether the CPU uses IEEE 754 floats or some other representation
pub(crate) unsafe extern "C" fn fp_from_ieee(mut raw_value: u32) -> f32 {
    unsafe {
        // TODO: Identify CPU family to provide proper conversion
        // if the CPU doesn't natively use IEEE style floats
        *((&raw mut raw_value).cast::<u8>()).cast::<f32>()
    }
}

// fpToIEEE
pub(crate) unsafe extern "C" fn fp_to_ieee(mut fp: f32) -> u32 {
    unsafe { *((&raw mut fp).cast::<u8>()).cast::<u32>() }
}

// fpFromIEEE
pub(crate) unsafe extern "C" fn fp_from_ieee_2(mut raw_value: u64) -> f64 {
    unsafe { *((&raw mut raw_value).cast::<u8>()).cast::<f64>() }
}

// fpToIEEE
pub(crate) unsafe extern "C" fn fp_to_ieee_2(mut fp: f64) -> u64 {
    unsafe { *((&raw mut fp).cast::<u8>()).cast::<u64>() }
}

// AttachMathFuncs
pub(crate) unsafe extern "C" fn attach_math_funcs(context: Ptr) {
    unsafe {
        ffi::as_context_register_global_property(
            context,
            c_text(c"uint UINT32MAX"),
            ffi::global_uint32max(),
        );
        // Conversion between floating point and IEEE bits representations
        HostCall::Cdecl(self::fp_from_ieee as *const ()).function(
            context,
            c"float fpFromIEEE(uint)",
            None,
        );
        HostCall::Cdecl(self::fp_to_ieee as *const ()).function(
            context,
            c"uint fpToIEEE(float)",
            None,
        );
        HostCall::Cdecl(self::fp_from_ieee_2 as *const ()).function(
            context,
            c"double fpFromIEEE(uint64)",
            None,
        );
        HostCall::Cdecl(self::fp_to_ieee_2 as *const ()).function(
            context,
            c"uint64 fpToIEEE(double)",
            None,
        );
        HostCall::Cdecl(self::as_min as *const ()).function(
            context,
            c"float min(float,float)",
            None,
        );
        HostCall::Cdecl(self::as_max as *const ()).function(
            context,
            c"float max(float,float)",
            None,
        );
        HostCall::Cdecl(self::as_min_int as *const ()).function(context, c"int min(int,int)", None);
        HostCall::Cdecl(self::as_max_int as *const ()).function(context, c"int max(int,int)", None);
        HostCall::Cdecl(crate::math::values::mix as *const ()).function(
            context,
            c"float mix(float a,float b,float amount)",
            None,
        );
        HostCall::Cdecl(crate::precision::cosf as *const ()).function(
            context,
            c"float cos(float)",
            None,
        );
        HostCall::Cdecl(crate::precision::sinf as *const ()).function(
            context,
            c"float sin(float)",
            None,
        );
        HostCall::Cdecl(crate::precision::tanf as *const ()).function(
            context,
            c"float tan(float)",
            None,
        );
        HostCall::Cdecl(crate::precision::acosf as *const ()).function(
            context,
            c"float acos(float)",
            None,
        );
        HostCall::Cdecl(crate::precision::asinf as *const ()).function(
            context,
            c"float asin(float)",
            None,
        );
        HostCall::Cdecl(crate::precision::atanf as *const ()).function(
            context,
            c"float atan(float)",
            None,
        );
        HostCall::Cdecl(crate::precision::atan2f as *const ()).function(
            context,
            c"float atan2(float,float)",
            None,
        );
        HostCall::Cdecl(crate::precision::logf as *const ()).function(
            context,
            c"float log(float)",
            None,
        );
        HostCall::Cdecl(crate::precision::log10f as *const ()).function(
            context,
            c"float log10(float)",
            None,
        );
        HostCall::Cdecl(crate::precision::powf as *const ()).function(
            context,
            c"float pow(float val, float exponent)",
            None,
        );
        HostCall::Cdecl(crate::math::script::sqrtf as *const ()).function(
            context,
            c"float sqrt(float)",
            None,
        );
        HostCall::Cdecl(crate::random::script_rand as *const ()).function(
            context,
            c"int rand()",
            None,
        );
        HostCall::Cdecl(crate::random::script_range as *const ()).function(
            context,
            c"float RangedRandomFloat(float min, float max)",
            None,
        );
        HostCall::Cdecl(crate::math::script::ceilf as *const ()).function(
            context,
            c"float ceil(float)",
            None,
        );
        HostCall::Cdecl(crate::math::script::fabsf as *const ()).function(
            context,
            c"float abs(float)",
            None,
        );
        HostCall::Cdecl(crate::math::script::floorf as *const ()).function(
            context,
            c"float floor(float)",
            None,
        );
    }
}

// quaternionDefaultConstructor
pub(crate) unsafe extern "C" fn quaternion_default_constructor(self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_quaternion(placement);
            placement
        };
    }
}

// quaternionCopyConstructor
pub(crate) unsafe extern "C" fn quaternion_copy_constructor(other: Ptr, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_quaternion_2(placement, other);
            placement
        };
    }
}

// quaternionInitConstructor
pub(crate) unsafe extern "C" fn quaternion_init_constructor(
    x: f32,
    y: f32,
    z: f32,
    w: f32,
    self_value: Ptr,
) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_quaternion_3(placement, x, y, z, w);
            placement
        };
    }
}

// quaternionInitConstructor2
pub(crate) unsafe extern "C" fn quaternion_init_constructor2(
    mut vec: view::Components<4>,
    self_value: Ptr,
) {
    let vec: Ptr = std::ptr::from_mut(&mut vec).cast();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            {
                let placement = self_value;
                ffi::init_quaternion_4(
                    placement,
                    tmp.create(|dst| {
                        copy_bytes(vec, dst, 16);
                    }),
                );
                placement
            };
        }
    }
}

// ASMult_Generic
pub(crate) unsafe extern "C" fn as_mult_generic(gen_value: Ptr) {
    unsafe {
        let a: Ptr = ffi::as_i_script_generic_get_arg_object(gen_value, 0i32 as u32);
        let b: Ptr = ffi::as_i_script_generic_get_arg_object(gen_value, 1i32 as u32);
        let prod_storage = std::pin::pin!(Storage::<12>::new(None));
        let prod = prod_storage.create(|dst| {
            copy_bytes(b, dst, 12);
        });
        ffi::quaternion_multiply_vector(a, prod);
        ffi::as_i_script_generic_set_return_object(gen_value, prod);
    }
}

// quatquatmult
pub(crate) unsafe extern "C" fn quatquatmult(output: Ptr, a: Ptr, b: Ptr) -> Ptr {
    unsafe {
        ffi::star(output, a, b);
        output
    }
}

// quatvecmult
pub(crate) unsafe extern "C" fn quatvecmult(a: Ptr, b: Ptr) -> view::Components<3> {
    unsafe {
        let prod_storage = std::pin::pin!(Storage::<12>::new(None));
        let prod = prod_storage.create(|dst| {
            copy_bytes(b, dst, 12);
        });
        ffi::quaternion_multiply_vector(a, prod);
        view::Components::load(prod)
    }
}

// quatdestructor
pub(crate) unsafe extern "C" fn quatdestructor(_: Ptr) {}

// quatassign
pub(crate) unsafe extern "C" fn quatassign(self_value: Ptr, other: Ptr) -> Ptr {
    unsafe { ffi::quaternion_assign(self_value, other) }
}

// ASQuatMix
pub(crate) unsafe extern "C" fn as_quat_mix(output: Ptr, a: Ptr, b: Ptr, alpha: f32) -> Ptr {
    unsafe {
        ffi::mix(output, a, b, alpha);
        output
    }
}

// AttachQuaternionFuncs
pub(crate) unsafe extern "C" fn attach_quaternion_funcs(context: Ptr) {
    unsafe {
        // Register the type
        ffi::as_context_register_object_type(
            context,
            c_text(c"quaternion"),
            16u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_APP_CLASS_CDAK as i32)) as u32,
        );
        // Register the object properties
        ffi::as_context_register_object_property(
            context,
            c_text(c"quaternion"),
            c_text(c"float x"),
            QUATERNION_ENTRIES as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"quaternion"),
            c_text(c"float y"),
            (QUATERNION_ENTRIES + 4) as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"quaternion"),
            c_text(c"float z"),
            (QUATERNION_ENTRIES + 8) as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"quaternion"),
            c_text(c"float w"),
            (QUATERNION_ENTRIES + 12) as i32,
        );
        // Register the constructors
        HostCall::ObjectLast(self::quaternion_default_constructor as *const ()).behaviour(
            context,
            c"quaternion",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::quaternion_copy_constructor as *const ()).behaviour(
            context,
            c"quaternion",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const quaternion &in)",
            None,
        );
        HostCall::ObjectLast(self::quaternion_init_constructor as *const ()).behaviour(
            context,
            c"quaternion",
            AS_BEHAVE_CONSTRUCT,
            c"void f(float, float, float, float)",
            None,
        );
        HostCall::ObjectLast(self::quaternion_init_constructor2 as *const ()).behaviour(
            context,
            c"quaternion",
            AS_BEHAVE_CONSTRUCT,
            c"void f(vec4)",
            Some(c"Axis-angle (axis.x, axis.y, axis.z, angle_radians)"),
        );
        HostCall::ObjectLast(self::quatdestructor as *const ()).behaviour(
            context,
            c"quaternion",
            AS_BEHAVE_DESTRUCT,
            c"void f()",
            None,
        );
        // Register the operator overloads
        HostCall::ObjectFirst(self::quatassign as *const ()).method(
            context,
            c"quaternion",
            c"quaternion &opAssign(const quaternion &in)",
            None,
        );
        HostCall::Method(crate::math::quaternions::quaternion_add_assign as *const ()).method(
            context,
            c"quaternion",
            c"quaternion &opAddAssign(const quaternion &in)",
            None,
        );
        HostCall::ObjectFirst(crate::math::quaternions::equal as *const ()).method(
            context,
            c"quaternion",
            c"bool opEquals(const quaternion &in) const",
            None,
        );
        HostCall::ObjectFirst(crate::math::quaternions::add as *const ()).method(
            context,
            c"quaternion",
            c"quaternion opAdd(const quaternion &in) const",
            None,
        );
        HostCall::ObjectFirst(self::quatquatmult as *const ()).method(
            context,
            c"quaternion",
            c"quaternion opMul(const quaternion &in) const",
            None,
        );
        HostCall::ObjectFirst(self::quatvecmult as *const ()).method(
            context,
            c"quaternion",
            c"vec3 opMul(const vec3 &in) const",
            None,
        );
        ffi::as_context_docs_close_brace(context);
        // Register the object methods
        HostCall::Generic(self::as_mult_generic as *const ()).function(
            context,
            c"vec3 Mult(quaternion, vec3)",
            Some(c"Applies a quaternion rotation to a vector"),
        );
        HostCall::Cdecl(self::as_quat_mix as *const ()).function(
            context,
            c"quaternion mix(const quaternion &in a, const quaternion &in b, float alpha)",
            None,
        );
        HostCall::Cdecl(crate::math::quaternions::invert_by_val as *const ()).function(
            context,
            c"quaternion invert(quaternion quat)",
            None,
        );
        HostCall::Cdecl(crate::host_callbacks::rotation_between as *const ()).function(
            context,
            c"void GetRotationBetweenVectors(const vec3 &in start, const vec3 &in end, quaternion &out rotation)",
            None,
        );
    }
}

// ASSetSunPosition
pub(crate) unsafe extern "C" fn as_set_sun_position(mut pos: view::Components<3>) {
    let pos: Ptr = std::ptr::from_mut(&mut pos).cast();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::normalize(dst, pos);
            }))
            .store(
                ((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_PRIMARY_LIGHT))
                    .add(SCENE_LIGHT_POS),
            );
        }
        view::Components::<3>::load(
            ((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_PRIMARY_LIGHT))
                .add(SCENE_LIGHT_POS),
        )
        .store(
            (*(view::elements::<8>(
                ((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_FLARES))
                    .add(FLARES_FLARES),
            )
            .get(0i32 as u64))
            .cast::<Ptr>())
            .add(FLARE_POSITION),
        );
    }
}

// ASSetSunColor
pub(crate) unsafe extern "C" fn as_set_sun_color(mut color: view::Components<3>) {
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    unsafe {
        view::Components::<3>::load(color).store(
            ((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_PRIMARY_LIGHT))
                .add(SCENE_LIGHT_COLOR),
        );
        view::Components::<3>::load(color).store(
            (*(view::elements::<8>(
                ((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_FLARES))
                    .add(FLARES_FLARES),
            )
            .get(0i32 as u64))
            .cast::<Ptr>())
            .add(FLARE_COLOR),
        );
    }
}

// ASSetSunAmbient
pub(crate) unsafe extern "C" fn as_set_sun_ambient(ambient: f32) {
    unsafe {
        *(((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_PRIMARY_LIGHT))
            .add(SCENE_LIGHT_INTENSITY))
        .cast::<f32>() = ambient;
    }
}

// ASGetSunPosition
pub(crate) unsafe extern "C" fn as_get_sun_position() -> view::Components<3> {
    unsafe {
        view::Components::load(
            ((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_PRIMARY_LIGHT))
                .add(SCENE_LIGHT_POS),
        )
    }
}

// ASGetSunColor
pub(crate) unsafe extern "C" fn as_get_sun_color() -> view::Components<3> {
    unsafe {
        view::Components::load(
            ((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_PRIMARY_LIGHT))
                .add(SCENE_LIGHT_COLOR),
        )
    }
}

// ASGetSunAmbient
pub(crate) unsafe extern "C" fn as_get_sun_ambient() -> f32 {
    unsafe {
        *(((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_PRIMARY_LIGHT))
            .add(SCENE_LIGHT_INTENSITY))
        .cast::<f32>()
    }
}

// ASSetSkyTint
pub(crate) unsafe extern "C" fn as_set_sky_tint(mut color: view::Components<3>) {
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    unsafe {
        view::Components::<3>::load(color).store(
            (*((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_SKY)).cast::<Ptr>())
                .add(SKY_SKY_TINT),
        );
    }
}

// ASGetSkyTint
pub(crate) unsafe extern "C" fn as_get_sky_tint() -> view::Components<3> {
    unsafe {
        view::Components::load(
            (*((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_SKY)).cast::<Ptr>())
                .add(SKY_SKY_TINT),
        )
    }
}

// ASGetBaseSkyTint
pub(crate) unsafe extern "C" fn as_get_base_sky_tint() -> view::Components<3> {
    unsafe {
        view::Components::load(
            (*((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_SKY)).cast::<Ptr>())
                .add(SKY_SKY_BASE_TINT),
        )
    }
}

// ASSetFlareDiffuse
pub(crate) unsafe extern "C" fn as_set_flare_diffuse(diffuse: f32) {
    unsafe {
        *((*(view::elements::<8>(
            ((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_FLARES))
                .add(FLARES_FLARES),
        )
        .get(0i32 as u64))
        .cast::<Ptr>())
        .add(FLARE_DIFFUSE))
        .cast::<f32>() = diffuse;
    }
}

// ASSetHDRWhitePoint
pub(crate) unsafe extern "C" fn as_set_hdr_white_point(val: f32) {
    unsafe {
        *ffi::graphics_instance()
            .add(GRAPHICS_HDR_WHITE_POINT)
            .cast::<f32>() = val;
    }
}

// ASSetHDRBlackPoint
pub(crate) unsafe extern "C" fn as_set_hdr_black_point(val: f32) {
    unsafe {
        *ffi::graphics_instance()
            .add(GRAPHICS_HDR_BLACK_POINT)
            .cast::<f32>() = val;
    }
}

// ASSetHDRBloomMult
pub(crate) unsafe extern "C" fn as_set_hdr_bloom_mult(val: f32) {
    unsafe {
        *ffi::graphics_instance()
            .add(GRAPHICS_HDR_BLOOM_MULT)
            .cast::<f32>() = val;
    }
}

// ASGetHDRWhitePoint
pub(crate) unsafe extern "C" fn as_get_hdr_white_point() -> f32 {
    unsafe {
        *ffi::graphics_instance()
            .add(GRAPHICS_HDR_WHITE_POINT)
            .cast::<f32>()
    }
}

// ASGetHDRBlackPoint
pub(crate) unsafe extern "C" fn as_get_hdr_black_point() -> f32 {
    unsafe {
        *ffi::graphics_instance()
            .add(GRAPHICS_HDR_BLACK_POINT)
            .cast::<f32>()
    }
}

// ASGetHDRBloomMult
pub(crate) unsafe extern "C" fn as_get_hdr_bloom_mult() -> f32 {
    unsafe {
        *ffi::graphics_instance()
            .add(GRAPHICS_HDR_BLOOM_MULT)
            .cast::<f32>()
    }
}

// AttachSky
pub(crate) unsafe extern "C" fn attach_sky(context: Ptr) {
    unsafe {
        // Register the object methods
        HostCall::Cdecl(self::as_set_sun_position as *const ()).function(
            context,
            c"void SetSunPosition(vec3)",
            None,
        );
        HostCall::Cdecl(self::as_set_sun_color as *const ()).function(
            context,
            c"void SetSunColor(vec3)",
            None,
        );
        HostCall::Cdecl(self::as_set_sun_ambient as *const ()).function(
            context,
            c"void SetSunAmbient(float)",
            None,
        );
        HostCall::Cdecl(self::as_get_sun_position as *const ()).function(
            context,
            c"vec3 GetSunPosition()",
            None,
        );
        HostCall::Cdecl(self::as_get_sun_color as *const ()).function(
            context,
            c"vec3 GetSunColor()",
            None,
        );
        HostCall::Cdecl(self::as_get_sun_ambient as *const ()).function(
            context,
            c"float GetSunAmbient()",
            None,
        );
        HostCall::Cdecl(self::as_set_flare_diffuse as *const ()).function(
            context,
            c"void SetFlareDiffuse(float)",
            None,
        );
        HostCall::Cdecl(self::as_set_sky_tint as *const ()).function(
            context,
            c"void SetSkyTint(vec3)",
            None,
        );
        HostCall::Cdecl(self::as_get_sky_tint as *const ()).function(
            context,
            c"vec3 GetSkyTint()",
            None,
        );
        HostCall::Cdecl(self::as_get_base_sky_tint as *const ()).function(
            context,
            c"vec3 GetBaseSkyTint()",
            None,
        );
        HostCall::Cdecl(self::as_set_hdr_white_point as *const ()).function(
            context,
            c"void SetHDRWhitePoint(float)",
            None,
        );
        HostCall::Cdecl(self::as_set_hdr_black_point as *const ()).function(
            context,
            c"void SetHDRBlackPoint(float)",
            None,
        );
        HostCall::Cdecl(self::as_set_hdr_bloom_mult as *const ()).function(
            context,
            c"void SetHDRBloomMult(float)",
            None,
        );
        HostCall::Cdecl(self::as_get_hdr_white_point as *const ()).function(
            context,
            c"float GetHDRWhitePoint(void)",
            None,
        );
        HostCall::Cdecl(self::as_get_hdr_black_point as *const ()).function(
            context,
            c"float GetHDRBlackPoint(void)",
            None,
        );
        HostCall::Cdecl(self::as_get_hdr_bloom_mult as *const ()).function(
            context,
            c"float GetHDRBloomMult(void)",
            None,
        );
    }
}

// ASLoadFile
pub(crate) unsafe extern "C" fn as_load_file(path: Ptr) -> bool {
    unsafe {
        let file_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_disk_file_descriptor)));
        let file = file_storage.create(|dst| {
            ffi::init_disk_file_descriptor(dst);
        });
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        if 1i32.wrapping_neg()
            == ffi::find_file_path(
                view::characters(path).first,
                abs_path,
                2048i32,
                ((((K_MOD_PATHS as i32) | (K_DATA_PATHS as i32)) | (K_ABS_PATH as i32))
                    | (K_WRITE_DIR as i32))
                    | (K_MOD_WRITE_DIRS as i32),
            )
        {
            let k_buf_size: i32 = 512i32;
            let err_storage = std::pin::pin!(Storage::<512>::new(None));
            let err = err_storage.zeroed();
            ffi::format_string(
                err,
                k_buf_size,
                c_text(c"Could not find file: %s"),
                view::characters(path).first,
            );
            ffi::display_error_2(c_text(c"Error"), err);
            return false;
        }
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::disk_file_descriptor_open(
                file,
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, abs_path);
                }),
                tmp_2.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"r"));
                }),
            ))
        } {
            let k_buf_size_2: i32 = 512i32;
            let err_2_storage = std::pin::pin!(Storage::<512>::new(None));
            let err_2 = err_2_storage.zeroed();
            ffi::format_string_2(
                err_2,
                k_buf_size_2,
                c_text(c"Could not open file: %s"),
                abs_path,
            );
            ffi::display_error_2(c_text(c"Error"), err_2);
            return false;
        }
        let file_size: i32 = ffi::disk_file_descriptor_get_size(file);
        ffi::vector_resize(ffi::global_file_buf(), file_size as u64);
        let bytes_read: i32 = ffi::disk_file_descriptor_read_bytes_partial(
            file,
            view::elements::<1>(ffi::global_file_buf()).get(0i32 as u64),
            file_size,
        );
        ffi::vector_resize(ffi::global_file_buf(), bytes_read.wrapping_add(1i32) as u64);
        *(view::elements::<1>(ffi::global_file_buf()).back()).cast::<i8>() = 0i8;
        ffi::disk_file_descriptor_close(file);
        *ffi::global_file_index().cast::<i32>() = 0i32;
        true
    }
}

// ASGetFileLine
pub(crate) unsafe extern "C" fn as_get_file_line(output: Ptr) -> Ptr {
    unsafe {
        let ret_storage_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let ret = ret_storage_2.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        let str_max: i32 = view::elements::<1>(ffi::global_file_buf()).len() as i32;
        if (*ffi::global_file_index().cast::<i32>() == str_max)
            || ((*(view::elements::<1>(ffi::global_file_buf())
                .get(*ffi::global_file_index().cast::<i32>() as u64))
            .cast::<i8>() as i32)
                == (0i8 as i32))
        {
            ffi::init_basic_string_2(output, c_text(c"end"));
            return output;
        }
        let mut str_end: i32 = *ffi::global_file_index().cast::<i32>();
        {
            let mut i: i32 = *ffi::global_file_index().cast::<i32>();
            'cycle_1: while i < str_max {
                {
                    str_end = i;
                    if (((*(view::elements::<1>(ffi::global_file_buf()).get(i as u64)).cast::<i8>()
                        as i32)
                        == (10i8 as i32))
                        || ((*(view::elements::<1>(ffi::global_file_buf()).get(i as u64))
                            .cast::<i8>() as i32)
                            == (13i8 as i32)))
                        || ((*(view::elements::<1>(ffi::global_file_buf()).get(i as u64))
                            .cast::<i8>() as i32)
                            == (0i8 as i32))
                    {
                        break 'cycle_1;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::basic_string_resize(
            ret,
            str_end.wrapping_sub(*ffi::global_file_index().cast::<i32>()) as u64,
        );
        {
            let mut i_2: i32 = *ffi::global_file_index().cast::<i32>();
            while i_2 < str_end {
                {
                    *(view::characters(ret)
                        .get(i_2.wrapping_sub(*ffi::global_file_index().cast::<i32>()) as u64))
                    .cast::<i8>() =
                        *(view::elements::<1>(ffi::global_file_buf()).get(i_2 as u64)).cast::<i8>();
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        *ffi::global_file_index().cast::<i32>() = str_end.wrapping_add(1i32);
        ffi::init_basic_string_4(output, ret);
        output
    }
}

// ASStartWriteFile
pub(crate) unsafe extern "C" fn as_start_write_file() {
    unsafe {
        ffi::vector_clear(ffi::global_file_buf());
    }
}

// ASAddFileString
pub(crate) unsafe extern "C" fn as_add_file_string(str_value: Ptr) {
    unsafe {
        let mut index: i32 = view::elements::<1>(ffi::global_file_buf()).len() as i32;
        let str_len: i32 = view::characters(str_value).len() as i32;
        ffi::vector_resize(ffi::global_file_buf(), index.wrapping_add(str_len) as u64);
        {
            let mut i: i32 = 0i32;
            while i < str_len {
                {
                    *(view::elements::<1>(ffi::global_file_buf()).get(index as u64)).cast::<i8>() =
                        *(view::characters(str_value).get(i as u64)).cast::<i8>();
                    index = index.wrapping_add(1i32);
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// ASWriteFile
pub(crate) unsafe extern "C" fn as_write_file(path: Ptr) -> bool {
    unsafe {
        let file_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_disk_file_descriptor)));
        let file = file_storage.create(|dst| {
            ffi::init_disk_file_descriptor(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::disk_file_descriptor_open(
                file,
                path,
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"w"));
                }),
            ))
        } {
            return false;
        }
        ffi::disk_file_descriptor_write_bytes(
            file,
            view::elements::<1>(ffi::global_file_buf()).get(0i32 as u64),
            view::elements::<1>(ffi::global_file_buf()).len() as i32,
        );
        ffi::disk_file_descriptor_close(file);
        true
    }
}

// ASWriteFileKeepBackup
pub(crate) unsafe extern "C" fn as_write_file_keep_backup(path: Ptr) -> bool {
    unsafe {
        let file_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_disk_file_descriptor)));
        let file = file_storage.create(|dst| {
            ffi::init_disk_file_descriptor(dst);
        });
        ffi::create_backup(view::characters(path).first);
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::disk_file_descriptor_open(
                file,
                path,
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"w"));
                }),
            ))
        } {
            return false;
        }
        ffi::disk_file_descriptor_write_bytes(
            file,
            view::elements::<1>(ffi::global_file_buf()).get(0i32 as u64),
            view::elements::<1>(ffi::global_file_buf()).len() as i32,
        );
        ffi::disk_file_descriptor_close(file);
        true
    }
}

// ASWriteFileToWriteDir
pub(crate) unsafe extern "C" fn as_write_file_to_write_dir(path: Ptr) -> bool {
    unsafe {
        let file_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_disk_file_descriptor)));
        let file = file_storage.create(|dst| {
            ffi::init_disk_file_descriptor(dst);
        });
        let full_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let full_path = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            full_path_storage.create(|dst| {
                ffi::std_add_2(
                    dst,
                    tmp_3.create(|dst| {
                        ffi::std_add(
                            dst,
                            tmp_2.create(|dst| {
                                ffi::init_basic_string_2(
                                    dst,
                                    view::characters(tmp.create(|dst| {
                                        ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                                    }))
                                    .first,
                                );
                            }),
                            c_text(c"/"),
                        );
                    }),
                    path,
                );
            })
        };
        ffi::create_parent_dirs(full_path);
        if {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::disk_file_descriptor_open(
                file,
                full_path,
                tmp_4.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"w"));
                }),
            ))
        } {
            return false;
        }
        ffi::disk_file_descriptor_write_bytes(
            file,
            view::elements::<1>(ffi::global_file_buf()).get(0i32 as u64),
            view::elements::<1>(ffi::global_file_buf()).len() as i32,
        );
        ffi::disk_file_descriptor_close(file);
        true
    }
}

// ASGetLocalizedDialoguePath
pub(crate) unsafe extern "C" fn as_get_localized_dialogue_path(output: Ptr, path: Ptr) -> Ptr {
    unsafe {
        let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let locale: Ptr = tmp_2.create(|dst| {
            ffi::string_variant_str(
                dst,
                crate::internal::config::lookup::global_value("language"),
            );
        });
        let buffer_storage = std::pin::pin!(Storage::<2048>::new(None));
        let buffer = buffer_storage.zeroed();
        ffi::strcpy(buffer, view::characters(path).first);
        ffi::application_path_separators(buffer);
        if ffi::memcmp(
            buffer,
            c_text(c"Data/Dialogues/"),
            ffi::strlen(c_text(c"Data/Dialogues/")),
        ) == 0i32
        {
            ffi::format_string_3(
                buffer,
                2048i32,
                c_text(c"Data/DialoguesLocalized/%s/%s"),
                view::characters(locale).first,
                (view::characters(path).first)
                    .wrapping_offset(ffi::strlen(c_text(c"Data/Dialogues/")) as isize),
            );
        }
        let found_path_storage = std::pin::pin!(Storage::<4108>::new(None));
        let found_path = found_path_storage.create(|dst| {
            ffi::find_file_path_2(dst, buffer, K_ANY_PATH as i32, false);
        });
        if ffi::path_is_valid(found_path) {
            ffi::init_basic_string_2(output, ffi::path_get_full_path(found_path));
            output
        } else {
            ffi::format_string(
                buffer,
                2048i32,
                c_text(c"Data/DialoguesLocalized/en_us/%s"),
                (view::characters(path).first)
                    .wrapping_offset(ffi::strlen(c_text(c"Data/Dialogues/")) as isize),
            );
            {
                let tmp_3 = std::pin::pin!(Storage::<4108>::new(None));
                ffi::path_assign(
                    found_path,
                    tmp_3.create(|dst| {
                        ffi::find_file_path_2(dst, buffer, K_ANY_PATH as i32, false);
                    }),
                );
            }
            if ffi::path_is_valid(found_path) {
                ffi::init_basic_string_2(output, ffi::path_get_full_path(found_path));
                return output;
            }
            ffi::init_basic_string(output, path);
            output
        }
    }
}

// AttachSimpleFile
pub(crate) unsafe extern "C" fn attach_simple_file(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::as_load_file as *const ()).function(
            context,
            c"bool LoadFile(const string &in)",
            None,
        );
        HostCall::Cdecl(self::as_get_file_line as *const ()).function(
            context,
            c"string GetFileLine()",
            None,
        );
        HostCall::Cdecl(self::as_start_write_file as *const ()).function(
            context,
            c"void StartWriteFile()",
            None,
        );
        HostCall::Cdecl(self::as_add_file_string as *const ()).function(
            context,
            c"void AddFileString(const string &in)",
            None,
        );
        HostCall::Cdecl(self::as_write_file as *const ()).function(
            context,
            c"bool WriteFile(const string &in)",
            None,
        );
        HostCall::Cdecl(self::as_write_file_keep_backup as *const ()).function(
            context,
            c"bool WriteFileKeepBackup(const string &in)",
            None,
        );
        HostCall::Cdecl(self::as_write_file_to_write_dir as *const ()).function(
            context,
            c"bool WriteFileToWriteDir(const string &in)",
            None,
        );
        HostCall::Cdecl(self::as_get_localized_dialogue_path as *const ()).function(
            context,
            c"string GetLocalizedDialoguePath(const string &in)",
            None,
        );
    }
}

// BoneTransformDefaultConstructor
pub(crate) unsafe extern "C" fn bone_transform_default_constructor(self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_bone_transform(placement);
            placement
        };
    }
}

// BoneTransformCopyConstructor
pub(crate) unsafe extern "C" fn bone_transform_copy_constructor(self_value: Ptr, other: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_bone_transform_2(placement, other);
            placement
        };
    }
}

// BoneTransformCopyConstructor2
pub(crate) unsafe extern "C" fn bone_transform_copy_constructor2(self_value: Ptr, other: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_bone_transform_3(placement, other);
            placement
        };
    }
}

// BoneTransformOpMult
pub(crate) unsafe extern "C" fn bone_transform_op_mult(
    output: Ptr,
    self_value: Ptr,
    other: Ptr,
) -> Ptr {
    unsafe {
        ffi::star_2(output, self_value, other);
        output
    }
}

// BoneTransformOpEquals
pub(crate) unsafe extern "C" fn bone_transform_op_equals(self_value: Ptr, other: Ptr) -> bool {
    unsafe { ffi::equal(self_value, other) }
}

// BoneTransformOpMultQuat
pub(crate) unsafe extern "C" fn bone_transform_op_mult_quat(
    output: Ptr,
    self_value: Ptr,
    other: Ptr,
) -> Ptr {
    unsafe {
        ffi::star_3(output, self_value, other);
        output
    }
}

// BoneTransformOpMult2
pub(crate) unsafe extern "C" fn bone_transform_op_mult2(
    self_value: Ptr,
    other: Ptr,
) -> view::Components<3> {
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        ffi::star_4(output, self_value, other);
        script_result
    }
}

// BoneTransformInvert
pub(crate) unsafe extern "C" fn bone_transform_invert(output: Ptr, transform: Ptr) -> Ptr {
    unsafe {
        ffi::invert(output, transform);
        output
    }
}

// BoneTransformMix
pub(crate) unsafe extern "C" fn bone_transform_mix(output: Ptr, a: Ptr, b: Ptr, alpha: f32) -> Ptr {
    unsafe {
        ffi::mix_2(output, a, b, alpha);
        output
    }
}

// BoneTransformGetMat4
pub(crate) unsafe extern "C" fn bone_transform_get_mat4(output: Ptr, self_value: Ptr) -> Ptr {
    unsafe {
        ffi::bone_transform_get_mat4(output, self_value);
        output
    }
}

// AttachBoneTransform
pub(crate) unsafe extern "C" fn attach_bone_transform(context: Ptr) {
    unsafe {
        // Register the type
        ffi::as_context_register_object_type_2(
            context,
            c_text(c"BoneTransform"),
            28u64 as i32,
            (((AS_OBJ_VALUE as i32) | (AS_OBJ_APP_CLASS as i32)) | (AS_OBJ_POD as i32)) as u32,
            c_text(c"An efficient way to define an unscaled transformation"),
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"BoneTransform"),
            c_text(c"quaternion rotation"),
            BONE_TRANSFORM_ROTATION as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"BoneTransform"),
            c_text(c"vec3 origin"),
            BONE_TRANSFORM_ORIGIN as i32,
        );
        // Register the constructors
        HostCall::ObjectFirst(self::bone_transform_default_constructor as *const ()).behaviour(
            context,
            c"BoneTransform",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectFirst(self::bone_transform_copy_constructor as *const ()).behaviour(
            context,
            c"BoneTransform",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const mat4 &in)",
            None,
        );
        HostCall::ObjectFirst(self::bone_transform_copy_constructor2 as *const ()).behaviour(
            context,
            c"BoneTransform",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const BoneTransform &in)",
            None,
        );
        // Register the operator overloads
        HostCall::ObjectFirst(self::bone_transform_op_equals as *const ()).method(
            context,
            c"BoneTransform",
            c"bool opEquals(const BoneTransform &in) const",
            None,
        );
        HostCall::ObjectFirst(self::bone_transform_op_mult as *const ()).method(
            context,
            c"BoneTransform",
            c"BoneTransform opMul(const BoneTransform &in) const",
            None,
        );
        HostCall::ObjectFirst(self::bone_transform_op_mult_quat as *const ()).method(
            context,
            c"quaternion",
            c"BoneTransform opMul(const BoneTransform &in) const",
            None,
        );
        HostCall::ObjectFirst(self::bone_transform_op_mult2 as *const ()).method(
            context,
            c"BoneTransform",
            c"vec3 opMul(const vec3 &in) const",
            None,
        );
        HostCall::ObjectFirst(self::bone_transform_get_mat4 as *const ()).method(
            context,
            c"BoneTransform",
            c"mat4 GetMat4() const",
            None,
        );
        ffi::as_context_docs_close_brace(context);
        HostCall::Cdecl(self::bone_transform_invert as *const ()).function(
            context,
            c"BoneTransform invert(const BoneTransform &in)",
            None,
        );
        HostCall::Cdecl(self::bone_transform_mix as *const ()).function(
            context,
            c"BoneTransform mix(const BoneTransform &in a, const BoneTransform &in b, float alpha)",
            None,
        );
    }
}

// mat4DefaultConstructor
pub(crate) unsafe extern "C" fn mat4_default_constructor(self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_mat4(placement);
            placement
        };
    }
}

// mat4CopyConstructor
pub(crate) unsafe extern "C" fn mat4_copy_constructor(other: Ptr, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_mat4_2(placement, other);
            placement
        };
    }
}

// ASSetTranslationPart
pub(crate) unsafe extern "C" fn as_set_translation_part(
    mut val: view::Components<3>,
    self_value: Ptr,
) {
    let val: Ptr = std::ptr::from_mut(&mut val).cast();
    unsafe {
        ffi::mat4_set_translation_part(self_value, val);
    }
}

// ASGetTranslationPart
pub(crate) unsafe extern "C" fn as_get_translation_part(self_value: Ptr) -> view::Components<3> {
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        ffi::mat4_get_translation_part(self_value).store(output);
        script_result
    }
}

// ASSetRotationPart
pub(crate) unsafe extern "C" fn as_set_rotation_part(val: Ptr, self_value: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            ffi::mat4_set_rotation_part(
                self_value,
                tmp.create(|dst| {
                    ffi::init_mat4_2(dst, val);
                }),
            );
        }
    }
}

// ASGetRotationPart
pub(crate) unsafe extern "C" fn as_get_rotation_part(output: Ptr, self_value: Ptr) -> Ptr {
    unsafe {
        ffi::mat4_get_rotation_part(output, self_value);
        output
    }
}

// ASSetColumn
pub(crate) unsafe extern "C" fn as_set_column(
    which: i32,
    mut val: view::Components<3>,
    self_value: Ptr,
) {
    let val: Ptr = std::ptr::from_mut(&mut val).cast();
    unsafe {
        ffi::mat4_set_column(self_value, which, val);
    }
}

// ASGetColumn
pub(crate) unsafe extern "C" fn as_get_column(which: i32, self_value: Ptr) -> view::Components<3> {
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::vec4_xyz(
                output,
                tmp.create(|dst| {
                    ffi::mat4_get_column(self_value, which).store(dst);
                }),
            );
            script_result
        }
    }
}

// AStranspose
pub(crate) unsafe extern "C" fn a_stranspose(output: Ptr, mat: Ptr) -> Ptr {
    unsafe {
        ffi::transpose(output, mat);
        output
    }
}

// ASinvert
pub(crate) unsafe extern "C" fn a_sinvert(output: Ptr, mat: Ptr) -> Ptr {
    unsafe {
        ffi::invert_2(output, mat);
        output
    }
}

// mat4multgeneric
pub(crate) unsafe extern "C" fn mat4multgeneric(gen_value: Ptr) {
    unsafe {
        let a: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let b: Ptr = ffi::as_i_script_generic_get_arg_object(gen_value, 0i32 as u32);
        let prod_storage = std::pin::pin!(Storage::<64>::new(None));
        let prod = prod_storage.create(|dst| {
            ffi::mat4_star(dst, a, b);
        });
        ffi::as_i_script_generic_set_return_object(gen_value, prod);
    }
}

// mat4multvec3generic
pub(crate) unsafe extern "C" fn mat4multvec3generic(gen_value: Ptr) {
    unsafe {
        let a: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let b: Ptr = ffi::as_i_script_generic_get_arg_object(gen_value, 0i32 as u32);
        let prod_storage = std::pin::pin!(Storage::<12>::new(None));
        let prod = prod_storage.create(|dst| {
            ffi::mat4_star_2(a, b).store(dst);
        });
        ffi::as_i_script_generic_set_return_object(gen_value, prod);
    }
}

// mat4multvec4generic
pub(crate) unsafe extern "C" fn mat4multvec4generic(gen_value: Ptr) {
    unsafe {
        let a: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let b: Ptr = ffi::as_i_script_generic_get_arg_object(gen_value, 0i32 as u32);
        let prod_storage = std::pin::pin!(Storage::<16>::new(None));
        let prod = prod_storage.create(|dst| {
            ffi::mat4_star_3(a, b).store(dst);
        });
        ffi::as_i_script_generic_set_return_object(gen_value, prod);
    }
}

// ASQuaternionFromMat4
pub(crate) unsafe extern "C" fn as_quaternion_from_mat4(output: Ptr, mat: Ptr) -> Ptr {
    unsafe {
        ffi::quaternion_from_mat4(output, mat);
        output
    }
}

// ASMatrixMix
pub(crate) unsafe extern "C" fn as_matrix_mix(output: Ptr, a: Ptr, b: Ptr, alpha: f32) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<64>::new(None));
            ffi::mix_3(
                output,
                tmp.create(|dst| {
                    ffi::init_mat4_2(dst, a);
                }),
                tmp_2.create(|dst| {
                    ffi::init_mat4_2(dst, b);
                }),
                alpha,
            );
            output
        }
    }
}

// The engine returns a reference for indexed script values. Raise a
// script exception before computing an out-of-bounds address. The VM
// discards the reference when an exception is pending.
unsafe fn checked_component(value: Ptr, index: usize, count: usize) -> Ptr {
    if index < count {
        return unsafe { value.add(index * 4) };
    }
    unsafe {
        let ctx = ffi::as_get_active_context();
        if !ctx.is_null() {
            crate::dispatch::script::context_set_exception(ctx, c_text(c"Index out of bounds"));
        }
    }
    NULL
}
unsafe extern "C" fn vector_index<const N: usize>(value: Ptr, index: i32) -> Ptr {
    unsafe { checked_component(value, index as usize, N) }
}

// mat4index
pub(crate) unsafe extern "C" fn mat4index(which: u32, mat: Ptr) -> Ptr {
    unsafe { checked_component(mat.add(MAT4_ENTRIES), which as usize, 16) }
}

// mat4indexconst
pub(crate) unsafe extern "C" fn mat4indexconst(which: u32, mat: Ptr) -> Ptr {
    unsafe { checked_component(mat.add(MAT4_ENTRIES), which as usize, 16) }
}

// mat3DefaultConstructor
pub(crate) unsafe extern "C" fn mat3_default_constructor(self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            crate::math::mat3::initialize_mat3_mat3_3(placement, 1.0);
            placement
        };
    }
}

// mat3CopyConstructor
pub(crate) unsafe extern "C" fn mat3_copy_constructor(other: Ptr, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            copy_bytes(other, placement, 36);
            placement
        };
    }
}

// mat3index
pub(crate) unsafe extern "C" fn mat3index(which: u32, mat: Ptr) -> Ptr {
    unsafe { checked_component(mat.add(MAT3_ENTRIES), which as usize, 9) }
}

// mat3indexconst
pub(crate) unsafe extern "C" fn mat3indexconst(which: u32, mat: Ptr) -> Ptr {
    unsafe { checked_component(mat.add(MAT3_ENTRIES), which as usize, 9) }
}

// mat3multvec3
pub(crate) unsafe extern "C" fn mat3multvec3(mat: Ptr, vec: Ptr) -> view::Components<3> {
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        ffi::mat3_star(mat, vec).store(output);
        script_result
    }
}

// AttachMatrixFuncs
pub(crate) unsafe extern "C" fn attach_matrix_funcs(context: Ptr) {
    unsafe {
        // Register the type
        ffi::as_context_register_object_type(
            context,
            c_text(c"mat4"),
            64u64 as i32,
            ((((AS_OBJ_VALUE as i32) | (AS_OBJ_POD as i32)) | (AS_OBJ_APP_CLASS_CDA as i32))
                | (AS_OBJ_APP_CLASS_ALLFLOATS as i32)) as u32,
        );
        // Register the constructors
        HostCall::ObjectLast(self::mat4_default_constructor as *const ()).behaviour(
            context,
            c"mat4",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::mat4_copy_constructor as *const ()).behaviour(
            context,
            c"mat4",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const mat4 &in)",
            None,
        );
        // Register the operator overloads
        HostCall::ObjectLast(self::mat4index as *const ()).method(
            context,
            c"mat4",
            c"float &opIndex(uint)",
            None,
        );
        HostCall::ObjectLast(self::mat4indexconst as *const ()).method(
            context,
            c"mat4",
            c"const float &opIndex(uint) const",
            None,
        );
        HostCall::Generic(self::mat4multgeneric as *const ()).method(
            context,
            c"mat4",
            c"mat4 opMul(mat4) const",
            None,
        );
        HostCall::Generic(self::mat4multvec3generic as *const ()).method(
            context,
            c"mat4",
            c"vec3 opMul(vec3) const",
            None,
        );
        HostCall::Generic(self::mat4multvec4generic as *const ()).method(
            context,
            c"mat4",
            c"vec3 opMul(vec4) const",
            None,
        );
        HostCall::ObjectLast(self::as_set_translation_part as *const ()).method(
            context,
            c"mat4",
            c"void SetTranslationPart(vec3)",
            None,
        );
        HostCall::ObjectLast(self::as_get_translation_part as *const ()).method(
            context,
            c"mat4",
            c"vec3 GetTranslationPart() const",
            None,
        );
        HostCall::ObjectLast(self::as_set_rotation_part as *const ()).method(
            context,
            c"mat4",
            c"void SetRotationPart(mat4)",
            None,
        );
        HostCall::ObjectLast(self::as_get_rotation_part as *const ()).method(
            context,
            c"mat4",
            c"mat4 GetRotationPart() const",
            None,
        );
        HostCall::Method(crate::math::mat4::mat4_set_rotation_x as *const ()).method(
            context,
            c"mat4",
            c"void SetRotationX(float)",
            None,
        );
        HostCall::Method(crate::math::mat4::mat4_set_rotation_y as *const ()).method(
            context,
            c"mat4",
            c"void SetRotationY(float)",
            None,
        );
        HostCall::Method(crate::math::mat4::mat4_set_rotation_z as *const ()).method(
            context,
            c"mat4",
            c"void SetRotationZ(float)",
            None,
        );
        HostCall::ObjectLast(self::as_set_column as *const ()).method(
            context,
            c"mat4",
            c"void SetColumn(int, vec3)",
            None,
        );
        HostCall::ObjectLast(self::as_get_column as *const ()).method(
            context,
            c"mat4",
            c"vec3 GetColumn(int)",
            None,
        );
        ffi::as_context_docs_close_brace(context);
        HostCall::Cdecl(self::a_stranspose as *const ()).function(
            context,
            c"mat4 transpose(mat4)",
            None,
        );
        HostCall::Cdecl(self::a_sinvert as *const ()).function(context, c"mat4 invert(mat4)", None);
        HostCall::Cdecl(self::as_matrix_mix as *const ()).function(
            context,
            c"mat4 mix(const mat4 &in a, const mat4 &in b, float alpha)",
            None,
        );
        // Register the type
        ffi::as_context_register_object_type(
            context,
            c_text(c"mat3"),
            36u64 as i32,
            ((((AS_OBJ_VALUE as i32) | (AS_OBJ_POD as i32)) | (AS_OBJ_APP_CLASS_CDA as i32))
                | (AS_OBJ_APP_CLASS_ALLFLOATS as i32)) as u32,
        );
        // Register the constructors
        HostCall::ObjectLast(self::mat3_default_constructor as *const ()).behaviour(
            context,
            c"mat3",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::mat3_copy_constructor as *const ()).behaviour(
            context,
            c"mat3",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const mat3 &in)",
            None,
        );
        // Register the operator overloads
        HostCall::ObjectLast(self::mat3index as *const ()).method(
            context,
            c"mat3",
            c"float &opIndex(uint)",
            None,
        );
        HostCall::ObjectLast(self::mat3indexconst as *const ()).method(
            context,
            c"mat3",
            c"const float &opIndex(uint) const",
            None,
        );
        HostCall::ObjectFirst(self::mat3multvec3 as *const ()).method(
            context,
            c"mat3",
            c"vec3 opMul(const vec3 &in) const",
            None,
        );
        ffi::as_context_docs_close_brace(context);
        ffi::attach_bone_transform(context);
    }
}

// vec3DefaultConstructor
pub(crate) unsafe extern "C" fn vec3_default_constructor(self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            (view::Components::<3>::splat(0.0)).store(placement);
            placement
        };
    }
}

// vec3CopyConstructor
pub(crate) unsafe extern "C" fn vec3_copy_constructor(other: Ptr, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            copy_bytes(other, placement, 12);
            placement
        };
    }
}

// vec3InitConstructor
pub(crate) unsafe extern "C" fn vec3_init_constructor(x: f32, y: f32, z: f32, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            (view::Components::<3>([x, y, z])).store(placement);
            placement
        };
    }
}

// vec3InitConstructor2
pub(crate) unsafe extern "C" fn vec3_init_constructor2(val: f32, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            (view::Components::<3>::splat(val)).store(placement);
            placement
        };
    }
}

// AttachVec3Funcs
pub(crate) unsafe extern "C" fn attach_vec3_funcs(context: Ptr) {
    unsafe {
        // Register the type
        ffi::as_context_register_object_type(
            context,
            c_text(c"vec3"),
            12u64 as i32,
            ((((AS_OBJ_VALUE as i32) | (AS_OBJ_POD as i32)) | (AS_OBJ_APP_CLASS_CA as i32))
                | (AS_OBJ_APP_CLASS_ALLFLOATS as i32)) as u32,
        );
        // Register the object properties
        ffi::as_context_register_object_property(
            context,
            c_text(c"vec3"),
            c_text(c"float x"),
            VEC3_ENTRIES as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"vec3"),
            c_text(c"float y"),
            (VEC3_ENTRIES + 4) as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"vec3"),
            c_text(c"float z"),
            (VEC3_ENTRIES + 8) as i32,
        );
        // Register the constructors
        HostCall::ObjectLast(self::vec3_default_constructor as *const ()).behaviour(
            context,
            c"vec3",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::vec3_copy_constructor as *const ()).behaviour(
            context,
            c"vec3",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const vec3 &in)",
            None,
        );
        HostCall::ObjectLast(self::vec3_init_constructor as *const ()).behaviour(
            context,
            c"vec3",
            AS_BEHAVE_CONSTRUCT,
            c"void f(float, float, float)",
            None,
        );
        HostCall::ObjectLast(self::vec3_init_constructor2 as *const ()).behaviour(
            context,
            c"vec3",
            AS_BEHAVE_CONSTRUCT,
            c"void f(float)",
            None,
        );
        // Register the operator overloads
        HostCall::ObjectFirst(crate::math::script::add_assign::<3> as *const ()).method(
            context,
            c"vec3",
            c"vec3 &opAddAssign(const vec3 &in)",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::sub_assign::<3> as *const ()).method(
            context,
            c"vec3",
            c"vec3 &opSubAssign(const vec3 &in)",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::mul_assign::<3> as *const ()).method(
            context,
            c"vec3",
            c"vec3 &opMulAssign(float)",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::div_assign::<3> as *const ()).method(
            context,
            c"vec3",
            c"vec3 &opDivAssign(float)",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::equal::<3> as *const ()).method(
            context,
            c"vec3",
            c"bool opEquals(const vec3 &in) const",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::add::<3> as *const ()).method(
            context,
            c"vec3",
            c"vec3 opAdd(const vec3 &in) const",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::sub::<3> as *const ()).method(
            context,
            c"vec3",
            c"vec3 opSub(const vec3 &in) const",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::mul::<3> as *const ()).method(
            context,
            c"vec3",
            c"vec3 opMul(float) const",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::product as *const ()).method(
            context,
            c"vec3",
            c"vec3 opMul(const vec3& in) const",
            None,
        );
        HostCall::ObjectLast(crate::math::script::scale::<3> as *const ()).method(
            context,
            c"vec3",
            c"vec3 opMul_r(float) const",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::div::<3> as *const ()).method(
            context,
            c"vec3",
            c"vec3 opDiv(float) const",
            None,
        );
        HostCall::Method(self::vector_index::<3> as *const ()).method(
            context,
            c"vec3",
            c"float &opIndex(int)",
            None,
        );
        ffi::as_context_docs_close_brace(context);
        // Register the object methods
        HostCall::Cdecl(crate::math::script::length::<3> as *const ()).function(
            context,
            c"float length(const vec3 &in)",
            None,
        );
        HostCall::Cdecl(crate::math::script::length_squared::<3> as *const ()).function(
            context,
            c"float length_squared(const vec3 &in)",
            None,
        );
        HostCall::Cdecl(crate::math::script::dot::<3> as *const ()).function(
            context,
            c"float dot(const vec3 &in, const vec3 &in)",
            None,
        );
        HostCall::Cdecl(crate::math::script::distance::<3> as *const ()).function(
            context,
            c"float distance(const vec3 &in, const vec3 &in)",
            None,
        );
        HostCall::Cdecl(crate::math::script::distance_squared::<3> as *const ()).function(
            context,
            c"float distance_squared(const vec3 &in, const vec3 &in)",
            None,
        );
        HostCall::Cdecl(crate::math::script::xz_distance as *const ()).function(
            context,
            c"float xz_distance(const vec3 &in, const vec3 &in)",
            None,
        );
        HostCall::Cdecl(crate::math::script::xz_distance_squared as *const ()).function(
            context,
            c"float xz_distance_squared(const vec3 &in, const vec3 &in)",
            None,
        );
        HostCall::Cdecl(crate::math::script::normalize::<3> as *const ()).function(
            context,
            c"vec3 normalize(const vec3 &in)",
            None,
        );
        HostCall::Cdecl(crate::math::script::cross as *const ()).function(
            context,
            c"vec3 cross(const vec3 &in, const vec3 &in)",
            None,
        );
        HostCall::Cdecl(crate::math::script::reflect::<3> as *const ()).function(
            context,
            c"vec3 reflect(const vec3 &in vec, const vec3 &in normal)",
            None,
        );
        HostCall::Cdecl(crate::math::script::mix::<3> as *const ()).function(
            context,
            c"vec3 mix(vec3 a,vec3 b,float alpha)",
            None,
        );
    }
}

// vec2DefaultConstructor
pub(crate) unsafe extern "C" fn vec2_default_constructor(self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            (view::Components::<2>::splat(0.0)).store(placement);
            placement
        };
    }
}

// vec2CopyConstructor
pub(crate) unsafe extern "C" fn vec2_copy_constructor(other: Ptr, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            copy_bytes(other, placement, 8);
            placement
        };
    }
}

// vec2InitConstructor
pub(crate) unsafe extern "C" fn vec2_init_constructor(x: f32, y: f32, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            (view::Components::<2>([x, y])).store(placement);
            placement
        };
    }
}

// vec2InitConstructor2
pub(crate) unsafe extern "C" fn vec2_init_constructor2(val: f32, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            (view::Components::<2>::splat(val)).store(placement);
            placement
        };
    }
}

// AttachVec2Funcs
pub(crate) unsafe extern "C" fn attach_vec2_funcs(context: Ptr) {
    unsafe {
        // Register the type
        ffi::as_context_register_object_type(
            context,
            c_text(c"vec2"),
            8u64 as i32,
            ((((AS_OBJ_VALUE as i32) | (AS_OBJ_POD as i32)) | (AS_OBJ_APP_CLASS_CA as i32))
                | (AS_OBJ_APP_CLASS_ALLFLOATS as i32)) as u32,
        );
        // Register the object properties
        ffi::as_context_register_object_property(
            context,
            c_text(c"vec2"),
            c_text(c"float x"),
            VEC2_ENTRIES as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"vec2"),
            c_text(c"float y"),
            (VEC2_ENTRIES + 4) as i32,
        );
        // Register the constructors
        HostCall::ObjectLast(self::vec2_default_constructor as *const ()).behaviour(
            context,
            c"vec2",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::vec2_copy_constructor as *const ()).behaviour(
            context,
            c"vec2",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const vec2 &in)",
            None,
        );
        HostCall::ObjectLast(self::vec2_init_constructor as *const ()).behaviour(
            context,
            c"vec2",
            AS_BEHAVE_CONSTRUCT,
            c"void f(float, float)",
            None,
        );
        HostCall::ObjectLast(self::vec2_init_constructor2 as *const ()).behaviour(
            context,
            c"vec2",
            AS_BEHAVE_CONSTRUCT,
            c"void f(float)",
            None,
        );
        // Register the operator overloads
        HostCall::ObjectFirst(crate::math::script::add_assign::<2> as *const ()).method(
            context,
            c"vec2",
            c"vec2 &opAddAssign(const vec2 &in)",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::sub_assign::<2> as *const ()).method(
            context,
            c"vec2",
            c"vec2 &opSubAssign(const vec2 &in)",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::mul_assign::<2> as *const ()).method(
            context,
            c"vec2",
            c"vec2 &opMulAssign(float)",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::div_assign::<2> as *const ()).method(
            context,
            c"vec2",
            c"vec2 &opDivAssign(float)",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::equal::<2> as *const ()).method(
            context,
            c"vec2",
            c"bool opEquals(const vec2 &in) const",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::add::<2> as *const ()).method(
            context,
            c"vec2",
            c"vec2 opAdd(const vec2 &in) const",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::sub::<2> as *const ()).method(
            context,
            c"vec2",
            c"vec2 opSub(const vec2 &in) const",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::mul::<2> as *const ()).method(
            context,
            c"vec2",
            c"vec2 opMul(float) const",
            None,
        );
        HostCall::ObjectLast(crate::math::script::scale::<2> as *const ()).method(
            context,
            c"vec2",
            c"vec2 opMul_r(float) const",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::div::<2> as *const ()).method(
            context,
            c"vec2",
            c"vec2 opDiv(float) const",
            None,
        );
        HostCall::Method(self::vector_index::<2> as *const ()).method(
            context,
            c"vec2",
            c"float &opIndex(int)",
            None,
        );
        ffi::as_context_docs_close_brace(context);
        // Register the object methods
        HostCall::Cdecl(crate::math::script::length::<2> as *const ()).function(
            context,
            c"float length(const vec2 &in)",
            None,
        );
        HostCall::Cdecl(crate::math::script::length_squared::<2> as *const ()).function(
            context,
            c"float length_squared(const vec2 &in)",
            None,
        );
        HostCall::Cdecl(crate::math::script::dot::<2> as *const ()).function(
            context,
            c"float dot(const vec2 &in, const vec2 &in)",
            None,
        );
        HostCall::Cdecl(crate::math::script::distance::<2> as *const ()).function(
            context,
            c"float distance(const vec2 &in, const vec2 &in)",
            None,
        );
        HostCall::Cdecl(crate::math::script::distance_squared::<2> as *const ()).function(
            context,
            c"float distance_squared(const vec2 &in, const vec2 &in)",
            None,
        );
        HostCall::Cdecl(crate::math::script::normalize::<2> as *const ()).function(
            context,
            c"vec2 normalize(const vec2 &in)",
            None,
        );
        HostCall::Cdecl(crate::math::script::reflect::<2> as *const ()).function(
            context,
            c"vec2 reflect(const vec2 &in vec, const vec2 &in normal)",
            None,
        );
        HostCall::Cdecl(crate::math::script::mix::<2> as *const ()).function(
            context,
            c"vec2 mix(vec2 a,vec2 b,float alpha)",
            None,
        );
    }
}

// vec4DefaultConstructor
pub(crate) unsafe extern "C" fn vec4_default_constructor(self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            (view::Components::<4>([0.0, 0.0, 0.0, 1.0])).store(placement);
            placement
        };
    }
}

// vec4CopyConstructor
pub(crate) unsafe extern "C" fn vec4_copy_constructor(other: Ptr, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            copy_bytes(other, placement, 16);
            placement
        };
    }
}

// vec4InitConstructor
pub(crate) unsafe extern "C" fn vec4_init_constructor(
    x: f32,
    y: f32,
    z: f32,
    a: f32,
    self_value: Ptr,
) {
    unsafe {
        {
            let placement = self_value;
            (view::Components::<4>([x, y, z, a])).store(placement);
            placement
        };
    }
}

// vec4InitConstructor2
pub(crate) unsafe extern "C" fn vec4_init_constructor2(val: f32, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            (view::Components::<4>::splat(val)).store(placement);
            placement
        };
    }
}

// vec4InitConstructor3
pub(crate) unsafe extern "C" fn vec4_init_constructor3(vec: Ptr, val: f32, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ({
                let v = view::Components::<3>::load(vec).0;
                view::Components::<4>([v[0], v[1], v[2], val])
            })
            .store(placement);
            placement
        };
    }
}

pub(crate) unsafe fn divide_by_zero() {
    unsafe {
        let ctx = ffi::as_get_active_context();
        if !ctx.is_null() {
            crate::dispatch::script::context_set_exception(ctx, c_text(c"Divide by zero"));
        }
    }
}

// AttachVec4Funcs
pub(crate) unsafe extern "C" fn attach_vec4_funcs(context: Ptr) {
    unsafe {
        // Register the type
        ffi::as_context_register_object_type(
            context,
            c_text(c"vec4"),
            16u64 as i32,
            ((((AS_OBJ_VALUE as i32) | (AS_OBJ_POD as i32)) | (AS_OBJ_APP_CLASS_CA as i32))
                | (AS_OBJ_APP_CLASS_ALLFLOATS as i32)) as u32,
        );
        // Register the object properties
        ffi::as_context_register_object_property(
            context,
            c_text(c"vec4"),
            c_text(c"float x"),
            VEC4_ENTRIES as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"vec4"),
            c_text(c"float y"),
            (VEC4_ENTRIES + 4) as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"vec4"),
            c_text(c"float z"),
            (VEC4_ENTRIES + 8) as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"vec4"),
            c_text(c"float a"),
            (VEC4_ENTRIES + 12) as i32,
        );
        // Register the constructors
        HostCall::ObjectLast(self::vec4_default_constructor as *const ()).behaviour(
            context,
            c"vec4",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::vec4_copy_constructor as *const ()).behaviour(
            context,
            c"vec4",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const vec4 &in)",
            None,
        );
        HostCall::ObjectLast(self::vec4_init_constructor as *const ()).behaviour(
            context,
            c"vec4",
            AS_BEHAVE_CONSTRUCT,
            c"void f(float, float, float, float)",
            None,
        );
        HostCall::ObjectLast(self::vec4_init_constructor3 as *const ()).behaviour(
            context,
            c"vec4",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const vec3 &in, float)",
            None,
        );
        HostCall::ObjectLast(self::vec4_init_constructor2 as *const ()).behaviour(
            context,
            c"vec4",
            AS_BEHAVE_CONSTRUCT,
            c"void f(float)",
            None,
        );
        HostCall::Cdecl(crate::math::script::mix::<4> as *const ()).function(
            context,
            c"vec4 mix(vec4 a,vec4 b,float alpha)",
            None,
        );
        // Register the operator overloads
        HostCall::Method(self::vector_index::<4> as *const ()).method(
            context,
            c"vec4",
            c"float &opIndex(int)",
            None,
        );
        ffi::as_context_docs_close_brace(context);
    }
}

// ivec2DefaultConstructor
pub(crate) unsafe extern "C" fn ivec2_default_constructor(self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_ivec2(placement);
            placement
        };
    }
}

// ivec2CopyConstructor
pub(crate) unsafe extern "C" fn ivec2_copy_constructor(other: Ptr, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            copy_bytes(other, placement, 8);
            placement
        };
    }
}

// ivec2InitConstructor
pub(crate) unsafe extern "C" fn ivec2_init_constructor(x: i32, y: i32, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_ivec2_2(placement, x, y);
            placement
        };
    }
}

// ivec2InitConstructor2
pub(crate) unsafe extern "C" fn ivec2_init_constructor2(val: i32, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_ivec2_3(placement, val);
            placement
        };
    }
}

// AttachIVec2Funcs
pub(crate) unsafe extern "C" fn attach_i_vec2_funcs(context: Ptr) {
    unsafe {
        // Register the type
        ffi::as_context_register_object_type(
            context,
            c_text(c"ivec2"),
            8u64 as i32,
            ((((AS_OBJ_VALUE as i32) | (AS_OBJ_POD as i32)) | (AS_OBJ_APP_CLASS_CA as i32))
                | (AS_OBJ_APP_CLASS_ALLINTS as i32)) as u32,
        );
        // Register the object properties
        ffi::as_context_register_object_property(
            context,
            c_text(c"ivec2"),
            c_text(c"int x"),
            IVEC2_ENTRIES as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"ivec2"),
            c_text(c"int y"),
            (IVEC2_ENTRIES + 4) as i32,
        );
        // Register the constructors
        HostCall::ObjectLast(self::ivec2_default_constructor as *const ()).behaviour(
            context,
            c"ivec2",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::ivec2_copy_constructor as *const ()).behaviour(
            context,
            c"ivec2",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const ivec2 &in)",
            None,
        );
        HostCall::ObjectLast(self::ivec2_init_constructor as *const ()).behaviour(
            context,
            c"ivec2",
            AS_BEHAVE_CONSTRUCT,
            c"void f(int, int)",
            None,
        );
        HostCall::ObjectLast(self::ivec2_init_constructor2 as *const ()).behaviour(
            context,
            c"ivec2",
            AS_BEHAVE_CONSTRUCT,
            c"void f(int)",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::iadd_assign as *const ()).method(
            context,
            c"ivec2",
            c"ivec2 &opAddAssign(const ivec2 &in)",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::isub_assign as *const ()).method(
            context,
            c"ivec2",
            c"ivec2 &opSubAssign(const ivec2 &in)",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::imul_assign as *const ()).method(
            context,
            c"ivec2",
            c"ivec2 &opMulAssign(int)",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::idiv_assign as *const ()).method(
            context,
            c"ivec2",
            c"ivec2 &opDivAssign(int)",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::iadd as *const ()).method(
            context,
            c"ivec2",
            c"ivec2 opAdd(const ivec2 &in) const",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::isub as *const ()).method(
            context,
            c"ivec2",
            c"ivec2 opSub(const ivec2 &in) const",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::imul as *const ()).method(
            context,
            c"ivec2",
            c"ivec2 opMul(int) const",
            None,
        );
        HostCall::ObjectFirst(crate::math::script::idiv as *const ()).method(
            context,
            c"ivec2",
            c"ivec2 opDiv(int) const",
            None,
        );
        HostCall::Method(self::vector_index::<2> as *const ()).method(
            context,
            c"ivec2",
            c"int &opIndex(int)",
            None,
        );
        ffi::as_context_docs_close_brace(context);
    }
}

// ivec3DefaultConstructor
pub(crate) unsafe extern "C" fn ivec3_default_constructor(self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_ivec3(placement);
            placement
        };
    }
}

// ivec3CopyConstructor
pub(crate) unsafe extern "C" fn ivec3_copy_constructor(other: Ptr, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            copy_bytes(other, placement, 12);
            placement
        };
    }
}

// ivec3InitConstructor
pub(crate) unsafe extern "C" fn ivec3_init_constructor(x: i32, y: i32, z: i32, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_ivec3_2(placement, x, y, z);
            placement
        };
    }
}

// ivec3InitConstructor2
pub(crate) unsafe extern "C" fn ivec3_init_constructor2(val: i32, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_ivec3_3(placement, val);
            placement
        };
    }
}

// AttachIVec3Funcs
pub(crate) unsafe extern "C" fn attach_i_vec3_funcs(context: Ptr) {
    unsafe {
        // Register the type
        ffi::as_context_register_object_type(
            context,
            c_text(c"ivec3"),
            12u64 as i32,
            ((((AS_OBJ_VALUE as i32) | (AS_OBJ_POD as i32)) | (AS_OBJ_APP_CLASS_CA as i32))
                | (AS_OBJ_APP_CLASS_ALLINTS as i32)) as u32,
        );
        // Register the object properties
        ffi::as_context_register_object_property(
            context,
            c_text(c"ivec3"),
            c_text(c"int x"),
            IVEC3_ENTRIES as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"ivec3"),
            c_text(c"int y"),
            (IVEC3_ENTRIES + 4) as i32,
        );
        // Register the constructors
        HostCall::ObjectLast(self::ivec3_default_constructor as *const ()).behaviour(
            context,
            c"ivec3",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::ivec3_copy_constructor as *const ()).behaviour(
            context,
            c"ivec3",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const ivec3 &in)",
            None,
        );
        HostCall::ObjectLast(self::ivec3_init_constructor as *const ()).behaviour(
            context,
            c"ivec3",
            AS_BEHAVE_CONSTRUCT,
            c"void f(int, int, int)",
            None,
        );
        HostCall::ObjectLast(self::ivec3_init_constructor2 as *const ()).behaviour(
            context,
            c"ivec3",
            AS_BEHAVE_CONSTRUCT,
            c"void f(int)",
            None,
        );
        // Register the operator overloads
        HostCall::Method(self::vector_index::<3> as *const ()).method(
            context,
            c"ivec3",
            c"int &opIndex(int)",
            None,
        );
        ffi::as_context_docs_close_brace(context);
    }
}

// ivec4DefaultConstructor
pub(crate) unsafe extern "C" fn ivec4_default_constructor(self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_ivec4(placement);
            placement
        };
    }
}

// ivec4CopyConstructor
pub(crate) unsafe extern "C" fn ivec4_copy_constructor(other: Ptr, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            copy_bytes(other, placement, 16);
            placement
        };
    }
}

// ivec4InitConstructor
pub(crate) unsafe extern "C" fn ivec4_init_constructor(
    x: i32,
    y: i32,
    z: i32,
    w: i32,
    self_value: Ptr,
) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_ivec4_2(placement, x, y, z, w);
            placement
        };
    }
}

// ivec4InitConstructor2
pub(crate) unsafe extern "C" fn ivec4_init_constructor2(val: i32, self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_ivec4_3(placement, val);
            placement
        };
    }
}

// AttachIVec4Funcs
pub(crate) unsafe extern "C" fn attach_i_vec4_funcs(context: Ptr) {
    unsafe {
        // Register the type
        ffi::as_context_register_object_type(
            context,
            c_text(c"ivec4"),
            16u64 as i32,
            ((((AS_OBJ_VALUE as i32) | (AS_OBJ_POD as i32)) | (AS_OBJ_APP_CLASS_CA as i32))
                | (AS_OBJ_APP_CLASS_ALLINTS as i32)) as u32,
        );
        // Register the object properties
        ffi::as_context_register_object_property(
            context,
            c_text(c"ivec4"),
            c_text(c"int x"),
            IVEC4_ENTRIES as i32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"ivec4"),
            c_text(c"int y"),
            (IVEC4_ENTRIES + 4) as i32,
        );
        // Register the constructors
        HostCall::ObjectLast(self::ivec4_default_constructor as *const ()).behaviour(
            context,
            c"ivec4",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::ivec4_copy_constructor as *const ()).behaviour(
            context,
            c"ivec4",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const ivec4 &in)",
            None,
        );
        HostCall::ObjectLast(self::ivec4_init_constructor as *const ()).behaviour(
            context,
            c"ivec4",
            AS_BEHAVE_CONSTRUCT,
            c"void f(int, int, int, int)",
            None,
        );
        HostCall::ObjectLast(self::ivec4_init_constructor2 as *const ()).behaviour(
            context,
            c"ivec4",
            AS_BEHAVE_CONSTRUCT,
            c"void f(int)",
            None,
        );
        // Register the operator overloads
        HostCall::Method(self::vector_index::<4> as *const ()).method(
            context,
            c"ivec4",
            c"int &opIndex(int)",
            None,
        );
        ffi::as_context_docs_close_brace(context);
    }
}

// Attach3DMathFuncs
pub(crate) unsafe extern "C" fn attach3_d_math_funcs(context: Ptr) {
    unsafe {
        ffi::attach_vec2_funcs(context);
        ffi::attach_vec3_funcs(context);
        ffi::attach_vec4_funcs(context);
        ffi::attach_i_vec2_funcs(context);
        ffi::attach_i_vec3_funcs(context);
        ffi::attach_i_vec4_funcs(context);
        ffi::attach_quaternion_funcs(context);
        ffi::attach_matrix_funcs(context);
        HostCall::Cdecl(crate::math::quaternions::mat4_from_quaternion as *const ()).function(
            context,
            c"mat4 Mat4FromQuaternion(const quaternion &in)",
            None,
        );
        HostCall::Cdecl(crate::math::quaternions::mat3_from_quaternion as *const ()).function(
            context,
            c"mat3 Mat3FromQuaternion(const quaternion &in)",
            None,
        );
        HostCall::Cdecl(self::as_quaternion_from_mat4 as *const ()).function(
            context,
            c"quaternion QuaternionFromMat4(const mat4 &in)",
            None,
        );
    }
}

// GetCamera
pub(crate) unsafe extern "C" fn get_camera(id: Ptr) -> Ptr {
    unsafe {
        if *id.cast::<i32>() == 1i32.wrapping_neg() {
            ffi::active_cameras_get()
        } else {
            ffi::active_cameras_get_camera(*id.cast::<i32>())
        }
    }
}

// AS_MetaCameraGetFacing
pub(crate) unsafe extern "C" fn as_meta_camera_get_facing(camera_id: Ptr) -> view::Components<3> {
    unsafe { view::Components::load(ffi::camera_get_facing(ffi::get_camera(camera_id))) }
}

// AS_MetaCameraFixDiscontinuity
pub(crate) unsafe extern "C" fn as_meta_camera_fix_discontinuity(camera_id: Ptr) {
    unsafe {
        ffi::camera_fix_discontinuity(ffi::get_camera(camera_id));
    }
}

// AS_MetaCameraGetFlatFacing
pub(crate) unsafe extern "C" fn as_meta_camera_get_flat_facing(
    camera_id: Ptr,
) -> view::Components<3> {
    unsafe { view::Components::load(ffi::camera_get_flat_facing(ffi::get_camera(camera_id))) }
}

// AS_MetaCameraGetMouseRay
pub(crate) unsafe extern "C" fn as_meta_camera_get_mouse_ray(
    camera_id: Ptr,
) -> view::Components<3> {
    unsafe { view::Components::load(ffi::camera_get_mouse_ray(ffi::get_camera(camera_id))) }
}

// AS_MetaCameraGetXRotation
pub(crate) unsafe extern "C" fn as_meta_camera_get_x_rotation(camera_id: Ptr) -> f32 {
    unsafe { ffi::camera_get_x_rotation(ffi::get_camera(camera_id)) }
}

// AS_MetaCameraSetXRotation
pub(crate) unsafe extern "C" fn as_meta_camera_set_x_rotation(camera_id: Ptr, val: f32) {
    unsafe {
        ffi::camera_set_x_rotation(ffi::get_camera(camera_id), val);
    }
}

// AS_MetaCameraGetYRotation
pub(crate) unsafe extern "C" fn as_meta_camera_get_y_rotation(camera_id: Ptr) -> f32 {
    unsafe { ffi::camera_get_y_rotation(ffi::get_camera(camera_id)) }
}

// AS_MetaCameraSetYRotation
pub(crate) unsafe extern "C" fn as_meta_camera_set_y_rotation(camera_id: Ptr, val: f32) {
    unsafe {
        ffi::camera_set_y_rotation(ffi::get_camera(camera_id), val);
    }
}

// AS_MetaCameraGetZRotation
pub(crate) unsafe extern "C" fn as_meta_camera_get_z_rotation(camera_id: Ptr) -> f32 {
    unsafe { ffi::camera_get_z_rotation(ffi::get_camera(camera_id)) }
}

// AS_MetaCameraSetZRotation
pub(crate) unsafe extern "C" fn as_meta_camera_set_z_rotation(camera_id: Ptr, val: f32) {
    unsafe {
        ffi::camera_set_z_rotation(ffi::get_camera(camera_id), val);
    }
}

// AS_MetaCameraGetPos
pub(crate) unsafe extern "C" fn as_meta_camera_get_pos(camera_id: Ptr) -> view::Components<3> {
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        ffi::camera_get_pos(ffi::get_camera(camera_id)).store(output);
        script_result
    }
}

// AS_MetaCameraGetUpVector
pub(crate) unsafe extern "C" fn as_meta_camera_get_up_vector(
    camera_id: Ptr,
) -> view::Components<3> {
    unsafe { view::Components::load(ffi::camera_get_up_vector(ffi::get_camera(camera_id))) }
}

// AS_MetaCameraSetPos
pub(crate) unsafe extern "C" fn as_meta_camera_set_pos(
    camera_id: Ptr,
    mut val: view::Components<3>,
) {
    let val: Ptr = std::ptr::from_mut(&mut val).cast();
    unsafe {
        ffi::camera_set_pos(ffi::get_camera(camera_id), val);
    }
}

// AS_MetaCameraSetFacing
pub(crate) unsafe extern "C" fn as_meta_camera_set_facing(
    camera_id: Ptr,
    mut val: view::Components<3>,
) {
    let val: Ptr = std::ptr::from_mut(&mut val).cast();
    unsafe {
        ffi::camera_set_facing(ffi::get_camera(camera_id), val);
    }
}

// AS_MetaCameraSetUp
pub(crate) unsafe extern "C" fn as_meta_camera_set_up(
    camera_id: Ptr,
    mut val: view::Components<3>,
) {
    let val: Ptr = std::ptr::from_mut(&mut val).cast();
    unsafe {
        ffi::camera_set_up(ffi::get_camera(camera_id), val);
    }
}

// AS_MetaCameraCalcFacing
pub(crate) unsafe extern "C" fn as_meta_camera_calc_facing(camera_id: Ptr) {
    unsafe {
        ffi::camera_calc_facing(ffi::get_camera(camera_id));
    }
}

// AS_MetaCameraCalcUp
pub(crate) unsafe extern "C" fn as_meta_camera_calc_up(camera_id: Ptr) {
    unsafe {
        ffi::camera_calc_up(ffi::get_camera(camera_id));
    }
}

// AS_MetaCameraSetVelocity
pub(crate) unsafe extern "C" fn as_meta_camera_set_velocity(
    camera_id: Ptr,
    mut val: view::Components<3>,
) {
    let val: Ptr = std::ptr::from_mut(&mut val).cast();
    unsafe {
        ffi::camera_set_velocity(ffi::get_camera(camera_id), val);
    }
}

// AS_MetaCameraLookAt
pub(crate) unsafe extern "C" fn as_meta_camera_look_at(
    camera_id: Ptr,
    mut val: view::Components<3>,
) {
    let val: Ptr = std::ptr::from_mut(&mut val).cast();
    unsafe {
        ffi::camera_look_at(ffi::get_camera(camera_id), val);
    }
}

// AS_MetaCameraSetFOV
pub(crate) unsafe extern "C" fn as_meta_camera_set_fov(camera_id: Ptr, val: f32) {
    unsafe {
        ffi::camera_set_fov(ffi::get_camera(camera_id), val);
    }
}

// AS_MetaCameraGetFOV
pub(crate) unsafe extern "C" fn as_meta_camera_get_fov(camera_id: Ptr) -> f32 {
    unsafe { *(ffi::camera_get_fov(ffi::get_camera(camera_id))).cast::<f32>() }
}

// AS_MetaCameraGetAutoCamera
pub(crate) unsafe extern "C" fn as_meta_camera_get_auto_camera(camera_id: Ptr) -> bool {
    unsafe { ffi::camera_get_auto_camera(ffi::get_camera(camera_id)) }
}

// AS_MetaCameraSetDistance
pub(crate) unsafe extern "C" fn as_meta_camera_set_distance(camera_id: Ptr, val: f32) {
    unsafe {
        ffi::camera_set_distance(ffi::get_camera(camera_id), val);
    }
}

// AS_MetaCameraSetInterpSteps
pub(crate) unsafe extern "C" fn as_meta_camera_set_interp_steps(camera_id: Ptr, val: i32) {
    unsafe {
        ffi::camera_set_interp_steps(ffi::get_camera(camera_id), val);
    }
}

// AS_MetaCameraGetFlags
pub(crate) unsafe extern "C" fn as_meta_camera_get_flags(camera_id: Ptr) -> i32 {
    unsafe { ffi::camera_get_flags(ffi::get_camera(camera_id)) }
}

// AS_MetaCameraSetFlags
pub(crate) unsafe extern "C" fn as_meta_camera_set_flags(camera_id: Ptr, val: i32) {
    unsafe { ffi::camera_set_flags(ffi::get_camera(camera_id), val) }
}

// AS_MetaCameraSetDOF
pub(crate) unsafe extern "C" fn as_meta_camera_set_dof(
    camera_id: Ptr,
    near_blur: f32,
    near_dist: f32,
    near_transition: f32,
    far_blur: f32,
    far_dist: f32,
    far_transition: f32,
) {
    unsafe {
        let camera: Ptr = ffi::get_camera(camera_id);
        *camera.add(CAMERA_NEAR_BLUR_AMOUNT).cast::<f32>() = near_blur;
        *camera.add(CAMERA_NEAR_SHARP_DIST).cast::<f32>() = near_dist;
        *camera.add(CAMERA_NEAR_BLUR_TRANSITION_SIZE).cast::<f32>() = near_transition;
        *camera.add(CAMERA_FAR_BLUR_AMOUNT).cast::<f32>() = far_blur;
        *camera.add(CAMERA_FAR_SHARP_DIST).cast::<f32>() = ffi::std_pow(far_dist, 0.5f32);
        *camera.add(CAMERA_FAR_BLUR_TRANSITION_SIZE).cast::<f32>() = far_transition;
    }
}

// ASGetTint
pub(crate) unsafe extern "C" fn as_get_tint(camera_id: Ptr) -> Ptr {
    unsafe { ffi::get_camera(camera_id).add(CAMERA_TINT) }
}

// ASSetTint
pub(crate) unsafe extern "C" fn as_set_tint(camera_id: Ptr, val: Ptr) {
    unsafe {
        view::Components::<3>::load(val).store(ffi::get_camera(camera_id).add(CAMERA_TINT));
    }
}

// ASGetVignetteTint
pub(crate) unsafe extern "C" fn as_get_vignette_tint(camera_id: Ptr) -> Ptr {
    unsafe { ffi::get_camera(camera_id).add(CAMERA_VIGNETTE_TINT) }
}

// ASSetVignetteTint
pub(crate) unsafe extern "C" fn as_set_vignette_tint(camera_id: Ptr, val: Ptr) {
    unsafe {
        view::Components::<3>::load(val)
            .store(ffi::get_camera(camera_id).add(CAMERA_VIGNETTE_TINT));
    }
}

// GetSplitscreen
pub(crate) unsafe extern "C" fn get_splitscreen() -> bool {
    unsafe { ffi::engine_get_split_screen(ffi::engine_instance()) }
}

// GetScreenWidth
pub(crate) unsafe extern "C" fn get_screen_width() -> i32 {
    unsafe { ffi::player_menu_ui_width() }
}

// GetScreenHeight
pub(crate) unsafe extern "C" fn get_screen_height() -> i32 {
    unsafe { ffi::player_menu_ui_height() }
}

// ProjectToLocalScreen

// Lobby screens are one-based. HUD images use bottom-left window pixels,
// even when a split view renders at a different internal resolution.
pub(crate) unsafe extern "C" fn project_to_local_screen(
    screen: i32,
    point: Ptr,
    inset: f32,
    pixel: Ptr,
    check_occlusion: bool,
    edge_marker: bool,
) -> bool {
    unsafe {
        let engine: Ptr = ffi::engine_instance();
        let views: i32 = ffi::engine_rendered_view_count(engine) as i32;
        if (((screen < 1i32) || (screen > views)) || (screen > ffi::active_cameras_num_cameras()))
            || (ffi::active_cameras_get_id() == -2i32)
        {
            return false;
        }
        let cam: Ptr = ffi::active_cameras_get_camera(crate::timeline::views::camera(
            screen.wrapping_sub(1i32),
        ));
        let eye_storage = std::pin::pin!(Storage::<12>::new(None));
        let eye = eye_storage.create(|dst| {
            ffi::camera_get_pos(cam).store(dst);
        });
        let delta_storage = std::pin::pin!(Storage::<12>::new(None));
        let delta = delta_storage.create(|dst| {
            view::Components::<3>::load(point)
                .sub(view::Components::<3>::load(eye))
                .store(dst);
        });
        let rect_storage = std::pin::pin!(Storage::<16>::new(None));
        let rect = rect_storage.create(|dst| {
            ffi::local_viewports_for_player(dst, screen.wrapping_sub(1i32), views);
        });
        let dims: Ptr = ffi::graphics_instance().add(GRAPHICS_WINDOW_DIMS);
        let center_storage = std::pin::pin!(Storage::<8>::new(None));
        let center = center_storage.create(|dst| {
            (view::Components::<2>([
                (((*rect.add(RECT_LEFT).cast::<f32>() + *rect.add(RECT_RIGHT).cast::<f32>())
                    * (*dims.cast::<i32>() as f32))
                    * 0.5f32),
                (((*rect.add(RECT_BOTTOM).cast::<f32>() + *rect.add(RECT_TOP).cast::<f32>())
                    * (*dims.wrapping_add(4).cast::<i32>() as f32))
                    * 0.5f32),
            ]))
            .store(dst);
        });
        let extent_storage = std::pin::pin!(Storage::<8>::new(None));
        let extent = extent_storage.create(|dst| {
            (view::Components::<2>([
                ((((*rect.add(RECT_RIGHT).cast::<f32>() - *rect.add(RECT_LEFT).cast::<f32>())
                    * (*dims.cast::<i32>() as f32))
                    * 0.5f32)
                    - inset),
                ((((*rect.add(RECT_TOP).cast::<f32>() - *rect.add(RECT_BOTTOM).cast::<f32>())
                    * (*dims.wrapping_add(4).cast::<i32>() as f32))
                    * 0.5f32)
                    - inset),
            ]))
            .store(dst);
        });
        if (*extent.wrapping_add(0).cast::<f32>() <= (0i32 as f32))
            || (*extent.wrapping_add(4).cast::<f32>() <= (0i32 as f32))
        {
            return false;
        }
        if view::Components::<3>::load(delta)
            .dot(view::Components::<3>::load(ffi::camera_get_facing(cam)))
            > (0i32 as f32)
        {
            let projected_storage = std::pin::pin!(Storage::<12>::new(None));
            let projected = projected_storage.create(|dst| {
                ffi::camera_project_point(cam, point).store(dst);
            });
            // Edge markers track a direction even beyond the camera's depth range.
            if !(ffi::std_isfinite(*projected.wrapping_add(0).cast::<f32>()))
                || !(ffi::std_isfinite(*projected.wrapping_add(4).cast::<f32>()))
            {
                return false;
            }
            if !edge_marker
                && !((*projected.wrapping_add(8).cast::<f32>() > (0i32 as f32))
                    && (*projected.wrapping_add(8).cast::<f32>() <= 1_f32))
            {
                return false;
            }
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp.create(|dst| {
                    (view::Components::<2>([
                        ((*rect.add(RECT_LEFT).cast::<f32>() * (*dims.cast::<i32>() as f32))
                            + (*projected.wrapping_add(0).cast::<f32>()
                                * (*rect.add(RECT_RIGHT).cast::<f32>()
                                    - *rect.add(RECT_LEFT).cast::<f32>()))),
                        ((*rect.add(RECT_BOTTOM).cast::<f32>()
                            * (*dims.wrapping_add(4).cast::<i32>() as f32))
                            + (*projected.wrapping_add(4).cast::<f32>()
                                * (*rect.add(RECT_TOP).cast::<f32>()
                                    - *rect.add(RECT_BOTTOM).cast::<f32>()))),
                    ]))
                    .store(dst);
                }))
                .store(pixel);
            }
            let offset_storage = std::pin::pin!(Storage::<8>::new(None));
            let offset = offset_storage.create(|dst| {
                ffi::vec2_sub(dst, pixel, center);
            });
            let outside: f32 = {
                crate::math::scalar::maximum::<f32>(
                    ffi::std_abs(*offset.wrapping_add(0).cast::<f32>())
                        / *extent.wrapping_add(0).cast::<f32>(),
                    ffi::std_abs(*offset.wrapping_add(4).cast::<f32>())
                        / *extent.wrapping_add(4).cast::<f32>(),
                )
            };
            if outside > 1_f32 {
                if !edge_marker {
                    return false;
                }
                {
                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                    view::Components::<2>::load(tmp_5.create(|dst| {
                        view::Components::<2>::load(center)
                            .add(view::Components::<2>::load(tmp_4.create(|dst| {
                                view::Components::<2>::load(offset)
                                    .div(view::Components::<2>::splat(outside))
                                    .store(dst);
                            })))
                            .store(dst);
                    }))
                    .store(pixel);
                }
            }
        } else {
            if !edge_marker {
                return false;
            }
            let side: f32 = {
                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(delta).dot(view::Components::<3>::load(tmp_6.create(
                    |dst| {
                        view::Components::<3>::load(ffi::camera_get_facing(cam))
                            .cross(view::Components::<3>::load(ffi::camera_get_up_vector(cam)))
                            .store(dst);
                    },
                )))
            };
            // Behind the viewer reads as down. Blend toward a side as the target moves around them.
            let behind: f32 = {
                crate::math::scalar::minimum::<f32>(
                    -0.001_f32,
                    view::Components::<3>::load(delta)
                        .dot(view::Components::<3>::load(ffi::camera_get_facing(cam))),
                )
            };
            let direction_storage = std::pin::pin!(Storage::<8>::new(None));
            let direction = direction_storage.create(|dst| {
                (view::Components::<2>([side, behind])).store(dst);
            });
            {
                let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp_12.create(|dst| {
                    view::Components::<2>::load(center)
                        .add(view::Components::<2>::load(tmp_11.create(|dst| {
                            view::Components::<2>::load(direction)
                                .div(view::Components::<2>::splat(
                                    crate::math::scalar::maximum::<f32>(
                                        ffi::std_abs(side) / *extent.wrapping_add(0).cast::<f32>(),
                                        -behind / *extent.wrapping_add(4).cast::<f32>(),
                                    ),
                                ))
                                .store(dst);
                        })))
                        .store(dst);
                }))
                .store(pixel);
            }
        }
        let scene: Ptr = ffi::engine_get_scene_graph(engine);
        !check_occlusion
            || ((!scene.is_null()
                && !(*scene.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>()).is_null())
                && (ffi::bullet_world_check_ray_collision(
                    *scene.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>(),
                    eye,
                    point,
                ))
                .is_null())
    }
}

// GetBloodLevel
pub(crate) unsafe extern "C" fn get_blood_level() -> i32 {
    unsafe { ffi::graphics_config_blood(ffi::graphics_instance().add(GRAPHICS_CONFIG)) }
}

// GetBloodTint
pub(crate) unsafe extern "C" fn get_blood_tint() -> Ptr {
    unsafe { ffi::graphics_config_blood_color(ffi::graphics_instance().add(GRAPHICS_CONFIG)) }
}

// AttachScreenWidth
pub(crate) unsafe extern "C" fn attach_screen_width(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::project_to_local_screen as *const ()).function(
            context,
            c"bool ProjectToLocalScreen(int screen, const vec3 &in point, float inset, vec2 &out pixel, bool check_occlusion = false, bool edge_marker = false)",
            None,
        );
        HostCall::Cdecl(self::get_screen_width as *const ()).function(
            context,
            c"int GetScreenWidth()",
            None,
        );
        HostCall::Cdecl(self::get_screen_height as *const ()).function(
            context,
            c"int GetScreenHeight()",
            None,
        );
    }
}

// AttachMovementObjectCamera
pub(crate) unsafe extern "C" fn attach_movement_object_camera(context: Ptr, mo: Ptr) {
    unsafe {
        ffi::as_context_register_object_type(
            context,
            c_text(c"Camera"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOHANDLE as i32)) as u32,
        );
        HostCall::ObjectFirst(self::as_get_tint as *const ()).method(
            context,
            c"Camera",
            c"vec3 &GetTint()",
            None,
        );
        HostCall::ObjectFirst(self::as_set_tint as *const ()).method(
            context,
            c"Camera",
            c"void SetTint(const vec3 &in)",
            None,
        );
        HostCall::ObjectFirst(self::as_get_vignette_tint as *const ()).method(
            context,
            c"Camera",
            c"vec3 &GetVignetteTint()",
            None,
        );
        HostCall::ObjectFirst(self::as_set_vignette_tint as *const ()).method(
            context,
            c"Camera",
            c"void SetVignetteTint(const vec3 &in)",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_fix_discontinuity as *const ()).method(
            context,
            c"Camera",
            c"void FixDiscontinuity()",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_get_facing as *const ()).method(
            context,
            c"Camera",
            c"vec3 GetFacing()",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_get_flat_facing as *const ()).method(
            context,
            c"Camera",
            c"vec3 GetFlatFacing()",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_get_mouse_ray as *const ()).method(
            context,
            c"Camera",
            c"vec3 GetMouseRay()",
            Some(c"Direction that mouse cursor is pointing"),
        );
        HostCall::ObjectFirst(self::as_meta_camera_get_x_rotation as *const ()).method(
            context,
            c"Camera",
            c"float GetXRotation()",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_set_x_rotation as *const ()).method(
            context,
            c"Camera",
            c"void SetXRotation(float)",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_get_y_rotation as *const ()).method(
            context,
            c"Camera",
            c"float GetYRotation()",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_set_y_rotation as *const ()).method(
            context,
            c"Camera",
            c"void SetYRotation(float)",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_get_z_rotation as *const ()).method(
            context,
            c"Camera",
            c"float GetZRotation()",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_set_z_rotation as *const ()).method(
            context,
            c"Camera",
            c"void SetZRotation(float)",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_get_pos as *const ()).method(
            context,
            c"Camera",
            c"vec3 GetPos()",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_get_up_vector as *const ()).method(
            context,
            c"Camera",
            c"vec3 GetUpVector()",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_set_pos as *const ()).method(
            context,
            c"Camera",
            c"void SetPos(vec3)",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_set_facing as *const ()).method(
            context,
            c"Camera",
            c"void SetFacing(vec3)",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_set_up as *const ()).method(
            context,
            c"Camera",
            c"void SetUp(vec3)",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_calc_facing as *const ()).method(
            context,
            c"Camera",
            c"void CalcFacing()",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_set_velocity as *const ()).method(
            context,
            c"Camera",
            c"void SetVelocity(vec3)",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_look_at as *const ()).method(
            context,
            c"Camera",
            c"void LookAt(vec3 target)",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_set_fov as *const ()).method(
            context,
            c"Camera",
            c"void SetFOV(float)",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_get_fov as *const ()).method(
            context,
            c"Camera",
            c"float GetFOV()",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_get_auto_camera as *const ()).method(
            context,
            c"Camera",
            c"bool GetAutoCamera()",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_set_distance as *const ()).method(
            context,
            c"Camera",
            c"void SetDistance(float)",
            Some(c"From orbit point, for chase camera"),
        );
        HostCall::ObjectFirst(self::as_meta_camera_set_interp_steps as *const ()).method(
            context,
            c"Camera",
            c"void SetInterpSteps(int)",
            Some(c"Number of time steps between camera updates"),
        );
        HostCall::ObjectFirst(self::as_meta_camera_get_flags as *const ()).method(
            context,
            c"Camera",
            c"int GetFlags()",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_set_flags as *const ()).method(
            context,
            c"Camera",
            c"void SetFlags(int)",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_calc_up as *const ()).method(
            context,
            c"Camera",
            c"void CalcUp()",
            None,
        );
        HostCall::ObjectFirst(self::as_meta_camera_set_dof as *const ()).method(
            context,
            c"Camera",
            c"void SetDOF(float near_blur, float near_dist, float near_transition, float far_blur, float far_dist, float far_transition)",
            None,
        );
        ffi::as_context_docs_close_brace(context);
        ffi::as_context_register_global_property(
            context,
            c_text(c"Camera camera"),
            if !mo.is_null() {
                mo.add(MOVEMENT_OBJECT_CAMERA_ID)
            } else {
                ffi::global_zero_camera_id()
            },
        );
        HostCall::Cdecl(self::get_splitscreen as *const ()).function(
            context,
            c"bool GetSplitscreen()",
            None,
        );
        HostCall::Cdecl(self::get_blood_level as *const ()).function(
            context,
            c"int GetBloodLevel()",
            None,
        );
        HostCall::Cdecl(self::get_blood_tint as *const ()).function(
            context,
            c"const vec3 &GetBloodTint()",
            None,
        );
        ffi::as_context_register_enum(context, c_text(c"CameraFlags"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"CameraFlags"),
            c_text(c"kEditorCamera"),
            K_EDITOR_CAMERA as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"CameraFlags"),
            c_text(c"kPreviewCamera"),
            K_PREVIEW_CAMERA as i32,
        );
        ffi::as_context_docs_close_brace(context);
    }
}

// AttachActiveCamera
pub(crate) unsafe extern "C" fn attach_active_camera(context: Ptr) {
    unsafe {
        ffi::attach_movement_object_camera(context, NULL);
    }
}

// ASAllowsSoloCinematics
pub(crate) unsafe extern "C" fn as_allows_solo_cinematics() -> bool {
    unsafe { ffi::online_allows_solo_cinematics(ffi::online_instance()) }
}

// ASTimedSlowMotion
pub(crate) unsafe extern "C" fn as_timed_slow_motion(
    target_time_scale: f32,
    how_long: f32,
    delay: f32,
) {
    unsafe {
        if !ffi::as_allows_solo_cinematics() {
            return;
        }
        ffi::timer_add_timed_slow_motion_layer(
            ffi::global_game_timer(),
            target_time_scale,
            how_long,
            delay,
        );
    }
}

// GetPerformanceCounter
pub(crate) unsafe extern "C" fn get_performance_counter() -> u64 {
    lichenthrope_platform::nanos()
}

// GetPerformanceFrequency
pub(crate) unsafe extern "C" fn get_performance_frequency() -> u64 {
    1_000_000_000
}

// GetMenuPaused
pub(crate) unsafe extern "C" fn get_menu_paused() -> bool {
    unsafe {
        *ffi::engine_instance()
            .add(ENGINE_MENU_PAUSED)
            .cast::<bool>()
    }
}

// AttachTimer
pub(crate) unsafe extern "C" fn attach_timer(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::as_allows_solo_cinematics as *const ()).function(
            context,
            c"bool AllowsSoloCinematics()",
            None,
        );
        ffi::as_context_register_global_property_2(
            context,
            c_text(c"float time_step"),
            ffi::global_game_timer().add(TIMER_TIMESTEP),
            c_text(c"Time in seconds between engine time steps"),
        );
        ffi::as_context_register_global_property_2(
            context,
            c_text(c"float the_time"),
            ffi::global_game_timer().add(TIMER_GAME_TIME),
            c_text(c"The current time in seconds since engine started (in-game time)"),
        );
        ffi::as_context_register_global_property_2(
            context,
            c_text(c"float ui_time"),
            ffi::global_ui_timer().add(TIMER_GAME_TIME),
            c_text(c"The current time in seconds since engine started (absolute time)"),
        );
        HostCall::Cdecl(self::as_timed_slow_motion as *const ()).function(
            context,
            c"void TimedSlowMotion(float target_time_scale, float how_long, float delay)",
            Some(c"Used to trigger brief periods of slow motion"),
        );
        HostCall::Cdecl(self::get_performance_counter as *const ()).function(
            context,
            c"uint64 GetPerformanceCounter()",
            Some(c"Get high precision time info for profiling"),
        );
        HostCall::Cdecl(self::get_performance_frequency as *const ()).function(
            context,
            c"uint64 GetPerformanceFrequency()",
            Some(c"Used to convert PerformanceCounter into seconds"),
        );
        HostCall::Cdecl(self::get_menu_paused as *const ()).function(
            context,
            c"bool GetMenuPaused()",
            Some(c"Is game paused by a menu"),
        );
    }
}

// AttachPhysics
pub(crate) unsafe extern "C" fn attach_physics(context: Ptr) {
    unsafe {
        let physics: Ptr = ffi::physics_instance();
        ffi::as_context_register_object_type(
            context,
            c_text(c"Physics"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOHANDLE as i32)) as u32,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"Physics"),
            c_text(c"vec3 gravity_vector"),
            PHYSICS_GRAVITY as i32,
        );
        ffi::as_context_docs_close_brace(context);
        ffi::as_context_register_global_property(context, c_text(c"Physics physics"), physics);
    }
}

// ASPlaySound
pub(crate) unsafe extern "C" fn as_play_sound(path: Ptr) -> i32 {
    unsafe {
        let spi_storage = std::pin::pin!(Storage::<136>::new(Some(ffi::drop_sound_play_info)));
        let spi = spi_storage.create(|dst| {
            ffi::init_sound_play_info(dst);
        });
        ffi::basic_string_assign(spi.add(SOUND_PLAY_INFO_PATH), path);
        *spi.add(SOUND_PLAY_INFO_FLAGS).cast::<u8>() =
            ((*spi.add(SOUND_PLAY_INFO_FLAGS).cast::<u8>() as i32) | (K_RELATIVE as i32)) as u8;
        let handle: i32 = ffi::threaded_sound_create_handle(
            ffi::engine_get_sound(ffi::engine_instance()),
            c_text(c"ASPlaySound"),
        ) as i32;
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<136>::new(Some(ffi::drop_sound_play_info)));
            ffi::threaded_sound_play(
                ffi::engine_get_sound(ffi::engine_instance()),
                tmp.put(handle as u64),
                tmp_2.create(|dst| {
                    ffi::init_sound_play_info_2(dst, spi);
                }),
            );
        }
        handle
    }
}

// ASPlaySoundLoop
pub(crate) unsafe extern "C" fn as_play_sound_loop(path: Ptr, gain: f32) -> i32 {
    unsafe {
        let spi_storage = std::pin::pin!(Storage::<136>::new(Some(ffi::drop_sound_play_info)));
        let spi = spi_storage.create(|dst| {
            ffi::init_sound_play_info(dst);
        });
        ffi::basic_string_assign(spi.add(SOUND_PLAY_INFO_PATH), path);
        *spi.add(SOUND_PLAY_INFO_FLAGS).cast::<u8>() =
            ((*spi.add(SOUND_PLAY_INFO_FLAGS).cast::<u8>() as i32) | (K_RELATIVE as i32)) as u8;
        *spi.add(SOUND_PLAY_INFO_LOOPING).cast::<bool>() = true;
        *spi.add(SOUND_PLAY_INFO_VOLUME).cast::<f32>() = gain;
        let handle: i32 = ffi::threaded_sound_create_handle(
            ffi::engine_get_sound(ffi::engine_instance()),
            c_text(c"ASPlaySoundLoop"),
        ) as i32;
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<136>::new(Some(ffi::drop_sound_play_info)));
            ffi::threaded_sound_play(
                ffi::engine_get_sound(ffi::engine_instance()),
                tmp.put(handle as u64),
                tmp_2.create(|dst| {
                    ffi::init_sound_play_info_2(dst, spi);
                }),
            );
        }
        handle
    }
}

// ASPlaySoundLoopAtLocation
pub(crate) unsafe extern "C" fn as_play_sound_loop_at_location(
    path: Ptr,
    mut pos: view::Components<3>,
    gain: f32,
) -> i32 {
    let pos: Ptr = std::ptr::from_mut(&mut pos).cast();
    unsafe {
        let spi_storage = std::pin::pin!(Storage::<136>::new(Some(ffi::drop_sound_play_info)));
        let spi = spi_storage.create(|dst| {
            ffi::init_sound_play_info(dst);
        });
        ffi::basic_string_assign(spi.add(SOUND_PLAY_INFO_PATH), path);
        *spi.add(SOUND_PLAY_INFO_LOOPING).cast::<bool>() = true;
        *spi.add(SOUND_PLAY_INFO_VOLUME).cast::<f32>() = gain;
        view::Components::<3>::load(pos).store(spi.add(SOUND_PLAY_INFO_POSITION));
        let handle: i32 = ffi::threaded_sound_create_handle(
            ffi::engine_get_sound(ffi::engine_instance()),
            c_text(c"ASPlaySoundLoopAtLocation"),
        ) as i32;
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<136>::new(Some(ffi::drop_sound_play_info)));
            ffi::threaded_sound_play(
                ffi::engine_get_sound(ffi::engine_instance()),
                tmp.put(handle as u64),
                tmp_2.create(|dst| {
                    ffi::init_sound_play_info_2(dst, spi);
                }),
            );
        }
        handle
    }
}

// ASPlaySoundAtLocation
pub(crate) unsafe extern "C" fn as_play_sound_at_location(
    path: Ptr,
    mut location: view::Components<3>,
) -> i32 {
    let location: Ptr = std::ptr::from_mut(&mut location).cast();
    unsafe {
        let online: Ptr = ffi::online_instance();
        if ffi::online_should_share_sound(online) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                ffi::online_send(
                    online,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, path);
                    }),
                    tmp_2.create(|dst| {
                        copy_bytes(location, dst, 12);
                    }),
                );
            }
        }
        let spi_storage = std::pin::pin!(Storage::<136>::new(Some(ffi::drop_sound_play_info)));
        let spi = spi_storage.create(|dst| {
            ffi::init_sound_play_info(dst);
        });
        ffi::basic_string_assign(spi.add(SOUND_PLAY_INFO_PATH), path);
        view::Components::<3>::load(location).store(spi.add(SOUND_PLAY_INFO_POSITION));
        let handle: i32 = ffi::threaded_sound_create_handle(
            ffi::engine_get_sound(ffi::engine_instance()),
            c_text(c"ASPlaySoundAtLocation"),
        ) as i32;
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<136>::new(Some(ffi::drop_sound_play_info)));
            ffi::threaded_sound_play(
                ffi::engine_get_sound(ffi::engine_instance()),
                tmp_3.put(handle as u64),
                tmp_4.create(|dst| {
                    ffi::init_sound_play_info_2(dst, spi);
                }),
            );
        }
        handle
    }
}

// ASPlaySoundGroupRelative
pub(crate) unsafe extern "C" fn as_play_sound_group_relative(path: Ptr) -> i32 {
    unsafe {
        // Overgrowth Online: not sent. A sound without a place is for this machine's player
        // (stings, ambience): every machine plays its own, guests heard the host's too
        let sgr_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let sgr = sgr_storage.create(|dst| {
            ffi::asset_manager_load_sync(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                path,
            );
        });
        let sgpi_storage =
            std::pin::pin!(Storage::<208>::new(Some(ffi::drop_sound_group_play_info)));
        let sgpi = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            sgpi_storage.create(|dst| {
                ffi::init_sound_group_play_info(
                    dst,
                    ffi::asset_ref_star(sgr),
                    tmp.create(|dst| {
                        (view::Components::<3>::splat(0.0f32)).store(dst);
                    }),
                );
            })
        };
        *sgpi.add(SOUND_GROUP_PLAY_INFO_FLAGS).cast::<u8>() =
            ((*sgpi.add(SOUND_GROUP_PLAY_INFO_FLAGS).cast::<u8>() as i32) | (K_RELATIVE as i32))
                as u8;
        let handle: i32 = ffi::threaded_sound_create_handle(
            ffi::engine_get_sound(ffi::engine_instance()),
            c_text(c"ASPlaySoundGroupRelative"),
        ) as i32;
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::threaded_sound_play_group(
                ffi::engine_get_sound(ffi::engine_instance()),
                tmp_2.put(handle as u64),
                sgpi,
            );
        }
        handle
    }
}

// ASPlaySoundGroupRelativeGain
pub(crate) unsafe extern "C" fn as_play_sound_group_relative_gain(path: Ptr, gain: f32) -> i32 {
    unsafe {
        let sgr_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let sgr = sgr_storage.create(|dst| {
            ffi::asset_manager_load_sync(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                path,
            );
        });
        let sgpi_storage =
            std::pin::pin!(Storage::<208>::new(Some(ffi::drop_sound_group_play_info)));
        let sgpi = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            sgpi_storage.create(|dst| {
                ffi::init_sound_group_play_info(
                    dst,
                    ffi::asset_ref_star(sgr),
                    tmp.create(|dst| {
                        (view::Components::<3>::splat(0.0f32)).store(dst);
                    }),
                );
            })
        };
        *sgpi.add(SOUND_GROUP_PLAY_INFO_FLAGS).cast::<u8>() =
            ((*sgpi.add(SOUND_GROUP_PLAY_INFO_FLAGS).cast::<u8>() as i32) | (K_RELATIVE as i32))
                as u8;
        *sgpi.add(SOUND_GROUP_PLAY_INFO_GAIN).cast::<f32>() = gain;
        let handle: i32 = ffi::threaded_sound_create_handle(
            ffi::engine_get_sound(ffi::engine_instance()),
            c_text(c"ASPlaySoundGroupRelativeGain"),
        ) as i32;
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::threaded_sound_play_group(
                ffi::engine_get_sound(ffi::engine_instance()),
                tmp_2.put(handle as u64),
                sgpi,
            );
        }
        handle
    }
}

// ASPlaySoundGroup
pub(crate) unsafe extern "C" fn as_play_sound_group(
    path: Ptr,
    mut location: view::Components<3>,
) -> i32 {
    let location: Ptr = std::ptr::from_mut(&mut location).cast();
    unsafe {
        let online: Ptr = ffi::online_instance();
        if ffi::online_should_share_sound(online) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                ffi::online_send_2(
                    online,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, path);
                    }),
                    tmp_2.create(|dst| {
                        copy_bytes(location, dst, 12);
                    }),
                );
            }
        }
        let handle: i32 = ffi::threaded_sound_create_handle(
            ffi::engine_get_sound(ffi::engine_instance()),
            c_text(c"ASPlaySoundGroup"),
        ) as i32;
        let sgr_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let sgr = sgr_storage.create(|dst| {
            ffi::asset_manager_load_sync(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                path,
            );
        });
        let sgpi_storage =
            std::pin::pin!(Storage::<208>::new(Some(ffi::drop_sound_group_play_info)));
        let sgpi = sgpi_storage.create(|dst| {
            ffi::init_sound_group_play_info(dst, ffi::asset_ref_star(sgr), location);
        });
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::threaded_sound_play_group(
                ffi::engine_get_sound(ffi::engine_instance()),
                tmp_3.put(handle as u64),
                sgpi,
            );
        }
        handle
    }
}

// ASPlaySoundGroupPriority
pub(crate) unsafe extern "C" fn as_play_sound_group_priority(
    path: Ptr,
    mut location: view::Components<3>,
    priority: i32,
) -> i32 {
    let location: Ptr = std::ptr::from_mut(&mut location).cast();
    unsafe {
        let online: Ptr = ffi::online_instance();
        if ffi::online_should_share_sound(online) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                ffi::online_send_3(
                    online,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, path);
                    }),
                    tmp_2.create(|dst| {
                        copy_bytes(location, dst, 12);
                    }),
                    priority,
                );
            }
        }
        let sgr_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let sgr = sgr_storage.create(|dst| {
            ffi::asset_manager_load_sync(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                path,
            );
        });
        let sgpi_storage =
            std::pin::pin!(Storage::<208>::new(Some(ffi::drop_sound_group_play_info)));
        let sgpi = sgpi_storage.create(|dst| {
            ffi::init_sound_group_play_info(dst, ffi::asset_ref_star(sgr), location);
        });
        *sgpi.add(SOUND_GROUP_PLAY_INFO_PRIORITY).cast::<u8>() = priority as u8;
        let handle: i32 = ffi::threaded_sound_create_handle(
            ffi::engine_get_sound(ffi::engine_instance()),
            c_text(c"ASPlaySoundGroupPriority"),
        ) as i32;
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::threaded_sound_play_group(
                ffi::engine_get_sound(ffi::engine_instance()),
                tmp_3.put(handle as u64),
                sgpi,
            );
        }
        handle
    }
}

// ASPlaySoundGroupGain
pub(crate) unsafe extern "C" fn as_play_sound_group_gain(
    path: Ptr,
    mut location: view::Components<3>,
    gain: f32,
) -> i32 {
    let location: Ptr = std::ptr::from_mut(&mut location).cast();
    unsafe {
        let online: Ptr = ffi::online_instance();
        if ffi::online_should_share_sound(online) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                ffi::online_send_4(
                    online,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, path);
                    }),
                    tmp_2.create(|dst| {
                        copy_bytes(location, dst, 12);
                    }),
                    gain,
                );
            }
        }
        let sgr_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let sgr = sgr_storage.create(|dst| {
            ffi::asset_manager_load_sync(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                path,
            );
        });
        let sgpi_storage =
            std::pin::pin!(Storage::<208>::new(Some(ffi::drop_sound_group_play_info)));
        let sgpi = sgpi_storage.create(|dst| {
            ffi::init_sound_group_play_info(dst, ffi::asset_ref_star(sgr), location);
        });
        *sgpi.add(SOUND_GROUP_PLAY_INFO_GAIN).cast::<f32>() = gain;
        let handle: i32 = ffi::threaded_sound_create_handle(
            ffi::engine_get_sound(ffi::engine_instance()),
            c_text(c"ASPlaySoundGroupGain"),
        ) as i32;
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::threaded_sound_play_group(
                ffi::engine_get_sound(ffi::engine_instance()),
                tmp_3.put(handle as u64),
                sgpi,
            );
        }
        handle
    }
}

// ASSetRemoteAirWhoosh
pub(crate) unsafe extern "C" fn as_set_remote_air_whoosh(id: i32, volume: f32, pitch: f32) {
    unsafe {
        // Overgrowth Online: not sent. A player's own machine runs its character and its
        // whoosh (the host's copy of a guest's character set the guest's from the stream)
        if ffi::online_is_active(ffi::online_instance()) {
            return;
        }
        // Send the whoosh to the client
        {
            let range1: Ptr = (*ffi::online_instance()
                .add(ONLINE_ONLINE_SESSION)
                .cast::<Ptr>())
            .add(ONLINE_SESSION_PLAYER_STATES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::unordered_map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::unordered_map_end(dst, range1);
            });
            'cycle_1: while ffi::std_detail_different(begin1, end1) {
                {
                    let it: Ptr = ffi::node_iterator_star(begin1);
                    {
                        if *it
                            .add(PAIR_SECOND_3)
                            .add(PLAYER_STATE_OBJECT_ID)
                            .cast::<i32>()
                            == id
                        {
                            let peer: Ptr = ffi::online_get_peer_from_id(
                                ffi::online_instance(),
                                *it.add(PAIR_FIRST).cast::<u32>() as u8,
                            );
                            if peer != NULL {
                                ffi::online_send_to(
                                    ffi::online_instance(),
                                    *peer.add(PEER_CONN_ID).cast::<u8>(),
                                    volume,
                                    pitch,
                                );
                            } else {
                                {
                                    crate::logging::Line::new(WARNING, b"as", b"economy_scripts.cpp", 2317)
                                        .bytes(b"Tried ASSetRemoteAirWhoosh(). We managed to find I PlayerState, but couldn't resolve a peer.")
                                        .newline();
                                }
                            }
                            break 'cycle_1;
                        }
                    }
                }
                ffi::node_iterator_next(begin1);
            }
        }
    }
}

// ASSetAirWhoosh
pub(crate) unsafe extern "C" fn as_set_air_whoosh(volume: f32, pitch: f32) {
    if !crate::spectator::pawn_audio() {
        return;
    }
    unsafe {
        ffi::threaded_sound_set_air_whoosh(
            ffi::engine_get_sound(ffi::engine_instance()),
            volume,
            pitch,
        );
    }
}

// ASUpdateListener
pub(crate) unsafe extern "C" fn as_update_listener(
    pos: view::Components<3>,
    vel: view::Components<3>,
    facing: view::Components<3>,
    up: view::Components<3>,
) {
    // The rendered eye owns the only listener throughout a film. Script
    // updates can arrive from several recorded players on the same tick.
    if !crate::spectator::active() {
        unsafe {
            ffi::threaded_sound_update_listener(
                ffi::engine_get_sound(ffi::engine_instance()),
                pos,
                vel,
                facing,
                up,
            );
        }
    }
}

// ASStopSound
pub(crate) unsafe extern "C" fn as_stop_sound(which: i32) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::threaded_sound_stop(
                ffi::engine_get_sound(ffi::engine_instance()),
                tmp.put(which as u64),
            );
        }
    }
}

// ASSetSoundGain
pub(crate) unsafe extern "C" fn as_set_sound_gain(which: i32, gain: f32) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::threaded_sound_set_volume(
                ffi::engine_get_sound(ffi::engine_instance()),
                tmp.put(which as u64),
                gain,
            );
        }
    }
}

// ASSetSoundPitch
pub(crate) unsafe extern "C" fn as_set_sound_pitch(which: i32, pitch: f32) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::threaded_sound_set_pitch(
                ffi::engine_get_sound(ffi::engine_instance()),
                tmp.put(which as u64),
                pitch,
            );
        }
    }
}

// ASSetSoundPosition
pub(crate) unsafe extern "C" fn as_set_sound_position(which: i32, mut pos: view::Components<3>) {
    let pos: Ptr = std::ptr::from_mut(&mut pos).cast();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::threaded_sound_set_position(
                ffi::engine_get_sound(ffi::engine_instance()),
                tmp.put(which as u64),
                pos,
            );
        }
    }
}

// ASPlaySong
pub(crate) unsafe extern "C" fn as_play_song(type_value: Ptr) {
    unsafe {
        ffi::threaded_sound_transition_to_song(
            ffi::engine_get_sound(ffi::engine_instance()),
            type_value,
        );
    }
}

// ASQueueSegment
pub(crate) unsafe extern "C" fn as_queue_segment(name: Ptr) {
    unsafe {
        ffi::threaded_sound_queue_segment(ffi::engine_get_sound(ffi::engine_instance()), name);
    }
}

// ASPlaySegment
pub(crate) unsafe extern "C" fn as_play_segment(name: Ptr) {
    unsafe {
        ffi::threaded_sound_transition_to_segment(
            ffi::engine_get_sound(ffi::engine_instance()),
            name,
        );
    }
}

// ASAddMusic
pub(crate) unsafe extern "C" fn as_add_music(path: Ptr) -> bool {
    unsafe {
        let p_storage = std::pin::pin!(Storage::<4108>::new(None));
        let p = p_storage.create(|dst| {
            ffi::find_file_path_3(dst, path);
        });
        if *p.add(PATH_VALID).cast::<bool>() {
            ffi::threaded_sound_add_music(ffi::engine_get_sound(ffi::engine_instance()), p);
            true
        } else {
            {
                crate::logging::Line::new(ERROR, b"as", b"economy_scripts.cpp", 2366)
                    .bytes(b"Invalid path, can't load music")
                    .path(&*(p).cast::<crate::AssetPath>())
                    .newline();
            }
            false
        }
    }
}

// ASRemoveMusic
pub(crate) unsafe extern "C" fn as_remove_music(path: Ptr) -> bool {
    unsafe {
        let p_storage = std::pin::pin!(Storage::<4108>::new(None));
        let p = p_storage.create(|dst| {
            ffi::find_file_path_3(dst, path);
        });
        if *p.add(PATH_VALID).cast::<bool>() {
            ffi::threaded_sound_remove_music(ffi::engine_get_sound(ffi::engine_instance()), p);
            true
        } else {
            {
                crate::logging::Line::new(ERROR, b"as", b"economy_scripts.cpp", 2377)
                    .bytes(b"Invalid path, can't remove music")
                    .path(&*(p).cast::<crate::AssetPath>())
                    .newline();
            }
            false
        }
    }
}

// ASSetSegment
pub(crate) unsafe extern "C" fn as_set_segment(name: Ptr) {
    unsafe {
        ffi::threaded_sound_set_segment(ffi::engine_get_sound(ffi::engine_instance()), name);
    }
}

// ASGetSegment
pub(crate) unsafe extern "C" fn as_get_segment(output: Ptr) -> Ptr {
    unsafe {
        ffi::threaded_sound_get_segment(output, ffi::engine_get_sound(ffi::engine_instance()));
        output
    }
}

// ASSetSong
pub(crate) unsafe extern "C" fn as_set_song(name: Ptr) {
    unsafe {
        ffi::threaded_sound_set_song(ffi::engine_get_sound(ffi::engine_instance()), name);
    }
}

// ASGetSong
pub(crate) unsafe extern "C" fn as_get_song(output: Ptr) -> Ptr {
    unsafe {
        ffi::threaded_sound_get_song_name(output, ffi::engine_get_sound(ffi::engine_instance()));
        output
    }
}

// ASGetLayerNames
pub(crate) unsafe extern "C" fn as_get_layer_names() -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<string>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let layer_gains_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let layer_gains = layer_gains_storage.create(|dst| {
            ffi::threaded_sound_get_layer_gains(dst, ffi::engine_get_sound(ffi::engine_instance()));
        });
        ffi::c_script_array_reserve(array, ffi::map_size(layer_gains) as u32);
        let layerit_storage = std::pin::pin!(Storage::<8>::new(None));
        let layerit = layerit_storage.create(|dst| {
            ffi::map_begin_2(dst, layer_gains);
        });
        while {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_4(
                layerit,
                tmp_2.create(|dst| {
                    ffi::map_end_3(dst, layer_gains);
                }),
            )
        } {
            {
                ffi::c_script_array_insert_last(
                    array,
                    ffi::rb_tree_iterator_get_2(layerit).add(PAIR_FIRST_2),
                );
            }
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                tmp.create(|dst| {
                    ffi::rb_tree_iterator_next_2(dst, layerit, 0i32);
                });
            }
        }
        array
    }
}

// ASSetLayerGain
pub(crate) unsafe extern "C" fn as_set_layer_gain(layer: Ptr, gain: f32) {
    unsafe {
        ffi::threaded_sound_set_layer_gain(
            ffi::engine_get_sound(ffi::engine_instance()),
            layer,
            gain,
        );
    }
}

// ASGetLayerGain
pub(crate) unsafe extern "C" fn as_get_layer_gain(layer: Ptr) -> f32 {
    unsafe {
        let layer_gains_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let layer_gains = layer_gains_storage.create(|dst| {
            ffi::threaded_sound_get_layer_gains(dst, ffi::engine_get_sound(ffi::engine_instance()));
        });
        let layerit_storage = std::pin::pin!(Storage::<8>::new(None));
        let layerit = layerit_storage.create(|dst| {
            ffi::map_find_2(dst, layer_gains, layer);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_4(
                layerit,
                tmp.create(|dst| {
                    ffi::map_end_3(dst, layer_gains);
                }),
            )
        } {
            *ffi::rb_tree_iterator_get_2(layerit)
                .add(PAIR_SECOND_4)
                .cast::<f32>()
        } else {
            0.0f32
        }
    }
}

// ASReloadMods
pub(crate) unsafe extern "C" fn as_reload_mods() {
    unsafe {
        ffi::mod_loading_reload(ffi::mod_loading_instance());
    }
}

// AttachSound
pub(crate) unsafe extern "C" fn attach_sound(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::as_update_listener as *const ()).function(
            context,
            c"void UpdateListener(vec3 pos, vec3 vel, vec3 facing, vec3 up)",
            None,
        );
        HostCall::Cdecl(self::as_play_sound as *const ()).function(
            context,
            c"int PlaySound(string path)",
            None,
        );
        HostCall::Cdecl(self::as_play_sound_loop as *const ()).function(
            context,
            c"int PlaySoundLoop(const string &in path, float gain)",
            None,
        );
        HostCall::Cdecl(self::as_play_sound_loop_at_location as *const ()).function(
            context,
            c"int PlaySoundLoopAtLocation(const string &in path, vec3 pos, float gain)",
            None,
        );
        HostCall::Cdecl(self::as_set_sound_gain as *const ()).function(
            context,
            c"void SetSoundGain(int handle, float gain)",
            None,
        );
        HostCall::Cdecl(self::as_set_sound_pitch as *const ()).function(
            context,
            c"void SetSoundPitch(int handle, float pitch)",
            None,
        );
        HostCall::Cdecl(self::as_set_sound_position as *const ()).function(
            context,
            c"void SetSoundPosition(int handle, vec3 pos)",
            None,
        );
        HostCall::Cdecl(self::as_stop_sound as *const ()).function(
            context,
            c"void StopSound(int handle)",
            None,
        );
        HostCall::Cdecl(self::as_play_sound_at_location as *const ()).function(
            context,
            c"int PlaySound(string path, vec3 position)",
            None,
        );
        HostCall::Cdecl(self::as_play_sound_group_relative as *const ()).function(
            context,
            c"int PlaySoundGroup(string path)",
            None,
        );
        HostCall::Cdecl(self::as_play_sound_group_relative_gain as *const ()).function(
            context,
            c"int PlaySoundGroup(string path, float gain)",
            None,
        );
        HostCall::Cdecl(self::as_play_sound_group as *const ()).function(
            context,
            c"int PlaySoundGroup(string path, vec3 position)",
            None,
        );
        HostCall::Cdecl(self::as_play_sound_group_gain as *const ()).function(
            context,
            c"int PlaySoundGroup(string path, vec3 position, float gain)",
            None,
        );
        HostCall::Cdecl(self::as_play_sound_group_priority as *const ()).function(
            context,
            c"int PlaySoundGroup(string path, vec3 position, int priority)",
            None,
        );
        HostCall::Cdecl(self::as_set_air_whoosh as *const ()).function(
            context,
            c"void SetAirWhoosh(float volume, float pitch)",
            None,
        );
        HostCall::Cdecl(self::as_set_remote_air_whoosh as *const ()).function(
            context,
            c"void SetRemoteAirWhoosh(int id, float volume, float pitch)",
            None,
        );
        ffi::as_context_register_global_property(
            context,
            c_text(c"const int _sound_priority_max"),
            {
                static CONSTANT: i32 = 0i32;
                (&raw const CONSTANT).cast_mut().cast::<u8>()
            },
        );
        ffi::as_context_register_global_property(
            context,
            c_text(c"const int _sound_priority_very_high"),
            {
                static CONSTANT: i32 = 1i32;
                (&raw const CONSTANT).cast_mut().cast::<u8>()
            },
        );
        ffi::as_context_register_global_property(
            context,
            c_text(c"const int _sound_priority_high"),
            {
                static CONSTANT: i32 = 2i32;
                (&raw const CONSTANT).cast_mut().cast::<u8>()
            },
        );
        ffi::as_context_register_global_property(
            context,
            c_text(c"const int _sound_priority_med"),
            {
                static CONSTANT: i32 = 3i32;
                (&raw const CONSTANT).cast_mut().cast::<u8>()
            },
        );
        ffi::as_context_register_global_property(
            context,
            c_text(c"const int _sound_priority_low"),
            {
                static CONSTANT: i32 = 4i32;
                (&raw const CONSTANT).cast_mut().cast::<u8>()
            },
        );
        HostCall::Cdecl(self::as_add_music as *const ()).function(
            context,
            c"bool AddMusic(const string& in)",
            None,
        );
        HostCall::Cdecl(self::as_remove_music as *const ()).function(
            context,
            c"bool RemoveMusic(const string& in)",
            None,
        );
        // Old music API (keep for backwards compatability)
        HostCall::Cdecl(self::as_play_song as *const ()).function(
            context,
            c"void PlaySong(const string& in)",
            None,
        );
        HostCall::Cdecl(self::as_set_song as *const ()).function(
            context,
            c"void SetSong(const string& in)",
            None,
        );
        HostCall::Cdecl(self::as_get_song as *const ()).function(
            context,
            c"string GetSong()",
            None,
        );
        HostCall::Cdecl(self::as_set_segment as *const ()).function(
            context,
            c"void SetSegment(const string& in)",
            None,
        );
        HostCall::Cdecl(self::as_queue_segment as *const ()).function(
            context,
            c"void QueueSegment(const string& in)",
            None,
        );
        HostCall::Cdecl(self::as_play_segment as *const ()).function(
            context,
            c"void PlaySegment(const string& in)",
            None,
        );
        HostCall::Cdecl(self::as_get_segment as *const ()).function(
            context,
            c"string GetSegment()",
            None,
        );
        HostCall::Cdecl(self::as_get_layer_names as *const ()).function(
            context,
            c"array<string>@ GetLayerNames()",
            None,
        );
        HostCall::Cdecl(self::as_set_layer_gain as *const ()).function(
            context,
            c"void SetLayerGain(const string &in layer, float gain)",
            None,
        );
        HostCall::Cdecl(self::as_get_layer_gain as *const ()).function(
            context,
            c"float GetLayerGain(const string &in layer)",
            None,
        );
        HostCall::Cdecl(self::as_reload_mods as *const ()).function(
            context,
            c"void ReloadMods()",
            None,
        );
    }
}

// ASMakeParticle
pub(crate) unsafe extern "C" fn as_make_particle(
    path: Ptr,
    mut pos: view::Components<3>,
    mut vel: view::Components<3>,
) -> u32 {
    let pos: Ptr = std::ptr::from_mut(&mut pos).cast();
    let vel: Ptr = std::ptr::from_mut(&mut vel).cast();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::particle_system_make_particle(
                *((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_PARTICLE_SYSTEM))
                    .cast::<Ptr>(),
                *ffi::global_the_scenegraph().cast::<Ptr>(),
                path,
                pos,
                vel,
                tmp.create(|dst| {
                    (view::Components::<3>::splat(1.0f32)).store(dst);
                }),
            )
        }
    }
}

// ASMakeParticleColor
pub(crate) unsafe extern "C" fn as_make_particle_color(
    path: Ptr,
    mut pos: view::Components<3>,
    mut vel: view::Components<3>,
    mut color: view::Components<3>,
) -> u32 {
    let pos: Ptr = std::ptr::from_mut(&mut pos).cast();
    let vel: Ptr = std::ptr::from_mut(&mut vel).cast();
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    unsafe {
        ffi::particle_system_make_particle(
            *((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_PARTICLE_SYSTEM))
                .cast::<Ptr>(),
            *ffi::global_the_scenegraph().cast::<Ptr>(),
            path,
            pos,
            vel,
            color,
        )
    }
}

// ASConnectParticles
pub(crate) unsafe extern "C" fn as_connect_particles(a: u32, b: u32) {
    unsafe {
        ffi::particle_system_connect_particles(
            *((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_PARTICLE_SYSTEM))
                .cast::<Ptr>(),
            a,
            b,
        );
    }
}

// ASTintParticle
pub(crate) unsafe extern "C" fn as_tint_particle(id: u32, color: Ptr) {
    unsafe {
        ffi::particle_system_tint_particle(
            *((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_PARTICLE_SYSTEM))
                .cast::<Ptr>(),
            id,
            color,
        );
    }
}

// AttachParticles
pub(crate) unsafe extern "C" fn attach_particles(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::as_connect_particles as *const ()).function(
            context,
            c"void ConnectParticles(uint32 id_a, uint32 id_b)",
            Some(c"Used for ribbon particles, like throat-cut blood"),
        );
        HostCall::Cdecl(self::as_make_particle as *const ()).function(
            context,
            c"uint32 MakeParticle(string path, vec3 pos, vec3 vel)",
            None,
        );
        HostCall::Cdecl(self::as_make_particle_color as *const ()).function(
            context,
            c"uint32 MakeParticle(string path, vec3 pos, vec3 vel, vec3 color)",
            None,
        );
        HostCall::Cdecl(self::as_tint_particle as *const ()).function(
            context,
            c"void TintParticle(uint32 id, const vec3 &in color)",
            None,
        );
    }
}

// ASStartStopwatch
pub(crate) unsafe extern "C" fn as_start_stopwatch() {
    crate::timeline::watch::start();
}

// AngelScript declares the duration in nanoseconds. Only the legacy
// engine entry point intentionally discards the result.
unsafe extern "C" fn lap_nanoseconds() -> u64 {
    crate::timeline::watch::lap()
}

// AttachStopwatch
pub(crate) unsafe extern "C" fn attach_stopwatch(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::as_start_stopwatch as *const ()).function(
            context,
            c"void StartStopwatch()",
            None,
        );
        HostCall::Cdecl(self::lap_nanoseconds as *const ()).function(
            context,
            c"uint64 StopAndReportStopwatch()",
            None,
        );
    }
}

// ASEnterTelemetryZone
pub(crate) unsafe extern "C" fn as_enter_telemetry_zone(_str_value: Ptr) {
    {}
}

// ASLeaveTelemetryZone
pub(crate) unsafe extern "C" fn as_leave_telemetry_zone() {
    {}
}

// AttachProfiler
pub(crate) unsafe extern "C" fn attach_profiler(context: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_global_function_this(
                context,
                c_text(c"void EnterTelemetryZone(const string& in name)"),
                tmp.create(|dst| {
                    crate::scripting::angelscript::callable::bound(dst, crate::scripting::angelscript::asprofiler::as_profiler_as_enter_telemetry_zone as *const () as Ptr);
                }),
                AS_CALL_THISCALL_ASGLOBAL,
                context.add(AS_CONTEXT_PROFILER),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_global_function_this(
                context,
                c_text(c"void LeaveTelemetryZone()"),
                tmp_2.create(|dst| {
                    crate::scripting::angelscript::callable::bound(dst, crate::scripting::angelscript::asprofiler::as_profiler_as_leave_telemetry_zone as *const () as Ptr);
                }),
                AS_CALL_THISCALL_ASGLOBAL,
                context.add(AS_CONTEXT_PROFILER),
            );
        }
    }
}

// AttachTelemetry
pub(crate) unsafe extern "C" fn attach_telemetry(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::as_enter_telemetry_zone as *const ()).function(
            context,
            c"void EnterTelemetryZone(const string& in name)",
            None,
        );
        HostCall::Cdecl(self::as_leave_telemetry_zone as *const ()).function(
            context,
            c"void LeaveTelemetryZone()",
            None,
        );
    }
}

// ASDebugDrawLine
pub(crate) unsafe extern "C" fn as_debug_draw_line(
    mut start: view::Components<3>,
    mut end: view::Components<3>,
    mut color: view::Components<3>,
    lifespan_int: i32,
) -> i32 {
    let start: Ptr = std::ptr::from_mut(&mut start).cast();
    let end: Ptr = std::ptr::from_mut(&mut end).cast();
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    unsafe {
        let lifespan: u32 = ffi::lifespan_from_int(lifespan_int);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::debug_draw_add_line(
                ffi::debug_draw_instance(),
                start,
                end,
                tmp.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(color).0;
                        view::Components::<4>([v[0], v[1], v[2], 1.0])
                    })
                    .store(dst);
                }),
                lifespan,
            )
        }
    }
}

// ASDebugDrawBillboard
pub(crate) unsafe extern "C" fn as_debug_draw_billboard(
    texture_path: Ptr,
    mut center: view::Components<3>,
    scale: f32,
    mut color: view::Components<4>,
    lifespan_int: i32,
) -> i32 {
    let center: Ptr = std::ptr::from_mut(&mut center).cast();
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    unsafe {
        let lifespan: u32 = ffi::lifespan_from_int(lifespan_int);
        let tex_ref_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
        let tex_ref = tex_ref_storage.create(|dst| {
            ffi::asset_manager_load_sync_2(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                texture_path,
            );
        });
        {
            let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::debug_draw_add_billboard(
                ffi::debug_draw_instance(),
                tmp.create(|dst| {
                    ffi::texture_asset_get_texture_ref(dst, ffi::asset_ref_get(tex_ref));
                }),
                center,
                scale,
                color,
                K_STRAIGHT_BLEND,
                lifespan,
            )
        }
    }
}

// ASDebugDrawLine2
pub(crate) unsafe extern "C" fn as_debug_draw_line2(
    mut start: view::Components<3>,
    mut end: view::Components<3>,
    mut color: view::Components<3>,
    mut color2: view::Components<3>,
    lifespan_int: i32,
) -> i32 {
    let start: Ptr = std::ptr::from_mut(&mut start).cast();
    let end: Ptr = std::ptr::from_mut(&mut end).cast();
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    let color2: Ptr = std::ptr::from_mut(&mut color2).cast();
    unsafe {
        let lifespan: u32 = ffi::lifespan_from_int(lifespan_int);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            ffi::debug_draw_add_line_2(
                ffi::debug_draw_instance(),
                start,
                end,
                tmp.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(color).0;
                        view::Components::<4>([v[0], v[1], v[2], 1.0])
                    })
                    .store(dst);
                }),
                tmp_2.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(color2).0;
                        view::Components::<4>([v[0], v[1], v[2], 1.0])
                    })
                    .store(dst);
                }),
                lifespan,
            )
        }
    }
}

// ASDebugDrawLine3
pub(crate) unsafe extern "C" fn as_debug_draw_line3(
    mut start: view::Components<3>,
    mut end: view::Components<3>,
    mut color: view::Components<4>,
    mut color2: view::Components<4>,
    lifespan_int: i32,
) -> i32 {
    let start: Ptr = std::ptr::from_mut(&mut start).cast();
    let end: Ptr = std::ptr::from_mut(&mut end).cast();
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    let color2: Ptr = std::ptr::from_mut(&mut color2).cast();
    unsafe {
        let lifespan: u32 = ffi::lifespan_from_int(lifespan_int);
        ffi::debug_draw_add_line_2(
            ffi::debug_draw_instance(),
            start,
            end,
            color,
            color2,
            lifespan,
        )
    }
}

// ASDebugDrawRibbon
pub(crate) unsafe extern "C" fn as_debug_draw_ribbon(
    mut start: view::Components<3>,
    mut end: view::Components<3>,
    mut color: view::Components<4>,
    mut color2: view::Components<4>,
    start_width: f32,
    end_width: f32,
    lifespan_int: i32,
) -> i32 {
    let start: Ptr = std::ptr::from_mut(&mut start).cast();
    let end: Ptr = std::ptr::from_mut(&mut end).cast();
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    let color2: Ptr = std::ptr::from_mut(&mut color2).cast();
    unsafe {
        let lifespan: u32 = ffi::lifespan_from_int(lifespan_int);
        ffi::debug_draw_add_ribbon(
            ffi::debug_draw_instance(),
            start,
            end,
            color,
            color2,
            start_width,
            end_width,
            lifespan,
        )
    }
}

// ASDebugDrawRibbon2
pub(crate) unsafe extern "C" fn as_debug_draw_ribbon2(lifespan_int: i32) -> i32 {
    unsafe {
        let lifespan: u32 = ffi::lifespan_from_int(lifespan_int);
        ffi::debug_draw_add_ribbon_2(ffi::debug_draw_instance(), lifespan)
    }
}

// ASDebugDrawColorRibbon
pub(crate) unsafe extern "C" fn as_debug_draw_color_ribbon(lifespan: i32) -> i32 {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::debug_draw_add_ribbon_3(
                ffi::debug_draw_instance(),
                ffi::lifespan_from_int(lifespan),
                tmp.put(DD_COLOR),
            )
        }
    }
}

// ASAddDebugDrawRibbonPoint
pub(crate) unsafe extern "C" fn as_add_debug_draw_ribbon_point(
    which: i32,
    mut pos: view::Components<3>,
    mut color: view::Components<4>,
    width: f32,
) {
    let pos: Ptr = std::ptr::from_mut(&mut pos).cast();
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    unsafe {
        let element: Ptr = ffi::debug_draw_get_element(ffi::debug_draw_instance(), which);
        let ribbon: Ptr = element;
        ffi::debug_draw_ribbon_add_point(ribbon, pos, color, width);
    }
}

// ASDebugDrawLines
pub(crate) unsafe extern "C" fn as_debug_draw_lines(
    array: Ptr,
    mut color: view::Components<4>,
    lifespan_int: i32,
) -> i32 {
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    unsafe {
        let data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let data = data_storage.create(|dst| {
            ffi::init_vector_4(dst);
        });
        ffi::vector_reserve(data, (ffi::c_script_array_get_size(array) as i32) as u64);
        {
            let mut n: i32 = 0i32;
            while n < (ffi::c_script_array_get_size(array) as i32) {
                {
                    ffi::vector_push_back(data, ffi::c_script_array_at(array, n as u32));
                }
                n = n.wrapping_add(1i32);
            }
        }
        let lifespan: u32 = ffi::lifespan_from_int(lifespan_int);
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::debug_draw_add_lines(
                ffi::debug_draw_instance(),
                data,
                color,
                lifespan,
                tmp.put(DD_NO_FLAG),
            )
        }
    }
}

// ASDebugDrawText
pub(crate) unsafe extern "C" fn as_debug_draw_text(
    mut pos: view::Components<3>,
    text: Ptr,
    mut scale: f32,
    screen_space: bool,
    lifespan_int: i32,
) -> i32 {
    let pos: Ptr = std::ptr::from_mut(&mut pos).cast();
    unsafe {
        let lifespan: u32 = ffi::lifespan_from_int(lifespan_int);
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            ffi::debug_draw_add_text(
                ffi::debug_draw_instance(),
                pos,
                text,
                (&raw mut scale).cast::<u8>(),
                lifespan,
                if screen_space {
                    tmp.put(DD_SCREEN_SPACE)
                } else {
                    tmp_2.put(DD_NO_FLAG)
                },
            )
        }
    }
}

// ASDebugSetPosition
// Scripts use an int here. A C++ bool only guarantees the value of the
// low byte of the result register. Keep the engine signature and widen
// explicitly before giving the result to the script interpreter.
unsafe extern "C" fn script_debug_set_position(id: i32, pos: view::Components<3>) -> i32 {
    i32::from(unsafe { as_debug_set_position(id, pos) })
}

pub(crate) unsafe extern "C" fn as_debug_set_position(
    id: i32,
    mut pos: view::Components<3>,
) -> bool {
    let pos: Ptr = std::ptr::from_mut(&mut pos).cast();
    unsafe { ffi::debug_draw_set_position(ffi::debug_draw_instance(), id, pos) }
}

// ASDebugDrawSphere
pub(crate) unsafe extern "C" fn as_debug_draw_sphere(
    mut pos: view::Components<3>,
    radius: f32,
    mut color: view::Components<3>,
    lifespan_int: i32,
) -> i32 {
    let pos: Ptr = std::ptr::from_mut(&mut pos).cast();
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    unsafe {
        let lifespan: u32 = ffi::lifespan_from_int(lifespan_int);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::debug_draw_add_wire_sphere(
                ffi::debug_draw_instance(),
                pos,
                radius,
                tmp.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(color).0;
                        view::Components::<4>([v[0], v[1], v[2], 1.0])
                    })
                    .store(dst);
                }),
                lifespan,
            )
        }
    }
}

// ASDebugDrawWireMesh
pub(crate) unsafe extern "C" fn as_debug_draw_wire_mesh(
    path: Ptr,
    transform: Ptr,
    mut color: view::Components<4>,
    lifespan_int: i32,
) -> i32 {
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    unsafe {
        let lifespan: u32 = ffi::lifespan_from_int(lifespan_int);
        ffi::debug_draw_add_wire_mesh(ffi::debug_draw_instance(), path, transform, color, lifespan)
    }
}

// ASDebugDrawScaledSphere
pub(crate) unsafe extern "C" fn as_debug_draw_scaled_sphere(
    mut pos: view::Components<3>,
    radius: f32,
    mut scale: view::Components<3>,
    mut color: view::Components<3>,
    lifespan_int: i32,
) -> i32 {
    let pos: Ptr = std::ptr::from_mut(&mut pos).cast();
    let scale: Ptr = std::ptr::from_mut(&mut scale).cast();
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    unsafe {
        let lifespan: u32 = ffi::lifespan_from_int(lifespan_int);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::debug_draw_add_wire_scaled_sphere(
                ffi::debug_draw_instance(),
                pos,
                radius,
                scale,
                tmp.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(color).0;
                        view::Components::<4>([v[0], v[1], v[2], 1.0])
                    })
                    .store(dst);
                }),
                lifespan,
            )
        }
    }
}

// ASDebugDrawScaledSphere2
pub(crate) unsafe extern "C" fn as_debug_draw_scaled_sphere2(
    mut pos: view::Components<3>,
    radius: f32,
    mut scale: view::Components<3>,
    mut color: view::Components<4>,
    lifespan_int: i32,
) -> i32 {
    let pos: Ptr = std::ptr::from_mut(&mut pos).cast();
    let scale: Ptr = std::ptr::from_mut(&mut scale).cast();
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    unsafe {
        let lifespan: u32 = ffi::lifespan_from_int(lifespan_int);
        ffi::debug_draw_add_wire_scaled_sphere(
            ffi::debug_draw_instance(),
            pos,
            radius,
            scale,
            color,
            lifespan,
        )
    }
}

// ASDebugDrawCylinder
pub(crate) unsafe extern "C" fn as_debug_draw_cylinder(
    mut pos: view::Components<3>,
    radius: f32,
    height: f32,
    mut color: view::Components<3>,
    lifespan_int: i32,
) -> i32 {
    let pos: Ptr = std::ptr::from_mut(&mut pos).cast();
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    unsafe {
        let lifespan: u32 = ffi::lifespan_from_int(lifespan_int);
        let dd: Ptr = ffi::debug_draw_instance();
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::debug_draw_add_wire_cylinder(
                dd,
                pos,
                radius,
                height,
                tmp.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(color).0;
                        view::Components::<4>([v[0], v[1], v[2], 1.0])
                    })
                    .store(dst);
                }),
                lifespan,
            )
        }
    }
}

// ASDebugDrawBox
pub(crate) unsafe extern "C" fn as_debug_draw_box(
    mut pos: view::Components<3>,
    mut dimensions: view::Components<3>,
    mut color: view::Components<3>,
    lifespan_int: i32,
) -> i32 {
    let pos: Ptr = std::ptr::from_mut(&mut pos).cast();
    let dimensions: Ptr = std::ptr::from_mut(&mut dimensions).cast();
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    unsafe {
        let lifespan: u32 = ffi::lifespan_from_int(lifespan_int);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::debug_draw_add_wire_box(
                ffi::debug_draw_instance(),
                pos,
                dimensions,
                tmp.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(color).0;
                        view::Components::<4>([v[0], v[1], v[2], 1.0])
                    })
                    .store(dst);
                }),
                lifespan,
            )
        }
    }
}

// ASDebugDrawCircle
pub(crate) unsafe extern "C" fn as_debug_draw_circle(
    transform: Ptr,
    mut color: view::Components<4>,
    lifespan_int: i32,
) -> i32 {
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    unsafe {
        let lifespan: u32 = ffi::lifespan_from_int(lifespan_int);
        ffi::debug_draw_add_circle(ffi::debug_draw_instance(), transform, color, lifespan)
    }
}

// ASDebugDrawClear
pub(crate) unsafe extern "C" fn as_debug_draw_clear(which: i32) {
    unsafe {
        ffi::debug_draw_remove(ffi::debug_draw_instance(), which);
    }
}

// ASDebugText
pub(crate) unsafe extern "C" fn as_debug_text(key_value: Ptr, text: Ptr, time: f32) {
    unsafe {
        ffi::gui_add_debug_text(
            *ffi::get_active_as_context()
                .add(AS_CONTEXT_GUI)
                .cast::<Ptr>(),
            key_value,
            text,
            time,
        );
    }
}

// ASDebugDrawPoint
pub(crate) unsafe extern "C" fn as_debug_draw_point(
    mut pos: view::Components<3>,
    mut color: view::Components<4>,
    lifespan_int: i32,
) -> i32 {
    let pos: Ptr = std::ptr::from_mut(&mut pos).cast();
    let color: Ptr = std::ptr::from_mut(&mut color).cast();
    unsafe {
        let lifespan: u32 = ffi::lifespan_from_int(lifespan_int);
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::debug_draw_add_point(
                ffi::debug_draw_instance(),
                pos,
                color,
                lifespan,
                tmp.put(DD_NO_FLAG),
            )
        }
    }
}

// AttachDebugDraw
pub(crate) unsafe extern "C" fn attach_debug_draw(context: Ptr) {
    unsafe {
        ffi::as_context_register_global_property(
            context,
            c_text(c"const int _delete_on_update"),
            {
                static CONSTANT: i32 = 1i32;
                (&raw const CONSTANT).cast_mut().cast::<u8>()
            },
        );
        ffi::as_context_register_global_property(context, c_text(c"const int _fade"), {
            static CONSTANT: i32 = 2i32;
            (&raw const CONSTANT).cast_mut().cast::<u8>()
        });
        ffi::as_context_register_global_property(context, c_text(c"const int _delete_on_draw"), {
            static CONSTANT: i32 = 0i32;
            (&raw const CONSTANT).cast_mut().cast::<u8>()
        });
        ffi::as_context_register_global_property(context, c_text(c"const int _persistent"), {
            static CONSTANT: i32 = 3i32;
            (&raw const CONSTANT).cast_mut().cast::<u8>()
        });
        HostCall::Cdecl(self::as_debug_draw_line as *const ()).function(
            context,
            c"int DebugDrawLine(vec3 start, vec3 end, vec3 color, int lifespan)",
            None,
        );
        HostCall::Cdecl(self::as_debug_draw_billboard as *const ()).function(
            context,
            c"int DebugDrawBillboard(const string &in path, vec3 center, float scale, vec4 color, int lifespan)",
            None,
        );
        HostCall::Cdecl(self::as_debug_draw_line2 as *const ()).function(
            context,
            c"int DebugDrawLine(vec3 start, vec3 end, vec3 start_color, vec3 end_color, int lifespan)",
            None,
        );
        HostCall::Cdecl(self::as_debug_draw_line3 as *const ()).function(
            context,
            c"int DebugDrawLine(vec3 start, vec3 end, vec4 start_color, vec4 end_color, int lifespan)",
            None,
        );
        HostCall::Cdecl(self::as_debug_draw_ribbon as *const ()).function(
            context,
            c"int DebugDrawRibbon(vec3 start, vec3 end, vec4 start_color, vec4 end_color, float start_width, float end_width, int lifespan)",
            None,
        );
        HostCall::Cdecl(self::as_debug_draw_ribbon2 as *const ()).function(
            context,
            c"int DebugDrawRibbon(int lifespan)",
            None,
        );
        HostCall::Cdecl(self::as_debug_draw_color_ribbon as *const ()).function(
            context,
            c"int DebugDrawColorRibbon(int lifespan)",
            None,
        );
        HostCall::Cdecl(self::as_add_debug_draw_ribbon_point as *const ()).function(
            context,
            c"void AddDebugDrawRibbonPoint(int which, vec3 pos, vec4 color, float width)",
            None,
        );
        HostCall::Cdecl(self::as_debug_draw_lines as *const ()).function(
            context,
            c"int DebugDrawLines(const array<vec3> &vertices, vec4 color, int lifespan)",
            None,
        );
        HostCall::Cdecl(self::as_debug_draw_text as *const ()).function(
            context,
            c"int DebugDrawText(vec3 pos, string text, float scale, bool screen_space, int lifespan)",
            None,
        );
        HostCall::Cdecl(script_debug_set_position as *const ()).function(
            context,
            c"int DebugSetPosition(int id, vec3 pos)",
            None,
        );
        HostCall::Cdecl(self::as_debug_draw_sphere as *const ()).function(
            context,
            c"int DebugDrawWireSphere(vec3 pos, float radius, vec3 color, int lifespan)",
            None,
        );
        HostCall::Cdecl(self::as_debug_draw_wire_mesh as *const ()).function(
            context,
            c"int DebugDrawWireMesh(string path, mat4 transform, vec4 color, int lifespan)",
            None,
        );
        HostCall::Cdecl(self::as_debug_draw_scaled_sphere as *const ()).function(
            context,
            c"int DebugDrawWireScaledSphere(vec3 pos, float radius, vec3 scale, vec3 color, int lifespan)",
            None,
        );
        HostCall::Cdecl(self::as_debug_draw_scaled_sphere2 as *const ()).function(
            context,
            c"int DebugDrawWireScaledSphere(vec3 pos, float radius, vec3 scale, vec4 color, int lifespan)",
            None,
        );
        HostCall::Cdecl(self::as_debug_draw_cylinder as *const ()).function(
            context,
            c"int DebugDrawWireCylinder(vec3 pos, float radius, float height, vec3 color, int lifespan)",
            None,
        );
        HostCall::Cdecl(self::as_debug_draw_box as *const ()).function(
            context,
            c"int DebugDrawWireBox(vec3 pos, vec3 dimensions, vec3 color, int lifespan)",
            None,
        );
        HostCall::Cdecl(self::as_debug_draw_circle as *const ()).function(
            context,
            c"int DebugDrawCircle(mat4 transform, vec4 color, int lifespan)",
            None,
        );
        HostCall::Cdecl(self::as_debug_draw_clear as *const ()).function(
            context,
            c"void DebugDrawRemove(int id)",
            None,
        );
        HostCall::Cdecl(self::as_debug_text as *const ()).function(
            context,
            c"void DebugText(string key, string display_text, float lifetime)",
            None,
        );
        HostCall::Cdecl(crate::internal::asset_io::float_text as *const ()).function(
            context,
            c"string FloatString(float val, int digits)",
            None,
        );
        HostCall::Cdecl(self::as_debug_draw_point as *const ()).function(
            context,
            c"int DebugDrawPoint(vec3 pos, vec4 color, int lifespan)",
            None,
        );
    }
}

// Preserve ObjectExists() for compiled scripts. Only ObjectExists(int)
// has an id to look up.
pub(crate) unsafe extern "C" fn object_exists() -> bool {
    false
}

// ReadObjectFromID
pub(crate) unsafe extern "C" fn read_object_from_id(id: i32) -> Ptr {
    unsafe {
        let obj: Ptr =
            ffi::scene_graph_get_object_from_id(*ffi::global_the_scenegraph().cast::<Ptr>(), id);
        if obj.is_null() {
            let callstack_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let callstack = callstack_storage.create(|dst| {
                ffi::as_context_get_callstack(
                    dst,
                    *(ffi::stack_top(ffi::global_active_context_stack())).cast::<Ptr>(),
                );
            });
            let oss_storage =
                std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
            let oss = oss_storage.create(|dst| {
                ffi::init_basic_ostringstream(dst);
            });
            ffi::std_append_2(
                ffi::std_append(
                    ffi::basic_ostream_append(
                        ffi::std_append(oss, c_text(c"There is no object ")),
                        id,
                    ),
                    c_text(c"\x0a Called from:\x0a"),
                ),
                callstack,
            );
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"There is no object %d\x0a Called from:\x0a%s"),
                id,
                view::characters(callstack).first,
            );
        }
        obj
    }
}

// ASSetTranslation
pub(crate) unsafe extern "C" fn as_set_translation(obj: Ptr, vec: Ptr) {
    unsafe {
        {
            match ffi::object_get_type(obj) as i32 {
                key if key == (ENV_OBJECT as i32) => {
                    ffi::object_set_translation(obj, vec);
                    ffi::env_object_update_physics_transform(obj);
                }
                key if key == (GROUP as i32) => {
                    ffi::object_set_translation(obj, vec);
                }
                key if key == (PREFAB as i32) => {
                    ffi::object_set_translation(obj, vec);
                }
                key if key == (DECAL_OBJECT as i32) => {
                    ffi::object_set_translation(obj, vec);
                }
                key if key == (MOVEMENT_OBJECT as i32) => {
                    ffi::object_set_translation(obj, vec);
                }
                _ => {
                    ffi::object_set_translation(obj, vec);
                }
            }
        }
    }
}

// ASIsSelected
pub(crate) unsafe extern "C" fn as_is_selected(obj: Ptr) -> bool {
    unsafe {
        if !obj.is_null() {
            ffi::object_selected(obj) != 0u32
        } else {
            false
        }
    }
}

// ASSetSelected
pub(crate) unsafe extern "C" fn as_set_selected(obj: Ptr, val: bool) {
    unsafe {
        if val && ((*obj.add(OBJECT_PERMISSION_FLAGS).cast::<i32>() & (CAN_SELECT as i32)) != 0i32)
        {
            ffi::object_select(obj, true);
        } else {
            ffi::object_select(obj, false);
        }
    }
}

// ASSetEnabled
pub(crate) unsafe extern "C" fn as_set_enabled(obj: Ptr, val: bool) {
    unsafe {
        ffi::object_set_enabled(obj, val);
    }
}

// ASSetCollisionEnabled
pub(crate) unsafe extern "C" fn as_set_collision_enabled(obj: Ptr, val: bool) {
    unsafe {
        ffi::object_set_collision_enabled(obj, val);
    }
}

// ASGetEnabled
pub(crate) unsafe extern "C" fn as_get_enabled(obj: Ptr) -> bool {
    unsafe { *obj.add(OBJECT_ENABLED).cast::<bool>() }
}

// ASDeselectAll
pub(crate) unsafe extern "C" fn as_deselect_all() {
    unsafe {
        ffi::map_editor_deselect_all(*ffi::global_the_scenegraph().cast::<Ptr>());
    }
}

// ASGetSelected
pub(crate) unsafe extern "C" fn as_get_selected() -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<int>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        ffi::c_script_array_reserve(
            array,
            view::elements::<8>(
                (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS),
            )
            .len() as u32,
        );
        let objects: Ptr = (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
        {
            let range1: Ptr = objects;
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
                        if ffi::object_selected(obj) != 0u32 {
                            let mut val: i32 = ffi::object_get_id(obj);
                            ffi::c_script_array_insert_last(array, (&raw mut val).cast::<u8>());
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        array
    }
}

// ASGetScale
pub(crate) unsafe extern "C" fn as_get_scale(obj: Ptr) -> view::Components<3> {
    unsafe { view::Components::load(ffi::object_get_scale(obj)) }
}

// ASSetScale
pub(crate) unsafe extern "C" fn as_set_scale(obj: Ptr, vec: Ptr) {
    unsafe {
        {
            match ffi::object_get_type(obj) as i32 {
                key if key == (ENV_OBJECT as i32) => {
                    ffi::object_set_scale(obj, vec);
                    ffi::env_object_update_physics_transform(obj);
                }
                key if key == (DECAL_OBJECT as i32) => {
                    ffi::object_set_scale(obj, vec);
                }
                key if key == (MOVEMENT_OBJECT as i32) => {
                    ffi::object_set_scale(obj, vec);
                }
                _ => {
                    ffi::object_set_scale(obj, vec);
                }
            }
        }
    }
}

// ASGetTranslation
pub(crate) unsafe extern "C" fn as_get_translation(obj: Ptr) -> view::Components<3> {
    unsafe { view::Components::load(ffi::object_get_translation(obj)) }
}

// ASSetRotation
pub(crate) unsafe extern "C" fn as_set_rotation(obj: Ptr, quat: Ptr) {
    unsafe {
        {
            match ffi::object_get_type(obj) as i32 {
                key if key == (ENV_OBJECT as i32) => {
                    ffi::object_set_rotation(obj, quat);
                    ffi::env_object_update_physics_transform(obj);
                }
                key if key == (DECAL_OBJECT as i32) => {
                    ffi::object_set_rotation(obj, quat);
                }
                key if key == (MOVEMENT_OBJECT as i32) => {
                    ffi::object_set_rotation(obj, quat);
                }
                _ => {
                    ffi::object_set_rotation(obj, quat);
                }
            }
        }
    }
}

// ASSetTranslationRotationFast
pub(crate) unsafe extern "C" fn as_set_translation_rotation_fast(obj: Ptr, vec: Ptr, quat: Ptr) {
    unsafe {
        {
            match ffi::object_get_type(obj) as i32 {
                key if key == (ENV_OBJECT as i32) => {
                    ffi::object_set_translation_rotation_fast(obj, vec, quat);
                }
                key if key == (GROUP as i32) => {
                    ffi::group_set_translation_rotation_fast(obj, vec, quat);
                }
                _ => {
                    ffi::object_set_translation_rotation_fast(obj, vec, quat);
                }
            }
        }
    }
}

// ASGetRotation
pub(crate) unsafe extern "C" fn as_get_rotation(output: Ptr, obj: Ptr) -> Ptr {
    unsafe {
        ffi::init_quaternion_2(output, ffi::object_get_rotation(obj));
        output
    }
}

// ASGetRotationVec4
pub(crate) unsafe extern "C" fn as_get_rotation_vec4(obj: Ptr) -> view::Components<4> {
    let mut script_result = view::Components::<4>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        let q_storage = std::pin::pin!(Storage::<16>::new(None));
        let q = q_storage.create(|dst| {
            ffi::init_quaternion_2(dst, ffi::object_get_rotation(obj));
        });
        let e: Ptr = q.add(QUATERNION_ENTRIES);
        (view::Components::<4>([
            *e.cast::<f32>(),
            *e.wrapping_add(4).cast::<f32>(),
            *e.wrapping_add(8).cast::<f32>(),
            *e.wrapping_add(12).cast::<f32>(),
        ]))
        .store(output);
        script_result
    }
}

// ASGetType
pub(crate) unsafe extern "C" fn as_get_type(obj: Ptr) -> u32 {
    unsafe { ffi::object_get_type(obj) }
}

// ASGetObjectIDArrayType
pub(crate) unsafe extern "C" fn as_get_object_id_array_type(type_value: i32) -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<int>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        ffi::c_script_array_reserve(
            array,
            view::elements::<8>(
                (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS),
            )
            .len() as u32,
        );
        let objects: Ptr = (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
        {
            let range1: Ptr = objects;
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
                        if (ffi::object_get_type(obj) as i32) == type_value {
                            let mut val: i32 = ffi::object_get_id(obj);
                            if val != 1i32.wrapping_neg() {
                                ffi::c_script_array_insert_last(array, (&raw mut val).cast::<u8>());
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        array
    }
}

// ASGetObjectIDArray
pub(crate) unsafe extern "C" fn as_get_object_id_array() -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<int>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        ffi::c_script_array_reserve(
            array,
            view::elements::<8>(
                (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS),
            )
            .len() as u32,
        );
        let objects: Ptr = (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
        {
            let range1: Ptr = objects;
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
                        let mut val: i32 = ffi::object_get_id(object);
                        if val != 1i32.wrapping_neg() {
                            ffi::c_script_array_insert_last(array, (&raw mut val).cast::<u8>());
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        array
    }
}

// ASDeleteObjectID
pub(crate) unsafe extern "C" fn as_delete_object_id(val: i32) {
    unsafe {
        ffi::map_editor_delete_id(
            *((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>(),
            val,
        );
    }
}

// ASQueueDeleteObjectID
pub(crate) unsafe extern "C" fn as_queue_delete_object_id(mut val: i32) {
    unsafe {
        ffi::vector_push_back_2(
            (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_OBJECT_IDS_TO_DELETE),
            (&raw mut val).cast::<u8>(),
        );
    }
}

// CreateScriptObject
pub(crate) unsafe extern "C" fn create_script_object(
    path: Ptr,
    exclude_from_save: bool,
    initial_position: Ptr,
) -> i32 {
    unsafe { create_script_part(path, exclude_from_save, initial_position, None) }
}

pub(crate) unsafe fn create_script_part(
    path: Ptr,
    exclude_from_save: bool,
    initial_position: Ptr,
    request: Option<crate::main::scenegraph::roster::Reservation<'_>>,
) -> i32 {
    unsafe {
        let mut id: i32 = 1i32.wrapping_neg();
        let desc_list_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
        let desc_list = desc_list_storage.create(|dst| {
            ffi::init_vector_5(dst);
        });
        let file_type_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let file_type = file_type_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        let source_storage = std::pin::pin!(Storage::<4108>::new(None));
        let source = source_storage.create(|dst| {
            ffi::init_path(dst);
        });
        ffi::actors_editor_load_entities_from_file(path, desc_list, file_type, source);
        for (i, part) in crate::main::scenegraph::roster::descriptors(desc_list, request) {
            let obj: Ptr = crate::editors::map_editor::add_description(
                *ffi::global_the_scenegraph().cast::<Ptr>(),
                i,
                false,
                request,
            );
            if !obj.is_null() {
                *obj.add(OBJECT_EXCLUDE_FROM_UNDO).cast::<bool>() = exclude_from_save;
                *obj.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>() = exclude_from_save;
                *obj.add(OBJECT_PERMISSION_FLAGS).cast::<i32>() = 0i32;
                if !initial_position.is_null() {
                    ffi::object_set_translation(obj, initial_position);
                }
                id = ffi::object_get_id(obj);
                crate::main::scenegraph::roster::note(
                    *ffi::global_the_scenegraph().cast::<Ptr>(),
                    obj,
                    part,
                    path,
                    crate::main::scenegraph::roster::Factory::Script {
                        exclude: exclude_from_save,
                    },
                    initial_position,
                );
                // Overgrowth Online: what a host script creates, every client creates
                // too, and late joiners (the arena's bots and weapons while the host
                // was alone were never sent: guests then crashed on their ids)
                let online: Ptr = ffi::online_instance();
                if ffi::online_shares_created_objects(online)
                    && (((ffi::object_get_type(obj) as i32) == (MOVEMENT_OBJECT as i32))
                        || ((ffi::object_get_type(obj) as i32) == (ITEM_OBJECT as i32)))
                {
                    {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                        ffi::online_send_5(
                            online,
                            tmp.create(|dst| {
                                ffi::init_basic_string(dst, path);
                            }),
                            tmp_2.create(|dst| {
                                copy_bytes(ffi::object_get_translation(obj), dst, 12);
                            }),
                            id,
                            false,
                            initial_position != NULL,
                        );
                    }
                }
                // The rest (env objects, hotspots, lights, decals: a spike's stick, a water
                // surface) each machine's script makes for itself, under its own ids
                *obj.add(OBJECT_ONLINE_LOCAL).cast::<bool>() = ((ffi::object_get_type(obj) as i32)
                    != (MOVEMENT_OBJECT as i32))
                    && ((ffi::object_get_type(obj) as i32) != (ITEM_OBJECT as i32));
            } else {
                {
                    crate::logging::Line::new(ERROR, b"as", b"economy_scripts.cpp", 2966)
                        .bytes(b"Failed at creating object from: ")
                        .text(path)
                        .newline();
                }
            }
        }
        id
    }
}

// ASCreateObject
pub(crate) unsafe extern "C" fn as_create_object(path: Ptr, exclude_from_save: bool) -> i32 {
    unsafe { ffi::create_script_object(path, exclude_from_save, NULL) }
}

// SetSurvivalStaged
pub(crate) unsafe extern "C" fn set_survival_staged(object: Ptr, staged: bool) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_set_int(
                ffi::object_get_script_params(object),
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"Survival Staged"));
                }),
                staged as i32,
            );
        }
        ffi::object_set_enabled(object, !staged);
        if (ffi::object_get_type(object) as i32) == (ITEM_OBJECT as i32) {
            let item: Ptr = object;
            if staged {
                {
                    let tmp_2 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::item_object_set_physics_transform(
                        item,
                        tmp_2.create(|dst| {
                            ffi::item_object_get_physics_transform(dst, item);
                        }),
                    );
                }
            }
            ffi::online_send_6(ffi::online_instance(), ffi::object_get_id(item), !staged);
        }
    }
}

// AS_PrepareSurvivalObject
pub(crate) unsafe extern "C" fn as_prepare_survival_object(path: Ptr, parking: Ptr) -> i32 {
    unsafe {
        let net: Ptr = ffi::online_instance();
        if !ffi::online_is_hosting(net) || !ffi::online_is_survival_mode(net) {
            return 1i32.wrapping_neg();
        }
        let id: i32 = ffi::create_script_object(path, true, parking);
        if id >= 0i32 {
            ffi::set_survival_staged(
                ffi::scene_graph_get_object_from_id(
                    *ffi::global_the_scenegraph().cast::<Ptr>(),
                    id,
                ),
                true,
            );
        }
        id
    }
}

// AS_DeploySurvivalObject
pub(crate) unsafe extern "C" fn as_deploy_survival_object(id: i32, position: Ptr) -> bool {
    unsafe {
        let net: Ptr = ffi::online_instance();
        if ((!ffi::online_is_hosting(net) || !ffi::online_is_survival_mode(net)) || (id < 0i32))
            || !(ffi::scene_graph_does_object_with_id_exist(
                *ffi::global_the_scenegraph().cast::<Ptr>(),
                id,
            ))
        {
            return false;
        }
        let object: Ptr =
            ffi::scene_graph_get_object_from_id(*ffi::global_the_scenegraph().cast::<Ptr>(), id);
        let params: Ptr = ffi::object_get_script_params(object);
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (*object.add(OBJECT_ENABLED).cast::<bool>()
                || !(ffi::script_params_has_param(
                    params,
                    tmp.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"Survival Staged"));
                    }),
                )))
                || !(ffi::script_params_as_get_int(
                    params,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"Survival Staged"));
                    }),
                ) != 0i32)
        } {
            return false;
        }
        ffi::object_set_translation(object, position);
        ffi::set_survival_staged(object, false);
        true
    }
}

// AS_Online_AnnounceObject

// Overgrowth Online (host): share an object a level script made while the level
// loaded (ASCreateObject shares only after the level started), so clients and
// late joiners have it under its id
pub(crate) unsafe extern "C" fn as_online_announce_object(id: i32, path: Ptr) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        let obj: Ptr =
            ffi::scene_graph_get_object_from_id(*ffi::global_the_scenegraph().cast::<Ptr>(), id);
        if ((ffi::online_is_hosting(online) && !ffi::online_shares_created_objects(online))
            && (obj != NULL))
            && (((ffi::object_get_type(obj) as i32) == (MOVEMENT_OBJECT as i32))
                || ((ffi::object_get_type(obj) as i32) == (ITEM_OBJECT as i32)))
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                ffi::online_send_7(
                    online,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, path);
                    }),
                    tmp_2.create(|dst| {
                        copy_bytes(ffi::object_get_translation(obj), dst, 12);
                    }),
                    id,
                );
            }
        }
    }
}

// ASCreateObject2
pub(crate) unsafe extern "C" fn as_create_object2(path: Ptr) -> i32 {
    unsafe { ffi::as_create_object(path, true) }
}

// ASDuplicateObject
pub(crate) unsafe extern "C" fn as_duplicate_object(obj: Ptr) -> i32 {
    unsafe {
        ffi::map_editor_duplicate_object(
            *((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>(),
            obj,
        )
    }
}

// ASSetPlayer
pub(crate) unsafe extern "C" fn as_set_player(obj: Ptr, val: bool) {
    unsafe {
        if (ffi::object_get_type(obj) as i32) == (MOVEMENT_OBJECT as i32) {
            *obj.add(MOVEMENT_OBJECT_IS_PLAYER).cast::<bool>() = val;
        }
    }
}

// ASGetPlayer
pub(crate) unsafe extern "C" fn as_get_player(obj: Ptr) -> bool {
    unsafe {
        if (ffi::object_get_type(obj) as i32) == (MOVEMENT_OBJECT as i32) {
            return *obj.add(MOVEMENT_OBJECT_IS_PLAYER).cast::<bool>();
        }
        false
    }
}

// ASGetNumPaletteColors
pub(crate) unsafe extern "C" fn as_get_num_palette_colors(obj: Ptr) -> i32 {
    unsafe {
        let palette: Ptr = ffi::object_get_palette(obj);
        if palette.is_null() {
            0i32
        } else {
            view::elements::<48>(palette).len() as i32
        }
    }
}

// GetPaletteColor
pub(crate) unsafe extern "C" fn get_palette_color(obj: Ptr, which: i32) -> view::Components<3> {
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        let palette: Ptr = ffi::object_get_palette(obj);
        copy_bytes(
            (ffi::vector_at(palette, which as u64)).add(LABELED_COLOR_COLOR),
            output,
            12,
        );
        script_result
    }
}

// SetPaletteColor
pub(crate) unsafe extern "C" fn set_palette_color(obj: Ptr, which: i32, color: Ptr) {
    unsafe {
        let palette: Ptr = ffi::object_get_palette(obj);
        if !palette.is_null() && ((view::elements::<48>(palette).len() as i32) > which) {
            view::Components::<3>::load(color)
                .store((ffi::vector_at(palette, which as u64)).add(LABELED_COLOR_COLOR));
            ffi::object_apply_palette(obj, palette);
        }
    }
}

// GetTint
pub(crate) unsafe extern "C" fn get_tint(obj: Ptr) -> view::Components<3> {
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        {
            match ffi::object_get_type(obj) as i32 {
                key if key == (ENV_OBJECT as i32) => {
                    view::Components::load(ffi::env_object_get_color_tint(obj))
                }
                key if key == (DECAL_OBJECT as i32) => {
                    copy_bytes(
                        obj.add(DECAL_OBJECT_COLOR_TINT_COMPONENT)
                            .add(COLOR_TINT_COMPONENT_TINT),
                        output,
                        12,
                    );
                    script_result
                }
                key if key == (DYNAMIC_LIGHT_OBJECT as i32) => {
                    ffi::dynamic_light_object_get_tint(obj).store(output);
                    script_result
                }
                _ => view::Components::<3>::splat(0.),
            }
        }
    }
}

// SetTint
pub(crate) unsafe extern "C" fn set_tint(obj: Ptr, color: Ptr) {
    unsafe {
        ffi::object_receive_object_message(obj, SET_COLOR, color);
    }
}

// ConnectTo
pub(crate) unsafe extern "C" fn connect_to(obj: Ptr, other: Ptr) -> bool {
    unsafe {
        if !obj.is_null() && !other.is_null() {
            return ffi::object_connect_to(obj, other);
        }
        false
    }
}

// Disconnect
pub(crate) unsafe extern "C" fn disconnect(obj: Ptr, other: Ptr) -> bool {
    unsafe {
        if !obj.is_null() && !other.is_null() {
            return ffi::object_disconnect(obj, other);
        }
        false
    }
}

// AttachItem
pub(crate) unsafe extern "C" fn attach_item(
    movement_object_base: Ptr,
    item_object_base: Ptr,
    type_value: i32,
    mirrored: bool,
) {
    unsafe {
        let item_object: Ptr = item_object_base;
        let movement_object: Ptr = movement_object_base;
        let attachment_slots_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_list)));
        let attachment_slots = attachment_slots_storage.create(|dst| {
            ffi::init_list(dst);
        });
        ffi::rigged_object_available_item_slots(
            ffi::movement_object_rigged_object(movement_object),
            ffi::item_object_item_ref(item_object),
            attachment_slots,
        );
        {
            let range1: Ptr = attachment_slots;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::list_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::list_end(dst, range1);
            });
            'cycle_1: while ffi::std_different_5(begin1, end1) {
                {
                    let slot_2: Ptr = ffi::list_iterator_star(begin1);
                    {
                        if ((*slot_2.add(ATTACHMENT_SLOT_MIRRORED).cast::<bool>() as i32)
                            == (mirrored as i32))
                            && ((*slot_2.add(ATTACHMENT_SLOT_TYPE).cast::<u32>() as i32)
                                == type_value)
                        {
                            ffi::movement_object_attach_item_to_slot_editor(
                                movement_object,
                                ffi::object_get_id(item_object),
                                *slot_2.add(ATTACHMENT_SLOT_TYPE).cast::<u32>(),
                                *slot_2.add(ATTACHMENT_SLOT_MIRRORED).cast::<bool>(),
                                slot_2.add(ATTACHMENT_SLOT_ATTACHMENT_REF),
                            );
                            break 'cycle_1;
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
    }
}

// GetScriptParams
pub(crate) unsafe extern "C" fn get_script_params(obj: Ptr) -> Ptr {
    unsafe { ffi::object_get_script_params(obj) }
}

// GetLabel
pub(crate) unsafe extern "C" fn get_label(output: Ptr, obj: Ptr) -> Ptr {
    unsafe {
        {
            match ffi::object_get_type(obj) as i32 {
                key if key == (ENV_OBJECT as i32) => {
                    ffi::env_object_get_label(output, obj);
                    output
                }
                _ => {
                    ffi::init_basic_string_2(output, c_text(c""));
                    output
                }
            }
        }
    }
}

// ASUpdateScriptParams
pub(crate) unsafe extern "C" fn as_update_script_params(obj: Ptr) {
    unsafe {
        ffi::object_update_script_params(obj);
    }
}

// SetBit
pub(crate) unsafe extern "C" fn set_bit(flags: Ptr, bit: i32, val: bool) {
    unsafe {
        if val {
            {
                let place = flags;
                *place.cast::<i32>() = *place.cast::<i32>() | bit;
            };
        } else {
            {
                let place = flags;
                *place.cast::<i32>() = *place.cast::<i32>() & !bit;
            };
        }
    }
}

// ASSetCopyable
pub(crate) unsafe extern "C" fn as_set_copyable(obj: Ptr, val: bool) {
    unsafe {
        ffi::set_bit(obj.add(OBJECT_PERMISSION_FLAGS), CAN_COPY as i32, val);
    }
}

// ASSetSelectable
pub(crate) unsafe extern "C" fn as_set_selectable(obj: Ptr, val: bool) {
    unsafe {
        ffi::set_bit(obj.add(OBJECT_PERMISSION_FLAGS), CAN_SELECT as i32, val);
    }
}

// ASSetDeletable
pub(crate) unsafe extern "C" fn as_set_deletable(obj: Ptr, val: bool) {
    unsafe {
        ffi::set_bit(obj.add(OBJECT_PERMISSION_FLAGS), CAN_DELETE as i32, val);
    }
}

// ASSetRotatable
pub(crate) unsafe extern "C" fn as_set_rotatable(obj: Ptr, val: bool) {
    unsafe {
        ffi::set_bit(obj.add(OBJECT_PERMISSION_FLAGS), CAN_ROTATE as i32, val);
    }
}

// ASSetTranslatable
pub(crate) unsafe extern "C" fn as_set_translatable(obj: Ptr, val: bool) {
    unsafe {
        ffi::set_bit(obj.add(OBJECT_PERMISSION_FLAGS), CAN_TRANSLATE as i32, val);
    }
}

// ASSetScalable
pub(crate) unsafe extern "C" fn as_set_scalable(obj: Ptr, val: bool) {
    unsafe {
        ffi::set_bit(obj.add(OBJECT_PERMISSION_FLAGS), CAN_SCALE as i32, val);
    }
}

// ASSetEditorLabel
pub(crate) unsafe extern "C" fn as_set_editor_label(obj: Ptr, value: Ptr) {
    unsafe {
        ffi::basic_string_assign(obj.add(OBJECT_EDITOR_LABEL), value);
    }
}

// ASGetEditorLabel
pub(crate) unsafe extern "C" fn as_get_editor_label(output: Ptr, obj: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string(output, obj.add(OBJECT_EDITOR_LABEL));
        output
    }
}

// ASSetEditorLabelOffset
pub(crate) unsafe extern "C" fn as_set_editor_label_offset(
    obj: Ptr,
    mut offset: view::Components<3>,
) {
    let offset: Ptr = std::ptr::from_mut(&mut offset).cast();
    unsafe {
        view::Components::<3>::load(offset).store(obj.add(OBJECT_EDITOR_LABEL_OFFSET));
    }
}

// ASGetEditorLabelOffset
pub(crate) unsafe extern "C" fn as_get_editor_label_offset(obj: Ptr) -> view::Components<3> {
    unsafe { view::Components::load(obj.add(OBJECT_EDITOR_LABEL_OFFSET)) }
}

// ASSetEditorLabelScale
pub(crate) unsafe extern "C" fn as_set_editor_label_scale(obj: Ptr, scale: f32) {
    unsafe {
        *obj.add(OBJECT_EDITOR_LABEL_SCALE).cast::<f32>() = scale;
    }
}

// ASGetEditorLabelScale
pub(crate) unsafe extern "C" fn as_get_editor_label_scale(obj: Ptr) -> f32 {
    unsafe { *obj.add(OBJECT_EDITOR_LABEL_SCALE).cast::<f32>() }
}

// ASGetTransform
pub(crate) unsafe extern "C" fn as_get_transform(output: Ptr, object: Ptr) -> Ptr {
    unsafe {
        ffi::init_mat4_2(output, ffi::object_get_transform(object));
        output
    }
}

// ASGetBoundingBox
pub(crate) unsafe extern "C" fn as_get_bounding_box(object: Ptr) -> view::Components<3> {
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        if (ffi::object_get_type(object) as i32) == (ENV_OBJECT as i32) {
            ffi::env_object_get_bounding_box_size(object).store(output);
            script_result
        } else {
            view::Components::<3>::splat(0.)
        }
    }
}

// ASIsExcludedFromSave
pub(crate) unsafe extern "C" fn as_is_excluded_from_save(obj: Ptr) -> bool {
    unsafe {
        if !obj.is_null() {
            *obj.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>()
        } else {
            {
                crate::logging::Line::new(ERROR, b"as", b"economy_scripts.cpp", 3205)
                    .bytes(b"Got NULL")
                    .newline();
            }
            true
        }
    }
}

// ASIsExcludedFromUndo
pub(crate) unsafe extern "C" fn as_is_excluded_from_undo(obj: Ptr) -> bool {
    unsafe {
        if !obj.is_null() {
            *obj.add(OBJECT_EXCLUDE_FROM_UNDO).cast::<bool>()
        } else {
            {
                crate::logging::Line::new(ERROR, b"as", b"economy_scripts.cpp", 3214)
                    .bytes(b"Got NULL")
                    .newline();
            }
            true
        }
    }
}

// ASGetParent
pub(crate) unsafe extern "C" fn as_get_parent(obj: Ptr) -> i32 {
    unsafe {
        if !(*obj.add(OBJECT_PARENT).cast::<Ptr>()).is_null() {
            ffi::object_get_id(*obj.add(OBJECT_PARENT).cast::<Ptr>())
        } else {
            1i32.wrapping_neg()
        }
    }
}

// ASGetChildren
pub(crate) unsafe extern "C" fn as_get_children(obj: Ptr) -> Ptr {
    unsafe {
        if (ffi::object_get_type(obj) as i32) != (GROUP as i32) {
            return NULL;
        }
        let group: Ptr = obj;
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<int>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        ffi::c_script_array_reserve(
            array,
            view::elements::<48>(group.add(GROUP_CHILDREN)).len() as u32,
        );
        {
            let range1: Ptr = group.add(GROUP_CHILDREN);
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
                    let iter: Ptr = view::cursor(begin1);
                    {
                        let mut val: i32 =
                            ffi::object_get_id(*iter.add(CHILD_DIRECT_PTR).cast::<Ptr>());
                        if val != 1i32.wrapping_neg() {
                            ffi::c_script_array_insert_last(array, (&raw mut val).cast::<u8>());
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
        array
    }
}

// ASObjectGetID
pub(crate) unsafe extern "C" fn as_object_get_id(obj: Ptr) -> i32 {
    unsafe { ffi::object_get_id(obj) }
}

// ASObjectGetName
pub(crate) unsafe extern "C" fn as_object_get_name(output: Ptr, obj: Ptr) -> Ptr {
    unsafe {
        ffi::object_get_name(output, obj);
        output
    }
}

// ASObjectSetName
pub(crate) unsafe extern "C" fn as_object_set_name(obj: Ptr, string: Ptr) {
    unsafe {
        ffi::object_set_name(obj, string);
    }
}

// AttachObject
pub(crate) unsafe extern "C" fn attach_object(context: Ptr) {
    unsafe {
        ffi::as_context_register_enum(context, c_text(c"EntityType"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_any_type"),
            ANY_TYPE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_no_type"),
            NO_TYPE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_camera_type"),
            CAMERA_TYPE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_terrain_type"),
            TERRAIN_TYPE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_env_object"),
            ENV_OBJECT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_movement_object"),
            MOVEMENT_OBJECT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_spawn_point"),
            SPAWN_POINT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_decal_object"),
            DECAL_OBJECT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_hotspot_object"),
            HOTSPOT_OBJECT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_group"),
            GROUP as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_rigged_object"),
            RIGGED_OBJECT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_item_object"),
            ITEM_OBJECT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_path_point_object"),
            PATH_POINT_OBJECT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_ambient_sound_object"),
            AMBIENT_SOUND_OBJECT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_placeholder_object"),
            PLACEHOLDER_OBJECT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_light_probe_object"),
            LIGHT_PROBE_OBJECT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_dynamic_light_object"),
            DYNAMIC_LIGHT_OBJECT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_navmesh_hint_object"),
            NAVMESH_HINT_OBJECT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_navmesh_region_object"),
            NAVMESH_REGION_OBJECT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_navmesh_connection_object"),
            NAVMESH_CONNECTION_OBJECT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_reflection_capture_object"),
            REFLECTION_CAPTURE_OBJECT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_light_volume_object"),
            LIGHT_VOLUME_OBJECT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EntityType"),
            c_text(c"_prefab"),
            PREFAB as i32,
        );
        ffi::as_context_docs_close_brace(context);
        ffi::as_context_register_enum(context, c_text(c"AttachmentType"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"AttachmentType"),
            c_text(c"_at_attachment"),
            AT_ATTACHMENT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"AttachmentType"),
            c_text(c"_at_grip"),
            AT_GRIP as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"AttachmentType"),
            c_text(c"_at_sheathe"),
            AT_SHEATHE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"AttachmentType"),
            c_text(c"_at_unspecified"),
            AT_UNSPECIFIED as i32,
        );
        ffi::as_context_docs_close_brace(context);
        ffi::as_context_register_enum(context, c_text(c"ConnectionType"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ConnectionType"),
            c_text(c"kCTNone"),
            K_CT_NONE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ConnectionType"),
            c_text(c"kCTMovementObjects"),
            K_CT_MOVEMENT_OBJECTS as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ConnectionType"),
            c_text(c"kCTItemObjects"),
            K_CT_ITEM_OBJECTS as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ConnectionType"),
            c_text(c"kCTEnvObjectsAndGroups"),
            K_CT_ENV_OBJECTS_AND_GROUPS as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ConnectionType"),
            c_text(c"kCTPathPoints"),
            K_CT_PATH_POINTS as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ConnectionType"),
            c_text(c"kCTPlaceholderObjects"),
            K_CT_PLACEHOLDER_OBJECTS as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ConnectionType"),
            c_text(c"kCTNavmeshConnections"),
            K_CT_NAVMESH_CONNECTIONS as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ConnectionType"),
            c_text(c"kCTHotspots"),
            K_CT_HOTSPOTS as i32,
        );
        ffi::as_context_docs_close_brace(context);
        HostCall::ObjectFirst(self::as_object_get_id as *const ()).method(
            context,
            c"Object",
            c"int GetID()",
            None,
        );
        HostCall::ObjectFirst(self::as_object_get_name as *const ()).method(
            context,
            c"Object",
            c"string GetName()",
            None,
        );
        HostCall::ObjectFirst(self::as_object_set_name as *const ()).method(
            context,
            c"Object",
            c"void SetName(const string &in)",
            None,
        );
        HostCall::ObjectFirst(self::as_is_selected as *const ()).method(
            context,
            c"Object",
            c"bool IsSelected()",
            None,
        );
        HostCall::ObjectFirst(self::as_set_selected as *const ()).method(
            context,
            c"Object",
            c"void SetSelected(bool)",
            None,
        );
        HostCall::ObjectFirst(self::as_set_enabled as *const ()).method(
            context,
            c"Object",
            c"void SetEnabled(bool)",
            None,
        );
        HostCall::ObjectFirst(self::as_set_collision_enabled as *const ()).method(
            context,
            c"Object",
            c"void SetCollisionEnabled(bool)",
            None,
        );
        HostCall::ObjectFirst(self::as_get_enabled as *const ()).method(
            context,
            c"Object",
            c"bool GetEnabled()",
            None,
        );
        HostCall::ObjectFirst(self::as_set_translation as *const ()).method(
            context,
            c"Object",
            c"void SetTranslation(const vec3 &in)",
            None,
        );
        HostCall::ObjectFirst(self::as_get_translation as *const ()).method(
            context,
            c"Object",
            c"vec3 GetTranslation()",
            None,
        );
        HostCall::ObjectFirst(self::as_set_scale as *const ()).method(
            context,
            c"Object",
            c"void SetScale(const vec3 &in)",
            None,
        );
        HostCall::ObjectFirst(self::as_get_transform as *const ()).method(
            context,
            c"Object",
            c"mat4 GetTransform()",
            None,
        );
        HostCall::ObjectFirst(self::as_get_scale as *const ()).method(
            context,
            c"Object",
            c"vec3 GetScale()",
            None,
        );
        HostCall::ObjectFirst(self::as_set_rotation as *const ()).method(
            context,
            c"Object",
            c"void SetRotation(const quaternion &in)",
            None,
        );
        HostCall::ObjectFirst(self::as_set_translation_rotation_fast as *const ()).method(
            context,
            c"Object",
            c"void SetTranslationRotationFast(const vec3 &in, const quaternion &in)",
            None,
        );
        HostCall::ObjectFirst(self::as_get_rotation as *const ()).method(
            context,
            c"Object",
            c"quaternion GetRotation()",
            None,
        );
        HostCall::ObjectFirst(self::as_get_rotation_vec4 as *const ()).method(
            context,
            c"Object",
            c"vec4 GetRotationVec4()",
            None,
        );
        HostCall::ObjectFirst(self::as_get_type as *const ()).method(
            context,
            c"Object",
            c"EntityType GetType()",
            None,
        );
        HostCall::ObjectFirst(self::as_set_player as *const ()).method(
            context,
            c"Object",
            c"void SetPlayer(bool)",
            None,
        );
        HostCall::ObjectFirst(self::as_get_player as *const ()).method(
            context,
            c"Object",
            c"bool GetPlayer()",
            None,
        );
        HostCall::ObjectFirst(self::as_get_num_palette_colors as *const ()).method(
            context,
            c"Object",
            c"int GetNumPaletteColors()",
            None,
        );
        HostCall::ObjectFirst(self::get_palette_color as *const ()).method(
            context,
            c"Object",
            c"vec3 GetPaletteColor(int which)",
            None,
        );
        HostCall::ObjectFirst(self::set_palette_color as *const ()).method(
            context,
            c"Object",
            c"void SetPaletteColor(int which, const vec3 &in color)",
            None,
        );
        HostCall::ObjectFirst(self::get_tint as *const ()).method(
            context,
            c"Object",
            c"vec3 GetTint()",
            None,
        );
        HostCall::ObjectFirst(self::set_tint as *const ()).method(
            context,
            c"Object",
            c"void SetTint(const vec3 &in)",
            None,
        );
        HostCall::ObjectFirst(self::connect_to as *const ()).method(
            context,
            c"Object",
            c"bool ConnectTo(Object@)",
            None,
        );
        HostCall::ObjectFirst(self::disconnect as *const ()).method(
            context,
            c"Object",
            c"bool Disconnect(Object@)",
            None,
        );
        HostCall::ObjectFirst(self::attach_item as *const ()).method(
            context,
            c"Object",
            c"void AttachItem(Object@, AttachmentType, bool mirrored)",
            None,
        );
        HostCall::Method(crate::objects::object::object_receive_script_message as *const ())
            .method(
                context,
                c"Object",
                c"void ReceiveScriptMessage(const string &in)",
                None,
            );
        HostCall::Method(crate::objects::object::object_queue_script_message as *const ()).method(
            context,
            c"Object",
            c"void QueueScriptMessage(const string &in)",
            None,
        );
        HostCall::ObjectFirst(self::as_update_script_params as *const ()).method(
            context,
            c"Object",
            c"void UpdateScriptParams()",
            None,
        );
        HostCall::ObjectFirst(self::as_set_copyable as *const ()).method(
            context,
            c"Object",
            c"void SetCopyable(bool)",
            None,
        );
        HostCall::ObjectFirst(self::as_set_selectable as *const ()).method(
            context,
            c"Object",
            c"void SetSelectable(bool)",
            None,
        );
        HostCall::ObjectFirst(self::as_set_deletable as *const ()).method(
            context,
            c"Object",
            c"void SetDeletable(bool)",
            None,
        );
        HostCall::ObjectFirst(self::as_set_scalable as *const ()).method(
            context,
            c"Object",
            c"void SetScalable(bool)",
            None,
        );
        HostCall::ObjectFirst(self::as_set_translatable as *const ()).method(
            context,
            c"Object",
            c"void SetTranslatable(bool)",
            None,
        );
        HostCall::ObjectFirst(self::as_set_rotatable as *const ()).method(
            context,
            c"Object",
            c"void SetRotatable(bool)",
            None,
        );
        HostCall::ObjectFirst(self::as_set_editor_label as *const ()).method(
            context,
            c"Object",
            c"void SetEditorLabel(string)",
            None,
        );
        HostCall::ObjectFirst(self::as_get_editor_label as *const ()).method(
            context,
            c"Object",
            c"string GetEditorLabel()",
            None,
        );
        HostCall::ObjectFirst(self::as_set_editor_label_offset as *const ()).method(
            context,
            c"Object",
            c"void SetEditorLabelOffset(vec3)",
            None,
        );
        HostCall::ObjectFirst(self::as_get_editor_label_offset as *const ()).method(
            context,
            c"Object",
            c"vec3 GetEditorLabelOffset()",
            None,
        );
        HostCall::ObjectFirst(self::as_set_editor_label_scale as *const ()).method(
            context,
            c"Object",
            c"void SetEditorLabelScale(float)",
            None,
        );
        HostCall::ObjectFirst(self::as_get_editor_label_scale as *const ()).method(
            context,
            c"Object",
            c"float GetEditorLabelScale()",
            None,
        );
        HostCall::ObjectFirst(self::get_script_params as *const ()).method(
            context,
            c"Object",
            c"ScriptParams@ GetScriptParams()",
            None,
        );
        HostCall::ObjectFirst(self::get_label as *const ()).method(
            context,
            c"Object",
            c"string GetLabel()",
            None,
        );
        HostCall::ObjectFirst(self::as_get_bounding_box as *const ()).method(
            context,
            c"Object",
            c"vec3 GetBoundingBox()",
            None,
        );
        HostCall::ObjectFirst(self::as_is_excluded_from_save as *const ()).method(
            context,
            c"Object",
            c"bool IsExcludedFromSave()",
            None,
        );
        HostCall::ObjectFirst(self::as_is_excluded_from_undo as *const ()).method(
            context,
            c"Object",
            c"bool IsExcludedFromUndo()",
            None,
        );
        HostCall::ObjectFirst(self::as_get_parent as *const ()).method(
            context,
            c"Object",
            c"int GetParent()",
            None,
        );
        HostCall::ObjectFirst(self::as_get_children as *const ()).method(
            context,
            c"Object",
            c"array<int>@ GetChildren()",
            None,
        );
        ffi::as_context_docs_close_brace(context);
        HostCall::Cdecl(self::read_object_from_id as *const ()).function(
            context,
            c"Object@ ReadObjectFromID(int)",
            None,
        );
        HostCall::Cdecl(self::object_exists as *const ()).function(
            context,
            c"bool ObjectExists()",
            None,
        );
        HostCall::Cdecl(self::as_get_object_id_array as *const ()).function(
            context,
            c"array<int> @GetObjectIDs()",
            None,
        );
        HostCall::Cdecl(self::as_get_object_id_array_type as *const ()).function(
            context,
            c"array<int> @GetObjectIDsType(int type)",
            None,
        );
        HostCall::Cdecl(self::as_delete_object_id as *const ()).function(
            context,
            c"void DeleteObjectID(int)",
            None,
        );
        HostCall::Cdecl(self::as_queue_delete_object_id as *const ()).function(
            context,
            c"void QueueDeleteObjectID(int)",
            None,
        );
        HostCall::Cdecl(self::as_create_object as *const ()).function(
            context,
            c"int CreateObject(const string &in path, bool exclude_from_save)",
            None,
        );
        HostCall::Cdecl(self::as_create_object2 as *const ()).function(
            context,
            c"int CreateObject(const string &in path)",
            None,
        );
        HostCall::Cdecl(self::as_duplicate_object as *const ()).function(
            context,
            c"int DuplicateObject(Object@ obj)",
            None,
        );
        HostCall::Cdecl(self::as_deselect_all as *const ()).function(
            context,
            c"void DeselectAll()",
            None,
        );
        HostCall::Cdecl(self::as_get_selected as *const ()).function(
            context,
            c"array<int> @GetSelected()",
            None,
        );
        ffi::path_point_object_register_to_script(context);
        HostCall::ObjectLast(crate::view::cast::path_point as *const ()).method(
            context,
            c"Object",
            c"PathPointObject@ opCast()",
            None,
        );
        HostCall::ObjectLast(crate::view::cast::hotspot as *const ()).method(
            context,
            c"Object",
            c"Hotspot@ opCast()",
            None,
        );
    }
}

// ASSetEditorDisplayName
pub(crate) unsafe extern "C" fn as_set_editor_display_name(obj: Ptr, name: Ptr) {
    unsafe {
        ffi::basic_string_assign(obj.add(PLACEHOLDER_OBJECT_EDITOR_DISPLAY_NAME), name);
    }
}

// ASSetUnsavedChanges
pub(crate) unsafe extern "C" fn as_set_unsaved_changes(obj: Ptr, changes: bool) {
    unsafe {
        *obj.add(PLACEHOLDER_OBJECT_UNSAVED_CHANGES).cast::<bool>() = changes;
    }
}

// ASGetUnsavedChanges
pub(crate) unsafe extern "C" fn as_get_unsaved_changes(obj: Ptr) -> bool {
    unsafe { *obj.add(PLACEHOLDER_OBJECT_UNSAVED_CHANGES).cast::<bool>() }
}

// AttachPlaceholderObject
pub(crate) unsafe extern "C" fn attach_placeholder_object(context: Ptr) {
    unsafe {
        ffi::as_context_register_enum(context, c_text(c"PlaceholderObjectType"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"PlaceholderObjectType"),
            c_text(c"kCamPreview"),
            K_CAM_PREVIEW as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"PlaceholderObjectType"),
            c_text(c"kPlayerConnect"),
            K_PLAYER_CONNECT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"PlaceholderObjectType"),
            c_text(c"kSpawn"),
            K_SPAWN as i32,
        );
        ffi::as_context_register_object_type(
            context,
            c_text(c"PlaceholderObject"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        HostCall::Method(
            crate::objects::placeholderobject::placeholder_object_set_preview as *const (),
        )
        .method(
            context,
            c"PlaceholderObject",
            c"void SetPreview(const string &in path)",
            None,
        );
        HostCall::Method(
            crate::objects::placeholderobject::placeholder_object_set_billboard as *const (),
        )
        .method(
            context,
            c"PlaceholderObject",
            c"void SetBillboard(const string &in path)",
            None,
        );
        HostCall::Method(
            crate::objects::placeholderobject::placeholder_object_set_special_type as *const (),
        )
        .method(
            context,
            c"PlaceholderObject",
            c"void SetSpecialType(int)",
            None,
        );
        HostCall::ObjectFirst(self::as_set_editor_display_name as *const ()).method(
            context,
            c"PlaceholderObject",
            c"void SetEditorDisplayName(const string &in name)",
            None,
        );
        HostCall::Method(
            crate::objects::placeholderobject::placeholder_object_get_connect_id as *const (),
        )
        .method(context, c"PlaceholderObject", c"int GetConnectID()", None);
        HostCall::Method(
            crate::objects::placeholderobject::placeholder_object_get_connect_to_type_filter_flags
                as *const (),
        )
        .method(
            context,
            c"PlaceholderObject",
            c"uint64 GetConnectToTypeFilterFlags()",
            Some(c"Returns a bit mask, with EntityType for bit indices"),
        );
        HostCall::Method(
            crate::objects::placeholderobject::placeholder_object_set_connect_to_type_filter_flags
                as *const (),
        )
        .method(
            context,
            c"PlaceholderObject",
            c"void SetConnectToTypeFilterFlags(uint64 flags)",
            Some(c"Set a bit mask, with EntityType for bit indices"),
        );
        HostCall::ObjectFirst(self::as_set_unsaved_changes as *const ()).method(
            context,
            c"PlaceholderObject",
            c"void SetUnsavedChanges(bool changes)",
            None,
        );
        HostCall::ObjectFirst(self::as_get_unsaved_changes as *const ()).method(
            context,
            c"PlaceholderObject",
            c"bool GetUnsavedChanges()",
            None,
        );
        HostCall::ObjectLast(crate::view::cast::placeholder as *const ()).method(
            context,
            c"Object",
            c"PlaceholderObject@ opCast()",
            None,
        );
        ffi::as_context_docs_close_brace(context);
    }
}

// ASClearTemporaryDecals
pub(crate) unsafe extern "C" fn as_clear_temporary_decals() {
    unsafe {
        while !(ffi::deque_empty(
            (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_DYNAMIC_DECALS),
        )) {
            let obj: Ptr = *(ffi::deque_front(
                (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_DYNAMIC_DECALS),
            ))
            .cast::<Ptr>();
            ffi::object_set_parent(obj, NULL);
            ffi::scene_graph_unlink_object(*ffi::global_the_scenegraph().cast::<Ptr>(), obj);
            ffi::decal_object_dispose(obj);
            ffi::delete_decal_object(obj);
        }
    }
}

// AttachDecals
pub(crate) unsafe extern "C" fn attach_decals(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::as_clear_temporary_decals as *const ()).function(
            context,
            c"void ClearTemporaryDecals()",
            Some(c"Like blood splats and footprints"),
        );
    }
}

// ResetLevel
pub(crate) unsafe extern "C" fn reset_level() {
    unsafe {
        ffi::scene_graph_queue_level_reset(*ffi::global_the_scenegraph().cast::<Ptr>());
    }
}

// ASGetNumCharacters
pub(crate) unsafe extern "C" fn as_get_num_characters() -> i32 {
    unsafe {
        view::elements::<8>(
            (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_MOVEMENT_OBJECTS),
        )
        .len() as i32
    }
}

// ASGetNumHotspots
pub(crate) unsafe extern "C" fn as_get_num_hotspots() -> i32 {
    unsafe {
        view::elements::<8>((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_HOTSPOTS))
            .len() as i32
    }
}

// Breakpoint
pub(crate) unsafe extern "C" fn breakpoint(val: i32) {
    {
        crate::logging::Line::new(INFO, b"as", b"economy_scripts.cpp", 3499)
            .bytes(b"Breakpoint: ")
            .number((val) as i32)
            .newline();
    }
}

// AttachTokenIterator
pub(crate) unsafe extern "C" fn attach_token_iterator(context: Ptr) {
    unsafe {
        super::tokens::register(context);
        ffi::as_context_docs_close_brace(context);
        HostCall::Cdecl(self::breakpoint as *const ()).function(
            context,
            c"void Breakpoint(int)",
            None,
        );
    }
}

// ASReadCharacter
pub(crate) unsafe extern "C" fn as_read_character(which: i32) -> Ptr {
    unsafe {
        if (which < 0i32)
            || (which
                >= (view::elements::<8>(
                    (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_MOVEMENT_OBJECTS),
                )
                .len() as i32))
        {
            let callstack_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let callstack = callstack_storage.create(|dst| {
                ffi::as_context_get_callstack(
                    dst,
                    *(ffi::stack_top(ffi::global_active_context_stack())).cast::<Ptr>(),
                );
            });
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"There is no movement object #%d\x0a Called from:\x0a%s"),
                which,
                view::characters(callstack).first,
            );
        }
        *(view::elements::<8>(
            (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_MOVEMENT_OBJECTS),
        )
        .get(which as u64))
        .cast::<Ptr>()
    }
}

// ASReadHotspot
pub(crate) unsafe extern "C" fn as_read_hotspot(which: i32) -> Ptr {
    unsafe {
        if (which < 0i32)
            || (which
                >= (view::elements::<8>(
                    (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_HOTSPOTS),
                )
                .len() as i32))
        {
            let callstack_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let callstack = callstack_storage.create(|dst| {
                ffi::as_context_get_callstack(
                    dst,
                    *(ffi::stack_top(ffi::global_active_context_stack())).cast::<Ptr>(),
                );
            });
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"There is no hotspot %d\x0a Called from:\x0a%s"),
                which,
                view::characters(callstack).first,
            );
        }
        *(view::elements::<8>(
            (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_HOTSPOTS),
        )
        .get(which as u64))
        .cast::<Ptr>()
    }
}

// ASReadCharacterID
pub(crate) unsafe extern "C" fn as_read_character_id(which: i32) -> Ptr {
    unsafe {
        if which == 1i32.wrapping_neg() {
            let callstack_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let callstack = callstack_storage.create(|dst| {
                ffi::as_context_get_callstack(
                    dst,
                    *(ffi::stack_top(ffi::global_active_context_stack())).cast::<Ptr>(),
                );
            });
            {
                crate::logging::Line::new(WARNING, b"as", b"economy_scripts.cpp", 3530)
                    .bytes(b"Called ReadCharacter ID with parameter -1 from\x0a ")
                    .c_string(view::characters(callstack).first)
                    .newline();
            }
            return NULL;
        }
        let obj: Ptr =
            ffi::scene_graph_get_object_from_id(*ffi::global_the_scenegraph().cast::<Ptr>(), which);
        if obj.is_null() || ((ffi::object_get_type(obj) as i32) != (MOVEMENT_OBJECT as i32)) {
            let callstack_2_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let callstack_2 = callstack_2_storage.create(|dst| {
                ffi::as_context_get_callstack(
                    dst,
                    *(ffi::stack_top(ffi::global_active_context_stack())).cast::<Ptr>(),
                );
            });
            {
                crate::logging::Line::new(ERROR, b"as", b"economy_scripts.cpp", 3536)
                    .bytes(b"There is no movement object with id ")
                    .number(which)
                    .bytes(b"\n Called from:\n")
                    .c_string(view::characters(callstack_2).first)
                    .newline();
            }
            return NULL;
        }
        obj
    }
}

// ASGetNumItems
pub(crate) unsafe extern "C" fn as_get_num_items() -> i32 {
    unsafe {
        view::elements::<8>(
            (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_ITEM_OBJECTS),
        )
        .len() as i32
    }
}

// ASReadItem
pub(crate) unsafe extern "C" fn as_read_item(which: i32) -> Ptr {
    unsafe {
        if (which < 0i32)
            || (which
                >= (view::elements::<8>(
                    (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_ITEM_OBJECTS),
                )
                .len() as i32))
        {
            let callstack_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let callstack = callstack_storage.create(|dst| {
                ffi::as_context_get_callstack(
                    dst,
                    *(ffi::stack_top(ffi::global_active_context_stack())).cast::<Ptr>(),
                );
            });
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"There is no item object %d\x0a Called from:\x0a%s"),
                which,
                view::characters(callstack).first,
            );
        }
        *(view::elements::<8>(
            (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_ITEM_OBJECTS),
        )
        .get(which as u64))
        .cast::<Ptr>()
    }
}

// ASReadItemID
pub(crate) unsafe extern "C" fn as_read_item_id(which: i32) -> Ptr {
    unsafe {
        let obj: Ptr =
            ffi::scene_graph_get_object_from_id(*ffi::global_the_scenegraph().cast::<Ptr>(), which);
        if obj.is_null() || ((ffi::object_get_type(obj) as i32) != (ITEM_OBJECT as i32)) {
            let callstack_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let callstack = callstack_storage.create(|dst| {
                ffi::as_context_get_callstack(
                    dst,
                    *(ffi::stack_top(ffi::global_active_context_stack())).cast::<Ptr>(),
                );
            });
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"There is no item object %d\x0a Called from:\x0a%s"),
                which,
                view::characters(callstack).first,
            );
        }
        obj
    }
}

// ASReadEnvObjectID
pub(crate) unsafe extern "C" fn as_read_env_object_id(which: i32) -> Ptr {
    unsafe {
        let obj: Ptr =
            ffi::scene_graph_get_object_from_id(*ffi::global_the_scenegraph().cast::<Ptr>(), which);
        if obj.is_null() || ((ffi::object_get_type(obj) as i32) != (ENV_OBJECT as i32)) {
            ffi::fatal_error_2(
                c_text(c"Error"),
                c_text(c"There is no env object %d"),
                which,
            );
        }
        obj
    }
}

// ASObjectExists
pub(crate) unsafe extern "C" fn as_object_exists(which: i32) -> bool {
    unsafe {
        ffi::scene_graph_does_object_with_id_exist(
            *ffi::global_the_scenegraph().cast::<Ptr>(),
            which,
        )
    }
}

// ASMovementObjectExists
pub(crate) unsafe extern "C" fn as_movement_object_exists(id: i32) -> bool {
    unsafe {
        let obj: Ptr =
            ffi::scene_graph_get_object_from_id(*ffi::global_the_scenegraph().cast::<Ptr>(), id);
        !obj.is_null() && ((ffi::object_get_type(obj) as i32) == (MOVEMENT_OBJECT as i32))
    }
}

// ASIsGroupDerived
pub(crate) unsafe extern "C" fn as_is_group_derived(id: i32) -> bool {
    unsafe {
        let obj: Ptr =
            ffi::scene_graph_get_object_from_id(*ffi::global_the_scenegraph().cast::<Ptr>(), id);
        !obj.is_null() && ffi::object_is_group_derived(obj)
    }
}

// GetCharactersInSphere
pub(crate) unsafe extern "C" fn get_characters_in_sphere(
    mut origin: view::Components<3>,
    radius: f32,
    array: Ptr,
) {
    let origin: Ptr = std::ptr::from_mut(&mut origin).cast();
    unsafe {
        let cb_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_contact_info_callback)));
        let cb = cb_storage.create(|dst| {
            ffi::init_contact_info_callback(dst);
        });
        ffi::bullet_world_get_sphere_collisions(
            *((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD))
                .cast::<Ptr>(),
            origin,
            radius,
            cb,
        );
        {
            let mut i: i32 = 0i32;
            while i < ffi::bt_aligned_object_array_size(cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO))
            {
                {
                    let bo: Ptr = *((ffi::bt_aligned_object_array_at(
                        cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO),
                        i,
                    ))
                    .add(CONTACT_INFO_OBJECT))
                    .cast::<Ptr>();
                    if ((!bo.is_null()
                        && !(*bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>()).is_null())
                        && ffi::scene_graph_is_object_sane(
                            *ffi::global_the_scenegraph().cast::<Ptr>(),
                            *bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>(),
                        ))
                        && ((ffi::object_get_type(*bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>())
                            as i32)
                            == (MOVEMENT_OBJECT as i32))
                    {
                        let mut val: i32 =
                            ffi::object_get_id(*bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>());
                        ffi::c_script_array_insert_last(array, (&raw mut val).cast::<u8>());
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// GetCharacters
pub(crate) unsafe extern "C" fn get_characters(array: Ptr) {
    unsafe {
        {
            let range1: Ptr =
                (*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_MOVEMENT_OBJECTS);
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
                        let mut val: i32 = ffi::object_get_id(*movement_object.cast::<Ptr>());
                        ffi::c_script_array_insert_last(array, (&raw mut val).cast::<u8>());
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// GetCharactersInHull
pub(crate) unsafe extern "C" fn get_characters_in_hull(path: Ptr, transform: Ptr, array: Ptr) {
    unsafe {
        let cb_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_contact_info_callback)));
        let cb = cb_storage.create(|dst| {
            ffi::init_contact_info_callback(dst);
        });
        ffi::bullet_world_get_convex_hull_collisions(
            *((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD))
                .cast::<Ptr>(),
            path,
            transform,
            cb,
        );
        {
            let mut i: i32 = 0i32;
            while i < ffi::bt_aligned_object_array_size(cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO))
            {
                {
                    let bo: Ptr = *((ffi::bt_aligned_object_array_at(
                        cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO),
                        i,
                    ))
                    .add(CONTACT_INFO_OBJECT))
                    .cast::<Ptr>();
                    if ((!bo.is_null()
                        && !(*bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>()).is_null())
                        && ffi::scene_graph_is_object_sane(
                            *ffi::global_the_scenegraph().cast::<Ptr>(),
                            *bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>(),
                        ))
                        && ((ffi::object_get_type(*bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>())
                            as i32)
                            == (MOVEMENT_OBJECT as i32))
                    {
                        let mo: Ptr = *bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>();
                        if *mo.add(MOVEMENT_OBJECT_VISIBLE).cast::<bool>() {
                            let mut val: i32 = ffi::object_get_id(mo);
                            ffi::c_script_array_insert_last(array, (&raw mut val).cast::<u8>());
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// GetObjectsInHull
pub(crate) unsafe extern "C" fn get_objects_in_hull(path: Ptr, transform: Ptr, array: Ptr) {
    unsafe {
        let cb_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_contact_info_callback)));
        let cb = cb_storage.create(|dst| {
            ffi::init_contact_info_callback(dst);
        });
        ffi::bullet_world_get_convex_hull_collisions(
            *((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD))
                .cast::<Ptr>(),
            path,
            transform,
            cb,
        );
        {
            let mut i: i32 = 0i32;
            while i < ffi::bt_aligned_object_array_size(cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO))
            {
                {
                    let bo: Ptr = *((ffi::bt_aligned_object_array_at(
                        cb.add(CONTACT_INFO_CALLBACK_CONTACT_INFO),
                        i,
                    ))
                    .add(CONTACT_INFO_OBJECT))
                    .cast::<Ptr>();
                    if (!bo.is_null()
                        && !(*bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>()).is_null())
                        && ffi::scene_graph_is_object_sane(
                            *ffi::global_the_scenegraph().cast::<Ptr>(),
                            *bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>(),
                        )
                    {
                        let mut val: i32 =
                            ffi::object_get_id(*bo.add(BULLET_OBJECT_OWNER_OBJECT).cast::<Ptr>());
                        ffi::c_script_array_insert_last(array, (&raw mut val).cast::<u8>());
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// CreateCustomHull
pub(crate) unsafe extern "C" fn create_custom_hull(key_value: Ptr, array: Ptr) {
    unsafe {
        let data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let data = data_storage.create(|dst| {
            ffi::init_vector_4(dst);
        });
        {
            let mut i: i32 = 0i32;
            let len: i32 = ffi::c_script_array_get_size(array) as i32;
            while i < len {
                {
                    ffi::vector_push_back(data, ffi::c_script_array_at(array, i as u32));
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::bullet_world_create_custom_hull_shape(
            *((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD))
                .cast::<Ptr>(),
            key_value,
            data,
        );
    }
}

// ASDoesItemFitInItem
pub(crate) unsafe extern "C" fn as_does_item_fit_in_item(a: i32, b: i32) -> bool {
    unsafe {
        let obj_a: Ptr =
            ffi::scene_graph_get_object_from_id(*ffi::global_the_scenegraph().cast::<Ptr>(), a);
        let obj_b: Ptr =
            ffi::scene_graph_get_object_from_id(*ffi::global_the_scenegraph().cast::<Ptr>(), b);
        if obj_a.is_null() || ((ffi::object_get_type(obj_a) as i32) != (ITEM_OBJECT as i32)) {
            let callstack_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let callstack = callstack_storage.create(|dst| {
                ffi::as_context_get_callstack(
                    dst,
                    *(ffi::stack_top(ffi::global_active_context_stack())).cast::<Ptr>(),
                );
            });
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"There is no item object %d.\x0a Called from:\x0a%s"),
                a,
                view::characters(callstack).first,
            );
        }
        if obj_b.is_null() || ((ffi::object_get_type(obj_b) as i32) != (ITEM_OBJECT as i32)) {
            let callstack_2_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let callstack_2 = callstack_2_storage.create(|dst| {
                ffi::as_context_get_callstack(
                    dst,
                    *(ffi::stack_top(ffi::global_active_context_stack())).cast::<Ptr>(),
                );
            });
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"There is no item object %d.\x0a Called from:\x0a%s"),
                b,
                view::characters(callstack_2).first,
            );
        }
        let item_obj_a: Ptr = obj_a;
        let item_obj_b: Ptr = obj_b;
        ffi::std_equal_2(
            ffi::item_get_contains(ffi::asset_ref_get_2(ffi::item_object_item_ref(item_obj_b))),
            (ffi::asset_ref_get_2(ffi::item_object_item_ref(item_obj_a))).add(ASSET_PATH),
        )
    }
}

// ASGetFriction
pub(crate) unsafe extern "C" fn as_get_friction(pos: Ptr) -> f32 {
    unsafe {
        ffi::scene_graph_get_material_friction(*ffi::global_the_scenegraph().cast::<Ptr>(), pos)
    }
}

// ASSetPaused
pub(crate) unsafe extern "C" fn as_set_paused(paused: bool) {
    unsafe {
        *ffi::engine_instance()
            .add(ENGINE_MENU_PAUSED)
            .cast::<bool>() = paused;
        ffi::engine_commit_pause(ffi::engine_instance());
    }
}

// ASFindFirstCharacterInGroup
pub(crate) unsafe extern "C" fn as_find_first_character_in_group(id: i32) -> i32 {
    unsafe {
        let obj: Ptr =
            ffi::scene_graph_get_object_from_id(*ffi::global_the_scenegraph().cast::<Ptr>(), id);
        if !obj.is_null() && ffi::object_is_group_derived(obj) {
            let group: Ptr = obj;
            let children_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
            let children = children_storage.create(|dst| {
                ffi::init_vector_7(dst);
            });
            ffi::group_get_top_down_complete_children(group, children);
            {
                let range2: Ptr = children;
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
                        let i: Ptr = view::cursor(begin2);
                        {
                            if (ffi::object_get_type(*i.cast::<Ptr>()) as i32)
                                == (MOVEMENT_OBJECT as i32)
                            {
                                return ffi::object_get_id(*i.cast::<Ptr>());
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
        }
        1i32.wrapping_neg()
    }
}

// AttachScenegraph
pub(crate) unsafe extern "C" fn attach_scenegraph(context: Ptr, scenegraph: Ptr) {
    unsafe {
        *ffi::global_the_scenegraph().cast::<Ptr>() = scenegraph;
        if crate::timeline::active() {
            let descriptor = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_global_function(
                context,
                c_text(c"void LichUpdateAnimationRates(float frames_per_second)"),
                descriptor.create(|dst| {
                    crate::scripting::angelscript::callable::global(
                        dst,
                        crate::objects::movementobject::animation_budget::update as *const ()
                            as Ptr,
                    );
                }),
                AS_CALL_CDECL,
            );
        }
        HostCall::Cdecl(self::as_get_num_characters as *const ()).function(
            context,
            c"int GetNumCharacters()",
            None,
        );
        HostCall::Cdecl(self::as_get_num_hotspots as *const ()).function(
            context,
            c"int GetNumHotspots()",
            None,
        );
        HostCall::Cdecl(self::as_get_num_items as *const ()).function(
            context,
            c"int GetNumItems()",
            None,
        );
        HostCall::Cdecl(self::get_characters_in_sphere as *const ()).function(
            context,
            c"void GetCharactersInSphere(vec3 position, float radius, array<int>@ id_array)",
            None,
        );
        HostCall::Cdecl(self::get_characters as *const ()).function(
            context,
            c"void GetCharacters(array<int>@ id_array)",
            None,
        );
        HostCall::Cdecl(self::get_characters_in_hull as *const ()).function(
            context,
            c"void GetCharactersInHull(string model_path, mat4, array<int>@ id_array)",
            None,
        );
        HostCall::Cdecl(self::get_objects_in_hull as *const ()).function(
            context,
            c"void GetObjectsInHull(string model_path, mat4, array<int>@ id_array)",
            None,
        );
        HostCall::Cdecl(self::reset_level as *const ()).function(
            context,
            c"void ResetLevel()",
            None,
        );
        HostCall::Cdecl(self::as_does_item_fit_in_item as *const ()).function(
            context,
            c"bool DoesItemFitInItem(int item_id, int holster_item_id)",
            None,
        );
        HostCall::Cdecl(self::as_get_friction as *const ()).function(
            context,
            c"float GetFriction(const vec3 &in position)",
            None,
        );
        HostCall::Cdecl(self::create_custom_hull as *const ()).function(
            context,
            c"void CreateCustomHull(const string &in key, const array<vec3> &vertices)",
            None,
        );
        ffi::as_context_register_object_type(
            context,
            c_text(c"Object"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        ffi::define_rigged_object_type_public(context);
        if {
            let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::as_context_type_exists(
                context,
                tmp_12.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"MovementObject"));
                }),
            ))
        } {
            ffi::define_movement_object_type_public(context);
            ffi::as_context_docs_close_brace(context);
        }
        ffi::define_item_object_type_public(context);
        ffi::define_env_object_type_public(context);
        ffi::define_hotspot_type_public(context);
        ffi::attach_object(context);
        HostCall::Cdecl(self::as_read_character as *const ()).function(
            context,
            c"MovementObject@ ReadCharacter(int index)",
            Some(c"e.g. first character in scene"),
        );
        HostCall::Cdecl(self::as_read_character_id as *const ()).function(
            context,
            c"MovementObject@ ReadCharacterID(int id)",
            Some(c"e.g. character with object ID 39"),
        );
        HostCall::Cdecl(self::as_read_hotspot as *const ()).function(
            context,
            c"Hotspot@ ReadHotspot(int index)",
            None,
        );
        HostCall::Cdecl(self::as_read_item as *const ()).function(
            context,
            c"ItemObject@ ReadItem(int index)",
            None,
        );
        HostCall::Cdecl(self::as_read_item_id as *const ()).function(
            context,
            c"ItemObject@ ReadItemID(int id)",
            None,
        );
        HostCall::Cdecl(self::as_read_env_object_id as *const ()).function(
            context,
            c"EnvObject@ ReadEnvObjectID(int id)",
            None,
        );
        HostCall::Cdecl(self::as_object_exists as *const ()).function(
            context,
            c"bool ObjectExists(int id)",
            None,
        );
        HostCall::Cdecl(self::as_movement_object_exists as *const ()).function(
            context,
            c"bool MovementObjectExists(int id)",
            None,
        );
        HostCall::Cdecl(self::as_is_group_derived as *const ()).function(
            context,
            c"bool IsGroupDerived(int id)",
            None,
        );
        HostCall::Cdecl(self::as_set_paused as *const ()).function(
            context,
            c"void SetPaused(bool paused)",
            None,
        );
        HostCall::Cdecl(self::as_find_first_character_in_group as *const ()).function(
            context,
            c"int FindFirstCharacterInGroup(int id)",
            None,
        );
    }
}

// ASClearUndoHistory
pub(crate) unsafe extern "C" fn as_clear_undo_history() {
    unsafe {
        ffi::map_editor_clear_undo_history(
            *((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>(),
        );
    }
}

// ASRibbonItemSetEnabled
pub(crate) unsafe extern "C" fn as_ribbon_item_set_enabled(_str_value: Ptr, _val: bool) {
    {}
}

// ASRibbonItemSetToggled
pub(crate) unsafe extern "C" fn as_ribbon_item_set_toggled(_str_value: Ptr, _val: bool) {
    {}
}

// ASRibbonItemFlash
pub(crate) unsafe extern "C" fn as_ribbon_item_flash(_str_value: Ptr) {
    {}
}

// ASMediaMode
pub(crate) unsafe extern "C" fn as_media_mode() -> bool {
    unsafe { ffi::graphics_media_mode(ffi::graphics_instance()) }
}

// ASSetMediaMode
pub(crate) unsafe extern "C" fn as_set_media_mode(val: bool) {
    unsafe {
        ffi::graphics_set_media_mode(ffi::graphics_instance(), val);
    }
}

// ASSetInterlevelData
pub(crate) unsafe extern "C" fn as_set_interlevel_data(key_value: Ptr, val: Ptr) {
    unsafe {
        ffi::basic_string_assign(
            ffi::map_at_2(
                ffi::engine_instance().add(ENGINE_INTERLEVEL_DATA),
                key_value,
            ),
            val,
        );
    }
}

// ASGetInterlevelData
pub(crate) unsafe extern "C" fn as_get_interlevel_data(output: Ptr, key_value: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string(
            output,
            ffi::map_at_2(
                ffi::engine_instance().add(ENGINE_INTERLEVEL_DATA),
                key_value,
            ),
        );
        output
    }
}

// AttachLevel
pub(crate) unsafe extern "C" fn attach_level(context: Ptr) {
    unsafe {
        ffi::level_define_level_type_public(context);
        ffi::as_context_register_global_property(
            context,
            c_text(c"Level level"),
            *((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_LEVEL)).cast::<Ptr>(),
        );
        HostCall::Cdecl(self::as_clear_undo_history as *const ()).function(
            context,
            c"void ClearUndoHistory()",
            None,
        );
        HostCall::Cdecl(self::as_ribbon_item_set_enabled as *const ()).function(
            context,
            c"void RibbonItemSetEnabled(const string &in, bool)",
            None,
        );
        HostCall::Cdecl(self::as_ribbon_item_set_toggled as *const ()).function(
            context,
            c"void RibbonItemSetToggled(const string &in, bool)",
            None,
        );
        HostCall::Cdecl(self::as_ribbon_item_flash as *const ()).function(
            context,
            c"void RibbonItemFlash(const string &in)",
            None,
        );
        HostCall::Cdecl(self::as_media_mode as *const ()).function(
            context,
            c"bool MediaMode()",
            None,
        );
        HostCall::Cdecl(self::as_set_media_mode as *const ()).function(
            context,
            c"void SetMediaMode(bool)",
            None,
        );
    }
}

// AttachInterlevelData
pub(crate) unsafe extern "C" fn attach_interlevel_data(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::as_set_interlevel_data as *const ()).function(
            context,
            c"void SetInterlevelData(const string &in, const string &in)",
            None,
        );
        HostCall::Cdecl(self::as_get_interlevel_data as *const ()).function(
            context,
            c"string GetInterlevelData(const string &in)",
            None,
        );
    }
}

// AS_TextureAssetRefConstructor
pub(crate) unsafe extern "C" fn as_texture_asset_ref_constructor(memory: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_asset_ref(placement);
            placement
        };
    }
}

// AS_TextureAssetRefCopyConstructor
pub(crate) unsafe extern "C" fn as_texture_asset_ref_copy_constructor(memory: Ptr, other: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_asset_ref_2(placement, other);
            placement
        };
    }
}

// AS_TextureAssetRefDestructor
pub(crate) unsafe extern "C" fn as_texture_asset_ref_destructor(memory: Ptr) {
    unsafe {
        ffi::asset_ref_asset_ref(memory);
    }
}

// AS_TextureAssetRefOpAssign
pub(crate) unsafe extern "C" fn as_texture_asset_ref_op_assign(self_value: Ptr, other: Ptr) -> Ptr {
    unsafe { ffi::asset_ref_assign(self_value, other) }
}

// AS_TextureAssetRefOpEquals
pub(crate) unsafe extern "C" fn as_texture_asset_ref_op_equals(
    self_value: Ptr,
    other: Ptr,
) -> bool {
    unsafe { ffi::asset_ref_equal(self_value, other) }
}

// AS_TextureAssetRefOpCmp
pub(crate) unsafe extern "C" fn as_texture_asset_ref_op_cmp(self_value: Ptr, other: Ptr) -> i32 {
    unsafe { ffi::asset_ref_cmp(self_value, other) as i32 }
}

// AS_LoadTexture
pub(crate) unsafe extern "C" fn as_load_texture(
    output: Ptr,
    path: Ptr,
    texture_load_flags: u32,
) -> Ptr {
    unsafe {
        ffi::asset_manager_load_sync_3(
            output,
            ffi::engine_get_asset_manager(ffi::engine_instance()),
            path,
            texture_load_flags,
            0i32 as u32,
        );
        output
    }
}

// GetUserPickedWritePath
pub(crate) unsafe extern "C" fn get_user_picked_write_path(
    output: Ptr,
    suffix: Ptr,
    default_path: Ptr,
) -> Ptr {
    unsafe {
        let buf_size: i32 = 512i32;
        let buf_storage = std::pin::pin!(Storage::<512>::new(None));
        let buf = buf_storage.zeroed();
        let err: u32 = ffi::dialog_write_file(
            view::characters(suffix).first,
            1i32,
            view::characters(default_path).first,
            buf,
            buf_size,
        );
        if !(err != 0u32) {
            ffi::init_basic_string_2(output, buf);
            output
        } else {
            ffi::init_basic_string_2(output, c_text(c""));
            output
        }
    }
}

// GetUserPickedReadPath
pub(crate) unsafe extern "C" fn get_user_picked_read_path(
    output: Ptr,
    suffix: Ptr,
    default_path: Ptr,
) -> Ptr {
    unsafe {
        *ffi::input_instance()
            .add(INPUT_IGNORE_MOUSE_FRAME)
            .cast::<bool>() = true;
        let buf_size: i32 = 512i32;
        let buffer_storage = std::pin::pin!(Storage::<512>::new(None));
        let buffer = buffer_storage.zeroed();
        let err: u32 = ffi::dialog_read_file(
            view::characters(suffix).first,
            1i32,
            view::characters(default_path).first,
            buffer,
            buf_size,
        );
        if (err as i32) != (NO_ERR as i32) {
            {
                crate::logging::Line::new(ERROR, b"as", b"economy_scripts.cpp", 5261)
                    .c_string(ffi::dialog_dialog_err_string(err))
                    .newline();
            }
            ffi::init_basic_string_2(output, c_text(c""));
            output
        } else {
            let shortened_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let shortened = {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                shortened_storage.create(|dst| {
                    ffi::find_shortest_path(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::init_basic_string_2(dst, buffer);
                        }),
                    );
                })
            };
            ffi::init_basic_string_4(output, shortened);
            output
        }
    }
}

// AS_FindShortestPath
pub(crate) unsafe extern "C" fn as_find_shortest_path(output: Ptr, path: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<4108>::new(None));
            ffi::path_get_original_path_str(
                output,
                tmp.create(|dst| {
                    ffi::find_shortest_path2(dst, path);
                }),
            );
            output
        }
    }
}

// AS_FindFilePath
pub(crate) unsafe extern "C" fn as_find_file_path(output: Ptr, path: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<4108>::new(None));
            ffi::path_get_full_path_str(
                output,
                tmp.create(|dst| {
                    ffi::find_file_path_3(dst, path);
                }),
            );
            output
        }
    }
}

// AttachIMGUI

// Register Dear ImGui functions to be accessible to an angelscript context
pub(crate) unsafe extern "C" fn attach_imgui(context: Ptr) {
    unsafe {
        // TextureLoadFlags - This is a phoenix engine thing, not a Dear ImGui thing, but is necessary in order to feed images to Dear ImGui
        ffi::as_context_register_enum(context, c_text(c"TextureLoadFlags"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"TextureLoadFlags"),
            c_text(c"TextureLoadFlags_SRGB"),
            PX_SRGB as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"TextureLoadFlags"),
            c_text(c"TextureLoadFlags_NoMipmap"),
            PX_NOMIPMAP as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"TextureLoadFlags"),
            c_text(c"TextureLoadFlags_NoConvert"),
            PX_NOCONVERT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"TextureLoadFlags"),
            c_text(c"TextureLoadFlags_NoLiveUpdate"),
            PX_NOLIVEUPDATE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"TextureLoadFlags"),
            c_text(c"TextureLoadFlags_NoReduce"),
            PX_NOREDUCE as i32,
        );
        // TextureAssetRef - This is a phoenix engine thing, not a Dear ImGui thing, but is necessary in order to feed images to Dear ImGui
        ffi::as_context_register_object_type(
            context,
            c_text(c"TextureAssetRef"),
            16u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_APP_CLASS_CDAK as i32)) as u32,
        );
        HostCall::ObjectFirst(self::as_texture_asset_ref_constructor as *const ()).behaviour(
            context,
            c"TextureAssetRef",
            AS_BEHAVE_CONSTRUCT,
            c"void TextureAssetRef()",
            None,
        );
        HostCall::ObjectFirst(self::as_texture_asset_ref_copy_constructor as *const ()).behaviour(
            context,
            c"TextureAssetRef",
            AS_BEHAVE_CONSTRUCT,
            c"void TextureAssetRef(const TextureAssetRef &in other)",
            None,
        );
        HostCall::ObjectFirst(self::as_texture_asset_ref_destructor as *const ()).behaviour(
            context,
            c"TextureAssetRef",
            AS_BEHAVE_DESTRUCT,
            c"void TextureAssetRef()",
            None,
        );
        HostCall::Method(self::texture_valid as *const ()).method(
            context,
            c"TextureAssetRef",
            c"bool IsValid()",
            None,
        );
        HostCall::Method(self::texture_clear as *const ()).method(
            context,
            c"TextureAssetRef",
            c"void Clear()",
            None,
        );
        HostCall::ObjectFirst(self::as_texture_asset_ref_op_assign as *const ()).method(
            context,
            c"TextureAssetRef",
            c"TextureAssetRef& opAssign(const TextureAssetRef &in other)",
            None,
        );
        HostCall::ObjectFirst(self::as_texture_asset_ref_op_equals as *const ()).method(
            context,
            c"TextureAssetRef",
            c"bool opEquals(const TextureAssetRef &in other)",
            None,
        );
        HostCall::ObjectFirst(self::as_texture_asset_ref_op_cmp as *const ()).method(
            context,
            c"TextureAssetRef",
            c"int opCmp(const TextureAssetRef &in other)",
            None,
        );
        HostCall::Cdecl(self::as_load_texture as *const ()).function(
            context,
            c"TextureAssetRef LoadTexture(const string &in name, uint32 texture_load_flags = 0)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_begin as *const ()).function(
            context,
            c"bool ImGui_Begin(const string &in name, int flags = 0)",
            Some(c"bool ImGui_Begin(const string &in name, ImGuiWindowFlags flags = 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_begin2 as *const ()).function(
            context,
            c"bool ImGui_Begin(const string &in name, bool &inout is_open, int flags = 0)",
            Some(c"bool ImGui_Begin(const string &in name, bool &inout is_open, ImGuiWindowFlags flags = 0)"),
        );
        HostCall::Cdecl(crate::gui::controls::ui_end as *const ()).function(
            context,
            c"void ImGui_End()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_begin_child as *const ()).function(
            context,
            c"bool ImGui_BeginChild(const string &in str_id, const vec2 &in size = vec2(0,0), bool border = false, int extra_flags = 0)",
            Some(c"bool ImGui_BeginChild(const string &in str_id, const vec2 &in size = vec2(0,0), bool border = false, ImGuiWindowFlags extra_flags = 0)"),
        );
        HostCall::Cdecl(crate::gui::imgui::begin_child_4 as *const ()).function(
            context,
            c"bool ImGui_BeginChild(uint id, const vec2 &in size = vec2(0,0), bool border = false, int extra_flags = 0)",
            Some(c"bool ImGui_BeginChild(uint id, const vec2 &in size = vec2(0,0), bool border = false, ImGuiWindowFlags extra_flags = 0)"),
        );
        HostCall::Cdecl(crate::gui::controls::ui_end_child as *const ()).function(
            context,
            c"void ImGui_EndChild()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_content_region_max as *const ()).function(
            context,
            c"vec2 ImGui_GetContentRegionMax()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_content_region_avail as *const ()).function(
            context,
            c"vec2 ImGui_GetContentRegionAvail()",
            None,
        );
        HostCall::Cdecl(crate::gui::imgui::get_content_region_avail_width as *const ()).function(
            context,
            c"float ImGui_GetContentRegionAvailWidth()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_window_content_region_min as *const ())
            .function(context, c"vec2 ImGui_GetWindowContentRegionMin()", None);
        HostCall::Cdecl(crate::gui::controls::ui_get_window_content_region_max as *const ())
            .function(context, c"vec2 ImGui_GetWindowContentRegionMax()", None);
        HostCall::Cdecl(crate::gui::imgui::get_window_content_region_width as *const ()).function(
            context,
            c"float ImGui_GetWindowContentRegionWidth()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_window_pos as *const ()).function(
            context,
            c"vec2 ImGui_GetWindowPos()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_window_size as *const ()).function(
            context,
            c"vec2 ImGui_GetWindowSize()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_window_width as *const ()).function(
            context,
            c"float ImGui_GetWindowWidth()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_window_height as *const ()).function(
            context,
            c"float ImGui_GetWindowHeight()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_is_window_collapsed as *const ()).function(
            context,
            c"bool ImGui_IsWindowCollapsed()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_is_window_appearing as *const ()).function(
            context,
            c"bool ImGui_IsWindowAppearing()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_window_font_scale as *const ()).function(
            context,
            c"void ImGui_SetWindowFontScale(float scale)",
            None,
        );
        HostCall::Cdecl(crate::gui::imgui::set_next_window_pos as *const ()).function(
            context,
            c"void ImGui_SetNextWindowPos(const vec2 &in pos, int cond = 0)",
            Some(c"void ImGui_SetNextWindowPos(const vec2 &in pos, ImGuiSetCond cond = 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_set_next_window_pos_center as *const ()).function(
            context,
            c"void ImGui_SetNextWindowPosCenter(int cond = 0)",
            Some(c"void ImGui_SetNextWindowPosCenter(ImGuiSetCond cond = 0)"),
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_next_window_size as *const ()).function(
            context,
            c"void ImGui_SetNextWindowSize(const vec2 &in size, int cond = 0)",
            Some(c"void ImGui_SetNextWindowSize(const vec2 &in size, ImGuiSetCond cond = 0)"),
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_next_window_content_size as *const ())
            .function(
                context,
                c"void ImGui_SetNextWindowContentSize(const vec2 &in size)",
                None,
            );
        HostCall::Cdecl(ui::as_im_gui_set_next_window_content_width as *const ()).function(
            context,
            c"void ImGui_SetNextWindowContentWidth(float width)",
            None,
        );
        HostCall::Cdecl(crate::gui::imgui::set_next_window_collapsed as *const ()).function(
            context,
            c"void ImGui_SetNextWindowCollapsed(bool collapsed, int cond = 0)",
            Some(c"void ImGui_SetNextWindowCollapsed(bool collapsed, ImGuiSetCond cond = 0)"),
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_next_window_focus as *const ()).function(
            context,
            c"void ImGui_SetNextWindowFocus()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_window_pos as *const ()).function(
            context,
            c"void ImGui_SetWindowPos(const vec2 &in pos, int cond = 0)",
            Some(c"void ImGui_SetWindowPos(const vec2 &in pos, ImGuiSetCond cond = 0)"),
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_window_size as *const ()).function(
            context,
            c"void ImGui_SetWindowSize(const vec2 &in size, int cond = 0)",
            Some(c"void ImGui_SetWindowSize(const vec2 &in size, ImGuiSetCond cond = 0)"),
        );
        HostCall::Cdecl(crate::gui::imgui::set_window_collapsed as *const ()).function(
            context,
            c"void ImGui_SetWindowCollapsed(bool collapsed, int cond = 0)",
            Some(c"void ImGui_SetWindowCollapsed(bool collapsed, ImGuiSetCond cond = 0)"),
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_window_focus as *const ()).function(
            context,
            c"void ImGui_SetWindowFocus()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_set_window_pos2 as *const ()).function(
            context,
            c"void ImGui_SetWindowPos(const string &in name, const vec2 &in pos, int cond = 0)",
            Some(c"void ImGui_SetWindowPos(const string &in name, const vec2 &in pos, ImGuiSetCond cond = 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_set_window_size2 as *const ()).function(
            context,
            c"void ImGui_SetWindowSize(const string &in name, const vec2 &in size, int cond = 0)",
            Some(c"void ImGui_SetWindowSize(const string &in name, const vec2 &in size, ImGuiSetCond cond = 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_set_window_collapsed2 as *const ()).function(
            context,
            c"void ImGui_SetWindowCollapsed(const string &in name, bool collapsed, int cond = 0)",
            Some(c"void ImGui_SetWindowCollapsed(const string &in name, bool collapsed, ImGuiSetCond cond = 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_set_window_focus2 as *const ()).function(
            context,
            c"void ImGui_SetWindowFocus(const string &in name)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_get_mouse_wheel as *const ()).function(
            context,
            c"float ImGui_GetMouseWheel()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_scroll_x as *const ()).function(
            context,
            c"float ImGui_GetScrollX()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_scroll_y as *const ()).function(
            context,
            c"float ImGui_GetScrollY()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_scroll_max_x as *const ()).function(
            context,
            c"float ImGui_GetScrollMaxX()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_scroll_max_y as *const ()).function(
            context,
            c"float ImGui_GetScrollMaxY()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_scroll_x as *const ()).function(
            context,
            c"void ImGui_SetScrollX(float scroll_x)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_scroll_y_here as *const ()).function(
            context,
            c"void ImGui_SetScrollY(float scroll_y)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_scroll_here_y as *const ()).function(
            context,
            c"void ImGui_SetScrollHere(float center_y_ratio = 0.5f)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_scroll_from_pos_y as *const ()).function(
            context,
            c"void ImGui_SetScrollFromPosY(float pos_y, float center_y_ratio = 0.5f)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_keyboard_focus_here as *const ()).function(
            context,
            c"void ImGui_SetKeyboardFocusHere(int offset = 0)",
            None,
        );
        HostCall::Cdecl(crate::sdk::default_focus as *const ()).function(
            context,
            c"void ImGui_SetItemDefaultFocus()",
            None,
        );
        // Parameters stacks (shared)
        HostCall::Cdecl(crate::gui::controls::ui_push_style_color as *const ()).function(
            context,
            c"void ImGui_PushStyleColor(int idx, const vec4 &in col)",
            Some(c"void ImGui_PushStyleColor(ImGuiCol idx, const vec4 &in col)"),
        );
        HostCall::Cdecl(crate::gui::controls::ui_pop_style_color as *const ()).function(
            context,
            c"void ImGui_PopStyleColor(int count = 1)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_push_style_var_scalar as *const ()).function(
            context,
            c"void ImGui_PushStyleVar(int idx, float val)",
            Some(c"void ImGui_PushStyleVar(ImGuiStyleVar idx, float val)"),
        );
        HostCall::Cdecl(crate::gui::controls::ui_push_style_var as *const ()).function(
            context,
            c"void ImGui_PushStyleVar(int idx, const vec2 &in val)",
            Some(c"void ImGui_PushStyleVar(ImGuiStyleVar idx, const vec2 &in val)"),
        );
        HostCall::Cdecl(ui::as_im_gui_push_style_var3 as *const ()).function(
            context,
            c"void ImGui_PushStyleVar(int idx, bool val)",
            Some(c"void ImGui_PushStyleVar(ImGuiStyleVar idx, bool val)"),
        );
        HostCall::Cdecl(ui::as_im_gui_push_style_var4 as *const ()).function(
            context,
            c"void ImGui_PushStyleVar(int idx, int val)",
            Some(c"void ImGui_PushStyleVar(ImGuiStyleVar idx, int val)"),
        );
        HostCall::Cdecl(crate::gui::imgui::begin_disabled as *const ()).function(
            context,
            c"void ImGui_BeginDisabled(bool is_disabled)",
            Some(c"void ImGui_BeginDisabled(bool is_disabled)"),
        );
        HostCall::Cdecl(crate::gui::controls::ui_end_disabled as *const ()).function(
            context,
            c"void ImGui_EndDisabled()",
            Some(c"void ImGui_EndDisabled()"),
        );
        HostCall::Cdecl(crate::gui::controls::ui_pop_style_var as *const ()).function(
            context,
            c"void ImGui_PopStyleVar(int count = 1)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_get_style_color_vec4 as *const ()).function(
            context,
            c"vec4 ImGui_GetStyleColorVec4(int idx)",
            Some(c"string ImGui_GetStyleColName(ImGuiCol idx)"),
        );
        HostCall::Cdecl(ui::as_im_gui_get_color_u32 as *const ()).function(
            context,
            c"uint32 ImGui_GetColorU32(uint32 idx, float alpha_mul = 1.0f)",
            Some(c"uint32 GetColorU32(ImGuiCol idx, float alpha_mul = 1.0f)"),
        );
        HostCall::Cdecl(ui::as_im_gui_get_color_u32_2 as *const ()).function(
            context,
            c"uint32 ImGui_GetColorU32(const vec3 &in col)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_color_u32 as *const ()).function(
            context,
            c"uint32 ImGui_GetColorU32(const vec4 &in col)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_get_color_u32_4 as *const ()).function(
            context,
            c"uint32 ImGui_GetColorU32(float r, float g, float b, float alpha_mul = 1.0f)",
            None,
        );
        // Parameters stacks (current window)
        HostCall::Cdecl(crate::gui::controls::ui_push_item_width as *const ()).function(
            context,
            c"void ImGui_PushItemWidth(float item_width)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_pop_item_width as *const ()).function(
            context,
            c"void ImGui_PopItemWidth()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_calc_item_width as *const ()).function(
            context,
            c"float ImGui_CalcItemWidth()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_push_text_wrap_pos as *const ()).function(
            context,
            c"void ImGui_PushTextWrapPos(float wrap_pos_x = 0.0f)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_pop_text_wrap_pos as *const ()).function(
            context,
            c"void ImGui_PopTextWrapPos()",
            None,
        );
        HostCall::Cdecl(crate::gui::imgui::push_allow_keyboard_focus as *const ()).function(
            context,
            c"void ImGui_PushAllowKeyboardFocus(bool allow_keyboard_focus)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_pop_allow_keyboard_focus as *const ()).function(
            context,
            c"void ImGui_PopAllowKeyboardFocus()",
            None,
        );
        HostCall::Cdecl(crate::gui::imgui::push_button_repeat as *const ()).function(
            context,
            c"void ImGui_PushButtonRepeat(bool repeat)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_pop_button_repeat as *const ()).function(
            context,
            c"void ImGui_PopButtonRepeat()",
            None,
        );
        // Cursor / Layout
        HostCall::Cdecl(crate::gui::controls::ui_separator as *const ()).function(
            context,
            c"void ImGui_Separator()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_same_line as *const ()).function(
            context,
            c"void ImGui_SameLine(float pos_x = 0.0, float spacing_w = -1.0)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_new_line as *const ()).function(
            context,
            c"void ImGui_NewLine()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_spacing as *const ()).function(
            context,
            c"void ImGui_Spacing()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_dummy as *const ()).function(
            context,
            c"void ImGui_Dummy(const vec2 &in size)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_indent as *const ()).function(
            context,
            c"void ImGui_Indent(float indent_w = 0.0f)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_unindent as *const ()).function(
            context,
            c"void ImGui_Unindent(float indent_w = 0.0f)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_begin_group as *const ()).function(
            context,
            c"void ImGui_BeginGroup()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_end_group as *const ()).function(
            context,
            c"void ImGui_EndGroup()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_cursor_pos as *const ()).function(
            context,
            c"vec2 ImGui_GetCursorPos()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_cursor_pos_x as *const ()).function(
            context,
            c"float ImGui_GetCursorPosX()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_cursor_pos_y as *const ()).function(
            context,
            c"float ImGui_GetCursorPosY()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_cursor_pos as *const ()).function(
            context,
            c"void ImGui_SetCursorPos(const vec2 &in local_pos)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_cursor_pos_x as *const ()).function(
            context,
            c"void ImGui_SetCursorPosX(float x)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_cursor_pos_y as *const ()).function(
            context,
            c"void ImGui_SetCursorPosY(float y)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_cursor_start_pos as *const ()).function(
            context,
            c"vec2 ImGui_GetCursorStartPos()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_cursor_screen_pos as *const ()).function(
            context,
            c"vec2 ImGui_GetCursorScreenPos()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_get_display_size as *const ()).function(
            context,
            c"vec2 ImGui_GetDisplaySize()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_cursor_screen_pos as *const ()).function(
            context,
            c"void ImGui_SetCursorScreenPos(const vec2 &in pos)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_align_text_to_frame_padding as *const ())
            .function(context, c"void ImGui_AlignFirstTextHeightToWidgets()", None);
        HostCall::Cdecl(crate::gui::controls::ui_align_text_to_frame_padding as *const ())
            .function(context, c"void ImGui_AlignTextToFramePadding()", None);
        HostCall::Cdecl(crate::gui::controls::ui_get_text_line_height as *const ()).function(
            context,
            c"float ImGui_GetTextLineHeight()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_text_line_height_with_spacing as *const ())
            .function(context, c"float ImGui_GetTextLineHeightWithSpacing()", None);
        HostCall::Cdecl(crate::gui::controls::ui_get_frame_height_with_spacing as *const ())
            .function(
                context,
                c"float ImGui_GetItemsLineHeightWithSpacing()",
                None,
            );
        HostCall::Cdecl(crate::gui::controls::ui_get_frame_height as *const ()).function(
            context,
            c"float ImGui_GetFrameHeight()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_frame_height_with_spacing as *const ())
            .function(context, c"float ImGui_GetFrameHeightWithSpacing()", None);
        HostCall::Cdecl(ui::script_columns as *const ()).function(
            context,
            c"bool ImGui_Columns(int count = 1, bool border = true)",
            None,
        );
        HostCall::Cdecl(ui::script_columns_named as *const ()).function(
            context,
            c"bool ImGui_Columns(int count, const string &in id, bool border = true)",
            None,
        );
        HostCall::Cdecl(ui::script_next_column as *const ()).function(
            context,
            c"bool ImGui_NextColumn()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_column_index as *const ()).function(
            context,
            c"int ImGui_GetColumnIndex()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_column_offset as *const ()).function(
            context,
            c"float ImGui_GetColumnOffset(int column_index = -1)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_column_offset as *const ()).function(
            context,
            c"void ImGui_SetColumnOffset(int column_index, float offset_x)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_column_width as *const ()).function(
            context,
            c"float ImGui_GetColumnWidth(int column_index = -1)",
            None,
        );
        HostCall::Cdecl(ui::script_set_column_width as *const ()).function(
            context,
            c"float ImGui_SetColumnWidth(int column_index, float width)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_columns_count as *const ()).function(
            context,
            c"int ImGui_GetColumnsCount()",
            None,
        );
        // ID scopes
        HostCall::Cdecl(ui::as_im_gui_push_id as *const ()).function(
            context,
            c"void ImGui_PushID(const string &in str)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_push_id_address as *const ()).function(
            context,
            c"void ImGui_PushID(const ? &in ptr_id)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_push_id_int as *const ()).function(
            context,
            c"void ImGui_PushID(int int_id)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_pop_id as *const ()).function(
            context,
            c"void ImGui_PopID()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_get_id as *const ()).function(
            context,
            c"uint ImGui_GetID(const string &in str_id)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_id_address as *const ()).function(
            context,
            c"uint ImGui_GetID(const ? &in ptr_id)",
            None,
        );
        // Widgets: Text
        HostCall::Cdecl(ui::as_im_gui_text as *const ()).function(
            context,
            c"void ImGui_Text(const string &in label)",
            Some(c"Note: label is not a format string, unlike in Dear ImGui. Use string concatenation instead"),
        );
        HostCall::Cdecl(ui::as_im_gui_text_colored as *const ()).function(
            context,
            c"void ImGui_TextColored(const vec4 &in color, const string &in label)",
            Some(c"Note: label is not a format string, unlike in Dear ImGui. Use string concatenation instead"),
        );
        HostCall::Cdecl(ui::as_im_gui_text_disabled as *const ()).function(
            context,
            c"void ImGui_TextDisabled(const string &in label)",
            Some(c"Note: label is not a format string, unlike in Dear ImGui. Use string concatenation instead"),
        );
        HostCall::Cdecl(ui::as_im_gui_text_wrapped as *const ()).function(
            context,
            c"void ImGui_TextWrapped(const string &in label)",
            Some(c"Note: label is not a format string, unlike in Dear ImGui. Use string concatenation instead"),
        );
        HostCall::Cdecl(ui::as_im_gui_label_text as *const ()).function(
            context,
            c"void ImGui_LabelText(const string &in str, const string &in label)",
            Some(c"Note: label is not a format string, unlike in Dear ImGui. Use string concatenation instead"),
        );
        HostCall::Cdecl(crate::gui::controls::ui_bullet as *const ()).function(
            context,
            c"void ImGui_Bullet()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_bullet_text as *const ()).function(
            context,
            c"void ImGui_BulletText(const string &in label)",
            Some(c"Note: label is not a format string, unlike in Dear ImGui. Use string concatenation instead"),
        );
        // Widgets: Main
        HostCall::Cdecl(ui::as_im_gui_button as *const ()).function(
            context,
            c"bool ImGui_Button(const string &in, const vec2 &in size = vec2(0,0))",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_small_button as *const ()).function(
            context,
            c"bool ImGui_SmallButton(const string &in label)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_invisible_button as *const ()).function(
            context,
            c"bool ImGui_InvisibleButton(const string &in str_id, const vec2 &in size)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_image as *const ()).function(
            context,
            c"void ImGui_Image(const TextureAssetRef &in texture, const vec2 &in size, const vec2 &in uv0 = vec2(0,0), const vec2 &in uv1 = vec2(1,1), const vec4 &in tint_color = vec4(1,1,1,1), const vec4 &in border_color = vec4(0,0,0,0))",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_image_button as *const ()).function(
            context,
            c"bool ImGui_ImageButton(const TextureAssetRef &in texture, const vec2 &in size, const vec2 &in uv0 = vec2(0,0), const vec2 &in uv1 = vec2(1,1), int frame_padding = -1, const vec4 &in background_color = vec4(0,0,0,0), const vec4 &in tint_color = vec4(1,1,1,1))",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_checkbox as *const ()).function(
            context,
            c"bool ImGui_Checkbox(const string &in label, bool &inout value)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_checkbox_flags as *const ()).function(
            context,
            c"bool ImGui_CheckboxFlags(const string &in label, uint &inout flags, uint flags_value)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_radio_button as *const ()).function(
            context,
            c"bool ImGui_RadioButton(const string &in label, bool active)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_radio_button2 as *const ()).function(
            context,
            c"bool ImGui_RadioButton(const string &in label, int &inout value, int v_button)",
            None,
        );
        // Widgets: Combo box
        HostCall::Cdecl(ui::as_im_gui_begin_combo as *const ()).function(
            context,
            c"bool ImGui_BeginCombo(const string &in label, const string& in preview_value, int flags = 0)",
            Some(c"bool ImGui_BeginCombo(const string &in label, const string& in preview_value, ImGuiComboFlags flags = 0)"),
        );
        HostCall::Cdecl(crate::gui::controls::ui_end_combo as *const ()).function(
            context,
            c"void ImGui_EndCombo()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_combo as *const ()).function(
            context,
            c"bool ImGui_Combo(const string &in label, int &inout current_item, const array<string> &in items, int popup_max_height_in_items = -1)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_combo2 as *const ()).function(
            context,
            c"bool ImGui_Combo(const string &in label, int &inout current_item, const string &in items_separated_by_zeros, int popup_max_height_in_items = -1)",
            None,
        );
        // Widgets: Drags
        HostCall::Cdecl(ui::as_im_gui_drag_float as *const ()).function(
            context,
            c"bool ImGui_DragFloat(const string &in label, float &inout value, float v_speed = 1.0f, float v_min = 0.0f, float v_max = 0.0f, const string &in display_format = \x22%.3f\x22, float power = 1.0f)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_drag_float2_vector as *const ()).function(
            context,
            c"bool ImGui_DragFloat2(const string &in label, vec2 &inout value, float v_speed = 1.0f, float v_min = 0.0f, float v_max = 0.0f, const string &in display_format = \x22%.3f\x22, float power = 1.0f)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_drag_float3_vector as *const ()).function(
            context,
            c"bool ImGui_DragFloat3(const string &in label, vec3 &inout value, float v_speed = 1.0f, float v_min = 0.0f, float v_max = 0.0f, const string &in display_format = \x22%.3f\x22, float power = 1.0f)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_drag_float4_vector as *const ()).function(
            context,
            c"bool ImGui_DragFloat4(const string &in label, vec4 &inout value, float v_speed = 1.0f, float v_min = 0.0f, float v_max = 0.0f, const string &in display_format = \x22%.3f\x22, float power = 1.0f)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_drag_float_range2_vector as *const ()).function(
            context,
            c"bool ImGui_DragFloatRange2(const string &in label, float &inout v_current_min, float &inout v_current_max, float v_speed = 1.0f, float v_min = 0.0f, float v_max = 0.0f, const string &in display_format = \x22%.3f\x22)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_drag_float_range2_vector2 as *const ()).function(
            context,
            c"bool ImGui_DragFloatRange2(const string &in label, float &inout v_current_min, float &inout v_current_max, float v_speed, float v_min, float v_max, const string &in display_format, const string &in display_format_max, float power = 1.0f)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_drag_int as *const ()).function(
            context,
            c"bool ImGui_DragInt(const string &in label, int &inout value, float v_speed = 1.0f, int v_min = 0, int v_max = 0, const string &in display_format = \x22%.0f\x22)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_drag_int2_vector as *const ()).function(
            context,
            c"bool ImGui_DragInt2(const string &in label, ivec2 &inout value, float v_speed = 1.0f, int v_min = 0, int v_max = 0, const string &in display_format = \x22%.0f\x22)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_drag_int3_vector as *const ()).function(
            context,
            c"bool ImGui_DragInt3(const string &in label, ivec3 &inout value, float v_speed = 1.0f, int v_min = 0, int v_max = 0, const string &in display_format = \x22%.0f\x22)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_drag_int4_vector as *const ()).function(
            context,
            c"bool ImGui_DragInt4(const string &in label, ivec4 &inout value, float v_speed = 1.0f, int v_min = 0, int v_max = 0, const string &in display_format = \x22%.0f\x22)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_drag_int_range2_vector as *const ()).function(
            context,
            c"bool ImGui_DragIntRange2(const string &in label, int &inout v_current_min, int &inout v_current_max, float v_speed = 1.0f, int v_min = 0.0f, int v_max = 0.0f, const string &in display_format = \x22%.3f\x22)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_drag_int_range2_vector2 as *const ()).function(
            context,
            c"bool ImGui_DragIntRange2(const string &in label, int &inout v_current_min, int &inout v_current_max, float v_speed, int v_min, int v_max, const string &in display_format, const string &in display_format_max)",
            None,
        );
        // Widgets: Input with Keyboard
        HostCall::Cdecl(ui::draft::input as *const ()).function(
            context,
            c"bool ImGui_InputText(const string &in label, int flags = 0)",
            Some(c"bool ImGui_InputText(const string &in label, ImGuiInputTextFlags flags = 0)"),
        );
        HostCall::Cdecl(ui::draft::edit_one as *const ()).function(
            context,
            c"bool ImGui_InputText(const string &in label, string &inout text_buffer, int buffer_size, int flags = 0)",
            Some(c"bool ImGui_InputText(const string &in label, string &inout text_buffer, int buffer_size, ImGuiInputTextFlags flags = 0)"),
        );
        HostCall::Cdecl(ui::draft::multiline as *const ()).function(
            context,
            c"bool ImGui_InputTextMultiline(const string &in label, const vec2 &in size = vec2(0,0), int flags = 0)",
            Some(c"bool ImGui_InputTextMultiline(const string &in label, const vec2 &in size = vec2(0,0), ImGuiInputTextFlags flags = 0)"),
        );
        HostCall::Cdecl(ui::draft::edit_many as *const ()).function(
            context,
            c"bool ImGui_InputTextMultiline(const string &in label, string &inout text_buffer, int buffer_size, const vec2 &in size = vec2(0,0), int flags = 0)",
            Some(c"bool ImGui_InputTextMultiline(const string &in label, string &inout text_buffer, int buffer_size, const vec2 &in size = vec2(0,0), ImGuiInputTextFlags flags = 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_input_float as *const ()).function(
            context,
            c"bool ImGui_InputFloat(const string &in label, float &inout value, float step = 0.0f, float step_fast = 0.0f, int decimal_precision = -1, int extra_flags = 0)",
            Some(c"bool ImGui_InputFloat(const string &in label, float &inout value, float step = 0.0f, float step_fast = 0.0f, int decimal_precision = -1, ImGuiInputTextFlags extra_flags = 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_input_float2_vector as *const ()).function(
            context,
            c"bool ImGui_InputFloat2(const string &in label, vec2 &inout value, int decimal_precision = -1, int extra_flags = 0)",
            Some(c"bool ImGui_InputFloat2(const string &in label, vec2 &inout value, int decimal_precision = -1, ImGuiInputTextFlags extra_flags = 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_input_float3_vector as *const ()).function(
            context,
            c"bool ImGui_InputFloat3(const string &in label, vec3 &inout value, int decimal_precision = -1, int extra_flags = 0)",
            Some(c"bool ImGui_InputFloat3(const string &in label, vec3 &inout value, int decimal_precision = -1, ImGuiInputTextFlags extra_flags = 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_input_float4_vector as *const ()).function(
            context,
            c"bool ImGui_InputFloat4(const string &in label, vec4 &inout value, int decimal_precision = -1, int extra_flags = 0)",
            Some(c"bool ImGui_InputFloat4(const string &in label, vec4 &inout value, int decimal_precision = -1, ImGuiInputTextFlags extra_flags = 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_input_int as *const ()).function(
            context,
            c"bool ImGui_InputInt(const string &in label, int &inout value, int step = 1, int step_fast = 100, int extra_flags = 0)",
            Some(c"bool ImGui_InputInt(const string &in label, int &inout value, int step = 1, int step_fast = 100, ImGuiInputTextFlags extra_flags = 0)"),
        );
        // Widgets:: Sliders
        HostCall::Cdecl(ui::as_im_gui_slider_float as *const ()).function(
            context,
            c"bool ImGui_SliderFloat(const string &in label, float &inout v, float v_min, float v_max, const string &in display_format = \x22%.3f\x22, float power = 1.0f)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_slider_float2 as *const ()).function(
            context,
            c"bool ImGui_SliderFloat2(const string &in label, vec2 &inout v, float v_min, float v_max, const string &in display_format = \x22%.3f\x22, float power = 1.0f)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_slider_float3 as *const ()).function(
            context,
            c"bool ImGui_SliderFloat3(const string &in label, vec3 &inout v, float v_min, float v_max, const string &in display_format = \x22%.3f\x22, float power = 1.0f)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_slider_float4 as *const ()).function(
            context,
            c"bool ImGui_SliderFloat4(const string &in label, vec4 &inout v, float v_min, float v_max, const string &in display_format = \x22%.3f\x22, float power = 1.0f)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_slider_angle as *const ()).function(
            context,
            c"bool ImGui_SliderAngle(const string &in label, float &inout v_rad, float v_degrees_min = -360.0f, float v_degrees_max = +360.0f)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_slider_int as *const ()).function(
            context,
            c"bool ImGui_SliderInt(const string &in label, int &inout v, int v_min, int v_max, const string &in display_format = \x22%.0f\x22)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_slider_int2 as *const ()).function(
            context,
            c"bool ImGui_SliderInt2(const string &in label, ivec2 &inout v, int v_min, int v_max, const string &in display_format = \x22%.0f\x22)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_slider_int3 as *const ()).function(
            context,
            c"bool ImGui_SliderInt3(const string &in label, ivec3 &inout v, int v_min, int v_max, const string &in display_format = \x22%.0f\x22)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_slider_int4 as *const ()).function(
            context,
            c"bool ImGui_SliderInt4(const string &in label, ivec4 &inout v, int v_min, int v_max, const string &in display_format = \x22%.0f\x22)",
            None,
        );
        // Widgets: Color Editor/Picker
        HostCall::Cdecl(ui::as_im_gui_color_edit3 as *const ()).function(
            context,
            c"bool ImGui_ColorEdit3(const string &in label, vec3 &inout color, int flags = 0)",
            Some(c"bool ImGui_ColorEdit3(const string &in label, vec3 &inout color, ImGuiColorEditFlags flags = 0"),
        );
        HostCall::Cdecl(ui::as_im_gui_color_edit4 as *const ()).function(
            context,
            c"bool ImGui_ColorEdit4(const string &in label, vec4 &inout color, bool show_alpha = true)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_color_edit4_2 as *const ()).function(
            context,
            c"bool ImGui_ColorEdit4(const string &in label, vec4 &inout color, int flags)",
            Some(c"void ImGui_ColorEdit4(const string in& label, vec4 &inout color, ImGuiColorEditFlags flags = 0"),
        );
        HostCall::Cdecl(ui::as_im_gui_color_picker3 as *const ()).function(
            context,
            c"bool ImGui_ColorPicker3(const string &in label, vec3 &inout color, int flags = 0)",
            Some(c"bool ImGui_ColorPicker3(const string &in label, vec3 &inout color, ImGuiColorEditFlags flags = 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_color_picker4 as *const ()).function(
            context,
            c"bool ImGui_ColorPicker4(const string &in label, vec4 &inout color, int flags = 0)",
            Some(c"bool ImGui_ColorPicker4(const string &in label, vec4 &inout color, ImGuiColorEditFlags flags = 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_color_picker4_2 as *const ()).function(
            context,
            c"bool ImGui_ColorPicker4(const string &in label, vec4 &inout color, int flags, vec4 ref_col)",
            Some(c"bool ImGui_ColorPicker4(const string &in label, vec4 &inout color, ImGuiColorEditFlags flags, const vec4 &in ref_color)"),
        );
        HostCall::Cdecl(ui::as_im_gui_color_button as *const ()).function(
            context,
            c"bool ImGui_ColorButton(const vec4 &in col, bool small_height = false, bool outline_border = true)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_color_button2 as *const ()).function(
            context,
            c"bool ImGui_ColorButton(const string &in desc, const vec4 &in col, int flags = 0, const vec2 &in size = vec2(0, 0))",
            Some(c"bool ImGui_ColorButton(const string &in desc, const vec4 &in col, ImGuiColorEditFlags flags = 0, const vec2 &in size = vec2(0, 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_color_edit_mode as *const ()).function(
            context,
            c"void ImGui_ColorEditMode(int)",
            Some(c"void ImGui_ColorEditMode(ImGuiColorEditMode mode)"),
        );
        // Widgets: Trees
        HostCall::Cdecl(ui::as_im_gui_tree_node as *const ()).function(
            context,
            c"bool ImGui_TreeNode(const string &in label)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_tree_node2 as *const ()).function(
            context,
            c"bool ImGui_TreeNode(const string &in str_id, const string &in label)",
            Some(c"Note: label is not a format string, unlike in Dear ImGui. Use string concatenation instead"),
        );
        HostCall::Cdecl(ui::as_im_gui_tree_node3 as *const ()).function(
            context,
            c"bool ImGui_TreeNode(const ? &in ptr_id, const string &in label)",
            Some(c"Note: label is not a format string, unlike in Dear ImGui. Use string concatenation instead"),
        );
        HostCall::Cdecl(ui::as_im_gui_tree_node_ex as *const ()).function(
            context,
            c"bool ImGui_TreeNodeEx(const string &in label, int flags = 0)",
            Some(c"bool ImGui_TreeNodeEx(const string &in label, ImGuiTreeNodeFlags_ flags = 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_tree_node_ex2 as *const ()).function(
            context,
            c"bool ImGui_TreeNodeEx(const string &in str_id, int flags, const string &in label)",
            Some(c"bool ImGui_TreeNodeEx(const string &in str_id, ImGuiTreeNodeFlags_ flags, const string &in label) - Note: label is not a format string, unlike in Dear ImGui. Use string concatenation instead"),
        );
        HostCall::Cdecl(ui::as_im_gui_tree_node_ex3 as *const ()).function(
            context,
            c"bool ImGui_TreeNodeEx(const ? &in ptr_id, int flags, const string &in label)",
            Some(c"bool ImGui_TreeNodeEx(const ? &in ptr_id, ImGuiTreeNodeFlags_ flags, const string &in label) - Note: label is not a format string, unlike in Dear ImGui. Use string concatenation instead"),
        );
        HostCall::Cdecl(ui::as_im_gui_tree_push as *const ()).function(
            context,
            c"void ImGui_TreePush()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_tree_push2 as *const ()).function(
            context,
            c"void ImGui_TreePush(const string &in str_id)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_tree_push3 as *const ()).function(
            context,
            c"void ImGui_TreePush(const ? &in ptr_id)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_tree_pop as *const ()).function(
            context,
            c"void ImGui_TreePop()",
            None,
        );
        HostCall::Cdecl(crate::gui::imgui::tree_advance_to_label_pos as *const ()).function(
            context,
            c"void ImGui_TreeAdvanceToLabelPos()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_tree_node_to_label_spacing as *const ())
            .function(context, c"float ImGui_GetTreeNodeToLabelSpacing()", None);
        HostCall::Cdecl(crate::gui::imgui::set_next_tree_node_open as *const ()).function(
            context,
            c"void ImGui_SetNextTreeNodeOpen(bool is_open, int cond = 0)",
            Some(c"void ImGui_SetNextTreeNodeOpen(bool is_open, ImGuiSetCond cond = 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_collapsing_header as *const ()).function(
            context,
            c"bool ImGui_CollapsingHeader(const string &in label, int flags = 0)",
            Some(c"bool ImGui_CollapsingHeader(const string &in label, ImGuiTreeNodeFlags flags = 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_collapsing_header2 as *const ()).function(
            context,
            c"bool ImGui_CollapsingHeader(const string &in label, bool &inout is_open, int flags = 0)",
            Some(c"bool ImGui_CollapsingHeader(const string &in label, bool &inout is_open, ImGuiTreeNodeFlags flags = 0)"),
        );
        // Widgets: Selectable / Lists
        HostCall::Cdecl(ui::as_im_gui_selectable as *const ()).function(
            context,
            c"bool ImGui_Selectable(const string &in label, bool selected = false, int flags = 0, const vec2 &in size = vec2(0,0))",
            Some(c"ImGui_Selectable(const string &in label, bool selected = false, ImGuiSelectableFlags flags = 0, const vec2& size = vec2(0,0))"),
        );
        HostCall::Cdecl(ui::as_im_gui_selectable_toggle as *const ()).function(
            context,
            c"bool ImGui_SelectableToggle(const string &in label, bool &inout selected, int flags = 0, const vec2 &in size = vec2(0,0))",
            Some(c"ImGui_SelectableToggle(const string &in label, bool &inout selected, ImGuiSelectableFlags flags = 0, const vec2& size = vec2(0,0))"),
        );
        HostCall::Cdecl(ui::as_im_gui_list_box as *const ()).function(
            context,
            c"bool ImGui_ListBox(const string &in label, int &inout current_item, const array<string> &in items, int height_in_items = -1)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_list_box_header as *const ()).function(
            context,
            c"bool ImGui_ListBoxHeader(const string &in label)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_list_box_header2 as *const ()).function(
            context,
            c"bool ImGui_ListBoxHeader(const string &in label, const vec2 &in size)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_list_box_header3 as *const ()).function(
            context,
            c"bool ImGui_ListBoxHeader(const string &in label, int items_count, int height_in_items = -1)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_end_list_box as *const ()).function(
            context,
            c"void ImGui_ListBoxFooter()",
            None,
        );
        // Tooltips
        HostCall::Cdecl(ui::as_im_gui_set_tooltip as *const ()).function(
            context,
            c"void ImGui_SetTooltip(const string &in text)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_begin_tooltip as *const ()).function(
            context,
            c"void ImGui_BeginTooltip()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_end_tooltip as *const ()).function(
            context,
            c"void ImGui_EndTooltip()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_begin_menu_bar as *const ()).function(
            context,
            c"bool ImGui_BeginMenuBar()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_end_menu_bar as *const ()).function(
            context,
            c"void ImGui_EndMenuBar()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_begin_menu as *const ()).function(
            context,
            c"bool ImGui_BeginMenu(const string &in label, bool enabled = true)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_end_menu as *const ()).function(
            context,
            c"void ImGui_EndMenu()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_menu_item as *const ()).function(
            context,
            c"bool ImGui_MenuItem(const string &in label, bool selected = false, bool enabled = true)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_open_popup as *const ()).function(
            context,
            c"void ImGui_OpenPopup(const string &in popup_id)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_open_popup_on_item_click as *const ()).function(
            context,
            c"void ImGui_OpenPopupOnItemClick(const string &in popup_id, int mouse_button = 1)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_begin_popup as *const ()).function(
            context,
            c"bool ImGui_BeginPopup(const string &in popup_id)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_begin_popup_modal as *const ()).function(
            context,
            c"bool ImGui_BeginPopupModal(const string &in name, int extra_flags = 0)",
            Some(c"bool ImGui_BeginPopupModal(const string &in name, ImGuiWindowFlags extra_flags = 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_begin_popup_modal2 as *const ()).function(
            context,
            c"bool ImGui_BeginPopupModal(const string &in name, bool &inout is_open, int extra_flags = 0)",
            Some(c"bool ImGui_BeginPopupModal(const string &in name, bool &inout is_open, ImGuiWindowFlags extra_flags = 0)"),
        );
        HostCall::Cdecl(ui::as_im_gui_begin_popup_context_item as *const ()).function(
            context,
            c"bool ImGui_BeginPopupContextItem(const string &in popup_id, int mouse_button = 1)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_begin_popup_context_window as *const ()).function(
            context,
            c"bool ImGui_BeginPopupContextWindow(bool also_over_items = true, int mouse_button = 1)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_begin_popup_context_window2 as *const ()).function(
            context,
            c"bool ImGui_BeginPopupContextWindow(bool also_over_items, const string &in popup_id, int mouse_button = 1)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_begin_popup_context_void as *const ()).function(
            context,
            c"bool ImGui_BeginPopupContextVoid(int mouse_button = 1)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_begin_popup_context_void2 as *const ()).function(
            context,
            c"bool ImGui_BeginPopupContextVoid(const string &in popup_id, int mouse_button = 1)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_end_popup as *const ()).function(
            context,
            c"void ImGui_EndPopup()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_is_popup_open as *const ()).function(
            context,
            c"bool ImGui_IsPopupOpen(const string &in str_id)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_is_any_popup_open as *const ()).function(
            context,
            c"bool ImGui_IsAnyPopupOpen()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_is_item_focused as *const ()).function(
            context,
            c"bool ImGui_IsItemFocused()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_push_menu_font as *const ()).function(
            context,
            c"void ImGui_PushMenuFont(bool heading = false)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_pop_font as *const ()).function(
            context,
            c"void ImGui_PopFont()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_close_current_popup as *const ()).function(
            context,
            c"void ImGui_CloseCurrentPopup()",
            None,
        );
        // Utilities
        HostCall::Cdecl(crate::gui::imgui::is_item_hovered as *const ()).function(
            context,
            c"bool ImGui_IsItemHovered()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_is_item_hovered_rect as *const ()).function(
            context,
            c"bool ImGui_IsItemHoveredRect()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_is_item_active as *const ()).function(
            context,
            c"bool ImGui_IsItemActive()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_is_item_clicked as *const ()).function(
            context,
            c"bool ImGui_IsItemClicked(int mouse_button = 0)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_is_item_visible as *const ()).function(
            context,
            c"bool ImGui_IsItemVisible()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_is_any_item_hovered as *const ()).function(
            context,
            c"bool ImGui_IsAnyItemHovered()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_is_any_item_active as *const ()).function(
            context,
            c"bool ImGui_IsAnyItemActive()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_item_rect_min as *const ()).function(
            context,
            c"vec2 ImGui_GetItemRectMin()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_item_rect_max as *const ()).function(
            context,
            c"vec2 ImGui_GetItemRectMax()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_item_rect_size as *const ()).function(
            context,
            c"vec2 ImGui_GetItemRectSize()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_item_allow_overlap as *const ()).function(
            context,
            c"void ImGui_SetItemAllowOverlap()",
            None,
        );
        HostCall::Cdecl(crate::gui::imgui::is_window_hovered as *const ()).function(
            context,
            c"bool ImGui_IsWindowHovered()",
            None,
        );
        HostCall::Cdecl(crate::gui::imgui::is_window_focused as *const ()).function(
            context,
            c"bool ImGui_IsWindowFocused()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_is_root_window_focused as *const ()).function(
            context,
            c"bool ImGui_IsRootWindowFocused()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_is_root_window_or_any_child_focused as *const ()).function(
            context,
            c"bool ImGui_IsRootWindowOrAnyChildFocused()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_is_root_window_or_any_child_hovered as *const ()).function(
            context,
            c"bool ImGui_IsRootWindowOrAnyChildHovered()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_is_rect_visible as *const ()).function(
            context,
            c"bool ImGui_IsRectVisible(const vec2 &in size)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_is_rect_visible_bounds as *const ()).function(
            context,
            c"bool ImGui_IsRectVisible(const vec2 &in rect_min, const vec2 &in rect_max)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_is_pos_hovering_any_window as *const ()).function(
            context,
            c"bool ImGui_IsPosHoveringAnyWindow(const vec2 &in pos)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_want_capture_mouse as *const ()).function(
            context,
            c"bool ImGui_WantCaptureMouse()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_get_time as *const ()).function(
            context,
            c"float ImGui_GetTime()",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_frame_count as *const ()).function(
            context,
            c"int ImGui_GetFrameCount()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_get_style_color_name as *const ()).function(
            context,
            c"string ImGui_GetStyleColName(int idx)",
            Some(c"string ImGui_GetStyleColName(ImGuiCol idx)"),
        );
        HostCall::Cdecl(ui::as_im_gui_get_style_color_name as *const ()).function(
            context,
            c"string ImGui_GetStyleColorName(int idx)",
            Some(c"string ImGui_GetStyleColorName(ImGuiCol idx)"),
        );
        HostCall::Cdecl(ui::as_im_gui_calc_text_size as *const ()).function(
            context,
            c"vec2 ImGui_CalcTextSize(const string &in text, bool hide_text_after_double_hash = false, float wrap_width = -1.0f)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_calc_list_clipping as *const ()).function(
            context,
            c"void ImGui_CalcListClipping(int items_count, float items_height, int &out out_items_display_start, int &out out_items_display_end)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_begin_child_frame as *const ()).function(
            context,
            c"bool ImGui_BeginChildFrame(uint id, const vec2 &in size, int extra_flags = 0)",
            Some(c"bool ImGui_BeginChildFrame(uint id, const vec2 &in size, ImGuiWindowFlags extra_flags = 0)"),
        );
        HostCall::Cdecl(crate::gui::controls::ui_end_child_frame as *const ()).function(
            context,
            c"void ImGui_EndChildFrame()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_color_convert_u32_to_float4 as *const ()).function(
            context,
            c"vec4 ImGui_ColorConvertU32ToFloat4(uint value)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_color_convert_float4_to_u32 as *const ())
            .function(
                context,
                c"uint ImGui_ColorConvertFloat4ToU32(const vec4 &in value)",
                None,
            );
        HostCall::Cdecl(crate::gui::controls::ui_color_convert_rgbto_hsv as *const ()).function(
            context,
            c"void ImGui_ColorConvertRGBtoHSV(float r, float g, float b, float &out out_h, float &out out_s, float &out out_v)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_color_convert_hsvto_rgb as *const ()).function(
            context,
            c"void ImGui_ColorConvertHSVtoRGB(float h, float s, float v, float &out out_r, float &out out_g, float &out out_b)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_key_index as *const ()).function(
            context,
            c"int ImGui_GetKeyIndex(int imgui_key)",
            Some(c"int ImGui_GetKeyIndex(ImGuiKey key)"),
        );
        HostCall::Cdecl(crate::gui::controls::ui_is_key_down as *const ()).function(
            context,
            c"bool ImGui_IsKeyDown(int key_index)",
            None,
        );
        HostCall::Cdecl(crate::gui::imgui::is_key_pressed_2 as *const ()).function(
            context,
            c"bool ImGui_IsKeyPressed(int key_index, bool repeat = true)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_is_key_released as *const ()).function(
            context,
            c"bool ImGui_IsKeyReleased(int key_index)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_is_mouse_down as *const ()).function(
            context,
            c"bool ImGui_IsMouseDown(int button)",
            None,
        );
        HostCall::Cdecl(crate::gui::imgui::is_mouse_clicked_2 as *const ()).function(
            context,
            c"bool ImGui_IsMouseClicked(int button, bool repeat = false)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_is_mouse_double_clicked as *const ()).function(
            context,
            c"bool ImGui_IsMouseDoubleClicked(int button)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_is_mouse_released as *const ()).function(
            context,
            c"bool ImGui_IsMouseReleased(int button)",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_is_mouse_hovering_window as *const ()).function(
            context,
            c"bool ImGui_IsMouseHoveringWindow()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_is_mouse_hovering_any_window as *const ()).function(
            context,
            c"bool ImGui_IsMouseHoveringAnyWindow()",
            None,
        );
        HostCall::Cdecl(crate::gui::imgui::is_mouse_hovering_rect as *const ()).function(
            context,
            c"bool ImGui_IsMouseHoveringRect(const vec2 &in r_min, const vec2 &in r_max, bool clip = true)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_is_mouse_dragging as *const ()).function(
            context,
            c"bool ImGui_IsMouseDragging(int button = 0, float lock_threshold = -1.0f)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_mouse_pos as *const ()).function(
            context,
            c"vec2 ImGui_GetMousePos()",
            None,
        );
        HostCall::Cdecl(
            crate::gui::controls::ui_get_mouse_pos_on_opening_current_popup as *const (),
        )
        .function(
            context,
            c"vec2 ImGui_GetMousePosOnOpeningCurrentPopup()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_get_mouse_drag_delta as *const ()).function(
            context,
            c"vec2 ImGui_GetMouseDragDelta(int button = 0, float lock_threshold = -1.0f)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_reset_mouse_drag_delta as *const ()).function(
            context,
            c"void ImGui_ResetMouseDragDelta(int button = 0)",
            None,
        );
        HostCall::Cdecl(crate::gui::controls::ui_get_mouse_cursor as *const ()).function(
            context,
            c"int ImGui_GetMouseCursor()",
            Some(c"ImGuiMouseCursor ImGui_GetMouseCursor()"),
        );
        HostCall::Cdecl(crate::gui::controls::ui_set_mouse_cursor as *const ()).function(
            context,
            c"void ImGui_SetMouseCursor(int type)",
            Some(c"void ImGui_SetMouseCursor(ImGuiMouseCursor type)"),
        );
        HostCall::Cdecl(crate::gui::imgui::capture_keyboard_from_app_2 as *const ()).function(
            context,
            c"void ImGui_CaptureKeyboardFromApp(bool capture = true)",
            None,
        );
        HostCall::Cdecl(crate::gui::imgui::capture_mouse_from_app_2 as *const ()).function(
            context,
            c"void ImGui_CaptureMouseFromApp(bool capture = true)",
            None,
        );
        // Helpers functions to access functions pointers in ImGui::GetIO()
        HostCall::Cdecl(ui::as_im_gui_get_clipboard_text as *const ()).function(
            context,
            c"string ImGui_GetClipboardText()",
            None,
        );
        HostCall::Cdecl(ui::as_im_gui_set_clipboard_text as *const ()).function(
            context,
            c"void ImGui_SetClipboardText(const string &in value)",
            None,
        );
        // Flags for ImGui::Begin()
        ffi::as_context_register_enum(context, c_text(c"ImGuiWindowFlags_"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_NoTitleBar"),
            IM_GUI_WINDOW_FLAGS_NO_TITLE_BAR as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_NoResize"),
            IM_GUI_WINDOW_FLAGS_NO_RESIZE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_NoMove"),
            IM_GUI_WINDOW_FLAGS_NO_MOVE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_NoScrollbar"),
            IM_GUI_WINDOW_FLAGS_NO_SCROLLBAR as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_NoScrollWithMouse"),
            IM_GUI_WINDOW_FLAGS_NO_SCROLL_WITH_MOUSE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_NoCollapse"),
            IM_GUI_WINDOW_FLAGS_NO_COLLAPSE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_AlwaysAutoResize"),
            IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_NoSavedSettings"),
            IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_NoInputs"),
            IM_GUI_WINDOW_FLAGS_NO_INPUTS as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_MenuBar"),
            IM_GUI_WINDOW_FLAGS_MENU_BAR as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_HorizontalScrollbar"),
            IM_GUI_WINDOW_FLAGS_HORIZONTAL_SCROLLBAR as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_LinkNavigation"),
            IM_GUI_WINDOW_FLAGS_LINK_NAVIGATION as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_NavFlattened"),
            IM_GUI_WINDOW_FLAGS_NAV_FLATTENED as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_NoFocusOnAppearing"),
            IM_GUI_WINDOW_FLAGS_NO_FOCUS_ON_APPEARING as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_NoBringToFrontOnFocus"),
            IM_GUI_WINDOW_FLAGS_NO_BRING_TO_FRONT_ON_FOCUS as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_AlwaysVerticalScrollbar"),
            IM_GUI_WINDOW_FLAGS_ALWAYS_VERTICAL_SCROLLBAR as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_AlwaysHorizontalScrollbar"),
            IM_GUI_WINDOW_FLAGS_ALWAYS_HORIZONTAL_SCROLLBAR as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiWindowFlags_"),
            c_text(c"ImGuiWindowFlags_AlwaysUseWindowPadding"),
            IM_GUI_WINDOW_FLAGS_ALWAYS_USE_WINDOW_PADDING as i32,
        );
        // Flags for ImGui::InputText()
        ffi::as_context_register_enum(context, c_text(c"ImGuiInputTextFlags_"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiInputTextFlags_"),
            c_text(c"ImGuiInputTextFlags_CharsDecimal"),
            IM_GUI_INPUT_TEXT_FLAGS_CHARS_DECIMAL as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiInputTextFlags_"),
            c_text(c"ImGuiInputTextFlags_CharsHexadecimal"),
            IM_GUI_INPUT_TEXT_FLAGS_CHARS_HEXADECIMAL as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiInputTextFlags_"),
            c_text(c"ImGuiInputTextFlags_CharsUppercase"),
            IM_GUI_INPUT_TEXT_FLAGS_CHARS_UPPERCASE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiInputTextFlags_"),
            c_text(c"ImGuiInputTextFlags_CharsNoBlank"),
            IM_GUI_INPUT_TEXT_FLAGS_CHARS_NO_BLANK as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiInputTextFlags_"),
            c_text(c"ImGuiInputTextFlags_AutoSelectAll"),
            IM_GUI_INPUT_TEXT_FLAGS_AUTO_SELECT_ALL as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiInputTextFlags_"),
            c_text(c"ImGuiInputTextFlags_EnterReturnsTrue"),
            IM_GUI_INPUT_TEXT_FLAGS_ENTER_RETURNS_TRUE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiInputTextFlags_"),
            c_text(c"ImGuiInputTextFlags_CallbackCompletion"),
            IM_GUI_INPUT_TEXT_FLAGS_CALLBACK_COMPLETION as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiInputTextFlags_"),
            c_text(c"ImGuiInputTextFlags_CallbackHistory"),
            IM_GUI_INPUT_TEXT_FLAGS_CALLBACK_HISTORY as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiInputTextFlags_"),
            c_text(c"ImGuiInputTextFlags_CallbackAlways"),
            IM_GUI_INPUT_TEXT_FLAGS_CALLBACK_ALWAYS as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiInputTextFlags_"),
            c_text(c"ImGuiInputTextFlags_CallbackCharFilter"),
            IM_GUI_INPUT_TEXT_FLAGS_CALLBACK_CHAR_FILTER as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiInputTextFlags_"),
            c_text(c"ImGuiInputTextFlags_AllowTabInput"),
            IM_GUI_INPUT_TEXT_FLAGS_ALLOW_TAB_INPUT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiInputTextFlags_"),
            c_text(c"ImGuiInputTextFlags_CtrlEnterForNewLine"),
            IM_GUI_INPUT_TEXT_FLAGS_CTRL_ENTER_FOR_NEW_LINE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiInputTextFlags_"),
            c_text(c"ImGuiInputTextFlags_NoHorizontalScroll"),
            IM_GUI_INPUT_TEXT_FLAGS_NO_HORIZONTAL_SCROLL as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiInputTextFlags_"),
            c_text(c"ImGuiInputTextFlags_AlwaysInsertMode"),
            IM_GUI_INPUT_TEXT_FLAGS_ALWAYS_INSERT_MODE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiInputTextFlags_"),
            c_text(c"ImGuiInputTextFlags_ReadOnly"),
            IM_GUI_INPUT_TEXT_FLAGS_READ_ONLY as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiInputTextFlags_"),
            c_text(c"ImGuiInputTextFlags_Password"),
            IM_GUI_INPUT_TEXT_FLAGS_PASSWORD as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiInputTextFlags_"),
            c_text(c"ImGuiInputTextFlags_NoUndoRedo"),
            IM_GUI_INPUT_TEXT_FLAGS_NO_UNDO_REDO as i32,
        );
        // Flags for ImGui::TreeNodeEx(), ImGui::CollapsingHeader*()
        ffi::as_context_register_enum(context, c_text(c"ImGuiTreeNodeFlags_"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiTreeNodeFlags_"),
            c_text(c"ImGuiTreeNodeFlags_Selected"),
            IM_GUI_TREE_NODE_FLAGS_SELECTED as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiTreeNodeFlags_"),
            c_text(c"ImGuiTreeNodeFlags_Framed"),
            IM_GUI_TREE_NODE_FLAGS_FRAMED as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiTreeNodeFlags_"),
            c_text(c"ImGuiTreeNodeFlags_AllowOverlapMode"),
            IM_GUI_TREE_NODE_FLAGS_ALLOW_ITEM_OVERLAP as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiTreeNodeFlags_"),
            c_text(c"ImGuiTreeNodeFlags_AllowItemOverlap"),
            IM_GUI_TREE_NODE_FLAGS_ALLOW_ITEM_OVERLAP as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiTreeNodeFlags_"),
            c_text(c"ImGuiTreeNodeFlags_NoTreePushOnOpen"),
            IM_GUI_TREE_NODE_FLAGS_NO_TREE_PUSH_ON_OPEN as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiTreeNodeFlags_"),
            c_text(c"ImGuiTreeNodeFlags_NoAutoOpenOnLog"),
            IM_GUI_TREE_NODE_FLAGS_NO_AUTO_OPEN_ON_LOG as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiTreeNodeFlags_"),
            c_text(c"ImGuiTreeNodeFlags_DefaultOpen"),
            IM_GUI_TREE_NODE_FLAGS_DEFAULT_OPEN as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiTreeNodeFlags_"),
            c_text(c"ImGuiTreeNodeFlags_OpenOnDoubleClick"),
            IM_GUI_TREE_NODE_FLAGS_OPEN_ON_DOUBLE_CLICK as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiTreeNodeFlags_"),
            c_text(c"ImGuiTreeNodeFlags_OpenOnArrow"),
            IM_GUI_TREE_NODE_FLAGS_OPEN_ON_ARROW as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiTreeNodeFlags_"),
            c_text(c"ImGuiTreeNodeFlags_Leaf"),
            IM_GUI_TREE_NODE_FLAGS_LEAF as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiTreeNodeFlags_"),
            c_text(c"ImGuiTreeNodeFlags_Bullet"),
            IM_GUI_TREE_NODE_FLAGS_BULLET as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiTreeNodeFlags_"),
            c_text(c"ImGuiTreeNodeFlags_FramePadding"),
            IM_GUI_TREE_NODE_FLAGS_FRAME_PADDING as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiTreeNodeFlags_"),
            c_text(c"ImGuiTreeNodeFlags_CollapsingHeader"),
            IM_GUI_TREE_NODE_FLAGS_COLLAPSING_HEADER as i32,
        );
        // Flags for ImGui::Selectable()
        ffi::as_context_register_enum(context, c_text(c"ImGuiSelectableFlags_"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiSelectableFlags_"),
            c_text(c"ImGuiSelectableFlags_DontClosePopups"),
            IM_GUI_SELECTABLE_FLAGS_DONT_CLOSE_POPUPS as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiSelectableFlags_"),
            c_text(c"ImGuiSelectableFlags_SpanAllColumns"),
            IM_GUI_SELECTABLE_FLAGS_SPAN_ALL_COLUMNS as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiSelectableFlags_"),
            c_text(c"ImGuiSelectableFlags_AllowDoubleClick"),
            IM_GUI_SELECTABLE_FLAGS_ALLOW_DOUBLE_CLICK as i32,
        );
        // Flags for ImGui::BeginCombo()
        ffi::as_context_register_enum(context, c_text(c"ImGuiComboFlags_"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiComboFlags_"),
            c_text(c"ImGuiComboFlags_PopupAlignLeft"),
            IM_GUI_COMBO_FLAGS_POPUP_ALIGN_LEFT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiComboFlags_"),
            c_text(c"ImGuiComboFlags_HeightSmall"),
            IM_GUI_COMBO_FLAGS_HEIGHT_SMALL as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiComboFlags_"),
            c_text(c"ImGuiComboFlags_HeightRegular"),
            IM_GUI_COMBO_FLAGS_HEIGHT_REGULAR as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiComboFlags_"),
            c_text(c"ImGuiComboFlags_HeightLarge"),
            IM_GUI_COMBO_FLAGS_HEIGHT_LARGE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiComboFlags_"),
            c_text(c"ImGuiComboFlags_HeightLargest"),
            IM_GUI_COMBO_FLAGS_HEIGHT_LARGEST as i32,
        );
        // A key identifier (ImGui-side enum)
        ffi::as_context_register_enum(context, c_text(c"ImGuiKey_"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_Tab"),
            IM_GUI_KEY_TAB as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_LeftArrow"),
            IM_GUI_KEY_LEFT_ARROW as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_RightArrow"),
            IM_GUI_KEY_RIGHT_ARROW as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_UpArrow"),
            IM_GUI_KEY_UP_ARROW as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_DownArrow"),
            IM_GUI_KEY_DOWN_ARROW as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_PageUp"),
            IM_GUI_KEY_PAGE_UP as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_PageDown"),
            IM_GUI_KEY_PAGE_DOWN as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_Home"),
            IM_GUI_KEY_HOME as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_End"),
            IM_GUI_KEY_END as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_Delete"),
            IM_GUI_KEY_DELETE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_Backspace"),
            IM_GUI_KEY_BACKSPACE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_Enter"),
            IM_GUI_KEY_ENTER as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_Escape"),
            IM_GUI_KEY_ESCAPE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_A"),
            IM_GUI_KEY_A as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_C"),
            IM_GUI_KEY_C as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_V"),
            IM_GUI_KEY_V as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_X"),
            IM_GUI_KEY_X as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_Y"),
            IM_GUI_KEY_Y as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_Z"),
            IM_GUI_KEY_Z as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiKey_"),
            c_text(c"ImGuiKey_COUNT"),
            IM_GUI_KEY_COUNT as i32,
        );
        // Enumeration for PushStyleColor() / PopStyleColor()
        ffi::as_context_register_enum(context, c_text(c"ImGuiCol_"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_Text"),
            IM_GUI_COL_TEXT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_TextDisabled"),
            IM_GUI_COL_TEXT_DISABLED as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_WindowBg"),
            IM_GUI_COL_WINDOW_BG as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_ChildWindowBg"),
            IM_GUI_COL_CHILD_BG as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_ChildBg"),
            IM_GUI_COL_CHILD_BG as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_PopupBg"),
            IM_GUI_COL_POPUP_BG as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_Border"),
            IM_GUI_COL_BORDER as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_BorderShadow"),
            IM_GUI_COL_BORDER_SHADOW as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_FrameBg"),
            IM_GUI_COL_FRAME_BG as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_FrameBgHovered"),
            IM_GUI_COL_FRAME_BG_HOVERED as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_FrameBgActive"),
            IM_GUI_COL_FRAME_BG_ACTIVE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_TitleBg"),
            IM_GUI_COL_TITLE_BG as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_TitleBgCollapsed"),
            IM_GUI_COL_TITLE_BG_COLLAPSED as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_TitleBgActive"),
            IM_GUI_COL_TITLE_BG_ACTIVE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_MenuBarBg"),
            IM_GUI_COL_MENU_BAR_BG as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_ScrollbarBg"),
            IM_GUI_COL_SCROLLBAR_BG as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_ScrollbarGrab"),
            IM_GUI_COL_SCROLLBAR_GRAB as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_ScrollbarGrabHovered"),
            IM_GUI_COL_SCROLLBAR_GRAB_HOVERED as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_ScrollbarGrabActive"),
            IM_GUI_COL_SCROLLBAR_GRAB_ACTIVE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_ComboBg"),
            IM_GUI_COL_POPUP_BG as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_CheckMark"),
            IM_GUI_COL_CHECK_MARK as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_SliderGrab"),
            IM_GUI_COL_SLIDER_GRAB as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_SliderGrabActive"),
            IM_GUI_COL_SLIDER_GRAB_ACTIVE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_Button"),
            IM_GUI_COL_BUTTON as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_ButtonHovered"),
            IM_GUI_COL_BUTTON_HOVERED as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_ButtonActive"),
            IM_GUI_COL_BUTTON_ACTIVE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_Header"),
            IM_GUI_COL_HEADER as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_HeaderHovered"),
            IM_GUI_COL_HEADER_HOVERED as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_HeaderActive"),
            IM_GUI_COL_HEADER_ACTIVE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_Column"),
            IM_GUI_COL_SEPARATOR as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_ColumnHovered"),
            IM_GUI_COL_SEPARATOR_HOVERED as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_ColumnActive"),
            IM_GUI_COL_SEPARATOR_ACTIVE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_ResizeGrip"),
            IM_GUI_COL_RESIZE_GRIP as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_ResizeGripHovered"),
            IM_GUI_COL_RESIZE_GRIP_HOVERED as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_ResizeGripActive"),
            IM_GUI_COL_RESIZE_GRIP_ACTIVE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_CloseButton"),
            IM_GUI_COL_BUTTON as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_CloseButtonHovered"),
            IM_GUI_COL_BUTTON_HOVERED as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_CloseButtonActive"),
            IM_GUI_COL_BUTTON_ACTIVE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_PlotLines"),
            IM_GUI_COL_PLOT_LINES as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_PlotLinesHovered"),
            IM_GUI_COL_PLOT_LINES_HOVERED as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_PlotHistogram"),
            IM_GUI_COL_PLOT_HISTOGRAM as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_PlotHistogramHovered"),
            IM_GUI_COL_PLOT_HISTOGRAM_HOVERED as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_TextSelectedBg"),
            IM_GUI_COL_TEXT_SELECTED_BG as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_NavHighlight"),
            IM_GUI_COL_NAV_HIGHLIGHT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_ModalWindowDarkening"),
            IM_GUI_COL_MODAL_WINDOW_DIM_BG as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiCol_"),
            c_text(c"ImGuiCol_COUNT"),
            IM_GUI_COL_COUNT as i32,
        );
        // Enumeration for PushStyleVar() / PopStyleVar()
        // NB: the enum only refers to fields of ImGuiStyle() which makes sense to be pushed/poped in UI code. Feel free to add others.
        ffi::as_context_register_enum(context, c_text(c"ImGuiStyleVar_"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiStyleVar_"),
            c_text(c"ImGuiStyleVar_Alpha"),
            IM_GUI_STYLE_VAR_ALPHA as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiStyleVar_"),
            c_text(c"ImGuiStyleVar_WindowPadding"),
            IM_GUI_STYLE_VAR_WINDOW_PADDING as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiStyleVar_"),
            c_text(c"ImGuiStyleVar_WindowRounding"),
            IM_GUI_STYLE_VAR_WINDOW_ROUNDING as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiStyleVar_"),
            c_text(c"ImGuiStyleVar_WindowMinSize"),
            IM_GUI_STYLE_VAR_WINDOW_MIN_SIZE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiStyleVar_"),
            c_text(c"ImGuiStyleVar_ChildWindowRounding"),
            IM_GUI_STYLE_VAR_CHILD_ROUNDING as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiStyleVar_"),
            c_text(c"ImGuiStyleVar_ChildRounding"),
            IM_GUI_STYLE_VAR_CHILD_ROUNDING as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiStyleVar_"),
            c_text(c"ImGuiStyleVar_FramePadding"),
            IM_GUI_STYLE_VAR_FRAME_PADDING as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiStyleVar_"),
            c_text(c"ImGuiStyleVar_FrameRounding"),
            IM_GUI_STYLE_VAR_FRAME_ROUNDING as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiStyleVar_"),
            c_text(c"ImGuiStyleVar_ItemSpacing"),
            IM_GUI_STYLE_VAR_ITEM_SPACING as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiStyleVar_"),
            c_text(c"ImGuiStyleVar_ItemInnerSpacing"),
            IM_GUI_STYLE_VAR_ITEM_INNER_SPACING as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiStyleVar_"),
            c_text(c"ImGuiStyleVar_IndentSpacing"),
            IM_GUI_STYLE_VAR_INDENT_SPACING as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiStyleVar_"),
            c_text(c"ImGuiStyleVar_GrabMinSize"),
            IM_GUI_STYLE_VAR_GRAB_MIN_SIZE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiStyleVar_"),
            c_text(c"ImGuiStyleVar_ScrollbarSize"),
            IM_GUI_STYLE_VAR_SCROLLBAR_SIZE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiStyleVar_"),
            c_text(c"ImGuiStyleVar_ButtonTextAlign"),
            IM_GUI_STYLE_VAR_BUTTON_TEXT_ALIGN as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiStyleVar_"),
            c_text(c"ImGuiStyleVar_Count_"),
            IM_GUI_STYLE_VAR_COUNT as i32,
        );
        // Enumeration for EditColor4/ColorPicker4
        ffi::as_context_register_enum(context, c_text(c"ImGuiColorEditFlags_"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_NoAlpha"),
            IM_GUI_COLOR_EDIT_FLAGS_NO_ALPHA as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_NoPicker"),
            IM_GUI_COLOR_EDIT_FLAGS_NO_PICKER as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_NoOptions"),
            IM_GUI_COLOR_EDIT_FLAGS_NO_OPTIONS as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_NoSmallPreview"),
            IM_GUI_COLOR_EDIT_FLAGS_NO_SMALL_PREVIEW as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_NoInputs"),
            IM_GUI_COLOR_EDIT_FLAGS_NO_INPUTS as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_NoTooltip"),
            IM_GUI_COLOR_EDIT_FLAGS_NO_TOOLTIP as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_NoLabel"),
            IM_GUI_COLOR_EDIT_FLAGS_NO_LABEL as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_NoSidePreview"),
            IM_GUI_COLOR_EDIT_FLAGS_NO_SIDE_PREVIEW as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_AlphaBar"),
            IM_GUI_COLOR_EDIT_FLAGS_ALPHA_BAR as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_AlphaPreview"),
            IM_GUI_COLOR_EDIT_FLAGS_ALPHA_PREVIEW as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_AlphaPreviewHalf"),
            IM_GUI_COLOR_EDIT_FLAGS_ALPHA_PREVIEW_HALF as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_HDR"),
            IM_GUI_COLOR_EDIT_FLAGS_HDR as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_RGB"),
            IM_GUI_COLOR_EDIT_FLAGS_RGB as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_HSV"),
            IM_GUI_COLOR_EDIT_FLAGS_HSV as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_HEX"),
            IM_GUI_COLOR_EDIT_FLAGS_HEX as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_Uint8"),
            IM_GUI_COLOR_EDIT_FLAGS_UINT8 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_Float"),
            IM_GUI_COLOR_EDIT_FLAGS_FLOAT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_PickerHueBar"),
            IM_GUI_COLOR_EDIT_FLAGS_PICKER_HUE_BAR as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditFlags_"),
            c_text(c"ImGuiColorEditFlags_PickerHueWheel"),
            IM_GUI_COLOR_EDIT_FLAGS_PICKER_HUE_WHEEL as i32,
        );
        // Enumeration for ColorEditMode()
        // This is from an old imgui version, but kept for backwards compatibility
        ffi::as_context_register_enum(context, c_text(c"ImGuiColorEditMode_"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditMode_"),
            c_text(c"ImGuiColorEditMode_UserSelect"),
            2i32.wrapping_neg(),
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditMode_"),
            c_text(c"ImGuiColorEditMode_UserSelectShowButton"),
            1i32.wrapping_neg(),
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditMode_"),
            c_text(c"ImGuiColorEditMode_RGB"),
            0i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditMode_"),
            c_text(c"ImGuiColorEditMode_HSV"),
            1i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiColorEditMode_"),
            c_text(c"ImGuiColorEditMode_HEX"),
            2i32,
        );
        // Condition flags for ImGui::SetWindow***(), SetNextWindow***(), SetNextTreeNode***() functions
        ffi::as_context_register_enum(context, c_text(c"ImGuiSetCond_"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiSetCond_"),
            c_text(c"ImGuiCond_Always"),
            IM_GUI_COND_ALWAYS as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiSetCond_"),
            c_text(c"ImGuiCond_Once"),
            IM_GUI_COND_ONCE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiSetCond_"),
            c_text(c"ImGuiCond_FirstUseEver"),
            IM_GUI_COND_FIRST_USE_EVER as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiSetCond_"),
            c_text(c"ImGuiCond_Appearing"),
            IM_GUI_COND_APPEARING as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiSetCond_"),
            c_text(c"ImGuiSetCond_Always"),
            IM_GUI_COND_ALWAYS as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiSetCond_"),
            c_text(c"ImGuiSetCond_Once"),
            IM_GUI_COND_ONCE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiSetCond_"),
            c_text(c"ImGuiSetCond_FirstUseEver"),
            IM_GUI_COND_FIRST_USE_EVER as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImGuiSetCond_"),
            c_text(c"ImGuiSetCond_Appearing"),
            IM_GUI_COND_APPEARING as i32,
        );
        // Primitives
        HostCall::Cdecl(ui::as_im_draw_list_add_line as *const ()).function(
            context,
            c"void ImDrawList_AddLine(const vec2 &in a, const vec2 &in b, uint32 col, float thickness = 1.0f)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_add_rect as *const ()).function(
            context,
            c"void ImDrawList_AddRect(const vec2 &in a, const vec2 &in b, uint32 col, float rounding = 0.0f, int rounding_corners_flags = 0xF, float thickness = 1.0f)",
            Some(c"void ImDrawList_AddRect(const vec2 &in a, const vec2 &in b, uint32 col, float rounding = 0.0f, int rounding_corners_flags = ImDrawCornerFlags_All, float thickness = 1.0f) - a: upper-left, b: lower-right, rounding_corners_flags: 4-bits corresponding to which corner to round"),
        );
        HostCall::Cdecl(ui::as_im_draw_list_add_rect_filled as *const ()).function(
            context,
            c"void ImDrawList_AddRectFilled(const vec2 &in a, const vec2 &in b, uint32 col, float rounding = 0.0f, int rounding_corners_flags = 0xF)",
            Some(c"void ImDrawList_AddRectFilled(const vec2 &in a, const vec2 &in b, uint32 col, float rounding = 0.0f, int rounding_corners_flags = ImDrawCornerFlags_All) - a: upper-left, b: lower-right"),
        );
        HostCall::Cdecl(ui::as_im_draw_list_add_rect_filled_multi_color as *const ()).function(
            context,
            c"void ImDrawList_AddRectFilledMultiColor(const vec2 &in a, const vec2 &in b, uint32 col_upr_left, uint32 col_upr_right, uint32 col_bot_right, uint32 col_bot_left)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_add_quad as *const ()).function(
            context,
            c"void ImDrawList_AddQuad(const vec2 &in a, const vec2 &in b, const vec2 &in c, const vec2 &in d, uint32 col, float thickness = 1.0f)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_add_quad_filled as *const ()).function(
            context,
            c"void ImDrawList_AddQuadFilled(const vec2 &in a, const vec2 &in b, const vec2 &in c, const vec2 &in d, uint32 col)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_add_triangle as *const ()).function(
            context,
            c"void ImDrawList_AddTriangle(const vec2 &in a, const vec2 &in b, const vec2 &in c, uint32 col, float thickness = 1.0f)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_add_triangle_filled as *const ()).function(
            context,
            c"void ImDrawList_AddTriangleFilled(const vec2 &in a, const vec2 &in b, const vec2 &in c, uint32 col)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_add_circle as *const ()).function(
            context,
            c"void ImDrawList_AddCircle(const vec2 &in center, float radius, uint32 col, int num_segments = 12, float thickness = 1.0f)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_add_circle_filled as *const ()).function(
            context,
            c"void ImDrawList_AddCircleFilled(const vec2 &in center, float radius, uint32 col, int num_segments = 12)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_add_text as *const ()).function(
            context,
            c"void ImDrawList_AddText(const vec2 &in pos, uint32 col, const string &in text)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_add_image as *const ()).function(
            context,
            c"void ImDrawList_AddImage(const TextureAssetRef &in texture, const vec2 &in a, const vec2 &in b, const vec2 &in uv_a = vec2(0, 0), const vec2 &in uv_b = vec2(1, 1), uint32 tint_color = 0xFFFFFFFF)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_add_image_quad as *const ()).function(
            context,
            c"void ImDrawList_AddImageQuad(const TextureAssetRef &in texture, const vec2 &in a, const vec2 &in b, const vec2 &in c, const vec2 &in d, const vec2 &in uv_a = vec2(0, 0), const vec2 &in uv_b = vec2(1, 0), const vec2 &in uv_c = vec2(1, 1), const vec2 &in uv_d = vec2(0, 1), uint32 tint_color = 0xFFFFFFFF)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_add_image_rounded as *const ()).function(
            context,
            c"void ImDrawList_AddImageRounded(const TextureAssetRef &in texture, const vec2 &in a, const vec2 &in b, const vec2 &in uv_a, const vec2 &in uv_b, uint32 tint_color, float rounding, int rounding_corners = 0xF)",
            Some(c"void ImDrawList_AddImageRounded(const TextureAssetRef &in texture, const vec2 &in a, const vec2 &in b, const vec2 &in uv_a, const vec2 &in uv_b, uint32 tint_color, float rounding, int rounding_corners = ImDrawCornerFlags_All)"),
        );
        HostCall::Cdecl(ui::as_im_draw_list_add_bezier_curve as *const ()).function(
            context,
            c"void ImDrawList_AddBezierCurve(const vec2 &in pos0, const vec2 &in cp0, const vec2 &in cp1, const vec2 &in pos1, uint32 col, float thickness, int num_segments = 0)",
            None,
        );
        // Stateful path API, add points then finish with PathFill() or PathStroke()
        HostCall::Cdecl(ui::as_im_draw_list_path_clear as *const ()).function(
            context,
            c"void ImDrawList_PathClear()",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_path_line_to as *const ()).function(
            context,
            c"void ImDrawList_PathLineTo(const vec2 &in pos)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_path_line_to_merge_duplicate as *const ()).function(
            context,
            c"void ImDrawList_PathLineToMergeDuplicate(const vec2 &in pos)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_path_fill_convex as *const ()).function(
            context,
            c"void ImDrawList_PathFillConvex(uint32 col)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_path_stroke as *const ()).function(
            context,
            c"void ImDrawList_PathStroke(uint32 col, bool closed, float thickness = 1.0f)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_path_arc_to as *const ()).function(
            context,
            c"void ImDrawList_PathArcTo(const vec2 &in center, float radius, float a_min, float a_max, int num_segments = 10)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_path_arc_to_fast as *const ()).function(
            context,
            c"void ImDrawList_PathArcToFast(const vec2 &in center, float radius, int a_min_of_12, int a_max_of_12)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_path_bezier_curve_to as *const ()).function(
            context,
            c"void ImDrawList_PathBezierCurveTo(const vec2 &in p1, const vec2 &in p2, const vec2 &in p3, int num_segments = 0)",
            None,
        );
        HostCall::Cdecl(ui::as_im_draw_list_path_rect as *const ()).function(
            context,
            c"void ImDrawList_PathRect(const vec2 &in rect_min, const vec2 &in rect_max, float rounding = 0.0f, int rounding_corners_flags = 0xF)",
            Some(c"void ImDrawList_PathRect(const vec2 &in rect_min, const vec2 &in rect_max, float rounding = 0.0f, ImDrawCornerFlags rounding_corners_flags = ImDrawCornerFlags_All)"),
        );
        // flags: for ImDrawList::AddRect*() etc.
        ffi::as_context_register_enum(context, c_text(c"ImDrawCornerFlags_"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImDrawCornerFlags_"),
            c_text(c"ImDrawCornerFlags_TopLeft"),
            IM_DRAW_CORNER_FLAGS_TOP_LEFT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImDrawCornerFlags_"),
            c_text(c"ImDrawCornerFlags_TopRight"),
            IM_DRAW_CORNER_FLAGS_TOP_RIGHT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImDrawCornerFlags_"),
            c_text(c"ImDrawCornerFlags_BotLeft"),
            IM_DRAW_CORNER_FLAGS_BOT_LEFT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImDrawCornerFlags_"),
            c_text(c"ImDrawCornerFlags_BotRight"),
            IM_DRAW_CORNER_FLAGS_BOT_RIGHT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImDrawCornerFlags_"),
            c_text(c"ImDrawCornerFlags_Top"),
            IM_DRAW_CORNER_FLAGS_TOP as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImDrawCornerFlags_"),
            c_text(c"ImDrawCornerFlags_Bot"),
            IM_DRAW_CORNER_FLAGS_BOT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImDrawCornerFlags_"),
            c_text(c"ImDrawCornerFlags_Left"),
            IM_DRAW_CORNER_FLAGS_LEFT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImDrawCornerFlags_"),
            c_text(c"ImDrawCornerFlags_Right"),
            IM_DRAW_CORNER_FLAGS_RIGHT as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"ImDrawCornerFlags_"),
            c_text(c"ImDrawCornerFlags_All"),
            IM_DRAW_CORNER_FLAGS_ALL as i32,
        );
        // Phoenix engine custom state
        HostCall::Cdecl(ui::draft::get as *const ()).function(
            context,
            c"string ImGui_GetTextBuf()",
            None,
        );
        HostCall::Cdecl(ui::draft::set as *const ()).function(
            context,
            c"void ImGui_SetTextBuf(const string &in value)",
            None,
        );
        ffi::as_context_register_global_property(
            context,
            c_text(c"int imgui_text_input_CursorPos"),
            ffi::global_imgui_text_input_cursor_pos(),
        );
        ffi::as_context_register_global_property(
            context,
            c_text(c"int imgui_text_input_SelectionStart"),
            ffi::global_imgui_text_input_selection_start(),
        );
        ffi::as_context_register_global_property(
            context,
            c_text(c"int imgui_text_input_SelectionEnd"),
            ffi::global_imgui_text_input_selection_end(),
        );
        // Phoenix engine custom functions
        HostCall::Cdecl(ui::as_im_gui_draw_settings as *const ()).function(
            context,
            c"void ImGui_DrawSettings()",
            None,
        );
        // TODO: Move these elsewhere!
        // These are not Dear ImGui functions, so do not belong here
        HostCall::Cdecl(self::get_user_picked_write_path as *const ()).function(
            context,
            c"string GetUserPickedWritePath(const string &in suffix, const string &in default_path)",
            None,
        );
        HostCall::Cdecl(self::get_user_picked_read_path as *const ()).function(
            context,
            c"string GetUserPickedReadPath(const string &in suffix, const string &in default_path)",
            None,
        );
        HostCall::Cdecl(self::as_find_shortest_path as *const ()).function(
            context,
            c"string FindShortestPath(const string &in path)",
            None,
        );
        HostCall::Cdecl(self::as_find_file_path as *const ()).function(
            context,
            c"string FindFilePath(const string &in path)",
            None,
        );
    }
}

// ASGetPath2
pub(crate) unsafe fn as_get_path2(
    output: Ptr,
    start: Ptr,
    end: Ptr,
    inclusive_poly_flags: u16,
    exclusive_poly_flags: u16,
) -> Ptr {
    unsafe {
        if !(ffi::scene_graph_get_nav_mesh(*ffi::global_the_scenegraph().cast::<Ptr>())).is_null() {
            ffi::nav_mesh_find_path(
                output,
                ffi::scene_graph_get_nav_mesh(*ffi::global_the_scenegraph().cast::<Ptr>()),
                start,
                end,
                inclusive_poly_flags,
                exclusive_poly_flags,
            );
            output
        } else {
            let path_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_nav_path)));
            let path = path_storage.create(|dst| {
                ffi::init_nav_path(dst);
            });
            ffi::vector_push_back(path.add(NAV_PATH_WAYPOINTS), end);
            ffi::init_nav_path_2(output, path);
            output
        }
    }
}

pub(crate) unsafe extern "C" fn as_get_path2_script(
    output: Ptr,
    mut start: view::Components<3>,
    mut end: view::Components<3>,
    inclusive_poly_flags: u16,
    exclusive_poly_flags: u16,
) -> Ptr {
    let start: Ptr = std::ptr::from_mut(&mut start).cast();
    let end: Ptr = std::ptr::from_mut(&mut end).cast();
    unsafe {
        as_get_path2(
            output,
            start,
            end,
            inclusive_poly_flags,
            exclusive_poly_flags,
        )
    }
}

// ASGetPath
pub(crate) unsafe extern "C" fn as_get_path(
    output: Ptr,
    mut start: view::Components<3>,
    mut end: view::Components<3>,
) -> Ptr {
    let start: Ptr = std::ptr::from_mut(&mut start).cast();
    let end: Ptr = std::ptr::from_mut(&mut end).cast();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            ffi::as_get_path2(
                output,
                tmp.create(|dst| {
                    copy_bytes(start, dst, 12);
                }),
                tmp_2.create(|dst| {
                    copy_bytes(end, dst, 12);
                }),
                SAMPLE_POLYFLAGS_ALL as u16,
                SAMPLE_POLYFLAGS_NONE as u16,
            );
            output
        }
    }
}

// ASNavRaycast
pub(crate) unsafe extern "C" fn as_nav_raycast(
    mut start: view::Components<3>,
    mut end: view::Components<3>,
) -> view::Components<3> {
    let start: Ptr = std::ptr::from_mut(&mut start).cast();
    let end: Ptr = std::ptr::from_mut(&mut end).cast();
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        if !(ffi::scene_graph_get_nav_mesh(*ffi::global_the_scenegraph().cast::<Ptr>())).is_null() {
            ffi::nav_mesh_ray_cast(
                ffi::scene_graph_get_nav_mesh(*ffi::global_the_scenegraph().cast::<Ptr>()),
                start,
                end,
            )
            .store(output);
            script_result
        } else {
            view::Components::load(end)
        }
    }
}

// ASNavRaycastSlide
pub(crate) unsafe extern "C" fn as_nav_raycast_slide(
    mut start: view::Components<3>,
    mut end: view::Components<3>,
    depth: i32,
) -> view::Components<3> {
    let start: Ptr = std::ptr::from_mut(&mut start).cast();
    let end: Ptr = std::ptr::from_mut(&mut end).cast();
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        if !(ffi::scene_graph_get_nav_mesh(*ffi::global_the_scenegraph().cast::<Ptr>())).is_null() {
            ffi::nav_mesh_ray_cast_slide(
                ffi::scene_graph_get_nav_mesh(*ffi::global_the_scenegraph().cast::<Ptr>()),
                start,
                end,
                depth,
            )
            .store(output);
            script_result
        } else {
            view::Components::load(end)
        }
    }
}

// ASGetNavPoint
pub(crate) unsafe extern "C" fn as_get_nav_point(
    output: Ptr,
    mut point: view::Components<3>,
) -> Ptr {
    let point: Ptr = std::ptr::from_mut(&mut point).cast();
    unsafe {
        if !(ffi::scene_graph_get_nav_mesh(*ffi::global_the_scenegraph().cast::<Ptr>())).is_null() {
            ffi::nav_mesh_get_nav_point(
                output,
                ffi::scene_graph_get_nav_mesh(*ffi::global_the_scenegraph().cast::<Ptr>()),
                point,
            );
            output
        } else {
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                ffi::init_nav_point(
                    output,
                    tmp.create(|dst| {
                        copy_bytes(point, dst, 12);
                    }),
                );
                output
            }
        }
    }
}

// ASGetNavPointPos
pub(crate) unsafe extern "C" fn as_get_nav_point_pos(
    mut point: view::Components<3>,
) -> view::Components<3> {
    let point: Ptr = std::ptr::from_mut(&mut point).cast();
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        if !(ffi::scene_graph_get_nav_mesh(*ffi::global_the_scenegraph().cast::<Ptr>())).is_null() {
            {
                let tmp = std::pin::pin!(Storage::<16>::new(None));
                ffi::nav_point_get_point(
                    output,
                    tmp.create(|dst| {
                        ffi::nav_mesh_get_nav_point(
                            dst,
                            ffi::scene_graph_get_nav_mesh(
                                *ffi::global_the_scenegraph().cast::<Ptr>(),
                            ),
                            point,
                        );
                    }),
                );
                script_result
            }
        } else {
            view::Components::load(point)
        }
    }
}

// ASGetReachableNavPerimeter
pub(crate) unsafe extern "C" fn as_get_reachable_nav_perimeter(
    mut origin: view::Components<3>,
    center: Ptr,
    half_extent: Ptr,
) -> Ptr {
    let origin: Ptr = std::ptr::from_mut(&mut origin).cast();
    unsafe {
        let engine: Ptr = ffi::as_i_script_context_get_engine(ffi::as_get_active_context());
        let array: Ptr = ffi::c_script_array_create(
            ffi::as_i_script_engine_get_type_info_by_decl(engine, c_text(c"array<vec3>")),
            0i32 as u32,
        );
        let points_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let points = points_storage.create(|dst| {
            ffi::competitive_spawn_perimeter(
                dst,
                *ffi::global_the_scenegraph().cast::<Ptr>(),
                origin,
                center,
                half_extent,
            );
        });
        ffi::c_script_array_reserve(array, view::elements::<12>(points).len() as u32);
        {
            let range1: Ptr = points;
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
                    let p: Ptr = view::cursor(begin1);
                    {
                        ffi::c_script_array_insert_last(array, p);
                    }
                }
                view::advance_cursor(begin1, 12);
            }
        }
        array
    }
}

// NavPathConstructor
pub(crate) unsafe extern "C" fn nav_path_constructor(memory: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_nav_path(placement);
            placement
        };
    }
}

// NavPathDestructor
pub(crate) unsafe extern "C" fn nav_path_destructor(memory: Ptr) {
    unsafe {
        ffi::nav_path_nav_path(memory);
    }
}

// NavPathAssign
pub(crate) unsafe extern "C" fn nav_path_assign(self_value: Ptr, other: Ptr) -> Ptr {
    unsafe { ffi::nav_path_assign(self_value, other) }
}

// NavPathCopyConstructor
pub(crate) unsafe extern "C" fn nav_path_copy_constructor(memory: Ptr, other: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_nav_path_3(placement, other);
            placement
        };
    }
}

// NavPointConstructor
pub(crate) unsafe extern "C" fn nav_point_constructor(memory: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_nav_point_2(placement);
            placement
        };
    }
}

// NavPointDestructor
pub(crate) unsafe extern "C" fn nav_point_destructor(_: Ptr) {}

// NavPointAssign
pub(crate) unsafe extern "C" fn nav_point_assign(self_value: Ptr, other: Ptr) -> Ptr {
    unsafe { ffi::nav_point_assign(self_value, other) }
}

// NavPointCopyConstructor
pub(crate) unsafe extern "C" fn nav_point_copy_constructor(memory: Ptr, other: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_nav_point_3(placement, other);
            placement
        };
    }
}

// AttachNavMesh
pub(crate) unsafe extern "C" fn attach_nav_mesh(context: Ptr) {
    unsafe {
        ffi::as_context_register_enum(context, c_text(c"SamplePolyFlag"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SamplePolyFlag"),
            c_text(c"POLYFLAGS_NONE"),
            SAMPLE_POLYFLAGS_NONE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SamplePolyFlag"),
            c_text(c"POLYFLAGS_WALK"),
            SAMPLE_POLYFLAGS_WALK as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SamplePolyFlag"),
            c_text(c"POLYFLAGS_SWIM"),
            SAMPLE_POLYFLAGS_SWIM as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SamplePolyFlag"),
            c_text(c"POLYFLAGS_DOOR"),
            SAMPLE_POLYFLAGS_DOOR as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SamplePolyFlag"),
            c_text(c"POLYFLAGS_JUMP1"),
            SAMPLE_POLYFLAGS_JUMP1 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SamplePolyFlag"),
            c_text(c"POLYFLAGS_JUMP2"),
            SAMPLE_POLYFLAGS_JUMP2 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SamplePolyFlag"),
            c_text(c"POLYFLAGS_JUMP3"),
            SAMPLE_POLYFLAGS_JUMP3 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SamplePolyFlag"),
            c_text(c"POLYFLAGS_JUMP4"),
            SAMPLE_POLYFLAGS_JUMP4 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SamplePolyFlag"),
            c_text(c"POLYFLAGS_JUMP5"),
            SAMPLE_POLYFLAGS_JUMP5 as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SamplePolyFlag"),
            c_text(c"POLYFLAGS_JUMP_ALL"),
            SAMPLE_POLYFLAGS_JUMP_ALL as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SamplePolyFlag"),
            c_text(c"POLYFLAGS_DISABLED"),
            SAMPLE_POLYFLAGS_DISABLED as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SamplePolyFlag"),
            c_text(c"POLYFLAGS_ALL"),
            SAMPLE_POLYFLAGS_ALL as i32,
        );
        ffi::as_context_register_enum(context, c_text(c"NavPathFlag"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"NavPathFlag"),
            c_text(c"DT_STRAIGHTPATH_START"),
            DT_STRAIGHTPATH_START as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"NavPathFlag"),
            c_text(c"DT_STRAIGHTPATH_END"),
            DT_STRAIGHTPATH_END as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"NavPathFlag"),
            c_text(c"DT_STRAIGHTPATH_OFFMESH_CONNECTION"),
            DT_STRAIGHTPATH_OFFMESH_CONNECTION as i32,
        );
        ffi::as_context_register_object_type(
            context,
            c_text(c"NavPath"),
            56u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_APP_CLASS_CDAK as i32)) as u32,
        );
        HostCall::ObjectFirst(self::nav_path_constructor as *const ()).behaviour(
            context,
            c"NavPath",
            AS_BEHAVE_CONSTRUCT,
            c"void NavPath()",
            None,
        );
        HostCall::ObjectFirst(self::nav_path_copy_constructor as *const ()).behaviour(
            context,
            c"NavPath",
            AS_BEHAVE_CONSTRUCT,
            c"void NavPath(const NavPath &in other)",
            None,
        );
        HostCall::ObjectFirst(self::nav_path_destructor as *const ()).behaviour(
            context,
            c"NavPath",
            AS_BEHAVE_DESTRUCT,
            c"void NavPath()",
            None,
        );
        HostCall::ObjectFirst(self::nav_path_assign as *const ()).method(
            context,
            c"NavPath",
            c"NavPath& opAssign(const NavPath &in other)",
            None,
        );
        ffi::as_context_register_object_property(
            context,
            c_text(c"NavPath"),
            c_text(c"bool success"),
            NAV_PATH_SUCCESS as i32,
        );
        HostCall::Method(crate::ai::pathfind::point_count as *const ()).method(
            context,
            c"NavPath",
            c"int NumPoints()",
            None,
        );
        HostCall::Method(crate::ai::pathfind::point as *const ()).method(
            context,
            c"NavPath",
            c"vec3 GetPoint(int)",
            None,
        );
        HostCall::Method(crate::ai::pathfind::flag as *const ()).method(
            context,
            c"NavPath",
            c"uint8 GetFlag(int)",
            None,
        );
        ffi::as_context_docs_close_brace(context);
        ffi::as_context_register_object_type(
            context,
            c_text(c"NavPoint"),
            16u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_APP_CLASS_CDAK as i32)) as u32,
        );
        HostCall::ObjectFirst(self::nav_point_constructor as *const ()).behaviour(
            context,
            c"NavPoint",
            AS_BEHAVE_CONSTRUCT,
            c"void NavPoint()",
            None,
        );
        HostCall::ObjectFirst(self::nav_point_copy_constructor as *const ()).behaviour(
            context,
            c"NavPoint",
            AS_BEHAVE_CONSTRUCT,
            c"void NavPoint(const NavPoint &in other)",
            None,
        );
        HostCall::ObjectFirst(self::nav_point_destructor as *const ()).behaviour(
            context,
            c"NavPoint",
            AS_BEHAVE_DESTRUCT,
            c"void NavPoint()",
            None,
        );
        HostCall::ObjectFirst(self::nav_point_assign as *const ()).method(
            context,
            c"NavPoint",
            c"NavPoint& opAssign(const NavPoint &in other)",
            None,
        );
        HostCall::Method(crate::ai::navmesh::nav_point_is_success as *const ()).method(
            context,
            c"NavPoint",
            c"bool IsSuccess()",
            None,
        );
        HostCall::Method(crate::ai::navmesh::position as *const ()).method(
            context,
            c"NavPoint",
            c"vec3 GetPoint()",
            None,
        );
        ffi::as_context_docs_close_brace(context);
        HostCall::Cdecl(self::as_get_path as *const ()).function(
            context,
            c"NavPath GetPath(vec3 start, vec3 end)",
            None,
        );
        HostCall::Cdecl(self::as_get_path2_script as *const ()).function(
            context,
            c"NavPath GetPath(vec3 start, vec3 end, uint16 include_poly_flags, uint16 exclude_poly_flags)",
            None,
        );
        HostCall::Cdecl(self::as_nav_raycast as *const ()).function(
            context,
            c"vec3 NavRaycast(vec3 start, vec3 end)",
            None,
        );
        HostCall::Cdecl(self::as_nav_raycast_slide as *const ()).function(
            context,
            c"vec3 NavRaycastSlide(vec3 start, vec3 end, int depth)",
            None,
        );
        HostCall::Cdecl(self::as_get_nav_point as *const ()).function(
            context,
            c"NavPoint GetNavPoint(vec3)",
            None,
        );
        HostCall::Cdecl(self::as_get_reachable_nav_perimeter as *const ()).function(
            context,
            c"array<vec3>@ GetReachableNavPerimeter(vec3 origin, vec3 &out center, vec3 &out half_extent)",
            None,
        );
        HostCall::Cdecl(self::as_get_nav_point_pos as *const ()).function(
            context,
            c"vec3 GetNavPointPos(vec3)",
            None,
        );
    }
}

// ASPrintCallstack
pub(crate) unsafe extern "C" fn as_print_callstack() {
    unsafe {
        let callstack_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let callstack = callstack_storage.create(|dst| {
            ffi::as_context_get_callstack(
                dst,
                *(ffi::stack_top(ffi::global_active_context_stack())).cast::<Ptr>(),
            );
        });
        {
            crate::logging::Line::new(INFO, b"as", b"economy_scripts.cpp", 6032)
                .bytes(b"Callstack: \x0a")
                .text(callstack)
                .newline();
        }
    }
}

// ASSendMessage
pub(crate) unsafe extern "C" fn as_send_message(
    target: i32,
    type_value: i32,
    mut vec_a: view::Components<3>,
    mut vec_b: view::Components<3>,
) {
    let vec_a: Ptr = std::ptr::from_mut(&mut vec_a).cast();
    let vec_b: Ptr = std::ptr::from_mut(&mut vec_b).cast();
    unsafe {
        let obj: Ptr = ffi::scene_graph_get_object_from_id(
            *ffi::global_the_scenegraph().cast::<Ptr>(),
            target,
        );
        if obj.is_null() {
            let callstack_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let callstack = callstack_storage.create(|dst| {
                ffi::as_context_get_callstack(
                    dst,
                    *(ffi::stack_top(ffi::global_active_context_stack())).cast::<Ptr>(),
                );
            });
            let oss_storage =
                std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
            let oss = oss_storage.create(|dst| {
                ffi::init_basic_ostringstream(dst);
            });
            ffi::std_append(
                ffi::basic_ostream_append(
                    ffi::std_append(oss, c_text(c"No object with id: ")),
                    target,
                ),
                c_text(c"\x0a"),
            );
            ffi::std_append_2(ffi::std_append(oss, c_text(c"Called from:\x0a")), callstack);
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::display_error_2(
                    c_text(c"Error"),
                    view::characters(tmp.create(|dst| {
                        ffi::basic_ostringstream_str(dst, oss);
                    }))
                    .first,
                );
            }
            return;
        }
        ffi::object_receive_as_vec3_message(obj, type_value, vec_a, vec_b);
    }
}

// ASSendMessageString
pub(crate) unsafe extern "C" fn as_send_message_string(_type_value: i32, msg: Ptr) {
    unsafe {
        ffi::map_editor_receive_message(
            *((*ffi::global_the_scenegraph().cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>(),
            msg,
        );
    }
}

// ASSendGlobalMessage
pub(crate) unsafe extern "C" fn as_send_global_message(msg: Ptr) {
    unsafe {
        let s: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if !s.is_null() {
            ffi::scene_graph_send_script_message_to_all_objects(s, msg);
            ffi::level_message(*s.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(), msg);
        }
        let sc: Ptr = ffi::engine_get_current_campaign(ffi::engine_instance());
        if !sc.is_null() {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::scriptable_campaign_receive_message(
                    sc,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, msg);
                    }),
                );
            }
        }
    }
}

// AttachMessages
pub(crate) unsafe extern "C" fn attach_messages(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::as_send_message as *const ()).function(
            context,
            c"void SendMessage(int target, int type, vec3 vec_a, vec3 vec_b)",
            None,
        );
        HostCall::Cdecl(self::as_send_message_string as *const ()).function(
            context,
            c"void SendMessage(int type, string msg)",
            None,
        );
        HostCall::Cdecl(self::as_send_global_message as *const ()).function(
            context,
            c"void SendGlobalMessage(string msg)",
            None,
        );
        ffi::as_context_register_global_property(context, c_text(c"int _plant_movement_msg"), {
            static CONSTANT: i32 = 0i32;
            (&raw const CONSTANT).cast_mut().cast::<u8>()
        });
        ffi::as_context_register_global_property(context, c_text(c"int _editor_msg"), {
            static CONSTANT: i32 = 1i32;
            (&raw const CONSTANT).cast_mut().cast::<u8>()
        });
    }
}

// ASatof
pub(crate) unsafe extern "C" fn a_satof(str_value: Ptr) -> f32 {
    unsafe { ffi::atof(view::characters(str_value).first) as f32 }
}

// ASatoi
pub(crate) unsafe extern "C" fn a_satoi(str_value: Ptr) -> i32 {
    unsafe { ffi::atoi(view::characters(str_value).first) }
}

// ASLoadLevel
pub(crate) unsafe extern "C" fn as_load_level(path: Ptr) {
    unsafe {
        let engine: Ptr = ffi::engine_instance();
        ffi::engine_scriptable_ui_callback(engine, path);
    }
}

// ASLoadLevelID
pub(crate) unsafe extern "C" fn as_load_level_id(id: Ptr) {
    unsafe {
        let engine: Ptr = ffi::engine_instance();
        let online: Ptr = ffi::online_instance();
        if ffi::online_is_hosting(online) {}
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::engine_scriptable_ui_callback(
                engine,
                tmp.create(|dst| {
                    ffi::std_add_3(dst, c_text(c"load_campaign_level "), id);
                }),
            );
        }
    }
}

// ASSetCampaignID
pub(crate) unsafe extern "C" fn as_set_campaign_id(id: Ptr) {
    unsafe {
        let engine: Ptr = ffi::engine_instance();
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::engine_scriptable_ui_callback(
                engine,
                tmp.create(|dst| {
                    ffi::std_add_3(dst, c_text(c"set_campaign "), id);
                }),
            );
        }
    }
}

// ASGetCurrLevelAbsPath
unsafe fn as_get_curr_level_abs_path(output: Ptr) -> Ptr {
    unsafe {
        let s: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if !s.is_null() {
            ffi::path_get_abs_path_str(output, s.add(SCENE_GRAPH_LEVEL_PATH));
            output
        } else {
            ffi::init_basic_string_2(output, c_text(c""));
            output
        }
    }
}

// ASGetCurrLevel
pub(crate) unsafe extern "C" fn as_get_curr_level(output: Ptr) -> Ptr {
    unsafe {
        let s: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if !s.is_null() {
            ffi::init_basic_string_2(
                output,
                ffi::path_get_full_path(s.add(SCENE_GRAPH_LEVEL_PATH)),
            );
            output
        } else {
            ffi::init_basic_string_2(output, c_text(c""));
            output
        }
    }
}

// ASGetCurrLevelID
pub(crate) unsafe extern "C" fn as_get_curr_level_id(output: Ptr) -> Ptr {
    unsafe {
        ffi::engine_get_current_level_id(output, ffi::engine_instance());
        output
    }
}

// ASGetCurrCampaignID
pub(crate) unsafe extern "C" fn as_get_curr_campaign_id(output: Ptr) -> Ptr {
    unsafe {
        let sc: Ptr = ffi::engine_get_current_campaign(ffi::engine_instance());
        if !sc.is_null() {
            ffi::scriptable_campaign_get_campaign_id(output, sc);
            output
        } else {
            ffi::init_basic_string_2(output, c_text(c""));
            output
        }
    }
}

// ASGetCurrLevelRelPath
pub(crate) unsafe extern "C" fn as_get_curr_level_rel_path(output: Ptr) -> Ptr {
    unsafe {
        let s: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if !s.is_null() {
            ffi::init_basic_string_2(
                output,
                ffi::path_get_original_path(s.add(SCENE_GRAPH_LEVEL_PATH)),
            );
            output
        } else {
            ffi::init_basic_string_2(output, c_text(c""));
            output
        }
    }
}

// ASGetLevelName
unsafe fn as_get_level_name(output: Ptr, path: Ptr) -> Ptr {
    unsafe {
        if ffi::file_exists(path, K_ANY_PATH as i32) {
            let levelinfo_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
            let levelinfo = levelinfo_storage.create(|dst| {
                ffi::asset_manager_load_sync_4(
                    dst,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    path,
                );
            });
            if ffi::asset_ref_valid_2(levelinfo) {
                ffi::level_info_asset_get_level_name(output, ffi::asset_ref_get_3(levelinfo));
                return output;
            } else {
                {
                    crate::logging::Line::new(WARNING, b"as", b"economy_scripts.cpp", 6152)
                        .bytes(b"Failed to load levelinfo for ")
                        .text(path)
                        .newline();
                }
            }
        } else {
            {
                crate::logging::Line::new(WARNING, b"as", b"economy_scripts.cpp", 6155)
                    .bytes(b"Failed to load levelinfo for ")
                    .text(path)
                    .newline();
            }
        }
        ffi::init_basic_string_2(output, c_text(c""));
        output
    }
}

// ASGetCurrLevelName
pub(crate) unsafe extern "C" fn as_get_curr_level_name(output: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            as_get_level_name(
                output,
                tmp.create(|dst| {
                    as_get_curr_level_abs_path(dst);
                }),
            );
            output
        }
    }
}

// ASGetCurrentMenuModsourceID
pub(crate) unsafe extern "C" fn as_get_current_menu_modsource_id(output: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<4108>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod_id(
                output,
                ffi::mod_loading_instance(),
                tmp_2.create(|dst| {
                    ffi::path_get_modsource(
                        dst,
                        tmp.create(|dst| {
                            ffi::engine_get_latest_menu_path(dst, ffi::engine_instance());
                        }),
                    );
                }),
            );
            output
        }
    }
}

// ASGetCurrentLevelModsourceID
pub(crate) unsafe extern "C" fn as_get_current_level_modsource_id(output: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<4108>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod_id(
                output,
                ffi::mod_loading_instance(),
                tmp_2.create(|dst| {
                    ffi::path_get_modsource(
                        dst,
                        tmp.create(|dst| {
                            ffi::engine_get_latest_level_path(dst, ffi::engine_instance());
                        }),
                    );
                }),
            );
            output
        }
    }
}

// ASEditorModeActive
pub(crate) unsafe extern "C" fn as_editor_mode_active() -> bool {
    unsafe {
        let s: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if !s.is_null() {
            (*((*s.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).add(MAP_EDITOR_STATE)).cast::<u32>()
                as i32)
                != (K_IN_GAME as i32)
        } else {
            false
        }
    }
}

// ASAssert
pub(crate) unsafe extern "C" fn as_assert(gen_value: Ptr) {
    unsafe {
        let arg0: bool = ffi::as_i_script_generic_get_arg_byte(gen_value, 0i32 as u32) != 0u8;
        if (arg0 as i32) == 0i32 {
            {
                crate::logging::Line::new(ERROR, b"as", b"economy_scripts.cpp", 6189)
                    .bytes(b"Failed assert in angelscript")
                    .newline();
            }
        }
    }
}

// ASSetSplitScreenMode
pub(crate) unsafe extern "C" fn as_set_split_screen_mode(mode: u32) {
    unsafe {
        ffi::engine_set_forced_split_screen_mode(ffi::engine_instance(), mode);
    }
}

// ASDebugAddLocalPlayer
pub(crate) unsafe extern "C" fn as_debug_add_local_player() -> i32 {
    unsafe { ffi::engine_debug_add_local_player(ffi::engine_instance()) }
}

// ASDebugLocalPlayerCount
pub(crate) unsafe extern "C" fn as_debug_local_player_count() -> i32 {
    unsafe { ffi::engine_debug_local_player_count(ffi::engine_instance()) }
}

// AS_LocalKeyboardPlayerIndex
pub(crate) unsafe extern "C" fn as_local_keyboard_player_index() -> i32 {
    unsafe { ffi::input_local_keyboard_player_index(ffi::input_instance()) }
}

// AS_IsPlayerMenuContext
pub(crate) unsafe extern "C" fn as_is_player_menu_context() -> bool {
    unsafe { ffi::player_menu_ui_current() != NULL }
}

// AS_PlayerMenuInputID
pub(crate) unsafe extern "C" fn as_player_menu_input_id() -> i32 {
    unsafe {
        let menu: Ptr = ffi::player_menu_ui_current();
        if !menu.is_null() {
            *menu.add(CONTEXT_INPUT_ID).cast::<i32>()
        } else {
            0i32
        }
    }
}

// AS_PlayerMenuLocalIndex
pub(crate) unsafe extern "C" fn as_player_menu_local_index() -> i32 {
    unsafe {
        let menu: Ptr = ffi::player_menu_ui_current();
        if !menu.is_null() {
            *menu.add(CONTEXT_LOCAL_INDEX).cast::<i32>()
        } else {
            0i32
        }
    }
}

// AS_PlayerMenuWorldPaused
pub(crate) unsafe extern "C" fn as_player_menu_world_paused() -> bool {
    unsafe { *ffi::engine_instance().add(ENGINE_PAUSED).cast::<bool>() }
}

// AS_CampaignDialogueControllerID
pub(crate) unsafe extern "C" fn as_campaign_dialogue_controller_id() -> i32 {
    unsafe {
        let scene: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let main: i32 = ffi::online_campaign_main_avatar_id(ffi::online_instance());
        let object: Ptr = if (scene != NULL) && (main != 1i32.wrapping_neg()) {
            ffi::scene_graph_get_object_from_id(scene, main)
        } else {
            NULL
        };
        if (object != NULL) && ((ffi::object_get_type(object) as i32) == (MOVEMENT_OBJECT as i32)) {
            let input: i32 = *object.add(MOVEMENT_OBJECT_CONTROLLER_ID).cast::<i32>();
            let controller: Ptr = if input >= 0i32 {
                ffi::input_get_controller(ffi::input_instance(), input)
            } else {
                NULL
            };
            if (controller != NULL) && *controller.add(PLAYER_INPUT_ENABLED).cast::<bool>() {
                return input;
            }
        }
        {
            crate::math::scalar::maximum::<i32>(
                0i32,
                ffi::input_get_local_player_input_id(ffi::input_instance(), 0i32 as u32),
            )
        }
    }
}

// AttachEngine
pub(crate) unsafe extern "C" fn attach_engine(context: Ptr) {
    unsafe {
        ffi::attach_lobby(context);
        // Tick-scoped services. The fixed simulation owns the storage.
        unsafe extern "C" {
            fn lich_in_tick() -> bool;
            fn lich_tick() -> u64;
            fn lich_keyed_random(key: Ptr, actor: u32, lane: u32) -> u32;
            fn lich_register_accumulator(key: Ptr, initial: i64) -> bool;
            fn lich_accumulate(key: Ptr, amount: i64) -> bool;
            fn lich_accumulator(key: Ptr) -> i64;
        }
        for (decl, callback) in [
            (c"bool LichInTick()", lich_in_tick as *const ()),
            (c"uint64 LichTick()", lich_tick as *const ()),
            (
                c"uint LichRandom(const string &in, uint actor = 0, uint lane = 0)",
                lich_keyed_random as *const (),
            ),
            (
                c"bool LichRegisterAccumulator(const string &in, int64 initial = 0)",
                lich_register_accumulator as *const (),
            ),
            (
                c"bool LichAccumulate(const string &in, int64 amount)",
                lich_accumulate as *const (),
            ),
            (
                c"int64 LichAccumulator(const string &in)",
                lich_accumulator as *const (),
            ),
        ] {
            let function = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_global_function(
                context,
                c_text(decl),
                function.create(|dst| {
                    crate::scripting::angelscript::callable::global(dst, callback as Ptr)
                }),
                AS_CALL_CDECL,
            );
        }
        HostCall::Cdecl(crate::host_callbacks::lich_film_count as *const ()).function(
            context,
            c"int LichFilmCount(bool)",
            None,
        );
        HostCall::Cdecl(crate::host_callbacks::lich_film_browse as *const ()).function(
            context,
            c"bool LichFilmBrowse(bool,bool)",
            None,
        );
        HostCall::Cdecl(crate::host_callbacks::lich_film_label as *const ()).function(
            context,
            c"string LichFilmLabel(int,int)",
            None,
        );
        HostCall::Cdecl(crate::host_callbacks::lich_film_open as *const ()).function(
            context,
            c"string LichFilmOpen(int,bool)",
            None,
        );
        {
            // The host bridge constructs the string in the caller's return
            // storage. Reuse the existing two-const-string binding shape.
            unsafe extern "C" {
                fn lich_link_action(out: Ptr, kind: Ptr, value: Ptr) -> Ptr;
            }
            let function = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_global_function(
                context,
                c_text(c"string LichLink(const string &in,const string &in)"),
                function.create(|dst| {
                    crate::scripting::angelscript::callable::global(
                        dst,
                        lich_link_action as *const () as Ptr,
                    );
                }),
                AS_CALL_CDECL,
            );
        }
        HostCall::Cdecl(self::as_local_keyboard_player_index as *const ()).function(
            context,
            c"int GetLocalKeyboardPlayerIndex()",
            None,
        );
        HostCall::Cdecl(self::as_is_player_menu_context as *const ()).function(
            context,
            c"bool IsPlayerMenuContext()",
            None,
        );
        HostCall::Cdecl(self::as_player_menu_input_id as *const ()).function(
            context,
            c"int GetPlayerMenuInputID()",
            None,
        );
        HostCall::Cdecl(self::as_player_menu_local_index as *const ()).function(
            context,
            c"int GetPlayerMenuLocalIndex()",
            None,
        );
        HostCall::Cdecl(self::as_player_menu_world_paused as *const ()).function(
            context,
            c"bool GetPlayerMenuWorldPaused()",
            None,
        );
        HostCall::Cdecl(self::as_campaign_dialogue_controller_id as *const ()).function(
            context,
            c"int GetCampaignDialogueControllerID()",
            None,
        );
        HostCall::Cdecl(self::as_player_menu_has_focus as *const ()).function(
            context,
            c"bool PlayerMenuHasFocus(int controller_id)",
            None,
        );
        ffi::as_context_register_enum(context, c_text(c"EngineState"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EngineState"),
            c_text(c"kEngineNoState"),
            K_ENGINE_NO_STATE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EngineState"),
            c_text(c"kEngineLevelState"),
            K_ENGINE_LEVEL_STATE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EngineState"),
            c_text(c"kEngineEditorLevelState"),
            K_ENGINE_EDITOR_LEVEL_STATE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EngineState"),
            c_text(c"kEngineEngineScriptableUIState"),
            K_ENGINE_SCRIPTABLE_UI_STATE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"EngineState"),
            c_text(c"kEngineCampaignState"),
            K_ENGINE_CAMPAIGN_STATE as i32,
        );
        ffi::as_context_register_enum(context, c_text(c"SplitScreenMode"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SplitScreenMode"),
            c_text(c"kModeNone"),
            K_FORCED_MODE_NONE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SplitScreenMode"),
            c_text(c"kModeFull"),
            K_FORCED_MODE_FULL as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"SplitScreenMode"),
            c_text(c"kModeSplit"),
            K_FORCED_MODE_SPLIT as i32,
        );
        HostCall::Cdecl(self::as_load_level as *const ()).function(
            context,
            c"void LoadLevel(string level_path)",
            None,
        );
        HostCall::Cdecl(self::as_load_level_id as *const ()).function(
            context,
            c"void LoadLevelID(string id)",
            None,
        );
        HostCall::Cdecl(self::as_set_campaign_id as *const ()).function(
            context,
            c"void SetCampaignID(string id)",
            None,
        );
        HostCall::Cdecl(self::as_get_curr_level_abs_path as *const ()).function(
            context,
            c"string GetCurrLevelAbsPath()",
            None,
        );
        HostCall::Cdecl(self::as_get_curr_level as *const ()).function(
            context,
            c"string GetCurrLevel()",
            None,
        );
        HostCall::Cdecl(self::as_get_curr_level_rel_path as *const ()).function(
            context,
            c"string GetCurrLevelRelPath()",
            None,
        );
        HostCall::Cdecl(self::as_get_level_name as *const ()).function(
            context,
            c"string GetLevelName(const string& path)",
            None,
        );
        HostCall::Cdecl(self::as_get_curr_level_name as *const ()).function(
            context,
            c"string GetCurrLevelName()",
            None,
        );
        HostCall::Cdecl(self::as_get_curr_level_id as *const ()).function(
            context,
            c"string GetCurrLevelID()",
            None,
        );
        HostCall::Cdecl(self::as_get_curr_campaign_id as *const ()).function(
            context,
            c"string GetCurrCampaignID()",
            None,
        );
        HostCall::Cdecl(self::as_get_current_menu_modsource_id as *const ()).function(
            context,
            c"string GetCurrentMenuModsourceID()",
            None,
        );
        HostCall::Cdecl(self::as_get_current_level_modsource_id as *const ()).function(
            context,
            c"string GetCurrentLevelModsourceID()",
            None,
        );
        HostCall::Cdecl(self::as_editor_mode_active as *const ()).function(
            context,
            c"bool EditorModeActive()",
            None,
        );
        HostCall::Generic(self::as_assert as *const ()).function(
            context,
            c"void assert(bool val)",
            None,
        );
        HostCall::Cdecl(self::as_set_split_screen_mode as *const ()).function(
            context,
            c"void SetSplitScreenMode(SplitScreenMode mode)",
            None,
        );
        HostCall::Cdecl(self::as_debug_add_local_player as *const ()).function(
            context,
            c"int DebugAddLocalPlayer()",
            None,
        );
        HostCall::Cdecl(self::as_debug_local_player_count as *const ()).function(
            context,
            c"int DebugLocalPlayerCount()",
            None,
        );
    }
}

// AS_Online_IsActive
pub(crate) unsafe extern "C" fn as_online_is_active() -> bool {
    unsafe { ffi::online_is_active(ffi::online_instance()) }
}

// AS_Online_SendHitRequest

// Overgrowth Online: an attack on a character another machine runs (aschar.as NetWasHit)
pub(crate) unsafe extern "C" fn as_online_send_hit_request(
    target_id: i32,
    type_value: Ptr,
    attack_path: Ptr,
    mut dir: view::Components<3>,
    mut pos: view::Components<3>,
    attacker_id: i32,
    damage_mult: f32,
    knockback_mult: f32,
    max_range: f32,
) {
    let dir: Ptr = std::ptr::from_mut(&mut dir).cast();
    let pos: Ptr = std::ptr::from_mut(&mut pos).cast();
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            ffi::online_send_hit_request(
                ffi::online_instance(),
                target_id,
                type_value,
                attack_path,
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    copy_bytes(dir, dst, 12);
                })),
                crate::view::Components::<3>::load(tmp_2.create(|dst| {
                    copy_bytes(pos, dst, 12);
                })),
                attacker_id,
                damage_mult,
                knockback_mult,
                max_range,
            );
        }
    }
}

// AS_Online_TakeOver

// Overgrowth Online: a throw, choke or drag takes the grabbed character for its length
pub(crate) unsafe extern "C" fn as_online_take_over(char_id: i32, max_seconds: f32) -> bool {
    unsafe { ffi::online_take_over(ffi::online_instance(), char_id, max_seconds) }
}

// AS_Online_ReleaseTakeOver
pub(crate) unsafe extern "C" fn as_online_release_take_over(char_id: i32) {
    unsafe {
        ffi::online_release_take_over(ffi::online_instance(), char_id);
    }
}

// ReportMatchDefeat
pub(crate) unsafe extern "C" fn report_match_defeat(
    victim: i32,
    killer: i32,
    contributors: Ptr,
    kind: i32,
) {
    unsafe {
        let assists_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
        let assists = assists_storage.create(|dst| {
            ffi::init_vector_9(dst);
        });
        {
            let mut i: u32 = 0i32 as u32;
            while i < ffi::c_script_array_get_size(contributors) {
                {
                    ffi::vector_push_back_2(assists, ffi::c_script_array_at(contributors, i));
                }
                i = i.wrapping_add(1u32);
            }
        }
        ffi::match_score_defeat(victim, killer, assists, kind);
    }
}

// AS_Online_SendKillMessage
pub(crate) unsafe extern "C" fn as_online_send_kill_message(victim_id: u32, killer_id: u32) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        let victim_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
        let victim = victim_storage.create(|dst| {
            ffi::init_player_state(dst);
        });
        let killer_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
        let killer = killer_storage.create(|dst| {
            ffi::init_player_state(dst);
        });
        if ffi::online_try_get_player_state(online, victim, victim_id as i32) {
            if ffi::online_try_get_player_state(online, killer, killer_id as i32) {
                {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::online_send_raw_chat_message(
                        online,
                        tmp_2.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                tmp.create(|dst| {
                                    ffi::std_add_4(
                                        dst,
                                        victim.add(PLAYER_STATE_PLAYERNAME),
                                        c_text(c" was killed by "),
                                    );
                                }),
                                killer.add(PLAYER_STATE_PLAYERNAME),
                            );
                        }),
                    );
                }
            } else {
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::online_send_raw_chat_message(
                        online,
                        tmp_3.create(|dst| {
                            ffi::std_add_4(
                                dst,
                                victim.add(PLAYER_STATE_PLAYERNAME),
                                c_text(c" died"),
                            );
                        }),
                    );
                }
            }
        }
    }
}

// AS_Online_SendChatMessage
pub(crate) unsafe extern "C" fn as_online_send_chat_message(message: Ptr) {
    unsafe {
        ffi::online_broadcast_chat_message(ffi::online_instance(), message);
    }
}

// AS_Online_SendChatSystemMessage
pub(crate) unsafe extern "C" fn as_online_send_chat_system_message(system_message: Ptr) {
    unsafe {
        ffi::online_send_raw_chat_message(ffi::online_instance(), system_message);
    }
}

// AS_Online_Host
pub(crate) unsafe extern "C" fn as_online_host() {
    unsafe {
        ffi::online_start_hosting_multiplayer(ffi::online_instance());
    }
}

// AS_Online_BuildMode

// Overgrowth Online: building a level together: the session in build mode (paused for everyone)
pub(crate) unsafe extern "C" fn as_online_build_mode() -> bool {
    unsafe {
        ffi::online_is_active(ffi::online_instance())
            && ffi::online_time_frozen(ffi::online_instance())
    }
}

// AS_Online_BuildOnLoad

// Overgrowth Online: Build a level (multiplayer_build_menu.as)
pub(crate) unsafe extern "C" fn as_online_build_on_load() {
    unsafe {
        ffi::online_build_on_load(ffi::online_instance());
    }
}

// AS_Online_SavedLevels
pub(crate) unsafe extern "C" fn as_online_saved_levels() -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<string>")),
        );
        let array: Ptr = ffi::c_script_array_create_2(array_type);
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_11)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_saved_levels(dst);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let level: Ptr = view::cursor(begin1);
                    {
                        let copy_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let copy = copy_storage.create(|dst| {
                            ffi::init_basic_string(dst, level);
                        });
                        ffi::c_script_array_insert_last(array, copy);
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        array
    }
}

// AS_Online_IsPlayerCharacter

// Overgrowth Online (host): a player's character up at `pos`, facing `facing`, on its machine
pub(crate) unsafe extern "C" fn as_online_is_player_character(char_id: i32) -> bool {
    unsafe { ffi::online_is_player_character(ffi::online_instance(), char_id) }
}

// AS_Online_PlaceAvatar
pub(crate) unsafe extern "C" fn as_online_place_avatar(char_id: i32, pos: Ptr, facing: Ptr) {
    unsafe {
        ffi::online_place_avatar(ffi::online_instance(), char_id, pos, facing);
    }
}

// AS_Online_SafeSpotNear

// Overgrowth Online: a co-op spawn spot for player `index` near `base` (see Online::SafeSpotNear)
pub(crate) unsafe extern "C" fn as_online_safe_spot_near(
    base: Ptr,
    facing: Ptr,
    index: i32,
) -> view::Components<3> {
    let mut script_result = view::Components::<3>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        ffi::online_safe_spot_near(ffi::online_instance(), base, facing, index).store(output);
        script_result
    }
}

// AS_Online_CampaignEncounterDefeated
pub(crate) unsafe extern "C" fn as_online_campaign_encounter_defeated(
    hotspot: i32,
    goal: i32,
) -> bool {
    unsafe { ffi::online_campaign_encounter_defeated(ffi::online_instance(), hotspot, goal) }
}

// AS_Online_CampaignHumanCount
pub(crate) unsafe extern "C" fn as_online_campaign_human_count() -> i32 {
    unsafe { ffi::online_campaign_human_count(ffi::online_instance()) }
}

// AS_Online_CampaignPartySize
pub(crate) unsafe extern "C" fn as_online_campaign_party_size() -> i32 {
    unsafe { ffi::online_campaign_party_size(ffi::online_instance()) }
}

// AS_Online_CoopRosterSize
pub(crate) unsafe extern "C" fn as_online_coop_roster_size() -> i32 {
    unsafe { ffi::online_coop_roster_size(ffi::online_instance()) }
}

// AS_Online_CampaignIsMainCharacter
pub(crate) unsafe extern "C" fn as_online_campaign_is_main_character(avatar: i32) -> bool {
    unsafe { ffi::online_campaign_character_on_main_team(ffi::online_instance(), avatar) }
}

// AS_Online_CampaignWaitingText
pub(crate) unsafe extern "C" fn as_online_campaign_waiting_text(output: Ptr) -> Ptr {
    unsafe {
        ffi::online_campaign_waiting_text(output, ffi::online_instance());
        output
    }
}

// AS_Online_ChallengeEncounterBegin
pub(crate) unsafe extern "C" fn as_online_challenge_encounter_begin(key_value: Ptr) {
    unsafe {
        ffi::online_challenge_encounter_begin(ffi::online_instance(), key_value);
    }
}

// AS_CaptureEnemyDifficulty
pub(crate) unsafe extern "C" fn as_capture_enemy_difficulty(new_match: bool) {
    unsafe {
        ffi::online_capture_enemy_difficulty(ffi::online_instance(), new_match);
    }
}

// AS_SurvivalDirectorOptions
pub(crate) unsafe extern "C" fn as_survival_director_options(team: i32, credits: Ptr) -> i32 {
    unsafe { ffi::online_survival_director_options(ffi::online_instance(), team, credits) }
}

// AS_EnemyTacticsBoost
pub(crate) unsafe extern "C" fn as_enemy_tactics_boost(id: i32) -> f32 {
    unsafe { ffi::online_enemy_tactics_boost(ffi::online_instance(), id) }
}

// AS_FreezeSurvivalEnemy
pub(crate) unsafe extern "C" fn as_freeze_survival_enemy(id: i32, allow_weapons: bool) {
    unsafe {
        ffi::online_freeze_survival_enemy(ffi::online_instance(), id, allow_weapons);
    }
}

// AS_ProgressionCampaignLoop
pub(crate) unsafe extern "C" fn as_progression_campaign_loop() {
    unsafe {
        ffi::online_begin_challenge_campaign_loop(ffi::online_instance());
    }
}

// ProgressionAvatars
pub(crate) unsafe extern "C" fn progression_avatars(output: Ptr, array: Ptr) -> Ptr {
    unsafe {
        let avatars_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
        let avatars = avatars_storage.create(|dst| {
            ffi::init_vector_9(dst);
        });
        {
            let mut i: u32 = 0i32 as u32;
            while i < ffi::c_script_array_get_size(array) {
                {
                    ffi::vector_push_back_2(avatars, ffi::c_script_array_at(array, i));
                }
                i = i.wrapping_add(1u32);
            }
        }
        ffi::init_vector_10(output, avatars);
        output
    }
}

// AS_ProgressionArenaWin
pub(crate) unsafe extern "C" fn as_progression_arena_win(winners: Ptr, match_value: bool) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
            ffi::friendly_progression_arena_win(
                tmp.create(|dst| {
                    ffi::progression_avatars(dst, winners);
                }),
                match_value,
            );
        }
    }
}

// AS_ProgressionArenaRoundComplete
pub(crate) unsafe extern "C" fn as_progression_arena_round_complete(winners: Ptr, roster: Ptr) {
    unsafe {
        let participants_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
        let participants = participants_storage.create(|dst| {
            ffi::progression_avatars(dst, roster);
        });
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
            ffi::friendly_progression_arena_win_2(
                tmp.create(|dst| {
                    ffi::progression_avatars(dst, winners);
                }),
                false,
                participants,
            );
        }
    }
}

// AS_ProgressionSurvivalClear
pub(crate) unsafe extern "C" fn as_progression_survival_clear(
    battery: i32,
    wave: i32,
    winners: Ptr,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
            ffi::friendly_progression_survival_clear(
                battery,
                wave,
                tmp.create(|dst| {
                    ffi::progression_avatars(dst, winners);
                }),
            );
        }
    }
}

// AS_ProgressionArenaLoadouts
pub(crate) unsafe extern "C" fn as_progression_arena_loadouts() {
    unsafe {
        ffi::session_saves_arena_armed();
        ffi::online_refresh_progression_loadouts(ffi::online_instance(), true);
    }
}

// AS_WornArmorRating
pub(crate) unsafe extern "C" fn as_worn_armor_rating(id: i32) -> f32 {
    unsafe { ffi::online_worn_armor_rating(ffi::online_instance(), id) }
}

// AS_Online_ChallengeEncounterWin
pub(crate) unsafe extern "C" fn as_online_challenge_encounter_win(key_value: Ptr) {
    unsafe {
        ffi::online_challenge_encounter_win(ffi::online_instance(), key_value);
    }
}

// AS_Online_ChallengeEncounterWipe
pub(crate) unsafe extern "C" fn as_online_challenge_encounter_wipe(key_value: Ptr) {
    unsafe {
        ffi::online_challenge_encounter_wipe(ffi::online_instance(), key_value);
    }
}

// AS_Online_ChallengeCompletion
pub(crate) unsafe extern "C" fn as_online_challenge_completion(key_value: Ptr) {
    unsafe {
        ffi::online_challenge_completion(ffi::online_instance(), key_value);
    }
}

// AS_Online_ChallengeReferenceAvatar
pub(crate) unsafe extern "C" fn as_online_challenge_reference_avatar() -> i32 {
    unsafe { ffi::online_challenge_reference_avatar(ffi::online_instance()) }
}

// AS_Online_ChallengePressure
pub(crate) unsafe extern "C" fn as_online_challenge_pressure() -> f32 {
    unsafe { ffi::online_mode_challenge_pressure(ffi::online_instance()) }
}

// AS_Online_GetEnemyDifficultySample
pub(crate) unsafe extern "C" fn as_online_get_enemy_difficulty_sample(
    pressure: Ptr,
    ai_rate: Ptr,
    humans: Ptr,
    actor: i32,
) -> bool {
    unsafe {
        let online: Ptr = ffi::online_instance();
        let sample_storage = std::pin::pin!(Storage::<24>::new(None));
        let sample = sample_storage.create(|dst| {
            (if actor < 0i32 {
                ffi::online_enemy_difficulty(dst, online)
            } else {
                ffi::online_enemy_difficulty_for(dst, online, actor)
            });
        });
        *pressure.cast::<f32>() = *sample.add(SAMPLE_PRESSURE).cast::<f32>();
        *ai_rate.cast::<i32>() = *sample.add(SAMPLE_AI_RATE).cast::<i32>();
        *humans.cast::<i32>() = *sample.add(SAMPLE_HUMANS).cast::<i32>();
        (ffi::online_is_hosting(online) && *sample.add(SAMPLE_AI).cast::<bool>())
            && (*sample.add(SAMPLE_HUMANS).cast::<i32>() > 0i32)
    }
}

// AS_Online_IsDifficultyEnemy
pub(crate) unsafe extern "C" fn as_online_is_difficulty_enemy(id: i32) -> bool {
    unsafe { ffi::online_is_difficulty_enemy(ffi::online_instance(), id) }
}

// AS_Online_FindSafeSpot
pub(crate) unsafe extern "C" fn as_online_find_safe_spot(
    base: Ptr,
    facing: Ptr,
    index: i32,
    spot: Ptr,
) -> bool {
    unsafe { ffi::online_find_safe_spot(ffi::online_instance(), base, facing, index, spot) }
}

// AS_Online_Spectating

// Spectating (Online::CoopSpectateUpdate): whose character we watch while ours
// is down ("" none), and the next player's
pub(crate) unsafe extern "C" fn as_online_spectating(output: Ptr) -> Ptr {
    unsafe {
        ffi::online_spectate_name(output, ffi::online_instance());
        output
    }
}

// AS_Online_SpectateNext
pub(crate) unsafe extern "C" fn as_online_spectate_next() {
    unsafe {
        ffi::online_spectate_next(ffi::online_instance());
    }
}

// AS_Online_SpectatePrevious
pub(crate) unsafe extern "C" fn as_online_spectate_previous() {
    unsafe {
        ffi::online_spectate_previous(ffi::online_instance());
    }
}

// AS_Online_RequestCheckpointRestart
pub(crate) unsafe extern "C" fn as_online_request_checkpoint_restart(avatar: i32) -> bool {
    unsafe { ffi::online_request_coop_checkpoint_restart(ffi::online_instance(), avatar) }
}

// AS_Online_OwnPlayerCharacter
pub(crate) unsafe extern "C" fn as_online_own_player_character(avatar: i32) -> bool {
    unsafe { ffi::online_own_player_character(ffi::online_instance(), avatar) }
}

// AS_Online_AuthoredArmorRegions
pub(crate) unsafe extern "C" fn as_online_authored_armor_regions(avatar: i32) -> i32 {
    unsafe { ffi::online_authored_armor_regions(ffi::online_instance(), avatar) }
}

// AS_Online_RestoreOwnCharacter

// Our own character choice and colours (mp_character, mp_fur, mp_cloth) again
pub(crate) unsafe extern "C" fn as_online_restore_own_character() {
    unsafe {
        ffi::online_restore_own_character(ffi::online_instance());
    }
}

// AS_Online_ObjectFile

// The file an object was made from ("Data/Items/..."): co-op copies of the host's weapons
pub(crate) unsafe extern "C" fn as_online_object_file(output: Ptr, id: i32) -> Ptr {
    unsafe {
        let sg: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        let o: Ptr = if sg != NULL {
            ffi::scene_graph_get_object_from_id(sg, id)
        } else {
            NULL
        };
        (if o != NULL {
            ffi::init_basic_string(output, o.add(OBJECT_OBJ_FILE))
        } else {
            ffi::init_basic_string_3(output)
        });
        output
    }
}

// AS_Online_Connect
pub(crate) unsafe extern "C" fn as_online_connect(ip: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::online_connect_by_ip_address(
                ffi::online_instance(),
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, view::characters(ip).first);
                }),
            );
        }
    }
}

// AS_Online_IsClient
pub(crate) unsafe extern "C" fn as_online_is_client() -> bool {
    unsafe { ffi::online_is_client(ffi::online_instance()) }
}

// AS_Online_SetAvatarCameraAttachedMode
pub(crate) unsafe extern "C" fn as_online_set_avatar_camera_attached_mode(mode: bool) {
    unsafe {
        ffi::online_set_avatar_camera_attached_mode(ffi::online_instance(), mode);
    }
}

// AS_Online_IsAvatarCameraAttached
pub(crate) unsafe extern "C" fn as_online_is_avatar_camera_attached() -> bool {
    unsafe { ffi::online_is_avatar_camera_attached(ffi::online_instance()) }
}

// AS_Online_IsHosting
pub(crate) unsafe extern "C" fn as_online_is_hosting() -> bool {
    unsafe { ffi::online_is_hosting(ffi::online_instance()) }
}

// AS_Online_Close
pub(crate) unsafe extern "C" fn as_online_close() {
    unsafe {
        ffi::online_queue_stop_multiplayer(ffi::online_instance());
    }
}

// AS_Online_IsLobbyFull
pub(crate) unsafe extern "C" fn as_online_is_lobby_full() -> bool {
    unsafe { ffi::online_is_lobby_full(ffi::online_instance()) }
}

// AS_Online_RegisterState
pub(crate) unsafe extern "C" fn as_online_register_state(state: Ptr) -> u32 {
    unsafe { ffi::online_register_mp_state(ffi::online_instance(), state) }
}

// AS_Online_SendStateToPeer
pub(crate) unsafe extern "C" fn as_online_send_state_to_peer(
    state: u32,
    avatar_id: u32,
    data: Ptr,
) {
    unsafe {
        let items_count: i32 = ffi::c_script_array_get_size(data) as i32;
        let array_data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
        let array_data = array_data_storage.create(|dst| {
            ffi::init_vector_11(dst);
        });
        ffi::vector_resize_2(array_data, items_count as u64);
        {
            let mut n: i32 = 0i32;
            while n < items_count {
                {
                    *(view::elements::<4>(array_data).get(n as u64)).cast::<u32>() =
                        *(ffi::c_script_array_at(data, n as u32)).cast::<u32>();
                }
                n = n.wrapping_add(1i32);
            }
        }
        let ctx: Ptr = ffi::get_active_as_context();
        {
            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
            ffi::online_send_8(
                ffi::online_instance(),
                avatar_id,
                state,
                tmp_3.create(|dst| {
                    ffi::init_vector_12(dst, array_data);
                }),
            );
        }
    }
}

// AS_Online_RegisterStateCallback
pub(crate) unsafe extern "C" fn as_online_register_state_callback(state: u32, function: Ptr) {
    unsafe {
        let ctx: Ptr = ffi::get_active_as_context();
        ffi::as_context_register_mp_state_callback(ctx, state, function);
    }
}

// Scripts can save the registered state id for future notifications.
unsafe extern "C" fn script_register_state_callback(state: u32, function: Ptr) -> u32 {
    unsafe {
        as_online_register_state_callback(state, function);
    }
    state
}

// AS_Online_IsValidPlayerName
pub(crate) unsafe extern "C" fn as_online_is_valid_player_name(name: Ptr) -> bool {
    unsafe { ffi::online_utility_is_valid_player_name(name) }
}

// AS_Online_NetFrameworkHasFriendInviteOverlay
pub(crate) unsafe extern "C" fn as_online_net_framework_has_friend_invite_overlay() -> bool {
    unsafe { ffi::online_net_framework_has_friend_invite_overlay(ffi::online_instance()) }
}

// AS_Online_SteamFriendsAvailable

// Overgrowth Online: Join a friend (see SteamworksMatchmaking::FriendGames)
pub(crate) unsafe extern "C" fn as_online_steam_friends_available() -> bool {
    unsafe { ffi::online_steam_friends_available(ffi::online_instance()) }
}

// AS_Online_RequestPublicGames

// Overgrowth Online: the server browser (Online::PublicGames)
pub(crate) unsafe extern "C" fn as_online_request_public_games() {
    unsafe {
        ffi::online_request_public_games(ffi::online_instance());
    }
}

// AS_Online_PublicGames
pub(crate) unsafe extern "C" fn as_online_public_games(output: Ptr) -> Ptr {
    unsafe {
        ffi::online_public_games(output, ffi::online_instance());
        output
    }
}

// AS_Online_GetVersion
pub(crate) unsafe extern "C" fn as_online_get_version(output: Ptr) -> Ptr {
    unsafe {
        ffi::online_utility_get_overgrowth_online_version(output);
        output
    }
}

// AS_Online_JoinPublicGame
pub(crate) unsafe extern "C" fn as_online_join_public_game(lobby: Ptr) -> bool {
    unsafe { ffi::online_join_public_game(ffi::online_instance(), lobby) }
}

// AS_Online_FriendGames
pub(crate) unsafe extern "C" fn as_online_friend_games(output: Ptr) -> Ptr {
    unsafe {
        ffi::online_friend_games(output, ffi::online_instance());
        output
    }
}

// AS_Online_JoinFriend
pub(crate) unsafe extern "C" fn as_online_join_friend(steam_id: Ptr) -> bool {
    unsafe { ffi::online_join_friend(ffi::online_instance(), steam_id) }
}

// AS_Online_ActivateInviteDialog
pub(crate) unsafe extern "C" fn as_online_activate_invite_dialog() {
    unsafe {
        ffi::online_activate_game_overlay_invite_dialog(ffi::online_instance());
    }
}

// AS_Online_AddSyncState
pub(crate) unsafe extern "C" fn as_online_add_sync_state(state: u32, data: Ptr) {
    unsafe {
        // This is the same as bellow, please write helper function instead of copy code
        let items_count: i32 = ffi::c_script_array_get_size(data) as i32;
        let array_data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
        let array_data = array_data_storage.create(|dst| {
            ffi::init_vector_6(dst);
        });
        ffi::vector_resize(array_data, items_count as u64);
        {
            let mut n: i32 = 0i32;
            while n < items_count {
                {
                    *(view::elements::<1>(array_data).get(n as u64)).cast::<i8>() =
                        *(ffi::c_script_array_at(data, n as u32)).cast::<i8>();
                }
                n = n.wrapping_add(1i32);
            }
        }
        ffi::online_add_sync_state(ffi::online_instance(), state, array_data);
    }
}

// AS_Online_SendState
pub(crate) unsafe extern "C" fn as_online_send_state(state: u32, data: Ptr) {
    unsafe {
        let items_count: i32 = ffi::c_script_array_get_size(data) as i32;
        let array_data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
        let array_data = array_data_storage.create(|dst| {
            ffi::init_vector_6(dst);
        });
        ffi::vector_resize(array_data, items_count as u64);
        {
            let mut n: i32 = 0i32;
            while n < items_count {
                {
                    *(view::elements::<1>(array_data).get(n as u64)).cast::<i8>() =
                        *(ffi::c_script_array_at(data, n as u32)).cast::<i8>();
                }
                n = n.wrapping_add(1i32);
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
            ffi::online_send_9(
                ffi::online_instance(),
                state,
                tmp.create(|dst| {
                    ffi::init_vector_13(dst, array_data);
                }),
                false,
            );
        }
    }
}

// AS_Online_HasActiveIncompatibleMods
pub(crate) unsafe extern "C" fn as_online_has_active_incompatible_mods() -> bool {
    unsafe { ffi::online_utility_has_active_incompatible_mods() }
}

// AS_Online_GetActiveIncompatibleModsString
pub(crate) unsafe extern "C" fn as_online_get_active_incompatible_mods_string(output: Ptr) -> Ptr {
    unsafe {
        ffi::online_utility_get_active_incompatible_mods_string(output);
        output
    }
}

// AS_Online_ApiVersion
pub(crate) unsafe extern "C" fn as_online_api_version() -> i32 {
    1i32
}

// AS_Online_GetOwnPlayerID
pub(crate) unsafe extern "C" fn as_online_get_own_player_id() -> i32 {
    unsafe { ffi::online_own_api_player_id(ffi::online_instance()) }
}

// AS_Online_GetHostPlayerID
pub(crate) unsafe extern "C" fn as_online_get_host_player_id() -> i32 {
    unsafe {
        if ffi::online_is_active(ffi::online_instance()) {
            0i32
        } else {
            1i32.wrapping_neg()
        }
    }
}

// AS_Online_GetPlayerIDs
pub(crate) unsafe extern "C" fn as_online_get_player_i_ds() -> Ptr {
    unsafe {
        let engine: Ptr = ffi::as_i_script_context_get_engine(ffi::as_get_active_context());
        let array: Ptr = ffi::c_script_array_create(
            ffi::as_i_script_engine_get_type_info_by_id(
                engine,
                ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<int>")),
            ),
            0i32 as u32,
        );
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_10)));
            let range1: Ptr = tmp.create(|dst| {
                ffi::online_api_player_i_ds(dst, ffi::online_instance());
            });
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
                    let mut id: i32 = *view::cursor(begin1).cast::<i32>();
                    {
                        ffi::c_script_array_insert_last(array, (&raw mut id).cast::<u8>());
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        array
    }
}

// AS_Online_GetPlayerName
pub(crate) unsafe extern "C" fn as_online_get_player_name(output: Ptr, player: i32) -> Ptr {
    unsafe {
        ffi::online_api_player_name(output, ffi::online_instance(), player);
        output
    }
}

// AS_Online_GetPlayerCharacter
pub(crate) unsafe extern "C" fn as_online_get_player_character(player: i32) -> i32 {
    unsafe { ffi::online_api_player_character(ffi::online_instance(), player) }
}

// AS_Online_GetCharacterPlayer
pub(crate) unsafe extern "C" fn as_online_get_character_player(character: i32) -> i32 {
    unsafe { ffi::online_character_api_player(ffi::online_instance(), character) }
}

// AS_Online_ToSharedID
pub(crate) unsafe extern "C" fn as_online_to_shared_id(object_id: i32) -> i32 {
    unsafe {
        let online: Ptr = ffi::online_instance();
        if ffi::online_is_active(online) {
            ffi::online_get_original_id(online, object_id)
        } else {
            object_id
        }
    }
}

// AS_Online_FromSharedID
pub(crate) unsafe extern "C" fn as_online_from_shared_id(shared_id: i32) -> i32 {
    unsafe {
        let online: Ptr = ffi::online_instance();
        if ffi::online_is_active(online) {
            ffi::online_get_object_id(online, shared_id)
        } else {
            shared_id
        }
    }
}

// AS_Online_Send
pub(crate) unsafe extern "C" fn as_online_send(channel: Ptr, text: Ptr) -> bool {
    unsafe { ffi::online_send_script_message(ffi::online_instance(), -1i32, channel, text) }
}

// AS_Online_SendToHost
pub(crate) unsafe extern "C" fn as_online_send_to_host(channel: Ptr, text: Ptr) -> bool {
    unsafe { ffi::online_send_script_message(ffi::online_instance(), 0i32, channel, text) }
}

// AS_Online_SendToPlayer
pub(crate) unsafe extern "C" fn as_online_send_to_player(
    player: i32,
    channel: Ptr,
    text: Ptr,
) -> bool {
    unsafe {
        if player < 0i32 {
            return false;
        }
        ffi::online_send_script_message(ffi::online_instance(), player, channel, text)
    }
}

// AS_Online_Listen
pub(crate) unsafe extern "C" fn as_online_listen(channel: Ptr, function: Ptr) -> bool {
    unsafe {
        let active: Ptr = ffi::as_get_active_context();
        let ctx: Ptr = ffi::get_active_as_context();
        ((active != NULL) && (ctx != NULL)) && ffi::as_context_listen_online(ctx, channel, function)
    }
}

// AS_Online_StopListening
pub(crate) unsafe extern "C" fn as_online_stop_listening(channel: Ptr) {
    unsafe {
        let ctx: Ptr = ffi::get_active_as_context();
        if ctx != NULL {
            ffi::as_context_stop_listening_online(ctx, channel);
        }
    }
}

// AttachOnline
pub(crate) unsafe extern "C" fn attach_online(context: Ptr) {
    unsafe {
        HostCall::Cdecl(
            crate::online::friendly_progression::friendly_progression_enabled as *const (),
        )
        .function(context, c"bool ProgressionEnabled()", None);
        HostCall::Cdecl(crate::economy::durability_multiplier as *const ()).function(
            context,
            c"float ProgressionDurabilityMultiplier(int rank)",
            None,
        );
        HostCall::Cdecl(crate::economy::damage_multiplier as *const ()).function(
            context,
            c"float ProgressionDamageMultiplier(int rank)",
            None,
        );
        HostCall::Cdecl(crate::economy::fall_damage_multiplier as *const ()).function(
            context,
            c"float ProgressionFallDamageMultiplier(int rank)",
            None,
        );
        HostCall::Cdecl(
            crate::online::friendly_progression::friendly_progression_attack_multiplier
                as *const (),
        )
        .function(
            context,
            c"float ProgressionAttackMultiplier(int attacker_id, bool flesh)",
            None,
        );
        HostCall::Cdecl(crate::economy::throw_distance_multiplier as *const ()).function(
            context,
            c"float ProgressionThrowDistance(int rank)",
            None,
        );
        HostCall::Cdecl(crate::economy::throw_speed_multiplier as *const ()).function(
            context,
            c"float ProgressionThrowSpeed(int rank)",
            None,
        );
        HostCall::Cdecl(crate::economy::speed_multiplier as *const ()).function(
            context,
            c"float ProgressionSpeedMultiplier(int rank)",
            None,
        );
        HostCall::Cdecl(crate::economy::stealth_range_multiplier as *const ()).function(
            context,
            c"float ProgressionStealthRange(int rank)",
            None,
        );
        HostCall::Cdecl(crate::gui::progression_ui::progression_ui_layout_arena_score as *const ())
            .function(
                context,
                c"vec2 ProgressionLayoutArenaScore(float, float, float, float)",
                None,
            );
        HostCall::Cdecl(
            crate::gui::progression_ui::progression_ui_layout_arena_announcement as *const (),
        )
        .function(
            context,
            c"vec2 ProgressionLayoutArenaAnnouncement(float, float, float)",
            None,
        );
        HostCall::Cdecl(
            crate::online::friendly_progression::friendly_progression_shop_healing_enabled
                as *const (),
        )
        .function(context, c"bool ProgressionShopHealingEnabled()", None);
        HostCall::Cdecl(
            crate::online::friendly_progression::friendly_progression_shop_open as *const (),
        )
        .function(context, c"bool ProgressionShopOpen()", None);
        HostCall::Cdecl(
            crate::online::friendly_progression::friendly_progression_survival_shop_seconds
                as *const (),
        )
        .function(context, c"int ProgressionSurvivalShopSeconds()", None);
        HostCall::Cdecl(
            crate::online::friendly_progression::friendly_progression_close_survival_upgrades
                as *const (),
        )
        .function(context, c"void ProgressionCloseSurvivalUpgrades()", None);
        HostCall::Cdecl(
            crate::online::friendly_progression::friendly_progression_loop_chosen as *const (),
        )
        .function(context, c"bool ProgressionLoopChosen()", None);
        HostCall::Cdecl(
            crate::online::friendly_progression::friendly_progression_campaign_complete
                as *const (),
        )
        .function(context, c"void ProgressionCampaignComplete()", None);
        HostCall::Cdecl(
            crate::online::friendly_progression::friendly_progression_begin_shop as *const (),
        )
        .function(
            context,
            c"bool ProgressionBeginShop(bool final_level = false)",
            None,
        );
        HostCall::Cdecl(self::as_progression_arena_win as *const ()).function(
            context,
            c"void ProgressionArenaWin(const array<int> &in winners, bool match)",
            None,
        );
        HostCall::Cdecl(self::as_progression_arena_round_complete as *const ()).function(
            context,
            c"void ProgressionArenaRoundComplete(const array<int> &in winners, const array<int> &in roster)",
            None,
        );
        HostCall::Cdecl(self::as_progression_survival_clear as *const ()).function(
            context,
            c"void ProgressionSurvivalClear(int battery, int wave, const array<int> &in winners)",
            None,
        );
        HostCall::Cdecl(
            crate::online::friendly_progression::friendly_progression_report_recovery as *const (),
        )
        .function(context, c"void ProgressionReportRecovery(int victim)", None);
        HostCall::Cdecl(
            crate::online::friendly_progression::friendly_progression_checkpoint as *const (),
        )
        .function(
            context,
            c"void ProgressionCheckpoint(int checkpoint = 0, int source = -1)",
            None,
        );
        HostCall::Cdecl(
            crate::online::friendly_progression::friendly_progression_reset_attempt as *const (),
        )
        .function(context, c"void ProgressionResetAttempt()", None);
        HostCall::Cdecl(crate::online::match_score::match_score_competitive_round as *const ())
            .function(context, c"int CompetitiveRound()", None);
        HostCall::Cdecl(
            crate::online::match_score::match_score_competitive_round_live as *const (),
        )
        .function(context, c"bool CompetitiveRoundLive()", None);
        HostCall::Cdecl(
            crate::online::match_score::match_score_competitive_teams_ready as *const (),
        )
        .function(context, c"bool CompetitiveTeamsReady()", None);
        HostCall::Cdecl(
            crate::online::match_score::match_score_competitive_seat_alive as *const (),
        )
        .function(context, c"bool CompetitiveSeatAlive(int seat)", None);
        HostCall::Cdecl(crate::online::match_score::match_score_confirmed_defeat as *const ())
            .function(context, c"bool CompetitiveAvatarDefeated(int avatar)", None);
        HostCall::Cdecl(crate::online::match_score::match_score_set_ctf_spawn_base as *const ())
            .function(
                context,
                c"void SetCTFSpawnBase(int team, const vec3 &in position, float radius)",
                None,
            );
        HostCall::Cdecl(crate::online::match_score::match_score_end_ctf_defense_round as *const ())
            .function(context, c"void EndCTFDefenseRound(int team)", None);
        HostCall::Cdecl(crate::online::match_score::match_score_ctf_bases_ready as *const ())
            .function(context, c"void CTFBasesReady()", None);
        HostCall::Cdecl(crate::online::match_score::match_score_credit_ctf_capture as *const ())
            .function(
                context,
                c"void CreditCTFCapture(int team, int player_id)",
                None,
            );
        HostCall::Cdecl(crate::online::match_score::match_score_credit_ctf_return as *const ())
            .function(context, c"void CreditCTFReturn(int player_id)", None);
        HostCall::Cdecl(crate::online::match_score::match_score_set_objective as *const ())
            .function(
                context,
                c"void SetScoreboardObjective(const string &in description)",
                None,
            );
        HostCall::Cdecl(crate::online::match_score::match_score_recover as *const ()).function(
            context,
            c"void ReportMatchRecovery(int victim)",
            None,
        );
        HostCall::Cdecl(crate::online::match_score::match_score_markers as *const ()).function(
            context,
            c"string CompetitiveMarkers()",
            None,
        );
        HostCall::Cdecl(crate::online::match_score::match_score_flag_away as *const ()).function(
            context,
            c"void CompetitiveFlagAway(bool)",
            None,
        );
        HostCall::Cdecl(self::report_match_defeat as *const ()).function(
            context,
            c"void ReportMatchDefeat(int victim, int source, const array<int> &in assists, int kind = 0)",
            None,
        );
        HostCall::Cdecl(
            crate::online::friendly_progression::friendly_progression_report_hit as *const (),
        )
        .function(
            context,
            c"void ProgressionReportHit(int victim, int attacker, float damage, bool defeat)",
            None,
        );
        HostCall::Cdecl(self::as_online_connect as *const ()).function(
            context,
            c"void Online_Connect(string ip)",
            None,
        );
        HostCall::Cdecl(self::as_online_host as *const ()).function(
            context,
            c"void Online_Host()",
            None,
        );
        HostCall::Cdecl(self::as_online_build_on_load as *const ()).function(
            context,
            c"void Online_BuildOnLoad()",
            None,
        );
        HostCall::Cdecl(self::as_online_build_mode as *const ()).function(
            context,
            c"bool Online_BuildMode()",
            None,
        );
        HostCall::Cdecl(self::as_online_saved_levels as *const ()).function(
            context,
            c"array<string>@ Online_SavedLevels()",
            None,
        );
        HostCall::Cdecl(self::as_online_safe_spot_near as *const ()).function(
            context,
            c"vec3 Online_SafeSpotNear(const vec3 &in base, const vec3 &in facing, int index)",
            None,
        );
        HostCall::Cdecl(self::as_online_campaign_encounter_defeated as *const ()).function(
            context,
            c"bool Online_CampaignEncounterDefeated(int hotspot, int goal)",
            None,
        );
        HostCall::Cdecl(self::as_online_campaign_human_count as *const ()).function(
            context,
            c"int Online_CampaignHumanCount()",
            None,
        );
        HostCall::Cdecl(self::as_online_campaign_party_size as *const ()).function(
            context,
            c"int Online_CampaignPartySize()",
            None,
        );
        HostCall::Cdecl(self::as_online_coop_roster_size as *const ()).function(
            context,
            c"int Online_CoopRosterSize()",
            None,
        );
        HostCall::Cdecl(self::as_online_campaign_is_main_character as *const ()).function(
            context,
            c"bool Online_CampaignIsMainCharacter(int avatar)",
            None,
        );
        HostCall::Cdecl(self::as_online_campaign_waiting_text as *const ()).function(
            context,
            c"string Online_CampaignWaitingText()",
            None,
        );
        HostCall::Cdecl(self::as_online_challenge_encounter_begin as *const ()).function(
            context,
            c"void Online_ChallengeEncounterBegin(const string &in key)",
            None,
        );
        HostCall::Cdecl(crate::online::session_saves::session_saves_resuming_gameplay as *const ())
            .function(context, c"bool SessionResumingGameplay()", None);
        HostCall::Cdecl(
            crate::online::session_saves::session_saves_set_campaign_transition as *const (),
        )
        .function(
            context,
            c"void SessionSetCampaignTransition(bool pending, const string &in destination)",
            None,
        );
        HostCall::Cdecl(
            crate::online::session_saves::session_saves_campaign_transition as *const (),
        )
        .function(
            context,
            c"bool SessionCampaignTransition(string &out destination)",
            None,
        );
        HostCall::Cdecl(crate::online::session_saves::session_saves_autosave as *const ())
            .function(context, c"void SessionAutosave()", None);
        HostCall::Cdecl(
            crate::online::session_saves::session_saves_finish_survival_run as *const (),
        )
        .function(context, c"void SessionFinishSurvivalRun()", None);
        HostCall::Cdecl(crate::online::session_saves::session_saves_end_survival_run as *const ())
            .function(context, c"bool Online_EndSurvivalRun()", None);
        HostCall::Cdecl(
            crate::online::session_saves::session_saves_retry_survival_run as *const (),
        )
        .function(context, c"bool Online_RetrySurvivalRun()", None);
        HostCall::Cdecl(crate::online::session_saves::session_saves_arena_round as *const ())
            .function(context, c"int SessionArenaRound(int)", None);
        HostCall::Cdecl(crate::online::session_saves::session_saves_arena_points as *const ())
            .function(context, c"int SessionArenaPoints(int,int)", None);
        HostCall::Cdecl(crate::online::session_saves::session_saves_arena_state as *const ())
            .function(context, c"void SessionArenaState(const string &in)", None);
        HostCall::Cdecl(crate::online::session_saves::session_saves_arena_restore as *const ())
            .function(context, c"string SessionArenaRestore()", None);
        HostCall::Cdecl(self::as_capture_enemy_difficulty as *const ()).function(
            context,
            c"void Online_CaptureEnemyDifficulty(bool new_match = false)",
            None,
        );
        HostCall::Cdecl(self::as_survival_director_options as *const ()).function(
            context,
            c"int Online_SurvivalDirectorOptions(int team, int &out credits)",
            None,
        );
        HostCall::Cdecl(crate::director::buy as *const ()).function(
            context,
            c"int Online_BuyEnemyUpgrades(int credits, int options, uint seed)",
            None,
        );
        HostCall::Cdecl(crate::director::cost as *const ()).function(
            context,
            c"int Online_EnemyUpgradeCost(int plan)",
            None,
        );
        HostCall::Cdecl(self::as_enemy_tactics_boost as *const ()).function(
            context,
            c"float Online_EnemyTacticsBoost(int actor)",
            None,
        );
        HostCall::Cdecl(self::as_freeze_survival_enemy as *const ()).function(
            context,
            c"void Online_FreezeSurvivalEnemy(int avatar, bool allow_weapons = true)",
            None,
        );
        HostCall::Cdecl(self::as_prepare_survival_object as *const ()).function(
            context,
            c"int Online_PrepareSurvivalObject(const string &in path, const vec3 &in parking)",
            None,
        );
        HostCall::Cdecl(self::as_deploy_survival_object as *const ()).function(
            context,
            c"bool Online_DeploySurvivalObject(int id, const vec3 &in position)",
            None,
        );
        HostCall::Cdecl(
            crate::online::survival_equipment::survival_equipment_drop_weapons as *const (),
        )
        .function(
            context,
            c"void Online_DropSurvivalWeapons(int character)",
            None,
        );
        HostCall::Cdecl(
            crate::online::survival_equipment::survival_equipment_recall_dropped_weapons
                as *const (),
        )
        .function(context, c"void Online_RecallSurvivalWeapons()", None);
        HostCall::Cdecl(self::as_progression_campaign_loop as *const ()).function(
            context,
            c"void ProgressionCampaignLoop()",
            None,
        );
        HostCall::Cdecl(self::as_progression_arena_loadouts as *const ()).function(
            context,
            c"void ProgressionArenaLoadouts()",
            None,
        );
        HostCall::Cdecl(self::as_worn_armor_rating as *const ()).function(
            context,
            c"float Online_WornArmorRating(int)",
            None,
        );
        HostCall::Cdecl(self::as_online_challenge_encounter_win as *const ()).function(
            context,
            c"void Online_ChallengeEncounterWin(const string &in key)",
            None,
        );
        HostCall::Cdecl(self::as_online_challenge_encounter_wipe as *const ()).function(
            context,
            c"void Online_ChallengeEncounterWipe(const string &in key)",
            None,
        );
        HostCall::Cdecl(self::as_online_challenge_completion as *const ()).function(
            context,
            c"void Online_ChallengeCompletion(const string &in key)",
            None,
        );
        HostCall::Cdecl(self::as_online_challenge_reference_avatar as *const ()).function(
            context,
            c"int Online_ChallengeReferenceAvatar()",
            None,
        );
        HostCall::Cdecl(self::as_online_challenge_pressure as *const ()).function(
            context,
            c"float Online_ChallengePressure()",
            None,
        );
        HostCall::Cdecl(self::as_online_get_enemy_difficulty_sample as *const ()).function(
            context,
            c"bool Online_GetEnemyDifficultySample(float &out pressure, int &out ai_rate, int &out humans, int avatar = -1)",
            None,
        );
        HostCall::Cdecl(self::as_online_is_difficulty_enemy as *const ()).function(
            context,
            c"bool Online_IsDifficultyEnemy(int local_id)",
            None,
        );
        HostCall::Cdecl(self::as_online_find_safe_spot as *const ()).function(
            context,
            c"bool Online_FindSafeSpot(const vec3 &in base, const vec3 &in facing, int index, vec3 &out spot)",
            None,
        );
        HostCall::Cdecl(self::as_online_object_file as *const ()).function(
            context,
            c"string Online_ObjectFile(int id)",
            None,
        );
        HostCall::Cdecl(self::as_online_spectating as *const ()).function(
            context,
            c"string Online_Spectating()",
            None,
        );
        HostCall::Cdecl(self::as_online_spectate_next as *const ()).function(
            context,
            c"void Online_SpectateNext()",
            None,
        );
        HostCall::Cdecl(self::as_online_spectate_previous as *const ()).function(
            context,
            c"void Online_SpectatePrevious()",
            None,
        );
        HostCall::Cdecl(self::as_online_request_checkpoint_restart as *const ()).function(
            context,
            c"bool Online_RequestCheckpointRestart(int avatar = -1)",
            None,
        );
        HostCall::Cdecl(self::as_online_own_player_character as *const ()).function(
            context,
            c"bool Online_OwnPlayerCharacter(int avatar)",
            None,
        );
        HostCall::Cdecl(self::as_online_authored_armor_regions as *const ()).function(
            context,
            c"int Online_AuthoredArmorRegions(int avatar)",
            None,
        );
        HostCall::Cdecl(self::as_online_restore_own_character as *const ()).function(
            context,
            c"void Online_RestoreOwnCharacter()",
            None,
        );
        HostCall::Cdecl(self::as_online_place_avatar as *const ()).function(
            context,
            c"void Online_PlaceAvatar(int char_id, const vec3 &in pos, const vec3 &in facing)",
            None,
        );
        HostCall::Cdecl(self::as_online_is_player_character as *const ()).function(
            context,
            c"bool Online_IsPlayerCharacter(int char_id)",
            None,
        );
        HostCall::Cdecl(self::as_online_announce_object as *const ()).function(
            context,
            c"void Online_AnnounceObject(int id, const string &in path)",
            None,
        );
        HostCall::Cdecl(self::as_online_send_kill_message as *const ()).function(
            context,
            c"void Online_SendKillMessage(uint victim, uint killer)",
            None,
        );
        HostCall::Cdecl(self::as_online_take_over as *const ()).function(
            context,
            c"bool Online_TakeOver(int char_id, float max_seconds)",
            None,
        );
        HostCall::Cdecl(self::as_online_release_take_over as *const ()).function(
            context,
            c"void Online_ReleaseTakeOver(int char_id)",
            None,
        );
        HostCall::Cdecl(self::as_online_send_hit_request as *const ()).function(
            context,
            c"void Online_SendHitRequest(int target_id, const string &in type, const string &in attack_path, vec3 dir, vec3 pos, int attacker_id, float damage_mult, float knockback_mult, float max_range)",
            None,
        );
        HostCall::Cdecl(self::as_online_send_chat_message as *const ()).function(
            context,
            c"void Online_SendChatMessage(string message)",
            None,
        );
        HostCall::Cdecl(self::as_online_send_chat_system_message as *const ()).function(
            context,
            c"void Online_SendChatSystemMessage(string system_message)",
            None,
        );
        HostCall::Cdecl(self::as_online_is_active as *const ()).function(
            context,
            c"bool Online_IsActive()",
            None,
        );
        HostCall::Cdecl(self::as_online_is_client as *const ()).function(
            context,
            c"bool Online_IsClient(void)",
            None,
        );
        HostCall::Cdecl(self::as_online_is_hosting as *const ()).function(
            context,
            c"bool Online_IsHosting(void)",
            None,
        );
        HostCall::Cdecl(self::as_online_set_avatar_camera_attached_mode as *const ()).function(
            context,
            c"void Online_SetAvatarCameraAttachedMode(bool mode)",
            None,
        );
        HostCall::Cdecl(self::as_online_is_avatar_camera_attached as *const ()).function(
            context,
            c"bool Online_IsAvatarCameraAttached()",
            None,
        );
        HostCall::Cdecl(self::as_online_send_state_to_peer as *const ()).function(
            context,
            c"void Online_SendStateToPeer(uint state, uint avatar_id, const array<uint>& data)",
            None,
        );
        HostCall::Cdecl(self::as_online_register_state as *const ()).function(
            context,
            c"uint Online_RegisterState(string state)",
            None,
        );
        HostCall::Cdecl(self::script_register_state_callback as *const ()).function(
            context,
            c"uint Online_RegisterStateCallback(uint state, string callback)",
            None,
        );
        HostCall::Cdecl(self::as_online_send_state as *const ()).function(
            context,
            c"void Online_SendState(uint state, const array<uint8>& data)",
            None,
        );
        HostCall::Cdecl(self::as_online_add_sync_state as *const ()).function(
            context,
            c"void Online_AddSyncState(uint state, const array<uint8>& data)",
            None,
        );
        HostCall::Cdecl(self::as_online_is_valid_player_name as *const ()).function(
            context,
            c"bool Online_IsValidPlayerName(string name)",
            None,
        );
        HostCall::Cdecl(self::as_online_close as *const ()).function(
            context,
            c"void Online_Close()",
            None,
        );
        HostCall::Cdecl(self::as_online_is_lobby_full as *const ()).function(
            context,
            c"bool Online_IsLobbyFull()",
            None,
        );
        HostCall::Cdecl(self::as_online_has_active_incompatible_mods as *const ()).function(
            context,
            c"bool Online_HasActiveIncompatibleMods()",
            None,
        );
        HostCall::Cdecl(self::as_online_get_active_incompatible_mods_string as *const ()).function(
            context,
            c"string Online_GetActiveIncompatibleModsString()",
            None,
        );
        HostCall::Cdecl(self::as_online_net_framework_has_friend_invite_overlay as *const ())
            .function(context, c"bool Online_HasFriendInviteOverlay()", None);
        HostCall::Cdecl(self::as_online_activate_invite_dialog as *const ()).function(
            context,
            c"void Online_ActivateInviteDialog()",
            None,
        );
        HostCall::Cdecl(self::as_online_steam_friends_available as *const ()).function(
            context,
            c"bool Online_SteamFriendsAvailable()",
            None,
        );
        HostCall::Cdecl(self::as_online_friend_games as *const ()).function(
            context,
            c"string Online_FriendGames()",
            None,
        );
        HostCall::Cdecl(self::as_online_join_friend as *const ()).function(
            context,
            c"bool Online_JoinFriend(const string &in steam_id)",
            None,
        );
        HostCall::Cdecl(self::as_online_request_public_games as *const ()).function(
            context,
            c"void Online_RequestPublicGames()",
            None,
        );
        HostCall::Cdecl(self::as_online_public_games as *const ()).function(
            context,
            c"string Online_PublicGames()",
            None,
        );
        HostCall::Cdecl(self::as_online_get_version as *const ()).function(
            context,
            c"string Online_GetVersion()",
            None,
        );
        HostCall::Cdecl(self::as_online_join_public_game as *const ()).function(
            context,
            c"bool Online_JoinPublicGame(const string &in lobby)",
            None,
        );
        // Overgrowth Online: the script API for mods (Docs/Markdown/Overgrowth Online Script API.md)
        HostCall::Cdecl(self::as_online_api_version as *const ()).function(
            context,
            c"int Online_ApiVersion()",
            Some(c"Overgrowth Online: the script API's version (1)"),
        );
        {
            let tmp_128 = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_global_function_2(
                context,
                 c_text(c"int Online_GetOwnPlayerID()"),
                 tmp_128.create(|dst|{
                    crate::scripting::angelscript::callable::global(dst, crate::scripting::angelscript::asfuncs::as_online_get_own_player_id as *const () as Ptr);
                }),
                 AS_CALL_CDECL,
                 c_text(c"Overgrowth Online: this machine's player (the host is 0); -1 without a session")
            );
        }
        {
            let tmp_129 = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_global_function_2(
                context,
                c_text(c"int Online_GetHostPlayerID()"),
                tmp_129.create(|dst| {
                    crate::scripting::angelscript::callable::global(
                        dst,
                        crate::scripting::angelscript::asfuncs::as_online_get_host_player_id
                            as *const () as Ptr,
                    );
                }),
                AS_CALL_CDECL,
                c_text(c"Overgrowth Online: the host's player, 0; -1 without a session"),
            );
        }
        HostCall::Cdecl(self::as_online_get_player_i_ds as *const ()).function(
            context,
            c"array<int>@ Online_GetPlayerIDs()",
            Some(c"Overgrowth Online: everyone in the session, the host first"),
        );
        {
            let tmp_131 = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_global_function_2(
                context,
                c_text(c"string Online_GetPlayerName(int player_id)"),
                tmp_131.create(|dst| {
                    crate::scripting::angelscript::callable::global(
                        dst,
                        self::as_online_get_player_name as *const () as Ptr,
                    );
                }),
                AS_CALL_CDECL,
                c_text(c"Overgrowth Online: a player's name; empty for no such player"),
            );
        }
        {
            let tmp_132 = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_global_function_2(
                context,
                c_text(c"int Online_GetPlayerCharacter(int player_id)"),
                tmp_132.create(|dst| {
                    crate::scripting::angelscript::callable::global(
                        dst,
                        crate::scripting::angelscript::asfuncs::as_online_get_player_character
                            as *const () as Ptr,
                    );
                }),
                AS_CALL_CDECL,
                c_text(c"Overgrowth Online: a player's character on this machine; -1 for none yet"),
            );
        }
        {
            let tmp_133 = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_global_function_2(
                context,
                c_text(c"int Online_GetCharacterPlayer(int character_id)"),
                tmp_133.create(|dst| {
                    crate::scripting::angelscript::callable::global(
                        dst,
                        crate::scripting::angelscript::asfuncs::as_online_get_character_player
                            as *const () as Ptr,
                    );
                }),
                AS_CALL_CDECL,
                c_text(c"Overgrowth Online: the player whose character this is; -1 for an NPC"),
            );
        }
        HostCall::Cdecl(self::as_online_to_shared_id as *const ()).function(
            context,
            c"int Online_ToSharedID(int object_id)",
            Some(c"Overgrowth Online: an object's id as every machine knows it (to send in a message)"),
        );
        HostCall::Cdecl(self::as_online_from_shared_id as *const ()).function(
            context,
            c"int Online_FromSharedID(int shared_id)",
            Some(c"Overgrowth Online: a shared id (from a message) as this machine's object id"),
        );
        HostCall::Cdecl(self::as_online_send as *const ()).function(
            context,
            c"bool Online_Send(const string &in channel, const string &in text)",
            Some(
                c"Overgrowth Online: text to every other player's scripts listening on the channel",
            ),
        );
        HostCall::Cdecl(self::as_online_send_to_host as *const ()).function(
            context,
            c"bool Online_SendToHost(const string &in channel, const string &in text)",
            Some(c"Overgrowth Online: text to the host's scripts listening on the channel"),
        );
        HostCall::Cdecl(self::as_online_send_to_player as *const ()).function(
            context,
            c"bool Online_SendToPlayer(int player_id, const string &in channel, const string &in text)",
            Some(c"Overgrowth Online: text to one player's scripts listening on the channel"),
        );
        HostCall::Cdecl(self::as_online_listen as *const ()).function(
            context,
            c"bool Online_Listen(const string &in channel, const string &in function)",
            Some(c"Overgrowth Online: a channel's messages to this script's \x22void F(int from_player, const string &in text)\x22 (a name is enough)"),
        );
        HostCall::Cdecl(self::as_online_stop_listening as *const ()).function(
            context,
            c"void Online_StopListening(const string &in channel)",
            Some(c"Overgrowth Online: no more of this channel's messages for this script"),
        );
    }
}

// AttachStringConvert
pub(crate) unsafe extern "C" fn attach_string_convert(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::a_satof as *const ()).function(
            context,
            c"float atof(const string &in str)",
            None,
        );
        HostCall::Cdecl(self::a_satoi as *const ()).function(
            context,
            c"int atoi(const string &in str)",
            None,
        );
    }
}

// ASWriteString
pub(crate) unsafe extern "C" fn as_write_string(chunk: Ptr, str_value: Ptr) {
    unsafe {
        ffi::entity_description_add_string(
            chunk.add(SAVED_CHUNK_DESC),
            EDF_SCRIPT_PARAMS,
            str_value,
        );
    }
}

// ASReadString
pub(crate) unsafe extern "C" fn as_read_string(output: Ptr, chunk: Ptr) -> Ptr {
    unsafe {
        let edf: Ptr =
            ffi::entity_description_get_field(chunk.add(SAVED_CHUNK_DESC), EDF_SCRIPT_PARAMS);
        if edf.is_null() {
            {
                crate::logging::Line::new(FATAL, b"as", b"economy_scripts.cpp", 6848)
                    .bytes(b"Failed assert \x22edf\x22")
                    .newline();
            }
        }
        let str_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let str_value = str_value_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        ffi::entity_description_field_read_string(edf, str_value);
        ffi::init_basic_string_4(output, str_value);
        output
    }
}

// AttachUndo
pub(crate) unsafe extern "C" fn attach_undo(context: Ptr) {
    unsafe {
        ffi::as_context_register_object_type(
            context,
            c_text(c"SavedChunk"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        HostCall::ObjectFirst(self::as_write_string as *const ()).method(
            context,
            c"SavedChunk",
            c"void WriteString(const string &in str)",
            None,
        );
        HostCall::ObjectFirst(self::as_read_string as *const ()).method(
            context,
            c"SavedChunk",
            c"string ReadString()",
            None,
        );
    }
}

// ASLog
pub(crate) unsafe extern "C" fn as_log(level: u32, str_value: Ptr) {
    unsafe {
        if ffi::stack_size(ffi::global_active_context_stack()) > (0i32 as u64) {
            let d_storage = std::pin::pin!(Storage::<4112>::new(None));
            let d = d_storage.create(|dst| {
                ffi::as_context_get_call_file(
                    dst,
                    *(ffi::stack_top(ffi::global_active_context_stack())).cast::<Ptr>(),
                );
            });
            if ffi::memcmp(
                ffi::path_get_original_path(d.add(PAIR_FIRST_3)),
                c_text(c"Data/Scripts/"),
                13i32 as u64,
            ) == 0i32
            {
                {
                    crate::logging::Line::new(
                        level,
                        b"us",
                        std::ffi::CStr::from_ptr(
                            ((ffi::path_get_original_path(d.add(PAIR_FIRST_3)))
                                .wrapping_offset(13i32 as isize))
                            .cast(),
                        )
                        .to_bytes(),
                        *d.add(PAIR_SECOND_5).cast::<i32>(),
                    )
                    .text(str_value)
                    .newline();
                }
            } else {
                {
                    crate::logging::Line::new(
                        level,
                        b"us",
                        std::ffi::CStr::from_ptr(
                            (ffi::path_get_original_path(d.add(PAIR_FIRST_3))).cast(),
                        )
                        .to_bytes(),
                        *d.add(PAIR_SECOND_5).cast::<i32>(),
                    )
                    .text(str_value)
                    .newline();
                }
            }
        } else {
            {
                crate::logging::Line::new(level, b"us", b"NO_CONTEXT", 0)
                    .text(str_value)
                    .newline();
            }
        }
    }
}

// AttachLog
pub(crate) unsafe extern "C" fn attach_log(context: Ptr) {
    unsafe {
        ffi::as_context_register_enum(context, c_text(c"LogType"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"LogType"),
            c_text(c"fatal"),
            FATAL as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"LogType"),
            c_text(c"error"),
            ERROR as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"LogType"),
            c_text(c"warning"),
            WARNING as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"LogType"),
            c_text(c"info"),
            INFO as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"LogType"),
            c_text(c"debug"),
            DEBUG as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"LogType"),
            c_text(c"spam"),
            SPAM as i32,
        );
        HostCall::Cdecl(self::as_log as *const ()).function(
            context,
            c"void Log( LogType level, const string &in str )",
            None,
        );
    }
}

// ASGetBuildVersionShort
pub(crate) unsafe extern "C" fn as_get_build_version_short(output: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, ffi::get_build_version());
        output
    }
}

// ASGetBuildVersionFull
pub(crate) unsafe extern "C" fn as_get_build_version_full(output: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_add_5(
                output,
                tmp_2.create(|dst| {
                    ffi::std_add(
                        dst,
                        tmp.create(|dst| {
                            ffi::init_basic_string_2(dst, ffi::get_build_version());
                        }),
                        c_text(c"_"),
                    );
                }),
                tmp_3.create(|dst| {
                    ffi::init_basic_string_2(dst, ffi::get_build_id_string());
                }),
            );
            output
        }
    }
}

// ASGetBuildTimestamp
pub(crate) unsafe extern "C" fn as_get_build_timestamp(output: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, ffi::get_build_timestamp());
        output
    }
}

// AttachInfo
pub(crate) unsafe extern "C" fn attach_info(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::as_get_build_version_short as *const ()).function(
            context,
            c"string GetBuildVersionShort( )",
            None,
        );
        HostCall::Cdecl(self::as_get_build_version_full as *const ()).function(
            context,
            c"string GetBuildVersionFull( )",
            None,
        );
        HostCall::Cdecl(self::as_get_build_timestamp as *const ()).function(
            context,
            c"string GetBuildTimestamp( )",
            None,
        );
    }
}

// JSONValueConstructor
pub(crate) unsafe extern "C" fn json_value_constructor(memory: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_value(placement);
            placement
        };
    }
}

// JSONValueTypeConstructor
pub(crate) unsafe extern "C" fn json_value_type_constructor(memory: Ptr, type_value: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_value_2(placement, *type_value.cast::<u32>());
            placement
        };
    }
}

// JSONValueIntConstructor
pub(crate) unsafe extern "C" fn json_value_int_constructor(memory: Ptr, value: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_value_3(placement, *value.cast::<i32>());
            placement
        };
    }
}

// JSONValueUIntConstructor
pub(crate) unsafe extern "C" fn json_value_u_int_constructor(memory: Ptr, value: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_value_4(placement, *value.cast::<u32>());
            placement
        };
    }
}

// JSONValueInt64Constructor
pub(crate) unsafe extern "C" fn json_value_int64_constructor(memory: Ptr, value: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_value_5(placement, *value.cast::<i64>());
            placement
        };
    }
}

// JSONValueUInt64Constructor
pub(crate) unsafe extern "C" fn json_value_u_int64_constructor(memory: Ptr, value: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_value_6(placement, *value.cast::<u64>());
            placement
        };
    }
}

// JSONValueDoubleConstructor
pub(crate) unsafe extern "C" fn json_value_double_constructor(memory: Ptr, value: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_value_7(placement, *value.cast::<f64>());
            placement
        };
    }
}

// JSONValueStringConstructor
pub(crate) unsafe extern "C" fn json_value_string_constructor(memory: Ptr, value: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_value_8(placement, value);
            placement
        };
    }
}

// JSONValueBoolConstructor
pub(crate) unsafe extern "C" fn json_value_bool_constructor(memory: Ptr, value: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_value_9(placement, *value.cast::<bool>());
            placement
        };
    }
}

// JSONValueValueConstructor
pub(crate) unsafe extern "C" fn json_value_value_constructor(memory: Ptr, value: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_value_10(placement, value);
            placement
        };
    }
}

// JSONValueDestructor
pub(crate) unsafe extern "C" fn json_value_destructor(memory: Ptr) {
    unsafe {
        ffi::value_value(memory);
    }
}

// JSONValueAssign
pub(crate) unsafe extern "C" fn json_value_assign(self_value: Ptr, other: Ptr) -> Ptr {
    unsafe { ffi::value_assign(self_value, other) }
}

// JSONValueConstStringIndex
pub(crate) unsafe extern "C" fn json_value_const_string_index(
    self_value: Ptr,
    key_value: Ptr,
) -> Ptr {
    unsafe { ffi::value_at(self_value, key_value) }
}

// JSONValueConstIntIndex
pub(crate) unsafe extern "C" fn json_value_const_int_index(self_value: Ptr, key_value: Ptr) -> Ptr {
    unsafe { ffi::value_at_2(self_value, *key_value.cast::<i32>()) }
}

// JSONValueRemoveIndex
pub(crate) unsafe extern "C" fn json_value_remove_index(self_value: Ptr, i: u32) -> bool {
    unsafe {
        let temp_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let temp_2 = temp_2_storage.create(|dst| {
            ffi::init_value(dst);
        });
        ffi::value_remove_index(self_value, i, temp_2)
    }
}

// JSONValueRemoveMember
pub(crate) unsafe extern "C" fn json_value_remove_member(self_value: Ptr, key_value: Ptr) -> bool {
    unsafe {
        let temp_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let temp_2 = temp_2_storage.create(|dst| {
            ffi::init_value(dst);
        });
        ffi::value_remove_member(self_value, key_value, temp_2)
    }
}

// JSONValueIsMember
pub(crate) unsafe extern "C" fn json_value_is_member(self_value: Ptr, key_value: Ptr) -> bool {
    unsafe { ffi::value_is_member(self_value, key_value) }
}

// JSONValueGetMembers
pub(crate) unsafe extern "C" fn json_value_get_members(self_value: Ptr) -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<string>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let members_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_11)));
        let members = members_storage.create(|dst| {
            ffi::value_get_member_names(dst, self_value);
        });
        ffi::c_script_array_reserve(array, view::elements::<32>(members).len() as u32);
        {
            let range1: Ptr = members;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let member: Ptr = view::cursor(begin1);
                    {
                        ffi::c_script_array_insert_last(array, member);
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        array
    }
}

// JSONValueTypeName
pub(crate) unsafe extern "C" fn json_value_type_name(output: Ptr, self_value: Ptr) -> Ptr {
    unsafe {
        {
            match ffi::value_type(self_value) as i32 {
                key if key == (NULL_VALUE as i32) => {
                    ffi::init_basic_string_2(output, c_text(c"null"));
                    output
                }
                key if key == (INT_VALUE as i32) => {
                    ffi::init_basic_string_2(output, c_text(c"int"));
                    output
                }
                key if key == (UINT_VALUE as i32) => {
                    ffi::init_basic_string_2(output, c_text(c"uint"));
                    output
                }
                key if key == (REAL_VALUE as i32) => {
                    ffi::init_basic_string_2(output, c_text(c"real"));
                    output
                }
                key if key == (STRING_VALUE as i32) => {
                    ffi::init_basic_string_2(output, c_text(c"string"));
                    output
                }
                key if key == (BOOLEAN_VALUE as i32) => {
                    ffi::init_basic_string_2(output, c_text(c"boolean"));
                    output
                }
                key if key == (ARRAY_VALUE as i32) => {
                    ffi::init_basic_string_2(output, c_text(c"array"));
                    output
                }
                key if key == (OBJECT_VALUE as i32) => {
                    ffi::init_basic_string_2(output, c_text(c"object"));
                    output
                }
                _ => {
                    ffi::init_basic_string_2(output, c_text(c"unknown"));
                    output
                }
            }
        }
    }
}

unsafe extern "C" fn wrapper_root(wrapper: Ptr) -> Ptr {
    wrapper
}
unsafe extern "C" fn texture_valid(asset: Ptr) -> bool {
    unsafe { crate::asset::assetref::valid(asset) }
}
unsafe extern "C" fn texture_clear(asset: Ptr) {
    unsafe { crate::asset::assetref::clear(asset) }
}

// SimpleJSONWrapperConstructor
pub(crate) unsafe extern "C" fn simple_json_wrapper_constructor(memory: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_simple_json_wrapper(placement);
            placement
        };
    }
}

// SimpleJSONWrapperDestructor
pub(crate) unsafe extern "C" fn simple_json_wrapper_destructor(memory: Ptr) {
    unsafe {
        ffi::simple_json_wrapper_simple_json_wrapper(memory);
    }
}

// SimpleJSONWrapperAssign
pub(crate) unsafe extern "C" fn simple_json_wrapper_assign(self_value: Ptr, other: Ptr) -> Ptr {
    unsafe { ffi::simple_json_wrapper_assign(self_value, other) }
}

// AttachJSON
pub(crate) unsafe extern "C" fn attach_json(context: Ptr) {
    unsafe {
        // Register the JSON value type enumeration
        ffi::as_context_register_enum(context, c_text(c"JsonValueType"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"JsonValueType"),
            c_text(c"JSONnullValue"),
            NULL_VALUE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"JsonValueType"),
            c_text(c"JSONintValue"),
            INT_VALUE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"JsonValueType"),
            c_text(c"JSONuintValue"),
            UINT_VALUE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"JsonValueType"),
            c_text(c"JSONrealValue"),
            REAL_VALUE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"JsonValueType"),
            c_text(c"JSONstringValue"),
            STRING_VALUE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"JsonValueType"),
            c_text(c"JSONbooleanValue"),
            BOOLEAN_VALUE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"JsonValueType"),
            c_text(c"JSONarrayValue"),
            ARRAY_VALUE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"JsonValueType"),
            c_text(c"JSONobjectValue"),
            OBJECT_VALUE as i32,
        );
        // Attach the JSON Value
        ffi::as_context_register_object_type(
            context,
            c_text(c"JSONValue"),
            24u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_APP_CLASS_CDAK as i32)) as u32,
        );
        HostCall::ObjectFirst(self::json_value_constructor as *const ()).behaviour(
            context,
            c"JSONValue",
            AS_BEHAVE_CONSTRUCT,
            c"void JSONValue()",
            None,
        );
        HostCall::ObjectFirst(self::json_value_type_constructor as *const ()).behaviour(
            context,
            c"JSONValue",
            AS_BEHAVE_CONSTRUCT,
            c"void JSONValue( JsonValueType &in )",
            None,
        );
        HostCall::ObjectFirst(self::json_value_int_constructor as *const ()).behaviour(
            context,
            c"JSONValue",
            AS_BEHAVE_CONSTRUCT,
            c"void JSONValue( int &in )",
            None,
        );
        HostCall::ObjectFirst(self::json_value_u_int_constructor as *const ()).behaviour(
            context,
            c"JSONValue",
            AS_BEHAVE_CONSTRUCT,
            c"void JSONValue( uint &in)",
            None,
        );
        HostCall::ObjectFirst(self::json_value_int64_constructor as *const ()).behaviour(
            context,
            c"JSONValue",
            AS_BEHAVE_CONSTRUCT,
            c"void JSONValue( int64 &in)",
            None,
        );
        HostCall::ObjectFirst(self::json_value_u_int64_constructor as *const ()).behaviour(
            context,
            c"JSONValue",
            AS_BEHAVE_CONSTRUCT,
            c"void JSONValue( uint64 &in )",
            None,
        );
        HostCall::ObjectFirst(self::json_value_double_constructor as *const ()).behaviour(
            context,
            c"JSONValue",
            AS_BEHAVE_CONSTRUCT,
            c"void JSONValue( double &in )",
            None,
        );
        HostCall::ObjectFirst(self::json_value_string_constructor as *const ()).behaviour(
            context,
            c"JSONValue",
            AS_BEHAVE_CONSTRUCT,
            c"void JSONValue( string &in )",
            None,
        );
        HostCall::ObjectFirst(self::json_value_bool_constructor as *const ()).behaviour(
            context,
            c"JSONValue",
            AS_BEHAVE_CONSTRUCT,
            c"void JSONValue( bool &in )",
            None,
        );
        HostCall::ObjectFirst(self::json_value_value_constructor as *const ()).behaviour(
            context,
            c"JSONValue",
            AS_BEHAVE_CONSTRUCT,
            c"void JSONValue( JSONValue &in )",
            None,
        );
        HostCall::ObjectFirst(self::json_value_destructor as *const ()).behaviour(
            context,
            c"JSONValue",
            AS_BEHAVE_DESTRUCT,
            c"void JSONValue()",
            None,
        );
        HostCall::ObjectFirst(self::json_value_assign as *const ()).method(
            context,
            c"JSONValue",
            c"JSONValue& opAssign(const JSONValue &in other)",
            None,
        );
        HostCall::ObjectFirst(self::json_value_const_string_index as *const ()).method(
            context,
            c"JSONValue",
            c"JSONValue& opIndex( const string &in )",
            None,
        );
        HostCall::ObjectFirst(self::json_value_const_int_index as *const ()).method(
            context,
            c"JSONValue",
            c"JSONValue& opIndex( const int &in )",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::render as *const ()).method(
            context,
            c"JSONValue",
            c"string asString()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::kind as *const ()).method(
            context,
            c"JSONValue",
            c"JsonValueType type()",
            None,
        );
        HostCall::ObjectFirst(self::json_value_type_name as *const ()).method(
            context,
            c"JSONValue",
            c"string typeName()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::as_int as *const ()).method(
            context,
            c"JSONValue",
            c"int asInt()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::as_uint as *const ()).method(
            context,
            c"JSONValue",
            c"uint asUInt()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::as_long as *const ()).method(
            context,
            c"JSONValue",
            c"int64 asInt64()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::as_ulong as *const ()).method(
            context,
            c"JSONValue",
            c"uint64 asUInt64()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::as_float as *const ()).method(
            context,
            c"JSONValue",
            c"float asFloat()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::as_double as *const ()).method(
            context,
            c"JSONValue",
            c"double asDouble()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::as_bool as *const ()).method(
            context,
            c"JSONValue",
            c"bool asBool()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::is_null as *const ()).method(
            context,
            c"JSONValue",
            c"bool isNull()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::is_bool as *const ()).method(
            context,
            c"JSONValue",
            c"bool isBool()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::is_int as *const ()).method(
            context,
            c"JSONValue",
            c"bool isInt()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::is_long as *const ()).method(
            context,
            c"JSONValue",
            c"bool isInt64()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::is_uint as *const ()).method(
            context,
            c"JSONValue",
            c"bool isUInt()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::is_ulong as *const ()).method(
            context,
            c"JSONValue",
            c"bool isUInt64()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::is_integral as *const ()).method(
            context,
            c"JSONValue",
            c"bool isIntegral()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::is_double as *const ()).method(
            context,
            c"JSONValue",
            c"bool isDouble()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::is_numeric as *const ()).method(
            context,
            c"JSONValue",
            c"bool isNumeric()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::is_string as *const ()).method(
            context,
            c"JSONValue",
            c"bool isString()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::is_array as *const ()).method(
            context,
            c"JSONValue",
            c"bool isArray()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::is_object as *const ()).method(
            context,
            c"JSONValue",
            c"bool isObject()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::convertible as *const ()).method(
            context,
            c"JSONValue",
            c"bool isConvertibleTo(JsonValueType type)",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::size as *const ()).method(
            context,
            c"JSONValue",
            c"uint size()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::empty as *const ()).method(
            context,
            c"JSONValue",
            c"bool empty()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::clear as *const ()).method(
            context,
            c"JSONValue",
            c"void clear()",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::script_resize as *const ()).method(
            context,
            c"JSONValue",
            c"void resize(uint64)",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::script_valid as *const ()).method(
            context,
            c"JSONValue",
            c"bool isValidIndex(uint64)",
            None,
        );
        HostCall::Method(crate::json::jsoncpp::api::append as *const ()).method(
            context,
            c"JSONValue",
            c"JSONValue& append(const JSONValue &in)",
            None,
        );
        HostCall::ObjectFirst(self::json_value_remove_member as *const ()).method(
            context,
            c"JSONValue",
            c"bool removeMember( const string &in )",
            None,
        );
        HostCall::ObjectFirst(self::json_value_remove_index as *const ()).method(
            context,
            c"JSONValue",
            c"bool removeIndex( uint  i )",
            None,
        );
        HostCall::ObjectFirst(self::json_value_is_member as *const ()).method(
            context,
            c"JSONValue",
            c"bool isMember(const string &in)",
            None,
        );
        HostCall::ObjectFirst(self::json_value_get_members as *const ()).method(
            context,
            c"JSONValue",
            c"array<string>@ getMemberNames()",
            None,
        );
        // Attach the wrapper
        ffi::as_context_register_object_type(
            context,
            c_text(c"JSON"),
            24u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_APP_CLASS_CDAK as i32)) as u32,
        );
        HostCall::ObjectFirst(self::simple_json_wrapper_constructor as *const ()).behaviour(
            context,
            c"JSON",
            AS_BEHAVE_CONSTRUCT,
            c"void JSON()",
            None,
        );
        HostCall::ObjectFirst(self::simple_json_wrapper_destructor as *const ()).behaviour(
            context,
            c"JSON",
            AS_BEHAVE_DESTRUCT,
            c"void JSON()",
            None,
        );
        HostCall::ObjectFirst(self::simple_json_wrapper_assign as *const ()).method(
            context,
            c"JSON",
            c"JSON& opAssign(const JSON &in other)",
            None,
        );
        HostCall::Method(crate::json::jsonhelper::simple_json_wrapper_parse_string as *const ())
            .method(context, c"JSON", c"bool parseString(string &in)", None);
        HostCall::Method(crate::json::jsonhelper::simple_json_wrapper_parse_file as *const ())
            .method(context, c"JSON", c"bool parseFile(string &in)", None);
        HostCall::Method(crate::json::jsonhelper::simple_json_wrapper_write_string as *const ())
            .method(context, c"JSON", c"string writeString(bool=false)", None);
        HostCall::Method(self::wrapper_root as *const ()).method(
            context,
            c"JSON",
            c"JSONValue& getRoot()",
            None,
        );
    }
}

// AS_GetConfigValueString
pub(crate) unsafe extern "C" fn as_get_config_value_string(output: Ptr, string: Ptr) -> Ptr {
    unsafe {
        if ffi::std_equal(string, c_text(c"overall")) {
            ffi::config_get_settings_preset(output, ffi::global_config());
            output
        } else {
            if ffi::std_equal(string, c_text(c"difficulty_preset")) {
                ffi::config_get_closest_difficulty(output, ffi::global_config());
                output
            } else {
                ffi::string_variant_str(output, ffi::config_at(ffi::global_config(), string));
                output
            }
        }
    }
}

// AS_GetConfigValueOptions
pub(crate) unsafe extern "C" fn as_get_config_value_options(string: Ptr) -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<string>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let values_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_11)));
        let values = values_storage.create(|dst| {
            ffi::init_vector_14(dst);
        });
        if ffi::std_equal(string, c_text(c"overall")) {
            {
                let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_11)));
                ffi::vector_assign(
                    values,
                    tmp.create(|dst| {
                        ffi::config_get_settings_presets(dst, ffi::global_config());
                    }),
                );
            }
        } else {
            if ffi::std_equal(string, c_text(c"difficulty_preset")) {
                {
                    let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_11)));
                    ffi::vector_assign(
                        values,
                        tmp_2.create(|dst| {
                            ffi::config_get_difficulty_presets(dst, ffi::global_config());
                        }),
                    );
                }
            }
        }
        ffi::c_script_array_reserve(array, view::elements::<32>(values).len() as u32);
        let valueit_storage = std::pin::pin!(Storage::<8>::new(None));
        let valueit = valueit_storage.create(|dst| {
            view::set_pointer(dst, view::elements::<32>(values).first);
        });
        while {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(valueit)
                != view::cursor(tmp_4.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(values).last);
                }))
        } {
            {
                ffi::c_script_array_insert_last(array, view::cursor(valueit));
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                tmp_3.create(|dst| {
                    ffi::normal_iterator_next(dst, valueit, 0i32);
                });
            }
        }
        array
    }
}

// AS_GetConfigValueFloat
pub(crate) unsafe extern "C" fn as_get_config_value_float(string: Ptr) -> f32 {
    unsafe {
        let value = ffi::config_at(ffi::global_config(), string);
        parsed::float(crate::text::bytes(string), crate::text::bytes(value))
    }
}

// AS_GetConfigValueBool
pub(crate) unsafe extern "C" fn as_get_config_value_bool(string: Ptr) -> bool {
    unsafe {
        let value = ffi::config_at(ffi::global_config(), string);
        parsed::boolean(crate::text::bytes(string), crate::text::bytes(value))
    }
}

// (anonymous namespace)::ScriptSettingsActor
pub(crate) unsafe extern "C" fn anonymous_namespace_script_settings_actor() -> u32 {
    unsafe {
        let online: Ptr = ffi::online_instance();
        let mut local: i32 = { crate::internal::config::lookup::integer("controller_menu_owner") };
        {
            let menu: Ptr = ffi::player_menu_ui_current();
            if !menu.is_null() {
                local = *menu.add(CONTEXT_LOCAL_INDEX).cast::<i32>();
            } else {
                let engine: Ptr = ffi::engine_instance();
                if ((*engine
                    .add(ENGINE_CURRENT_ENGINE_STATE)
                    .add(ENGINE_STATE_TYPE)
                    .cast::<u32>() as i32)
                    != (K_ENGINE_SCRIPTABLE_UI_STATE as i32))
                    && (*engine.add(ENGINE_CURRENT_MENU_PLAYER).cast::<i32>() >= 0i32)
                {
                    let mapped: i32 = ffi::input_local_player_index_for_input_id(
                        ffi::input_instance(),
                        *engine.add(ENGINE_CURRENT_MENU_PLAYER).cast::<i32>(),
                    );
                    if mapped >= 0i32 {
                        local = mapped;
                    }
                }
            }
        }
        {
            local = crate::math::scalar::maximum::<i32>(
                0i32,
                crate::math::scalar::minimum::<i32>(
                    (crate::math::scalar::maximum::<u32>(
                        1u32,
                        ffi::input_get_num_local_players(ffi::input_instance()),
                    ) as i32)
                        .wrapping_sub(1i32),
                    local,
                ),
            );
        }
        ffi::online_lobby_player_id_for_local_index(online, local as u32)
    }
}

// (anonymous namespace)::CanEditClientSetting
pub(crate) unsafe extern "C" fn anonymous_namespace_can_edit_client_setting(
    key_value: Ptr,
) -> bool {
    unsafe {
        let online: Ptr = ffi::online_instance();
        if ffi::online_is_active(online)
            && settings::policy::match_setting(crate::text::bytes(key_value))
        {
            return ffi::online_is_lobby_host(
                online,
                ffi::anonymous_namespace_script_settings_actor(),
            );
        }
        let menu: Ptr = ffi::player_menu_ui_current();
        if menu.is_null() || !settings::policy::shared(crate::text::bytes(key_value)) {
            return true;
        }
        if ffi::std_equal(key_value, c_text(c"show_difficulty_readout"))
            || ffi::std_equal(key_value, c_text(c"show_stats_readout"))
            || ffi::std_equal(key_value, c_text(c"fps_label"))
        {
            return true;
        }
        ffi::online_is_lobby_leader(
            online,
            ffi::online_lobby_player_id_for_local_index(
                online,
                *menu.add(CONTEXT_LOCAL_INDEX).cast::<i32>() as u32,
            ),
        )
    }
}

// (anonymous namespace)::AS_GetSettingsRevision
pub(crate) unsafe extern "C" fn anonymous_namespace_as_get_settings_revision() -> u32 {
    unsafe {
        // Authoritative lobby snapshots and the native settings panel write config
        // directly. Retained menus must observe those updates without feeding the
        // client's old choices back to the host or rebuilding any render targets.
        static ONCE_PREVIOUS_MATCH_SETTINGS: OnceValue<32> =
            OnceValue::new(Some(ffi::drop_basic_string));
        let previous_match_settings = ONCE_PREVIOUS_MATCH_SETTINGS.get(|dst| {
            ffi::init_basic_string_3(dst);
        });
        let current_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let current = current_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<96>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            let range1: Ptr = tmp_2.create(|dst| {
                {
                    let items = tmp.create(|dst| {
                        {
                            zero_bytes(dst, 96);
                            *dst.add(0).cast::<Ptr>() = c_text(c"game_difficulty");
                            *dst.add(8).cast::<Ptr>() = c_text(c"global_time_scale_mult");
                            *dst.add(16).cast::<Ptr>() = c_text(c"tutorials");
                            *dst.add(24).cast::<Ptr>() = c_text(c"auto_ledge_grab");
                            *dst.add(32).cast::<Ptr>() = c_text(c"campaign_mp_scaling");
                            *dst.add(40).cast::<Ptr>() = c_text(c"campaign_mp_nightmare");
                            *dst.add(48).cast::<Ptr>() = c_text(c"difficulty_scaling");
                            *dst.add(56).cast::<Ptr>() = c_text(c"campaign_ai_scaling");
                            *dst.add(64).cast::<Ptr>() = c_text(c"campaign_ai_scaling_rate");
                            *dst.add(72).cast::<Ptr>() = c_text(c"campaign_armor_scaling");
                            *dst.add(80).cast::<Ptr>() = c_text(c"campaign_weapon_scaling");
                            *dst.add(88).cast::<Ptr>() = c_text(c"armor_localized");
                        };
                    });
                    *dst.cast::<Ptr>() = items;
                    *dst.add(8).cast::<usize>() = 12;
                };
            });
            let mut begin1: Ptr = ffi::initializer_list_begin(range1);
            let end1: Ptr = ffi::initializer_list_end(range1);
            while begin1 != end1 {
                {
                    let key_value: Ptr = *begin1.cast::<Ptr>();
                    {
                        {
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_add_assign(
                                current,
                                tmp_4.create(|dst| {
                                    ffi::string_variant_str(
                                        dst,
                                        ffi::config_at(
                                            ffi::global_config(),
                                            tmp_3.create(|dst| {
                                                ffi::init_basic_string_2(dst, key_value);
                                            }),
                                        ),
                                    );
                                }),
                            );
                        }
                        ffi::basic_string_add_assign_2(current, 10i8);
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 8);
            }
        }
        if ffi::std_different_6(current, previous_match_settings) {
            ffi::basic_string_assign(previous_match_settings, current);
            settings::policy::changed(b"campaign_mp_scaling");
        }
        settings::policy::revision()
    }
}

// AS_SetConfigValueString
pub(crate) unsafe extern "C" fn as_set_config_value_string(key_value: Ptr, value: Ptr) {
    unsafe {
        if ffi::online_is_active(ffi::online_instance())
            && settings::policy::match_setting(crate::text::bytes(key_value))
        {
            settings::change(key_value, value);
            return;
        }
        if !ffi::anonymous_namespace_can_edit_client_setting(key_value) {
            return;
        }
        if ffi::std_equal(key_value, c_text(c"overall")) {
            let before_storage = std::pin::pin!(Storage::<168>::new(Some(ffi::drop_config)));
            let before = before_storage.create(|dst| {
                ffi::init_config(dst, ffi::global_config());
            });
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::config_set_settings_to_preset(
                    ffi::global_config(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, value);
                    }),
                );
            }
            if ffi::config_different(ffi::global_config(), before) {
                settings::policy::changed(crate::text::bytes(key_value));
                settings::policy::take_graphics();
                ffi::config_reload_static_settings(ffi::global_config());
                ffi::config_reload_dynamic_settings(ffi::global_config());
            }
        } else {
            if ffi::std_equal(key_value, c_text(c"difficulty_preset")) {
                let before_2_storage = std::pin::pin!(Storage::<168>::new(Some(ffi::drop_config)));
                let before_2 = before_2_storage.create(|dst| {
                    ffi::init_config(dst, ffi::global_config());
                });
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::config_set_difficulty_preset(
                        ffi::global_config(),
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, value);
                        }),
                    );
                }
                if ffi::config_different(ffi::global_config(), before_2) {
                    settings::policy::changed(crate::text::bytes(key_value));
                    ffi::config_reload_dynamic_settings(ffi::global_config());
                }
            } else {
                settings::change(key_value, value);
            }
        }
    }
}

// AS_SetConfigValueBool
pub(crate) unsafe extern "C" fn as_set_config_value_bool(key_value: Ptr, value: bool) {
    unsafe {
        settings::number(key_value, if value { "1" } else { "0" });
    }
}

// AS_SetConfigValueInt
pub(crate) unsafe extern "C" fn as_set_config_value_int(key_value: Ptr, value: i32) {
    unsafe {
        settings::number(key_value, &value.to_string());
    }
}

// AS_GetConfigValueInt
pub(crate) unsafe extern "C" fn as_get_config_value_int(string: Ptr) -> i32 {
    unsafe { ffi::string_variant_to_number_2(ffi::config_at(ffi::global_config(), string)) }
}

// AS_SetConfigValueFloat
pub(crate) unsafe extern "C" fn as_set_config_value_float(key_value: Ptr, value: f32) {
    unsafe {
        settings::number(
            key_value,
            &crate::internal::config::variant::number::display(value),
        );
    }
}

// AS_GetMonitorCount
pub(crate) unsafe extern "C" fn as_get_monitor_count() -> i32 {
    ffi::sdl_get_num_video_displays()
}

// AS_RayTracingSupport

// Overgrowth Online (RT): what the ray tracing can use on this PC, for the settings menu:
// 1 the Vulkan renderer runs, 2 its GPU ray traces, 4 NVIDIA NRD is there, 8 DLSS Ray
// Reconstruction is, 16 reflections and 32 GI are supported
pub(crate) unsafe extern "C" fn as_ray_tracing_support() -> i32 {
    unsafe {
        let mut support: i32 = 0i32;
        if ffi::use_vulkan() {
            support = support | 1i32;
            support = support | (if ffi::vk_rt_available() { 2i32 } else { 0i32 });
            support = support
                | (if ffi::vk_rt_nrd_available() {
                    4i32
                } else {
                    0i32
                });
            support = support
                | (if ffi::vk_ngx_rr_available() {
                    8i32
                } else {
                    0i32
                });
            support = support
                | (if ffi::vk_rt_draws_can_trace() {
                    16i32
                } else {
                    0i32
                });
            support = support
                | (if ffi::vk_rt_gi_supported() {
                    32i32
                } else {
                    0i32
                });
        }
        support
    }
}

// AS_GetPossibleResolutions
pub(crate) unsafe extern "C" fn as_get_possible_resolutions() -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<vec2>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let resolutions_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_13)));
        let resolutions = resolutions_storage.create(|dst| {
            ffi::config_get_possible_resolutions(dst, ffi::global_config());
        });
        ffi::c_script_array_reserve(array, view::elements::<8>(resolutions).len() as u32);
        {
            let range1: Ptr = resolutions;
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
                    let resolution: Ptr = view::cursor(begin1);
                    {
                        let cur_res_storage = std::pin::pin!(Storage::<8>::new(None));
                        let cur_res = cur_res_storage.create(|dst| {
                            (view::Components::<2>([
                                *resolution.add(RESOLUTION_W).cast::<i32>() as f32,
                                *resolution.add(RESOLUTION_H).cast::<i32>() as f32,
                            ]))
                            .store(dst);
                        });
                        ffi::c_script_array_insert_last(array, cur_res);
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        array
    }
}

// AS_ReloadStaticValues
pub(crate) unsafe extern "C" fn as_reload_static_values() {
    unsafe {
        if settings::policy::take_graphics() {
            ffi::config_reload_static_settings(ffi::global_config());
        }
    }
}

// ASGetAvailableBindingCategories
pub(crate) unsafe extern "C" fn as_get_available_binding_categories() -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<string>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let descs_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_11)));
        let descs = descs_storage.create(|dst| {
            ffi::input_get_available_binding_categories(dst, ffi::input_instance());
        });
        ffi::c_script_array_reserve(array, view::elements::<32>(descs).len() as u32);
        let descit_storage = std::pin::pin!(Storage::<8>::new(None));
        let descit = descit_storage.create(|dst| {
            view::set_pointer(dst, view::elements::<32>(descs).first);
        });
        while {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(descit)
                != view::cursor(tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(descs).last);
                }))
        } {
            {
                ffi::c_script_array_insert_last(array, view::cursor(descit));
            }
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                tmp.create(|dst| {
                    ffi::normal_iterator_next(dst, descit, 0i32);
                });
            }
        }
        array
    }
}

// ASGetAvailableBindings
pub(crate) unsafe extern "C" fn as_get_available_bindings(category: Ptr) -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<string>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let descs_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_11)));
        let descs = descs_storage.create(|dst| {
            ffi::input_get_available_bindings(dst, ffi::input_instance(), category);
        });
        ffi::c_script_array_reserve(array, view::elements::<32>(descs).len() as u32);
        let descit_storage = std::pin::pin!(Storage::<8>::new(None));
        let descit = descit_storage.create(|dst| {
            view::set_pointer(dst, view::elements::<32>(descs).first);
        });
        while {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(descit)
                != view::cursor(tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(descs).last);
                }))
        } {
            {
                ffi::c_script_array_insert_last(array, view::cursor(descit));
            }
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                tmp.create(|dst| {
                    ffi::normal_iterator_next(dst, descit, 0i32);
                });
            }
        }
        array
    }
}

// ASGetBindingValue
pub(crate) unsafe extern "C" fn as_get_binding_value(
    output: Ptr,
    binding_category: Ptr,
    binding: Ptr,
) -> Ptr {
    unsafe {
        ffi::input_get_binding_value(output, ffi::input_instance(), binding_category, binding);
        output
    }
}

// ASSetBindingValue
pub(crate) unsafe extern "C" fn as_set_binding_value(
    binding_category: Ptr,
    binding: Ptr,
    value: Ptr,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::input_set_binding_value(
                ffi::input_instance(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, binding_category);
                }),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, binding);
                }),
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, value);
                }),
            );
        }
    }
}

// ASSetKeyboardBindingValue
pub(crate) unsafe extern "C" fn as_set_keyboard_binding_value(
    binding_category: Ptr,
    binding: Ptr,
    scancode: u32,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::input_set_keyboard_binding_value(
                ffi::input_instance(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, binding_category);
                }),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, binding);
                }),
                scancode,
            );
        }
    }
}

// ASSetMouseBindingValue
pub(crate) unsafe extern "C" fn as_set_mouse_binding_value(
    binding_category: Ptr,
    binding: Ptr,
    button: u32,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::input_set_mouse_binding_value(
                ffi::input_instance(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, binding_category);
                }),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, binding);
                }),
                button,
            );
        }
    }
}

// ASSetMouseBindingValueString
pub(crate) unsafe extern "C" fn as_set_mouse_binding_value_string(
    binding_category: Ptr,
    binding: Ptr,
    text: Ptr,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::input_set_mouse_binding_value_2(
                ffi::input_instance(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, binding_category);
                }),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, binding);
                }),
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, text);
                }),
            );
        }
    }
}

// ASSetControllerBindingValue
pub(crate) unsafe extern "C" fn as_set_controller_binding_value(
    binding_category: Ptr,
    binding: Ptr,
    input: u32,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::input_set_controller_binding_value(
                ffi::input_instance(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, binding_category);
                }),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, binding);
                }),
                input,
            );
        }
    }
}

// ASSaveConfig
pub(crate) unsafe extern "C" fn as_save_config() {
    unsafe {
        let config_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let config_path = config_path_storage.create(|dst| {
            ffi::get_config_path(dst);
        });
        if ffi::config_has_changed_since_last_save(ffi::global_config()) {
            {
                crate::logging::Line::new(INFO, b"as", b"economy_scripts.cpp", 7468)
                    .bytes(b"Saving config at request from angel script")
                    .newline();
            }
            ffi::config_save(ffi::global_config(), config_path);
        }
    }
}

// ASConfigHasKey
pub(crate) unsafe extern "C" fn as_config_has_key(key_value: Ptr) -> bool {
    unsafe { ffi::config_has_key(ffi::global_config(), key_value) }
}

// ASResetBinding
pub(crate) unsafe extern "C" fn as_reset_binding(category: Ptr, binding: Ptr) {
    unsafe {
        let config_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let config_value = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            config_value_storage.create(|dst| {
                ffi::std_add(
                    dst,
                    tmp_2.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp.create(|dst| {
                                ffi::std_add_4(dst, category, c_text(c"["));
                            }),
                            binding,
                        );
                    }),
                    c_text(c"]"),
                );
            })
        };
        if ffi::memcmp(
            view::characters(category).first,
            c_text(c"gamepad_"),
            ffi::strlen(c_text(c"gamepad_")),
        ) == 0i32
        {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::config_remove_config(
                    ffi::global_config(),
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, config_value);
                    }),
                );
            }
        } else {
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::string_variant_assign(
                    ffi::config_get_ref(
                        ffi::global_config(),
                        tmp_4.create(|dst| {
                            ffi::init_basic_string(dst, config_value);
                        }),
                    ),
                    ffi::config_get_ref(
                        ffi::global_default_config(),
                        tmp_5.create(|dst| {
                            ffi::init_basic_string(dst, config_value);
                        }),
                    ),
                );
            }
        }
        ffi::input_set_from_config(ffi::input_instance(), ffi::global_config());
        settings::policy::changed(crate::text::bytes(config_value));
    }
}

// AttachConfig
pub(crate) unsafe extern "C" fn attach_config(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::anonymous_namespace_as_get_settings_revision as *const ()).function(
            context,
            c"uint GetSettingsRevision()",
            None,
        );
        HostCall::Cdecl(self::as_get_config_value_string as *const ()).function(
            context,
            c"string GetConfigValueString(string index)",
            None,
        );
        HostCall::Cdecl(self::as_get_config_value_options as *const ()).function(
            context,
            c"array<string>@ GetConfigValueOptions(string index)",
            None,
        );
        HostCall::Cdecl(self::as_get_config_value_float as *const ()).function(
            context,
            c"float GetConfigValueFloat(const string &in index)",
            None,
        );
        HostCall::Cdecl(self::as_set_config_value_float as *const ()).function(
            context,
            c"void SetConfigValueFloat(string key, float value)",
            None,
        );
        HostCall::Cdecl(self::as_get_config_value_bool as *const ()).function(
            context,
            c"bool GetConfigValueBool(const string &in index)",
            None,
        );
        HostCall::Cdecl(self::as_set_config_value_string as *const ()).function(
            context,
            c"void SetConfigValueString(string key, string value)",
            None,
        );
        HostCall::Cdecl(self::as_set_config_value_bool as *const ()).function(
            context,
            c"void SetConfigValueBool(string key, bool value)",
            None,
        );
        HostCall::Cdecl(self::as_set_config_value_int as *const ()).function(
            context,
            c"void SetConfigValueInt(string key, int value)",
            None,
        );
        HostCall::Cdecl(self::as_get_config_value_int as *const ()).function(
            context,
            c"int GetConfigValueInt(string key)",
            None,
        );
        HostCall::Cdecl(self::as_get_monitor_count as *const ()).function(
            context,
            c"int GetMonitorCount()",
            None,
        );
        HostCall::Cdecl(self::as_ray_tracing_support as *const ()).function(
            context,
            c"int RayTracingSupport()",
            None,
        );
        HostCall::Cdecl(self::as_get_possible_resolutions as *const ()).function(
            context,
            c"array<vec2>@ GetPossibleResolutions()",
            None,
        );
        HostCall::Cdecl(self::as_reload_static_values as *const ()).function(
            context,
            c"void ReloadStaticValues()",
            None,
        );
        HostCall::Cdecl(self::as_get_available_binding_categories as *const ()).function(
            context,
            c"array<string>@ GetAvailableBindingCategories()",
            None,
        );
        HostCall::Cdecl(self::as_get_available_bindings as *const ()).function(
            context,
            c"array<string>@ GetAvailableBindings(const string& in)",
            None,
        );
        HostCall::Cdecl(self::as_get_binding_value as *const ()).function(
            context,
            c"string GetBindingValue(string binding_category, string binding)",
            None,
        );
        HostCall::Cdecl(self::as_set_binding_value as *const ()).function(
            context,
            c"void SetBindingValue(string binding_category, string binding, string value)",
            None,
        );
        HostCall::Cdecl(self::as_set_keyboard_binding_value as *const ()).function(
            context,
            c"void SetKeyboardBindingValue(string binding_category, string binding, uint32 scancode)",
            None,
        );
        HostCall::Cdecl(self::as_set_mouse_binding_value as *const ()).function(
            context,
            c"void SetMouseBindingValue(string binding_category, string binding, uint32 button)",
            None,
        );
        HostCall::Cdecl(self::as_set_mouse_binding_value_string as *const ()).function(
            context,
            c"void SetMouseBindingValue(string binding_category, string binding, string text)",
            None,
        );
        HostCall::Cdecl(self::as_set_controller_binding_value as *const ()).function(
            context,
            c"void SetControllerBindingValue(string binding_category, string binding, uint32 input)",
            None,
        );
        HostCall::Cdecl(self::as_save_config as *const ()).function(
            context,
            c"void SaveConfig()",
            None,
        );
        HostCall::Cdecl(self::as_config_has_key as *const ()).function(
            context,
            c"bool ConfigHasKey(string key)",
            None,
        );
        HostCall::Cdecl(self::as_reset_binding as *const ()).function(
            context,
            c"void ResetBinding(string binding_category, string binding)",
            None,
        );
    }
}

// AS_ToUpper
pub(crate) unsafe extern "C" fn as_to_upper(output: Ptr, in_value: Ptr) -> Ptr {
    unsafe {
        let len: u64 = ((view::characters(in_value).len().wrapping_add(1i32 as u64))
            .wrapping_add(view::characters(in_value).len().wrapping_div(10i32 as u64)))
        .wrapping_add(10i32 as u64);
        let mut output_2_memory = vec![0u32; (len as usize).div_ceil(4)];
        let output_2: Ptr = output_2_memory.as_mut_ptr().cast();
        ffi::utf8_to_upper(output_2, len, view::characters(in_value).first);
        ffi::init_basic_string_2(output, output_2);
        output
    }
}

// AS_GetLengthInBytesForNCodepoints
pub(crate) unsafe extern "C" fn as_get_length_in_bytes_for_n_codepoints(
    utf8in: Ptr,
    codepoint_index: u32,
) -> u32 {
    unsafe { ffi::get_length_in_bytes_for_n_codepoints(utf8in, codepoint_index) }
}

// AS_GetCodepointCount
pub(crate) unsafe extern "C" fn as_get_codepoint_count(utf8in: Ptr) -> u32 {
    unsafe { ffi::get_codepoint_count(utf8in) }
}

// AttachStringUtil
pub(crate) unsafe extern "C" fn attach_string_util(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::as_to_upper as *const ()).function(
            context,
            c"string ToUpper(string &in)",
            None,
        );
        HostCall::Cdecl(self::as_get_length_in_bytes_for_n_codepoints as *const ()).function(
            context,
            c"uint GetLengthInBytesForNCodepoints( const string& in, uint codepoint_index )",
            None,
        );
        HostCall::Cdecl(self::as_get_codepoint_count as *const ()).function(
            context,
            c"uint GetCodepointCount( const string& in )",
            None,
        );
    }
}

// AS_DirectoryExists
pub(crate) unsafe extern "C" fn as_directory_exists(in_value: Ptr) -> bool {
    unsafe {
        let out_value_storage = std::pin::pin!(Storage::<2048>::new(None));
        let out_value = out_value_storage.zeroed();
        (0i32
            == ffi::find_file_path_4(
                view::characters(in_value).first,
                out_value,
                2048i32,
                (((K_MOD_PATHS as i32) | (K_DATA_PATHS as i32)) | (K_WRITE_DIR as i32))
                    | (K_MOD_WRITE_DIRS as i32),
                false,
            ))
            && !ffi::is_file(out_value)
    }
}

// AS_FileExists
pub(crate) unsafe extern "C" fn as_file_exists(in_value: Ptr) -> bool {
    unsafe {
        let out_value_storage = std::pin::pin!(Storage::<2048>::new(None));
        let out_value = out_value_storage.zeroed();
        (0i32
            == ffi::find_file_path_4(
                view::characters(in_value).first,
                out_value,
                2048i32,
                (((K_MOD_PATHS as i32) | (K_DATA_PATHS as i32)) | (K_WRITE_DIR as i32))
                    | (K_MOD_WRITE_DIRS as i32),
                false,
            ))
            && ffi::is_file(out_value)
    }
}

// AttachIO
pub(crate) unsafe extern "C" fn attach_io(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::as_directory_exists as *const ()).function(
            context,
            c"bool DirectoryExists(string& in)",
            None,
        );
        HostCall::Cdecl(self::as_file_exists as *const ()).function(
            context,
            c"bool FileExists(string& in)",
            None,
        );
    }
}

// AttachDebug
pub(crate) unsafe extern "C" fn attach_debug(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::as_print_callstack as *const ()).function(
            context,
            c"void PrintCallstack()",
            None,
        );
    }
}

// ASParameterConstructor
pub(crate) unsafe extern "C" fn as_parameter_constructor(m: Ptr) {
    unsafe {
        {
            let placement = m;
            ffi::init_parameter(placement);
            placement
        };
    }
}

// ASParameterCopyConstructor
pub(crate) unsafe extern "C" fn as_parameter_copy_constructor(other: Ptr, m: Ptr) {
    unsafe {
        {
            let placement = m;
            ffi::init_parameter_2(placement, other);
            placement
        };
    }
}

// ASParameterDestructor
pub(crate) unsafe extern "C" fn as_parameter_destructor(m: Ptr) {
    unsafe {
        ffi::parameter_parameter(m);
    }
}

// ASParameterOpAssign
pub(crate) unsafe extern "C" fn as_parameter_op_assign(self_value: Ptr, other: Ptr) -> Ptr {
    unsafe {
        ffi::parameter_assign(self_value, other);
        self_value
    }
}

// ParameterConstStringIndex
pub(crate) unsafe extern "C" fn parameter_const_string_index(
    output: Ptr,
    self_value: Ptr,
    key_value: Ptr,
) -> Ptr {
    unsafe {
        if ffi::strmtch(
            ffi::fixed_string_as_const_char(self_value.add(PARAMETER_TYPE)),
            c_text(c"table"),
        ) {
            {
                let range2: Ptr = self_value.add(PARAMETER_PARAMETERS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<208>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<208>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let parameter: Ptr = view::cursor(begin2);
                        {
                            if ffi::strmtch(
                                ffi::fixed_string_as_const_char_2(parameter.add(PARAMETER_NAME)),
                                view::characters(key_value).first,
                            ) {
                                ffi::init_parameter_2(output, parameter);
                                return output;
                            }
                        }
                    }
                    view::advance_cursor(begin2, 208);
                }
            }
        }
        ffi::init_parameter(output);
        output
    }
}

// ParameterConstIntIndex
pub(crate) unsafe extern "C" fn parameter_const_int_index(
    output: Ptr,
    self_value: Ptr,
    key_value: Ptr,
) -> Ptr {
    unsafe {
        if (*key_value.cast::<i32>() >= 0i32)
            && (*key_value.cast::<i32>()
                < (view::elements::<208>(self_value.add(PARAMETER_PARAMETERS)).len() as i32))
        {
            ffi::init_parameter_2(
                output,
                view::elements::<208>(self_value.add(PARAMETER_PARAMETERS))
                    .get(*key_value.cast::<i32>() as u64),
            );
            return output;
        }
        ffi::init_parameter(output);
        output
    }
}

// ASParameterIsEmpty
pub(crate) unsafe extern "C" fn as_parameter_is_empty(self_value: Ptr) -> bool {
    unsafe {
        ffi::strmtch(
            ffi::fixed_string_as_const_char(self_value.add(PARAMETER_TYPE)),
            c_text(c"empty"),
        )
    }
}

// ASParameterIsString
pub(crate) unsafe extern "C" fn as_parameter_is_string(self_value: Ptr) -> bool {
    unsafe {
        ffi::strmtch(
            ffi::fixed_string_as_const_char(self_value.add(PARAMETER_TYPE)),
            c_text(c"string"),
        )
    }
}

// ASParameterIsArray
pub(crate) unsafe extern "C" fn as_parameter_is_array(self_value: Ptr) -> bool {
    unsafe {
        ffi::strmtch(
            ffi::fixed_string_as_const_char(self_value.add(PARAMETER_TYPE)),
            c_text(c"array"),
        )
    }
}

// ASParameterIsTable
pub(crate) unsafe extern "C" fn as_parameter_is_table(self_value: Ptr) -> bool {
    unsafe {
        ffi::strmtch(
            ffi::fixed_string_as_const_char(self_value.add(PARAMETER_TYPE)),
            c_text(c"table"),
        )
    }
}

// ASParameterSize
pub(crate) unsafe extern "C" fn as_parameter_size(self_value: Ptr) -> u32 {
    unsafe { view::elements::<208>(self_value.add(PARAMETER_PARAMETERS)).len() as u32 }
}

// ASParameterAsString
pub(crate) unsafe extern "C" fn as_parameter_as_string(output: Ptr, self_value: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::fixed_string_as_const_char_3(self_value.add(PARAMETER_VALUE)),
        );
        output
    }
}

// ASParameterGetName
pub(crate) unsafe extern "C" fn as_parameter_get_name(output: Ptr, self_value: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::fixed_string_as_const_char_2(self_value.add(PARAMETER_NAME)),
        );
        output
    }
}

// ASParameterContains
pub(crate) unsafe extern "C" fn as_parameter_contains(self_value: Ptr, val: Ptr) -> bool {
    unsafe {
        {
            let range1: Ptr = self_value.add(PARAMETER_PARAMETERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<208>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<208>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let parameter: Ptr = view::cursor(begin1);
                    {
                        if ffi::strmtch(
                            ffi::fixed_string_as_const_char_3(parameter.add(PARAMETER_VALUE)),
                            view::characters(val).first,
                        ) {
                            return true;
                        }
                    }
                }
                view::advance_cursor(begin1, 208);
            }
        }
        false
    }
}

// ASParameterContainsName
pub(crate) unsafe extern "C" fn as_parameter_contains_name(self_value: Ptr, val: Ptr) -> bool {
    unsafe {
        {
            let range1: Ptr = self_value.add(PARAMETER_PARAMETERS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<208>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<208>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let parameter: Ptr = view::cursor(begin1);
                    {
                        if ffi::strmtch(
                            ffi::fixed_string_as_const_char_2(parameter.add(PARAMETER_NAME)),
                            view::characters(val).first,
                        ) {
                            return true;
                        }
                    }
                }
                view::advance_cursor(begin1, 208);
            }
        }
        false
    }
}

// ASLevelDetailsConstruct
pub(crate) unsafe extern "C" fn as_level_details_construct(obj: Ptr) {
    unsafe {
        *obj.add(AS_LEVEL_DETAILS_NAME).cast::<i8>() = 0i8;
    }
}

// ASLevelDetailsGetName
pub(crate) unsafe extern "C" fn as_level_details_get_name(output: Ptr, obj: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, obj.add(AS_LEVEL_DETAILS_NAME));
        output
    }
}

// AttachLevelDetails
pub(crate) unsafe extern "C" fn attach_level_details(context: Ptr) {
    unsafe {
        ffi::as_context_register_object_type(
            context,
            c_text(c"LevelDetails"),
            128u64 as i32,
            (((AS_OBJ_VALUE as i32) | (AS_OBJ_POD as i32)) | (AS_OBJ_APP_CLASS_C as i32)) as u32,
        );
        HostCall::ObjectLast(self::as_level_details_construct as *const ()).behaviour(
            context,
            c"LevelDetails",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectFirst(self::as_level_details_get_name as *const ()).method(
            context,
            c"LevelDetails",
            c"string GetName()",
            None,
        );
        ffi::as_context_docs_close_brace(context);
    }
}

// ASModIDConstructor
pub(crate) unsafe extern "C" fn as_mod_id_constructor(memory: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_mod_id(placement);
            placement
        };
    }
}

// ASModIDDestructor
pub(crate) unsafe extern "C" fn as_mod_id_destructor(_: Ptr) {}

// ASModIDValid
pub(crate) unsafe extern "C" fn as_mod_id_valid(memory: Ptr) -> bool {
    unsafe { memory.cast::<i32>().read() != -1 }
}

// ASMenuItemConstructor
pub(crate) unsafe extern "C" fn as_menu_item_constructor(memory: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_menu_item(placement);
            placement
        };
    }
}

// ASMenuItemDestructor
pub(crate) unsafe extern "C" fn as_menu_item_destructor(_: Ptr) {}

// ASMenuItemGetTitle
pub(crate) unsafe extern "C" fn as_menu_item_get_title(output: Ptr, memory: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::fixed_string_as_const_char_4(memory.add(MENU_ITEM_TITLE)),
        );
        output
    }
}

// ASMenuItemGetCategory
pub(crate) unsafe extern "C" fn as_menu_item_get_category(output: Ptr, memory: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::fixed_string_as_const_char_2(memory.add(MENU_ITEM_CATEGORY)),
        );
        output
    }
}

// ASMenuItemGetPath
pub(crate) unsafe extern "C" fn as_menu_item_get_path(output: Ptr, memory: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::fixed_string_as_const_char_5(memory.add(MENU_ITEM_PATH)),
        );
        output
    }
}

// ASMenuItemGetThumbnail
pub(crate) unsafe extern "C" fn as_menu_item_get_thumbnail(output: Ptr, memory: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::fixed_string_as_const_char_5(memory.add(MENU_ITEM_THUMBNAIL)),
        );
        output
    }
}

// ASSpawnerItemConstructor
pub(crate) unsafe extern "C" fn as_spawner_item_constructor(memory: Ptr) {
    unsafe {
        {
            let placement = memory;
            ffi::init_item(placement);
            placement
        };
    }
}

// ASSpawnerItemDestructor
pub(crate) unsafe extern "C" fn as_spawner_item_destructor(_: Ptr) {}

// ASSpawnerItemGetTitle
pub(crate) unsafe extern "C" fn as_spawner_item_get_title(output: Ptr, memory: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::fixed_string_as_const_char_3(memory.add(ITEM_TITLE)),
        );
        output
    }
}

// ASSpawnerItemGetCategory
pub(crate) unsafe extern "C" fn as_spawner_item_get_category(output: Ptr, memory: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::fixed_string_as_const_char_3(memory.add(ITEM_CATEGORY)),
        );
        output
    }
}

// ASSpawnerItemGetPath
pub(crate) unsafe extern "C" fn as_spawner_item_get_path(output: Ptr, memory: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::fixed_string_as_const_char_5(memory.add(ITEM_PATH)),
        );
        output
    }
}

// ASSpawnerItemGetThumbnail
pub(crate) unsafe extern "C" fn as_spawner_item_get_thumbnail(output: Ptr, memory: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::fixed_string_as_const_char_5(memory.add(ITEM_THUMBNAIL)),
        );
        output
    }
}

// ASModSessionFeature
pub(crate) unsafe extern "C" fn as_mod_session_feature(feature: Ptr) -> bool {
    unsafe { ffi::mod_loading_has_session_feature(ffi::mod_loading_instance(), feature) }
}

// ASModIsActive
pub(crate) unsafe extern "C" fn as_mod_is_active(sid: Ptr) -> bool {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::mod_instance_is_active(mod_value)
        } else {
            false
        }
    }
}

// ASModNeedsRestart
pub(crate) unsafe extern "C" fn as_mod_needs_restart(sid: Ptr) -> bool {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::mod_instance_needs_restart(mod_value)
        } else {
            false
        }
    }
}

// ASModIsValid
pub(crate) unsafe extern "C" fn as_mod_is_valid(sid: Ptr) -> bool {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::mod_instance_is_valid(mod_value)
        } else {
            false
        }
    }
}

// ASModIsCore
pub(crate) unsafe extern "C" fn as_mod_is_core(sid: Ptr) -> bool {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::mod_instance_is_core(mod_value)
        } else {
            false
        }
    }
}

// ASModCanActivate
pub(crate) unsafe extern "C" fn as_mod_can_activate(sid: Ptr) -> bool {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::mod_instance_can_activate(mod_value)
        } else {
            false
        }
    }
}

// ASModGetSource
pub(crate) unsafe extern "C" fn as_mod_get_source(sid: Ptr) -> i32 {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            *mod_value.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32
        } else {
            0i32
        }
    }
}

// ASModGetID
pub(crate) unsafe extern "C" fn as_mod_get_id(output: Ptr, sid: Ptr) -> Ptr {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::init_basic_string_2(
                output,
                ffi::fixed_string_as_const_char_4(mod_value.add(MOD_INSTANCE_ID)),
            );
            output
        } else {
            ffi::init_basic_string_3(output);
            output
        }
    }
}

// ASModGetName
pub(crate) unsafe extern "C" fn as_mod_get_name(output: Ptr, sid: Ptr) -> Ptr {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::init_basic_string_2(
                output,
                ffi::fixed_string_as_const_char_3(mod_value.add(MOD_INSTANCE_NAME)),
            );
            output
        } else {
            ffi::init_basic_string_3(output);
            output
        }
    }
}

// ASModOnlineAdapterActive
pub(crate) unsafe extern "C" fn as_mod_online_adapter_active(id: Ptr) -> bool {
    unsafe {
        let loading: Ptr = ffi::mod_loading_instance();
        {
            let range1: Ptr = ffi::mod_loading_get_mods(loading);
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
                        if {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::mod_instance_is_active(mod_value)
                                && ffi::std_equal_2(
                                    id,
                                    tmp.create(|dst| {
                                        ffi::fixed_string_str(dst, mod_value.add(MOD_INSTANCE_ID));
                                    }),
                                )
                        } {
                            return ffi::mod_loading_online_adapter_for(loading, mod_value) != NULL;
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        false
    }
}

// ASModGetSupportsOnline
pub(crate) unsafe extern "C" fn as_mod_get_supports_online(sid: Ptr) -> bool {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::mod_instance_supports_online(mod_value)
        } else {
            false
        }
    }
}

// ASModGetSupportsCurrentVersion
pub(crate) unsafe extern "C" fn as_mod_get_supports_current_version(sid: Ptr) -> bool {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::mod_instance_explicit_version_support(mod_value)
        } else {
            false
        }
    }
}

// ASModGetAuthor
pub(crate) unsafe extern "C" fn as_mod_get_author(output: Ptr, sid: Ptr) -> Ptr {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::init_basic_string_2(
                output,
                ffi::fixed_string_as_const_char_3(mod_value.add(MOD_INSTANCE_AUTHOR)),
            );
            output
        } else {
            ffi::init_basic_string_3(output);
            output
        }
    }
}

// ASModGetDescription
pub(crate) unsafe extern "C" fn as_mod_get_description(output: Ptr, sid: Ptr) -> Ptr {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::init_basic_string_2(
                output,
                ffi::fixed_string_as_const_char_6(mod_value.add(MOD_INSTANCE_DESCRIPTION)),
            );
            output
        } else {
            ffi::init_basic_string_3(output);
            output
        }
    }
}

// ASModGetVersion
pub(crate) unsafe extern "C" fn as_mod_get_version(output: Ptr, sid: Ptr) -> Ptr {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::init_basic_string_2(
                output,
                ffi::fixed_string_as_const_char_2(mod_value.add(MOD_INSTANCE_VERSION)),
            );
            output
        } else {
            ffi::init_basic_string_3(output);
            output
        }
    }
}

// ASModGetTags
pub(crate) unsafe extern "C" fn as_mod_get_tags(output: Ptr, sid: Ptr) -> Ptr {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::mod_instance_get_tags_list_string(output, mod_value);
            output
        } else {
            ffi::init_basic_string_3(output);
            output
        }
    }
}

// ASModActivation
pub(crate) unsafe extern "C" fn as_mod_activation(sid: Ptr, active: bool) -> bool {
    unsafe {
        let inst: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !inst.is_null() {
            ffi::mod_instance_activate(inst, active)
        } else {
            false
        }
    }
}

// ASGetModPath
pub(crate) unsafe extern "C" fn as_get_mod_path(output: Ptr, sid: Ptr) -> Ptr {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::init_basic_string(output, mod_value.add(MOD_INSTANCE_PATH));
            output
        } else {
            ffi::init_basic_string_3(output);
            output
        }
    }
}

// ASGetModValidityString
pub(crate) unsafe extern "C" fn as_get_mod_validity_string(output: Ptr, sid: Ptr) -> Ptr {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::mod_instance_get_validity_errors(output, mod_value);
            output
        } else {
            ffi::init_basic_string_2(output, c_text(c""));
            output
        }
    }
}

// ASGetModThumbnail
pub(crate) unsafe extern "C" fn as_get_mod_thumbnail(output: Ptr, sid: Ptr) -> Ptr {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::fixed_string_str_2(output, mod_value.add(MOD_INSTANCE_THUMBNAIL));
            output
        } else {
            ffi::init_basic_string_2(output, c_text(c""));
            output
        }
    }
}

// ASGetModThumbnailImage
pub(crate) unsafe extern "C" fn as_get_mod_thumbnail_image(sid: Ptr) -> Ptr {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        let _image: Ptr = NULL;
        if !mod_value.is_null() {
            let thumb_storage = std::pin::pin!(Storage::<4108>::new(None));
            let thumb = thumb_storage.create(|dst| {
                ffi::mod_instance_get_full_abs_thumbnail_path(dst, mod_value);
            });
            if ffi::path_is_valid(thumb) && ffi::is_image_file(thumb) {
                ffi::im_image_as_factory_path(thumb)
            } else {
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::im_image_as_factory(tmp_2.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"Images/thumb_fallback.png"));
                    }))
                }
            }
        } else {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::im_image_as_factory(tmp_3.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"Images/thumb_fallback.png"));
                }))
            }
        }
    }
}

// ASGetModSids
pub(crate) unsafe extern "C" fn as_get_mod_sids() -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<ModID>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let sids_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_14)));
        let sids = sids_storage.create(|dst| {
            ffi::mod_loading_get_mods_sid(dst, ffi::mod_loading_instance());
        });
        ffi::c_script_array_reserve(array, view::elements::<4>(sids).len() as u32);
        {
            let range1: Ptr = sids;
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
                    let sid: Ptr = view::cursor(begin1);
                    {
                        ffi::c_script_array_insert_last(array, sid);
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        array
    }
}

// ASGetActiveModSids
pub(crate) unsafe extern "C" fn as_get_active_mod_sids() -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<ModID>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let sids_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_14)));
        let sids = sids_storage.create(|dst| {
            ffi::mod_loading_get_mods_sid(dst, ffi::mod_loading_instance());
        });
        ffi::c_script_array_reserve(array, view::elements::<4>(sids).len() as u32);
        {
            let range1: Ptr = sids;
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
                    let sid: Ptr = view::cursor(begin1);
                    {
                        if {
                            let tmp = std::pin::pin!(Storage::<4>::new(None));
                            ffi::mod_loading_is_active(
                                ffi::mod_loading_instance(),
                                (tmp.create(|dst| {
                                    copy_bytes(sid, dst, 4);
                                }))
                                .cast::<i32>()
                                .read_unaligned(),
                            )
                        } {
                            ffi::c_script_array_insert_last(array, sid);
                        }
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        array
    }
}

// ASModGetMenuItems
pub(crate) unsafe extern "C" fn as_mod_get_menu_items(sid: Ptr) -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<MenuItem>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            let mmi: Ptr = mod_value.add(MOD_INSTANCE_MAIN_MENU_ITEMS);
            ffi::c_script_array_reserve(array, view::elements::<612>(mmi).len() as u32);
            {
                let range2: Ptr = mmi;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<612>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<612>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let i: Ptr = view::cursor(begin2);
                        {
                            ffi::c_script_array_insert_last(array, i);
                        }
                    }
                    view::advance_cursor(begin2, 612);
                }
            }
        }
        array
    }
}

// ASModGetSpawnerItems
pub(crate) unsafe extern "C" fn as_mod_get_spawner_items(sid: Ptr) -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<SpawnerItem>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            let msi: Ptr = mod_value.add(MOD_INSTANCE_ITEMS);
            ffi::c_script_array_reserve(array, view::elements::<772>(msi).len() as u32);
            {
                let range2: Ptr = msi;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<772>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<772>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let i: Ptr = view::cursor(begin2);
                        {
                            ffi::c_script_array_insert_last(array, i);
                        }
                    }
                    view::advance_cursor(begin2, 772);
                }
            }
        }
        array
    }
}

// ASModGetAllSpawnerItems
pub(crate) unsafe extern "C" fn as_mod_get_all_spawner_items(only_include_active: bool) -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<SpawnerItem>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let mods: Ptr = ffi::mod_loading_get_mods(ffi::mod_loading_instance());
        let mut item_count: u32 = 0i32 as u32;
        {
            let range1: Ptr = mods;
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
                        if !only_include_active || ffi::mod_instance_is_active(mod_value) {
                            item_count = (item_count as u64).wrapping_add(
                                view::elements::<772>(mod_value.add(MOD_INSTANCE_ITEMS)).len(),
                            ) as u32;
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::c_script_array_reserve(array, item_count);
        {
            let range1_2: Ptr = mods;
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
                    let mod_value_2: Ptr = *view::cursor(begin1_2).cast::<Ptr>();
                    {
                        if !only_include_active || ffi::mod_instance_is_active(mod_value_2) {
                            let msi: Ptr = mod_value_2.add(MOD_INSTANCE_ITEMS);
                            {
                                let range3: Ptr = msi;
                                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<772>(range3).first);
                                });
                                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<772>(range3).last);
                                });
                                while view::cursor(begin3) != view::cursor(end3) {
                                    {
                                        let i: Ptr = view::cursor(begin3);
                                        {
                                            ffi::c_script_array_insert_last(array, i);
                                        }
                                    }
                                    view::advance_cursor(begin3, 772);
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_2, 8);
            }
        }
        array
    }
}

// ASGetCampaign
pub(crate) unsafe extern "C" fn as_get_campaign(output: Ptr, campaign_id: Ptr) -> Ptr {
    unsafe {
        ffi::mod_loading_get_campaign(output, ffi::mod_loading_instance(), campaign_id);
        output
    }
}

// ASGetCampaigns
pub(crate) unsafe extern "C" fn as_get_campaigns() -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<Campaign>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let campaigns_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_15)));
        let campaigns = campaigns_storage.create(|dst| {
            ffi::mod_loading_get_campaigns(dst, ffi::mod_loading_instance());
        });
        ffi::c_script_array_reserve(array, view::elements::<1168>(campaigns).len() as u32);
        {
            let range1: Ptr = campaigns;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<1168>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<1168>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let campaign: Ptr = view::cursor(begin1);
                    {
                        ffi::c_script_array_insert_last(array, campaign);
                    }
                }
                view::advance_cursor(begin1, 1168);
            }
        }
        array
    }
}

// ASLevelConstructor
pub(crate) unsafe extern "C" fn as_level_constructor(m: Ptr) {
    unsafe {
        {
            let placement = m;
            ffi::init_level(placement);
            placement
        };
    }
}

// ASLevelCopyConstructor
pub(crate) unsafe extern "C" fn as_level_copy_constructor(other: Ptr, m: Ptr) {
    unsafe {
        {
            let placement = m;
            ffi::init_level_2(placement, other);
            placement
        };
    }
}

// ASLevelDestructor
pub(crate) unsafe extern "C" fn as_level_destructor(m: Ptr) {
    unsafe {
        ffi::level_level(m);
    }
}

// ASLevelOpAssign
pub(crate) unsafe extern "C" fn as_level_op_assign(self_value: Ptr, other: Ptr) -> Ptr {
    unsafe {
        ffi::level_assign(self_value, other);
        self_value
    }
}

// ASLevelGetTitle
pub(crate) unsafe extern "C" fn as_level_get_title(output: Ptr, m: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::fixed_string_as_const_char_4(m.add(LEVEL_TITLE)),
        );
        output
    }
}

// ASLevelGetID
pub(crate) unsafe extern "C" fn as_level_get_id(output: Ptr, m: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, ffi::fixed_string_as_const_char_2(m.add(LEVEL_ID)));
        output
    }
}

// ASLevelGetSupportsOnline
pub(crate) unsafe extern "C" fn as_level_get_supports_online(m: Ptr) -> bool {
    unsafe { *m.add(LEVEL_SUPPORTS_ONLINE).cast::<bool>() }
}

// ASLevelGetRequiresOnline
pub(crate) unsafe extern "C" fn as_level_get_requires_online(m: Ptr) -> bool {
    unsafe { *m.add(LEVEL_REQUIRES_ONLINE).cast::<bool>() }
}

// ASLevelGetThumbnail
pub(crate) unsafe extern "C" fn as_level_get_thumbnail(output: Ptr, m: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::fixed_string_as_const_char_5(m.add(LEVEL_THUMBNAIL)),
        );
        output
    }
}

// ASLevelGetPath
pub(crate) unsafe extern "C" fn as_level_get_path(output: Ptr, m: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, ffi::fixed_string_as_const_char_5(m.add(LEVEL_PATH)));
        output
    }
}

// ASLevelGetLevelDetails
pub(crate) unsafe extern "C" fn as_level_get_level_details(output: Ptr, m: Ptr) -> Ptr {
    unsafe {
        let li_storage = std::pin::pin!(Storage::<128>::new(None));
        let li = li_storage.create(|dst| {
            zero_bytes(dst, 128);
        });
        ffi::as_level_details_construct(li);
        let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = path_storage.create(|dst| {
            ffi::assemble_path(
                dst,
                c_text(c"Data/Levels/"),
                ffi::fixed_string_as_const_char_5(m.add(LEVEL_PATH)),
            );
        });
        if ffi::file_exists(path, K_ANY_PATH as i32) {
            let levelinfo_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
            let levelinfo = {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                levelinfo_storage.create(|dst| {
                    ffi::asset_manager_load_sync_4(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        tmp.create(|dst| {
                            ffi::assemble_path(
                                dst,
                                c_text(c"Data/Levels/"),
                                ffi::fixed_string_as_const_char_5(m.add(LEVEL_PATH)),
                            );
                        }),
                    );
                })
            };
            if ffi::asset_ref_valid_2(levelinfo) {
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::strscpy(
                        li.add(AS_LEVEL_DETAILS_NAME),
                        view::characters(tmp_2.create(|dst| {
                            ffi::level_info_asset_get_level_name(
                                dst,
                                ffi::asset_ref_get_3(levelinfo),
                            );
                        }))
                        .first,
                        128i32 as u64,
                    );
                }
            } else {
                {
                    crate::logging::Line::new(WARNING, b"as", b"economy_scripts.cpp", 8178)
                        .bytes(b"Failed to load levelinfo for ")
                        .c_string(m.add(LEVEL_PATH))
                        .newline();
                }
            }
        } else {
            {
                crate::logging::Line::new(WARNING, b"as", b"economy_scripts.cpp", 8181)
                    .bytes(b"Unable to load level details for ")
                    .text(path)
                    .newline();
            }
        }
        copy_bytes(li, output, 128);
        output
    }
}

// ASLevelCompletionOptional
pub(crate) unsafe extern "C" fn as_level_completion_optional(m: Ptr) -> bool {
    unsafe { *m.add(LEVEL_COMPLETION_OPTIONAL).cast::<bool>() }
}

// ASLevelGetParameter
pub(crate) unsafe extern "C" fn as_level_get_parameter(output: Ptr, m: Ptr) -> Ptr {
    unsafe {
        let level: Ptr = m;
        ffi::init_parameter_2(output, level.add(LEVEL_PARAMETER));
        output
    }
}

// ASCampaignConstructor
pub(crate) unsafe extern "C" fn as_campaign_constructor(m: Ptr) {
    unsafe {
        {
            let placement = m;
            ffi::init_campaign_2(placement);
            placement
        };
    }
}

// ASCampaignCopyConstructor
pub(crate) unsafe extern "C" fn as_campaign_copy_constructor(other: Ptr, m: Ptr) {
    unsafe {
        {
            let placement = m;
            ffi::init_campaign(placement, other);
            placement
        };
    }
}

// ASCampaignDestructor
pub(crate) unsafe extern "C" fn as_campaign_destructor(m: Ptr) {
    unsafe {
        ffi::campaign_campaign(m);
    }
}

// ASCampaignGetParameter
pub(crate) unsafe extern "C" fn as_campaign_get_parameter(output: Ptr, m: Ptr) -> Ptr {
    unsafe {
        let level: Ptr = m;
        ffi::init_parameter_2(output, level.add(CAMPAIGN_PARAMETER));
        output
    }
}

// ASCampaignOpAssign
pub(crate) unsafe extern "C" fn as_campaign_op_assign(self_value: Ptr, other: Ptr) -> Ptr {
    unsafe {
        ffi::campaign_assign(self_value, other);
        self_value
    }
}

// ASCampaignGetID
pub(crate) unsafe extern "C" fn as_campaign_get_id(output: Ptr, m: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::fixed_string_as_const_char_4(m.add(CAMPAIGN_ID)),
        );
        output
    }
}

// ASCampaignGetTitle
pub(crate) unsafe extern "C" fn as_campaign_get_title(output: Ptr, m: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::fixed_string_as_const_char_4(m.add(CAMPAIGN_TITLE)),
        );
        output
    }
}

// ASCampaignGetSupportsOnline
pub(crate) unsafe extern "C" fn as_campaign_get_supports_online(m: Ptr) -> bool {
    unsafe { *m.add(CAMPAIGN_SUPPORTS_ONLINE).cast::<bool>() }
}

// ASCampaignGetRequiresOnline
pub(crate) unsafe extern "C" fn as_campaign_get_requires_online(m: Ptr) -> bool {
    unsafe { *m.add(CAMPAIGN_REQUIRES_ONLINE).cast::<bool>() }
}

// ASCampaignGetThumbnail
pub(crate) unsafe extern "C" fn as_campaign_get_thumbnail(output: Ptr, m: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::fixed_string_as_const_char_5(m.add(CAMPAIGN_THUMBNAIL)),
        );
        output
    }
}

// ASCampaignGetMainScript
pub(crate) unsafe extern "C" fn as_campaign_get_main_script(output: Ptr, m: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::fixed_string_as_const_char_5(m.add(CAMPAIGN_MAIN_SCRIPT)),
        );
        output
    }
}

// ASCampaignGetMenuScript
pub(crate) unsafe extern "C" fn as_campaign_get_menu_script(output: Ptr, m: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(
            output,
            ffi::fixed_string_as_const_char_5(m.add(CAMPAIGN_MENU_SCRIPT)),
        );
        output
    }
}

// ASCampaignGetAttribute
pub(crate) unsafe extern "C" fn as_campaign_get_attribute(output: Ptr, m: Ptr, id: Ptr) -> Ptr {
    unsafe {
        let attributes: Ptr = m.add(CAMPAIGN_ATTRIBUTES);
        {
            let range1: Ptr = attributes;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<290>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<290>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let attribute: Ptr = view::cursor(begin1);
                    {
                        if ffi::strmtch(
                            ffi::fixed_string_as_const_char_2(attribute.add(ATTRIBUTE_ID)),
                            view::characters(id).first,
                        ) {
                            ffi::fixed_string_str_3(output, attribute.add(ATTRIBUTE_VALUE));
                            return output;
                        }
                    }
                }
                view::advance_cursor(begin1, 290);
            }
        }
        ffi::init_basic_string_2(output, c_text(c""));
        output
    }
}

// ASCampaignGetLevels
pub(crate) unsafe extern "C" fn as_campaign_get_levels(m: Ptr) -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<ModLevel>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let mmi_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_16)));
        let mmi = mmi_storage.create(|dst| {
            ffi::init_vector_15(dst, m.add(CAMPAIGN_LEVELS));
        });
        ffi::c_script_array_reserve(array, view::elements::<824>(mmi).len() as u32);
        {
            let range1: Ptr = mmi;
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
                    let i: Ptr = view::cursor(begin1);
                    {
                        ffi::c_script_array_insert_last(array, i);
                    }
                }
                view::advance_cursor(begin1, 824);
            }
        }
        array
    }
}

// ASCampaignGetLevel
pub(crate) unsafe extern "C" fn as_campaign_get_level(output: Ptr, m: Ptr, id: Ptr) -> Ptr {
    unsafe {
        {
            let range1: Ptr = m.add(CAMPAIGN_LEVELS);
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
                        if ffi::strmtch_2(
                            id,
                            ffi::fixed_string_as_const_char_2(level.add(LEVEL_ID)),
                        ) {
                            ffi::init_level_2(output, level);
                            return output;
                        }
                    }
                }
                view::advance_cursor(begin1, 824);
            }
        }
        ffi::init_level(output);
        output
    }
}

// ASModGetModCampaignLevels
pub(crate) unsafe extern "C" fn as_mod_get_mod_campaign_levels(sid: Ptr) -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<ModLevel>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null()
            && !(view::elements::<1168>(mod_value.add(MOD_INSTANCE_CAMPAIGNS)).is_empty())
        {
            let mmi: Ptr = (view::elements::<1168>(mod_value.add(MOD_INSTANCE_CAMPAIGNS))
                .get(0i32 as u64))
            .add(CAMPAIGN_LEVELS);
            ffi::c_script_array_reserve(array, view::elements::<824>(mmi).len() as u32);
            {
                let range2: Ptr = mmi;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<824>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<824>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let i: Ptr = view::cursor(begin2);
                        {
                            ffi::c_script_array_insert_last(array, i);
                        }
                    }
                    view::advance_cursor(begin2, 824);
                }
            }
        }
        array
    }
}

// ASModGetModSingleLevels
pub(crate) unsafe extern "C" fn as_mod_get_mod_single_levels(sid: Ptr) -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<ModLevel>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            let mmi: Ptr = mod_value.add(MOD_INSTANCE_LEVELS);
            ffi::c_script_array_reserve(array, view::elements::<824>(mmi).len() as u32);
            {
                let range2: Ptr = mmi;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<824>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<824>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let i: Ptr = view::cursor(begin2);
                        {
                            ffi::c_script_array_insert_last(array, i);
                        }
                    }
                    view::advance_cursor(begin2, 824);
                }
            }
        }
        array
    }
}

// ASModGetModUserVote
pub(crate) unsafe extern "C" fn as_mod_get_mod_user_vote(sid: Ptr) -> u32 {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            return ffi::mod_instance_get_user_vote(mod_value);
        }
        K_VOTE_UNKNOWN
    }
}

// ASRequestModSetUserVote
pub(crate) unsafe extern "C" fn as_request_mod_set_user_vote(sid: Ptr, voteup: bool) {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::mod_instance_request_vote_set(mod_value, voteup);
        }
    }
}

// ASRequestModSetFavorite
pub(crate) unsafe extern "C" fn as_request_mod_set_favorite(sid: Ptr, fav: bool) {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::mod_instance_request_favorite_set(mod_value, fav);
        }
    }
}

// ASModIsFavorite
pub(crate) unsafe extern "C" fn as_mod_is_favorite(sid: Ptr) -> bool {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::mod_instance_is_favorite(mod_value)
        } else {
            false
        }
    }
}

// ASRequestWorkshopSubscribe
pub(crate) unsafe extern "C" fn as_request_workshop_subscribe(sid: Ptr) {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::mod_instance_request_subscribe(mod_value);
        }
    }
}

// ASRequestWorkshopUnSubscribe
pub(crate) unsafe extern "C" fn as_request_workshop_un_subscribe(sid: Ptr) {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::mod_instance_request_unsubscribe(mod_value);
        }
    }
}

// ASIsWorkshopSubscribed
pub(crate) unsafe extern "C" fn as_is_workshop_subscribed(sid: Ptr) -> bool {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            ffi::mod_instance_is_subscribed(mod_value)
        } else {
            true
        }
    }
}

// ASIsWorkshopMod
pub(crate) unsafe extern "C" fn as_is_workshop_mod(sid: Ptr) -> bool {
    unsafe {
        let mod_value: Ptr = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::mod_loading_get_mod(
                ffi::mod_loading_instance(),
                (tmp.create(|dst| {
                    copy_bytes(sid, dst, 4);
                }))
                .cast::<i32>()
                .read_unaligned(),
            )
        };
        if !mod_value.is_null() {
            (*mod_value.add(MOD_INSTANCE_MODSOURCE).cast::<u32>() as i32)
                == (MOD_SOURCE_STEAMWORKS as i32)
        } else {
            true
        }
    }
}

// ASOpenModWorkshopPage
pub(crate) unsafe extern "C" fn as_open_mod_workshop_page(_id: Ptr) {
    {}
}

// ASOpenModAuthorWorkshopPage
pub(crate) unsafe extern "C" fn as_open_mod_author_workshop_page(_id: Ptr) {
    {}
}

// ASOpenWorkshop
pub(crate) unsafe extern "C" fn as_open_workshop() {
    {}
}

// ASDeactivateAllMods
pub(crate) unsafe extern "C" fn as_deactivate_all_mods() {
    unsafe {
        let mods_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_17)));
        let mods = mods_storage.create(|dst| {
            ffi::mod_loading_get_all_mods(dst, ffi::mod_loading_instance());
        });
        {
            let range1: Ptr = mods;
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
                    let mod_value: Ptr = view::cursor(begin1);
                    {
                        ffi::mod_instance_activate(*mod_value.cast::<Ptr>(), false);
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// ASIsWorkshopAvailable
pub(crate) unsafe extern "C" fn as_is_workshop_available() -> bool {
    false
}

// ASSaveModConfig
pub(crate) unsafe extern "C" fn as_save_mod_config() {
    unsafe {
        {
            crate::logging::Line::new(INFO, b"as", b"economy_scripts.cpp", 8419)
                .bytes(b"Saving mod config")
                .newline();
        }
        ffi::mod_loading_save_mod_config(ffi::mod_loading_instance());
    }
}

// ASWorkshopSubscribedNotInstalledCount
pub(crate) unsafe extern "C" fn as_workshop_subscribed_not_installed_count() -> u32 {
    0i32 as u32
}

// ASWorkshopDownloadingCount
pub(crate) unsafe extern "C" fn as_workshop_downloading_count() -> u32 {
    0i32 as u32
}

// ASWorkshopDownloadPendingCount
pub(crate) unsafe extern "C" fn as_workshop_download_pending_count() -> u32 {
    0i32 as u32
}

// ASWorkshopNeedsUpdateCount
pub(crate) unsafe extern "C" fn as_workshop_needs_update_count() -> u32 {
    0i32 as u32
}

// ASWorkshopTotalDownloadProgress
pub(crate) unsafe extern "C" fn as_workshop_total_download_progress() -> f32 {
    0.0f32
}

// AttachModding
pub(crate) unsafe extern "C" fn attach_modding(context: Ptr) {
    unsafe {
        ffi::as_context_register_enum(context, c_text(c"UserVote"));
        ffi::as_context_register_enum_value(
            context,
            c_text(c"UserVote"),
            c_text(c"k_VoteUnknown"),
            K_VOTE_UNKNOWN as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"UserVote"),
            c_text(c"k_VoteNone"),
            K_VOTE_NONE as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"UserVote"),
            c_text(c"k_VoteUp"),
            K_VOTE_UP as i32,
        );
        ffi::as_context_register_enum_value(
            context,
            c_text(c"UserVote"),
            c_text(c"k_VoteDown"),
            K_VOTE_DOWN as i32,
        );
        ffi::as_context_register_object_type(
            context,
            c_text(c"Parameter"),
            208u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_APP_CLASS_CDAK as i32)) as u32,
        );
        HostCall::ObjectLast(self::as_parameter_constructor as *const ()).behaviour(
            context,
            c"Parameter",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::as_parameter_copy_constructor as *const ()).behaviour(
            context,
            c"Parameter",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const Parameter &in other)",
            None,
        );
        HostCall::ObjectLast(self::as_parameter_destructor as *const ()).behaviour(
            context,
            c"Parameter",
            AS_BEHAVE_DESTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectFirst(self::as_parameter_op_assign as *const ()).method(
            context,
            c"Parameter",
            c"Parameter& opAssign(const Parameter &in other)",
            None,
        );
        HostCall::ObjectFirst(self::parameter_const_string_index as *const ()).method(
            context,
            c"Parameter",
            c"Parameter opIndex( const string &in )",
            None,
        );
        HostCall::ObjectFirst(self::parameter_const_int_index as *const ()).method(
            context,
            c"Parameter",
            c"Parameter opIndex( const int &in )",
            None,
        );
        HostCall::ObjectFirst(self::as_parameter_get_name as *const ()).method(
            context,
            c"Parameter",
            c"string getName()",
            None,
        );
        HostCall::ObjectFirst(self::as_parameter_is_empty as *const ()).method(
            context,
            c"Parameter",
            c"bool isEmpty()",
            None,
        );
        HostCall::ObjectFirst(self::as_parameter_is_string as *const ()).method(
            context,
            c"Parameter",
            c"bool isString()",
            None,
        );
        HostCall::ObjectFirst(self::as_parameter_is_array as *const ()).method(
            context,
            c"Parameter",
            c"bool isArray()",
            None,
        );
        HostCall::ObjectFirst(self::as_parameter_is_table as *const ()).method(
            context,
            c"Parameter",
            c"bool isTable()",
            None,
        );
        HostCall::ObjectFirst(self::as_parameter_size as *const ()).method(
            context,
            c"Parameter",
            c"uint size()",
            None,
        );
        HostCall::ObjectFirst(self::as_parameter_as_string as *const ()).method(
            context,
            c"Parameter",
            c"string asString()",
            None,
        );
        HostCall::ObjectFirst(self::as_parameter_contains as *const ()).method(
            context,
            c"Parameter",
            c"bool contains(const string &in value)",
            None,
        );
        HostCall::ObjectFirst(self::as_parameter_contains_name as *const ()).method(
            context,
            c"Parameter",
            c"bool containsName(const string &in value)",
            None,
        );
        ffi::as_context_register_object_type(
            context,
            c_text(c"ModID"),
            4u64 as i32,
            (((AS_OBJ_VALUE as i32) | (AS_OBJ_POD as i32)) | (AS_OBJ_APP_CLASS_CD as i32)) as u32,
        );
        HostCall::ObjectLast(self::as_mod_id_constructor as *const ()).behaviour(
            context,
            c"ModID",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::as_mod_id_destructor as *const ()).behaviour(
            context,
            c"ModID",
            AS_BEHAVE_DESTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectFirst(self::as_mod_id_valid as *const ()).method(
            context,
            c"ModID",
            c"bool Valid()",
            None,
        );
        ffi::as_context_docs_close_brace(context);
        ffi::as_context_register_object_type(
            context,
            c_text(c"MenuItem"),
            612u64 as i32,
            (((AS_OBJ_VALUE as i32) | (AS_OBJ_POD as i32)) | (AS_OBJ_APP_CLASS_CD as i32)) as u32,
        );
        HostCall::ObjectLast(self::as_menu_item_constructor as *const ()).behaviour(
            context,
            c"MenuItem",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::as_menu_item_destructor as *const ()).behaviour(
            context,
            c"MenuItem",
            AS_BEHAVE_DESTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectFirst(self::as_menu_item_get_title as *const ()).method(
            context,
            c"MenuItem",
            c"string GetTitle()",
            None,
        );
        HostCall::ObjectFirst(self::as_menu_item_get_category as *const ()).method(
            context,
            c"MenuItem",
            c"string GetCategory()",
            None,
        );
        HostCall::ObjectFirst(self::as_menu_item_get_path as *const ()).method(
            context,
            c"MenuItem",
            c"string GetPath()",
            None,
        );
        HostCall::ObjectFirst(self::as_menu_item_get_thumbnail as *const ()).method(
            context,
            c"MenuItem",
            c"string GetThumbnail()",
            None,
        );
        ffi::as_context_docs_close_brace(context);
        ffi::as_context_register_object_type(
            context,
            c_text(c"SpawnerItem"),
            772u64 as i32,
            (((AS_OBJ_VALUE as i32) | (AS_OBJ_POD as i32)) | (AS_OBJ_APP_CLASS_CD as i32)) as u32,
        );
        HostCall::ObjectLast(self::as_spawner_item_constructor as *const ()).behaviour(
            context,
            c"SpawnerItem",
            AS_BEHAVE_CONSTRUCT,
            c"void SpawnerItem()",
            None,
        );
        HostCall::ObjectLast(self::as_spawner_item_destructor as *const ()).behaviour(
            context,
            c"SpawnerItem",
            AS_BEHAVE_DESTRUCT,
            c"void SpawnerItem()",
            None,
        );
        HostCall::ObjectFirst(self::as_spawner_item_get_title as *const ()).method(
            context,
            c"SpawnerItem",
            c"string GetTitle()",
            None,
        );
        HostCall::ObjectFirst(self::as_spawner_item_get_category as *const ()).method(
            context,
            c"SpawnerItem",
            c"string GetCategory()",
            None,
        );
        HostCall::ObjectFirst(self::as_spawner_item_get_path as *const ()).method(
            context,
            c"SpawnerItem",
            c"string GetPath()",
            None,
        );
        HostCall::ObjectFirst(self::as_spawner_item_get_thumbnail as *const ()).method(
            context,
            c"SpawnerItem",
            c"string GetThumbnail()",
            None,
        );
        ffi::as_context_docs_close_brace(context);
        ffi::as_context_register_object_type(
            context,
            c_text(c"ModLevel"),
            824u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_APP_CLASS_CDAK as i32)) as u32,
        );
        HostCall::ObjectLast(self::as_level_constructor as *const ()).behaviour(
            context,
            c"ModLevel",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::as_level_copy_constructor as *const ()).behaviour(
            context,
            c"ModLevel",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const ModLevel &in other)",
            None,
        );
        HostCall::ObjectLast(self::as_level_destructor as *const ()).behaviour(
            context,
            c"ModLevel",
            AS_BEHAVE_DESTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectFirst(self::as_level_op_assign as *const ()).method(
            context,
            c"ModLevel",
            c"ModLevel& opAssign(const ModLevel &in other)",
            None,
        );
        HostCall::ObjectFirst(self::as_level_get_title as *const ()).method(
            context,
            c"ModLevel",
            c"string GetTitle()",
            None,
        );
        HostCall::ObjectFirst(self::as_level_get_id as *const ()).method(
            context,
            c"ModLevel",
            c"string GetID()",
            None,
        );
        HostCall::ObjectFirst(self::as_level_get_thumbnail as *const ()).method(
            context,
            c"ModLevel",
            c"string GetThumbnail()",
            None,
        );
        HostCall::ObjectFirst(self::as_level_get_supports_online as *const ()).method(
            context,
            c"ModLevel",
            c"bool GetSupportsOnline()",
            None,
        );
        HostCall::ObjectFirst(self::as_level_get_requires_online as *const ()).method(
            context,
            c"ModLevel",
            c"bool GetRequiresOnline()",
            None,
        );
        HostCall::ObjectFirst(self::as_level_get_path as *const ()).method(
            context,
            c"ModLevel",
            c"string GetPath()",
            None,
        );
        HostCall::ObjectFirst(self::as_level_get_level_details as *const ()).method(
            context,
            c"ModLevel",
            c"LevelDetails GetDetails()",
            None,
        );
        HostCall::ObjectFirst(self::as_level_completion_optional as *const ()).method(
            context,
            c"ModLevel",
            c"bool CompletionOptional()",
            None,
        );
        HostCall::ObjectFirst(self::as_level_get_parameter as *const ()).method(
            context,
            c"ModLevel",
            c"Parameter GetParameter()",
            None,
        );
        ffi::as_context_docs_close_brace(context);
        ffi::as_context_register_object_type(
            context,
            c_text(c"Campaign"),
            1168u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_APP_CLASS_CDAK as i32)) as u32,
        );
        HostCall::ObjectLast(self::as_campaign_constructor as *const ()).behaviour(
            context,
            c"Campaign",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectLast(self::as_campaign_copy_constructor as *const ()).behaviour(
            context,
            c"Campaign",
            AS_BEHAVE_CONSTRUCT,
            c"void f(const Campaign &in other)",
            None,
        );
        HostCall::ObjectLast(self::as_campaign_destructor as *const ()).behaviour(
            context,
            c"Campaign",
            AS_BEHAVE_DESTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectFirst(self::as_campaign_op_assign as *const ()).method(
            context,
            c"Campaign",
            c"Campaign& opAssign(const Campaign &in other)",
            None,
        );
        HostCall::ObjectFirst(self::as_campaign_get_id as *const ()).method(
            context,
            c"Campaign",
            c"string GetID()",
            None,
        );
        HostCall::ObjectFirst(self::as_campaign_get_title as *const ()).method(
            context,
            c"Campaign",
            c"string GetTitle()",
            None,
        );
        HostCall::ObjectFirst(self::as_campaign_get_supports_online as *const ()).method(
            context,
            c"Campaign",
            c"bool GetSupportsOnline()",
            None,
        );
        HostCall::ObjectFirst(self::as_campaign_get_requires_online as *const ()).method(
            context,
            c"Campaign",
            c"bool GetRequiresOnline()",
            None,
        );
        HostCall::ObjectFirst(self::as_campaign_get_thumbnail as *const ()).method(
            context,
            c"Campaign",
            c"string GetThumbnail()",
            None,
        );
        HostCall::ObjectFirst(self::as_campaign_get_main_script as *const ()).method(
            context,
            c"Campaign",
            c"string GetMainScript()",
            None,
        );
        HostCall::ObjectFirst(self::as_campaign_get_menu_script as *const ()).method(
            context,
            c"Campaign",
            c"string GetMenuScript()",
            None,
        );
        HostCall::ObjectFirst(self::as_campaign_get_attribute as *const ()).method(
            context,
            c"Campaign",
            c"string GetAttribute(string &in id)",
            None,
        );
        HostCall::ObjectFirst(self::as_campaign_get_levels as *const ()).method(
            context,
            c"Campaign",
            c"array<ModLevel>@ GetLevels()",
            None,
        );
        HostCall::ObjectFirst(self::as_campaign_get_level as *const ()).method(
            context,
            c"Campaign",
            c"ModLevel GetLevel(string &in id)",
            None,
        );
        HostCall::ObjectFirst(self::as_campaign_get_parameter as *const ()).method(
            context,
            c"Campaign",
            c"Parameter GetParameter()",
            None,
        );
        HostCall::Cdecl(self::as_get_campaign as *const ()).function(
            context,
            c"Campaign GetCampaign(string& campaign_id)",
            None,
        );
        HostCall::Cdecl(self::as_get_campaigns as *const ()).function(
            context,
            c"array<Campaign>@ GetCampaigns()",
            None,
        );
        HostCall::Cdecl(self::as_mod_session_feature as *const ()).function(
            context,
            c"bool ModSessionFeature(const string &in)",
            None,
        );
        HostCall::Cdecl(self::as_mod_is_active as *const ()).function(
            context,
            c"bool ModIsActive(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_mod_needs_restart as *const ()).function(
            context,
            c"bool ModNeedsRestart(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_mod_is_valid as *const ()).function(
            context,
            c"bool ModIsValid(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_mod_is_core as *const ()).function(
            context,
            c"bool ModIsCore(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_mod_can_activate as *const ()).function(
            context,
            c"bool ModCanActivate(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_mod_get_source as *const ()).function(
            context,
            c"int ModGetSource(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_mod_get_id as *const ()).function(
            context,
            c"string ModGetID(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_mod_get_name as *const ()).function(
            context,
            c"string ModGetName(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_mod_get_supports_online as *const ()).function(
            context,
            c"bool ModGetSupportsOnline(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_mod_online_adapter_active as *const ()).function(
            context,
            c"bool ModOnlineAdapterActive(const string &in mod_id)",
            None,
        );
        HostCall::Cdecl(self::as_mod_get_supports_current_version as *const ()).function(
            context,
            c"bool ModGetSupportsCurrentVersion(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_mod_get_author as *const ()).function(
            context,
            c"string ModGetAuthor(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_mod_get_version as *const ()).function(
            context,
            c"string ModGetVersion(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_mod_get_tags as *const ()).function(
            context,
            c"string ModGetTags(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_get_mod_path as *const ()).function(
            context,
            c"string ModGetPath(ModID& sid)",
            None,
        );
        HostCall::Cdecl(self::as_get_mod_validity_string as *const ()).function(
            context,
            c"string ModGetValidityString(ModID& sid)",
            None,
        );
        HostCall::Cdecl(self::as_mod_get_description as *const ()).function(
            context,
            c"string ModGetDescription(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_get_mod_thumbnail as *const ()).function(
            context,
            c"string ModGetThumbnail(ModID& sid)",
            None,
        );
        HostCall::Cdecl(self::as_mod_get_menu_items as *const ()).function(
            context,
            c"array<MenuItem>@ ModGetMenuItems(ModID& sid)",
            None,
        );
        HostCall::Cdecl(self::as_mod_get_spawner_items as *const ()).function(
            context,
            c"array<SpawnerItem>@ ModGetSpawnerItems(ModID& sid)",
            None,
        );
        HostCall::Cdecl(self::as_mod_get_all_spawner_items as *const ()).function(
            context,
            c"array<SpawnerItem>@ ModGetAllSpawnerItems(bool only_include_active = true)",
            None,
        );
        HostCall::Cdecl(self::as_mod_get_mod_campaign_levels as *const ()).function(
            context,
            c"array<ModLevel>@ ModGetCampaignLevels(ModID& sid)",
            None,
        );
        HostCall::Cdecl(self::as_mod_get_mod_single_levels as *const ()).function(
            context,
            c"array<ModLevel>@ ModGetSingleLevels(ModID& sid)",
            None,
        );
        HostCall::Cdecl(self::as_mod_get_mod_user_vote as *const ()).function(
            context,
            c"UserVote ModGetUserVote(ModID& sid)",
            None,
        );
        HostCall::Cdecl(self::as_request_mod_set_user_vote as *const ()).function(
            context,
            c"void RequestModSetUserVote(ModID& id, bool voteup)",
            None,
        );
        HostCall::Cdecl(self::as_request_mod_set_favorite as *const ()).function(
            context,
            c"void RequestModSetFavorite(ModID& id, bool fav)",
            None,
        );
        HostCall::Cdecl(self::as_mod_is_favorite as *const ()).function(
            context,
            c"bool ModIsFavorite(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_get_mod_sids as *const ()).function(
            context,
            c"array<ModID>@ GetModSids()",
            None,
        );
        HostCall::Cdecl(self::as_get_active_mod_sids as *const ()).function(
            context,
            c"array<ModID>@ GetActiveModSids()",
            None,
        );
        HostCall::Cdecl(self::as_mod_activation as *const ()).function(
            context,
            c"bool ModActivation(ModID& sid, bool active)",
            None,
        );
        HostCall::Cdecl(self::as_request_workshop_subscribe as *const ()).function(
            context,
            c"void RequestWorkshopSubscribe(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_request_workshop_un_subscribe as *const ()).function(
            context,
            c"void RequestWorkshopUnSubscribe(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_is_workshop_subscribed as *const ()).function(
            context,
            c"bool IsWorkshopSubscribed(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_is_workshop_mod as *const ()).function(
            context,
            c"bool IsWorkshopMod(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_is_workshop_available as *const ()).function(
            context,
            c"bool IsWorkshopAvailable()",
            None,
        );
        HostCall::Cdecl(self::as_save_mod_config as *const ()).function(
            context,
            c"void SaveModConfig()",
            None,
        );
        HostCall::Cdecl(self::as_open_mod_workshop_page as *const ()).function(
            context,
            c"void OpenModWorkshopPage(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_open_mod_author_workshop_page as *const ()).function(
            context,
            c"void OpenModAuthorWorkshopPage(ModID& id)",
            None,
        );
        HostCall::Cdecl(self::as_open_workshop as *const ()).function(
            context,
            c"void OpenWorkshop()",
            None,
        );
        HostCall::Cdecl(self::as_deactivate_all_mods as *const ()).function(
            context,
            c"void DeactivateAllMods()",
            None,
        );
        HostCall::Cdecl(self::as_workshop_subscribed_not_installed_count as *const ()).function(
            context,
            c"uint WorkshopSubscribedNotInstalledCount()",
            None,
        );
        HostCall::Cdecl(self::as_workshop_downloading_count as *const ()).function(
            context,
            c"uint WorkshopDownloadingCount()",
            None,
        );
        HostCall::Cdecl(self::as_workshop_download_pending_count as *const ()).function(
            context,
            c"uint WorkshopDownloadPendingCount()",
            None,
        );
        HostCall::Cdecl(self::as_workshop_needs_update_count as *const ()).function(
            context,
            c"uint WorkshopNeedsUpdateCount()",
            None,
        );
        HostCall::Cdecl(self::as_workshop_total_download_progress as *const ()).function(
            context,
            c"float WorkshopTotalDownloadProgress()",
            None,
        );
    }
}

// AttachIMGUIModding
pub(crate) unsafe extern "C" fn attach_imgui_modding(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::as_get_mod_thumbnail_image as *const ()).function(
            context,
            c"IMImage@ ModGetThumbnailImage(ModID& sid)",
            None,
        );
    }
}

// ASStorageSetString
pub(crate) unsafe extern "C" fn as_storage_set_string(index: Ptr, value: Ptr) {
    unsafe {
        ffi::basic_string_assign(ffi::map_at_2(ffi::global_storage_string(), index), value);
    }
}

// ASStorageHasString
pub(crate) unsafe extern "C" fn as_storage_has_string(index: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_7(
                tmp.create(|dst| {
                    ffi::map_find_3(dst, ffi::global_storage_string(), index);
                }),
                tmp_2.create(|dst| {
                    ffi::map_end_4(dst, ffi::global_storage_string());
                }),
            )
        }
    }
}

// ASStorageGetString
pub(crate) unsafe extern "C" fn as_storage_get_string(output: Ptr, index: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string(output, ffi::map_at_2(ffi::global_storage_string(), index));
        output
    }
}

// ASStorageSetInt32
pub(crate) unsafe extern "C" fn as_storage_set_int32(index: Ptr, value: i32) {
    unsafe {
        *(ffi::map_at_3(ffi::global_storage_int32(), index)).cast::<i32>() = value;
    }
}

// ASStorageHasInt32
pub(crate) unsafe extern "C" fn as_storage_has_int32(index: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_8(
                tmp.create(|dst| {
                    ffi::map_find_4(dst, ffi::global_storage_int32(), index);
                }),
                tmp_2.create(|dst| {
                    ffi::map_end_5(dst, ffi::global_storage_int32());
                }),
            )
        }
    }
}

// ASStorageGetInt32
pub(crate) unsafe extern "C" fn as_storage_get_int32(index: Ptr) -> i32 {
    unsafe { *(ffi::map_at_3(ffi::global_storage_int32(), index)).cast::<i32>() }
}

// AttachStorage

// Routine for storing angelscript data over the course of single run.
pub(crate) unsafe extern "C" fn attach_storage(context: Ptr) {
    unsafe {
        HostCall::Cdecl(self::as_storage_set_string as *const ()).function(
            context,
            c"void StorageSetString(string index, string value)",
            None,
        );
        HostCall::Cdecl(self::as_storage_has_string as *const ()).function(
            context,
            c"bool StorageHasString(string index)",
            None,
        );
        HostCall::Cdecl(self::as_storage_get_string as *const ()).function(
            context,
            c"string StorageGetString(string index)",
            None,
        );
        HostCall::Cdecl(self::as_storage_set_int32 as *const ()).function(
            context,
            c"void StorageSetInt32(string index, int value)",
            None,
        );
        HostCall::Cdecl(self::as_storage_has_int32 as *const ()).function(
            context,
            c"bool StorageHasInt32(string index)",
            None,
        );
        HostCall::Cdecl(self::as_storage_get_int32 as *const ()).function(
            context,
            c"int StorageGetInt32(string index)",
            None,
        );
    }
}
