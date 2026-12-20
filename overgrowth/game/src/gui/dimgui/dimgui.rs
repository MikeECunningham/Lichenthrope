//! GUI/dimgui/dimgui from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: dimgui.cpp
//      Developer: Wolfire Games LLC
//    Modified By: Overgrowth Online (crxhvrd)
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
#[path = "bindings/dimgui.rs"]
mod ffi;
mod graphs;
mod preview;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const IM_VEC2_X: usize = 0;
const IM_VEC2_Y: usize = 4;
const IM_VEC4_X: usize = 0;
const IM_VEC4_Y: usize = 4;
const IM_VEC4_Z: usize = 8;
const OBJECT_EXCLUDE_FROM_SAVE: usize = 228;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const LABELED_COLOR_LABEL: usize = 0;
const LABELED_COLOR_COLOR: usize = 32;
const DECAL_OBJECT_COLOR_TINT_COMPONENT: usize = 648;
const COLOR_TINT_COMPONENT_TINT: usize = 12;
const COLOR_TINT_COMPONENT_OVERBRIGHT: usize = 24;
const SCENE_GRAPH_OBJECTS: usize = 13120;
const SOUND_SOURCE_INFO_NAME: usize = 12;
const SOUND_SOURCE_INFO_POS: usize = 0;
const PAIR_FIRST: usize = 0;
const GUI_DEBUG_TEXT: usize = 0;
const PAIR_SECOND: usize = 32;
const DEBUG_TEXT_ENTRY_DELETE_TIME: usize = 32;
const DEBUG_TEXT_ENTRY_TEXT: usize = 0;
const PAIR_SECOND_2: usize = 32;
const PAIR_FIRST_2: usize = 0;
const ALLOCATION_STACK: usize = 0;
const ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE: usize = 96;
const ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR: usize = 120;
const ITEM_OBJECT_SCRIPT_READER_OBJ: usize = 8;
const OBJECT_SCENEGRAPH: usize = 344;
const SCENE_GRAPH_ITEM_OBJECTS: usize = 13408;
const SCENE_GRAPH_LEVEL: usize = 40;
const OBJECT_ENABLED: usize = 45;
const PREFAB_PREFAB_LOCKED: usize = 674;
const PREFAB_PREFAB_PATH: usize = 676;
const SCENE_GRAPH_PATH_POINTS: usize = 13504;
const MOVEMENT_OBJECT_CONNECTED_PATHPOINT_ID: usize = 1088;
const SCENE_GRAPH_MOVEMENT_OBJECTS: usize = 13336;
const MOVEMENT_OBJECT_ITEM_CONNECTIONS: usize = 1176;
const RIGGED_OBJECT_CHILDREN: usize = 6120;
const ATTACHED_ENV_OBJECT_DIRECT_PTR: usize = 8;
const PATH_POINT_OBJECT_CONNECTION_IDS: usize = 648;
const NAVMESH_CONNECTION_OBJECT_CONNECTIONS: usize = 648;
const NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID: usize = 0;
const SCENE_GRAPH_NAVMESH_CONNECTIONS: usize = 13480;
const OBJECT_CONNECTED_TO: usize = 320;
const ENV_OBJECT_NO_NAVMESH: usize = 800;
const PAIR_SECOND_3: usize = 32;
const MOVEMENT_OBJECT_OBJECT_NPC_SCRIPT_PATH: usize = 1232;
const MOVEMENT_OBJECT_IS_PLAYER: usize = 1488;
const MOVEMENT_OBJECT_OBJECT_PC_SCRIPT_PATH: usize = 1264;
const OBJECT_SELECTABLE: usize = 44;
const OBJECT_PARENT: usize = 240;
const SPAWNER_ITEM_DISPLAY_NAME: usize = 32;
const SPAWNER_ITEM_THUMBNAIL_PATH: usize = 96;
const ENGINE_CURRENT_SPAWNER_THUMBNAIL: usize = 96;
const ENGINE_SPAWNER_THUMBNAIL: usize = 128;
const MAP_EDITOR_STATE: usize = 0;
const SPAWNER_ITEM_PATH: usize = 64;
const MAP_EDITOR_ACTIVE_TOOL: usize = 172;
const LEVEL_TITLE: usize = 33;
const LEVEL_PATH: usize = 355;
const LEVEL_ID: usize = 0;
const CAMPAIGN_ID: usize = 0;
const CAMPAIGN_LEVELS: usize = 928;
const GROUP_CHILDREN: usize = 648;
const CHILD_DIRECT_PTR: usize = 0;
const MODEL_VERTICES: usize = 8;
const VERT_SORTABLE_ID: usize = 12;
const VERT_SORTABLE_VERT: usize = 0;
const SIMPLIFY_MODEL_VERTICES: usize = 0;
const MODEL_FACES: usize = 200;
const EDGE_SORTABLE_ID: usize = 8;
const EDGE_SORTABLE_VERTS: usize = 0;
const HALF_EDGE_VERT: usize = 0;
const IM_GUI_INPUT_TEXT_CALLBACK_DATA_USER_DATA: usize = 8;
const IM_GUI_INPUT_TEXT_CALLBACK_DATA_SELECTION_START: usize = 48;
const IM_GUI_INPUT_TEXT_CALLBACK_DATA_SELECTION_END: usize = 52;
const MOD_INSTANCE_ITEMS: usize = 9016;
const ITEM_CATEGORY: usize = 129;
const SPAWNER_ITEM_MOD_SOURCE_TITLE: usize = 0;
const MOD_INSTANCE_NAME: usize = 361;
const ITEM_TITLE: usize = 0;
const ITEM_PATH: usize = 258;
const ITEM_THUMBNAIL: usize = 515;
const GRAPHICS_SDL_WINDOW: usize = 184;
const GRAPHICS_QUEUED_SCREENSHOT: usize = 248;
const OBJECT_EDITOR_VISIBLE: usize = 88;
const GRAPHICS_RENDER_DIMS: usize = 1756;
const GRAPHICS_POST_EFFECTS: usize = 196;
const POST_EFFECTS_TEMP_SCREEN_TEX: usize = 0;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const ENGINE_ACTIVE_SCREEN_START: usize = 4584;
const ENGINE_ACTIVE_SCREEN_END: usize = 4592;
const IM_GUI_SIZE_CALLBACK_DATA_CURRENT_SIZE: usize = 16;
const IM_GUI_SIZE_CALLBACK_DATA_DESIRED_SIZE: usize = 24;
const ENGINE_CURRENT_ENGINE_STATE: usize = 368;
const ENGINE_STATE_TYPE: usize = 0;
const ONLINE_EVERYONE_BUILDS: usize = 5530;
const ONLINE_BUILDERS_MAY_SAVE: usize = 5529;
const ONLINE_EDIT_CHAT: usize = 5528;
const ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING: usize = 83;
const ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED: usize = 85;
const ENGINE_CHECK_SAVE_LEVEL_CHANGES_LAST_RESULT: usize = 86;
const KEYBOARD_KEYS: usize = 8;
const PAIR_SECOND_4: usize = 4;
const KEY_STATUS_DOWN: usize = 0;
const PAIR_FIRST_3: usize = 0;
const INPUT_IGNORE_MOUSE_FRAME: usize = 16;
const SCENE_GRAPH_SKY: usize = 48;
const SKY_DOME_TEXTURE_NAME: usize = 2912;
const SCENE_GRAPH_TERRAIN_OBJECT: usize = 264;
const IM_GUI_TEXT_FILTER_INPUT_BUF: usize = 0;
const PAIR_SECOND_5: usize = 32;
const PAIR_FIRST_4: usize = 0;
const LEVEL_NAV_MESH_PARAMETERS: usize = 52;
const NAV_MESH_PARAMETERS_GENERATE: usize = 0;
const NAV_MESH_PARAMETERS_M_CELL_SIZE: usize = 4;
const GRAPHICS_NAV_MESH_OUT_OF_DATE: usize = 1720;
const NAV_MESH_PARAMETERS_M_CELL_HEIGHT: usize = 8;
const NAV_MESH_PARAMETERS_M_AGENT_HEIGHT: usize = 12;
const NAV_MESH_PARAMETERS_M_AGENT_RADIUS: usize = 16;
const NAV_MESH_PARAMETERS_M_AGENT_MAX_CLIMB: usize = 20;
const NAV_MESH_PARAMETERS_M_AGENT_MAX_SLOPE: usize = 24;
const LEVEL_AS_CONTEXTS: usize = 24;
const HOOKED_AS_CONTEXT_CONTEXT_NAME: usize = 4192;
const HOOKED_AS_CONTEXT_CTX: usize = 4224;
const HOOKED_AS_CONTEXT_AS_FUNCS: usize = 0;
const MENU: usize = 72;
const LEVEL_LOADING_SCREEN: usize = 80;
const LOADING_SCREEN_IMAGE: usize = 0;
const SCENE_GRAPH_PRIMARY_LIGHT: usize = 0;
const SCENE_LIGHT_POS: usize = 0;
const MAP_EDITOR_SKY_EDITOR: usize = 176;
const SKY_EDITOR_M_SUN_COLOR_ANGLE: usize = 68;
const SKY_EDITOR_M_SUN_ANGULAR_RAD: usize = 60;
const SKY_SKY_ROTATION: usize = 2976;
const GRAPHICS_HDR_WHITE_POINT: usize = 988;
const GRAPHICS_HDR_BLACK_POINT: usize = 992;
const GRAPHICS_HDR_BLOOM_MULT: usize = 996;
const SCENE_GRAPH_FOG_AMOUNT: usize = 700;
const OBJECT_OBJ_FILE: usize = 144;
const SCENE_GRAPH_COLLIDE_OBJECTS: usize = 13144;
const ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM: usize = 1016;
const ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY: usize = 1068;
const RAY_RESULT_CALLBACK_M_COLLISION_OBJECT: usize = 16;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const SIMPLE_RAY_TRI_RESULT_CALLBACK_M_OBJECT: usize = 64;
const BULLET_OBJECT_OWNER_OBJECT: usize = 208;
const COLLISION_HIT_WHAT: usize = 8;
const COLLISION_HIT_WHERE: usize = 32;
const SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_POS: usize = 52;
const SIMPLE_RAY_TRI_RESULT_CALLBACK_M_TRI: usize = 48;
const COLLISION_HIT_HOW: usize = 16;
const HALF_EDGE_ID: usize = 48;
const SIMPLIFY_MODEL_OLD_VERT_ID: usize = 96;
const HALF_EDGE_NEXT: usize = 32;
const HALF_EDGE_TWIN: usize = 24;
const ENV_OBJECT_LEDGE_LINES: usize = 1040;
const ENGINE_WAITING_FOR_INPUT: usize = 6648;
const ONLINE_HOST_STARTED_LEVEL: usize = 2728;
const TIMER_GAME_TIME: usize = 16;
const PLAYER_STATE_OBJECT_ID: usize = 56;
const MOVEMENT_OBJECT_AS_CONTEXT: usize = 1056;
const AS_CONTEXT_MODULE: usize = 4488;
const LEVEL_SHOWING_RESULTS: usize = 48;
const CHAT_MESSAGE_MESSAGE: usize = 8;
const ONLINE_COMPRESSION_LEVEL: usize = 0;
const PEER_CURRENT_PING_DELTA: usize = 68;
const CONNECTION_STATUS_MS_PING: usize = 0;
const CONNECTION_STATUS_IN_BYTES_PER_SEC: usize = 24;
const CONNECTION_STATUS_OUT_BYTES_PER_SEC: usize = 16;
const CONNECTION_STATUS_CONNECTION_QUALITY_REMOTE: usize = 8;
const PLAYER_STATE_PLAYERNAME: usize = 24;
const PLAYER_STATE_PING: usize = 60;
const PLAYER_STATE_CONTROLLER_ID: usize = 64;
const PLAYER_STATE_CAMERA_ID: usize = 68;
const PEER_CONN_ID: usize = 1;
const PEER_PEER_ID: usize = 0;
const MOVEMENT_OBJECT_CONTROLLER_ID: usize = 1208;
const MOVEMENT_OBJECT_CONTROLLED: usize = 792;
const MOVEMENT_OBJECT_CAMERA_ID: usize = 1212;
const MOVEMENT_OBJECT_NET_BUFFER: usize = 1592;
const MOVEMENT_OBJECT_VELOCITY: usize = 1504;
const RIGGED_OBJECT_UPDATE_CAMERA_POS: usize = 2292;
const ENGINE_STATE_PATH: usize = 40;
const ENGINE_STATE_ID: usize = 8;
const ENGINE_STATE_HISTORY: usize = 6656;
const ENGINE_SAVE_FILE: usize = 256;
const SAVED_LEVEL_CAMPAIGN_ID: usize = 0;
const SAVED_LEVEL_SAVE_CATEGORY: usize = 32;
const SAVED_LEVEL_SAVE_NAME: usize = 64;
const PAIR_FIRST_5: usize = 0;
const PAIR_SECOND_6: usize = 32;
const PAIR_FIRST_6: usize = 0;
const PAIR_SECOND_7: usize = 32;
const SCENE_GRAPH_SANITY_LIST: usize = 32544;
const PAIR_FIRST_7: usize = 0;
const PAIR_SECOND_8: usize = 32;
const AS_CONTEXT_CURRENT_SCRIPT: usize = 12064;
const SCRIPT_FILE_FILE_PATH: usize = 72;
const SCRIPT_FILE_UNEXPANDED_CONTENTS: usize = 8;
const AS_CONTEXT_DBG: usize = 48;
const AS_CONTEXT_PROFILER: usize = 4392;
const AS_PROFILER_ENABLED: usize = 0;
const OBJECT_NAME: usize = 8;
const MOVEMENT_OBJECT_ACTOR_FILE_REF: usize = 1352;
const ACTOR_FILE_CHARACTER: usize = 88;
const PAIR_SECOND_9: usize = 8;
const JOYSTICK_STRUCT_SDL_JOYSTICK: usize = 0;
const PAIR_FIRST_8: usize = 0;
const JOYSTICK_STRUCT_PLAYER_INPUT: usize = 432;
const ONLINE_ONLINE_SESSION: usize = 2736;
const ONLINE_SESSION_PLAYER_STATES: usize = 448;
const PAIR_SECOND_10: usize = 8;
const PAIR_FIRST_9: usize = 0;
const MOD_INSTANCE_POSES: usize = 9088;
const POSE_NAME: usize = 0;
const POSE_PATH: usize = 66;
const ENV_OBJECT: u32 = 20u32;
const MOVEMENT_OBJECT: u32 = 21u32;
const HOTSPOT_OBJECT: u32 = 26u32;
const DECAL_OBJECT: u32 = 24u32;
const ITEM_OBJECT: u32 = 32u32;
const DYNAMIC_LIGHT_OBJECT: u32 = 37u32;
const SET_COLOR: u32 = 4u32;
const SET_OVERBRIGHT: u32 = 5u32;
const INFO: u32 = 4u32;
const IM_GUI_INPUT_TEXT_FLAGS_ENTER_RETURNS_TRUE: u32 = 32u32;
const CHECKBOX: u32 = 4u32;
const COLOR_PICKER: u32 = 3u32;
const DISPLAY_SLIDER: u32 = 2u32;
const TEXTFIELD: u32 = 1u32;
const PLACEHOLDER_OBJECT: u32 = 35u32;
const PREFAB: u32 = 43u32;
const PATH_POINT_OBJECT: u32 = 33u32;
const NAVMESH_CONNECTION_OBJECT: u32 = 40u32;
const AT_GRIP: u32 = 0u32;
const AT_SHEATHE: u32 = 1u32;
const NO_ERR: u32 = 0u32;
const ERROR: u32 = 16u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const PX_NOMIPMAP: u32 = 2u32;
const PX_NOREDUCE: u32 = 16u32;
const PX_NOCONVERT: u32 = 4u32;
const IM_GUI_COL_POPUP_BG: u32 = 4u32;
const K_IDLE: u32 = 1u32;
const ADD_ONCE: u32 = 0u32;
const K_ANY_PATH: u32 = 31u32;
const K_ENGINE_EDITOR_LEVEL_STATE: u32 = 2u32;
const IM_GUI_TREE_NODE_FLAGS_OPEN_ON_ARROW: u32 = 128u32;
const IM_GUI_TREE_NODE_FLAGS_OPEN_ON_DOUBLE_CLICK: u32 = 64u32;
const IM_GUI_TREE_NODE_FLAGS_SELECTED: u32 = 1u32;
const GROUP: u32 = 29u32;
const IM_GUI_TREE_NODE_FLAGS_LEAF: u32 = 256u32;
const IM_GUI_COL_TEXT: u32 = 0u32;
const IM_GUI_KEY_L_SHIFT: u32 = 22u32;
const IM_GUI_KEY_R_SHIFT: u32 = 23u32;
const K_PREVIEW_CAMERA: u32 = 2u32;
const IM_GUI_WINDOW_FLAGS_NO_SCROLLBAR: u32 = 8u32;
const IM_GUI_WINDOW_FLAGS_NO_FOCUS_ON_APPEARING: u32 = 4096u32;
const K_WINDOW: u32 = 0u32;
const K_VIEWPORT: u32 = 0u32;
const K_FINAL: u32 = 1u32;
const K_STATIC_AND_DYNAMIC: u32 = 1u32;
const K_SAVE_IN_PLACE: u32 = 0u32;
const IM_GUI_COND_APPEARING: u32 = 8u32;
const IM_GUI_WINDOW_FLAGS_NO_MOVE: u32 = 4u32;
const IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE: u32 = 64u32;
const IM_GUI_KEY_ESCAPE: u32 = 14u32;
const SDLK_Z: u32 = 122u32;
const SDLK_CAPSLOCK: u32 = 1073741881u32;
const K_IN_GAME: u32 = 0u32;
const K_NEW_LEVEL: u32 = 44u32;
const K_OPEN_LEVEL: u32 = 45u32;
const K_QUIT: u32 = 0u32;
const IMGST_MENU: u32 = 0u32;
const K_SAVE_LEVEL: u32 = 19u32;
const K_SAVE_LEVEL_AS: u32 = 20u32;
const K_SAVE_AS: u32 = 1u32;
const K_UNDO: u32 = 21u32;
const K_REDO: u32 = 22u32;
const K_CUT: u32 = 23u32;
const K_COPY: u32 = 25u32;
const K_PASTE: u32 = 24u32;
const K_SELECT_ALL: u32 = 34u32;
const K_DESELECT_ALL: u32 = 33u32;
const NAVMESH_HINT_OBJECT: u32 = 38u32;
const NAVMESH_REGION_OBJECT: u32 = 39u32;
const IM_GUI_ITEM_FLAGS_DISABLED: u32 = 4u32;
const IM_GUI_STYLE_VAR_ALPHA: u32 = 0u32;
const K_OPEN_CUSTOM_EDITOR: u32 = 51u32;
const K_FRAME_SELECTED: u32 = 46u32;
const K_GROUP: u32 = 30u32;
const K_UNGROUP: u32 = 31u32;
const K_SAVE_SELECTED_ITEMS: u32 = 18u32;
const K_MAKE_SELECTED_CHARACTER_SAVED_CORPSE: u32 = 49u32;
const K_REVIVE_SELECTED_CHARACTER_AND_UNSAVE_CORPSE: u32 = 50u32;
const IM_GUI_INPUT_TEXT_FLAGS_AUTO_SELECT_ALL: u32 = 16u32;
const K_SCENEGRAPH: u32 = 12u32;
const K_EDIT_SCRIPT_PARAMS: u32 = 8u32;
const K_EDIT_COLOR: u32 = 10u32;
const IM_GUI_COND_ALWAYS: u32 = 1u32;
const SDLK_1: u32 = 49u32;
const SDLK_9: u32 = 57u32;
const IM_GUI_KEY_ENTER: u32 = 13u32;
const IM_GUI_COND_FIRST_USE_EVER: u32 = 4u32;
const DELETE_ON_DRAW: u32 = 0u32;
const DD_XRAY: u32 = 1u32;
const SDL_SCANCODE_B: u32 = 5u32;
const KIMF_LEVEL_EDITOR_GENERAL: u32 = 4u32;
const SDL_SCANCODE_V: u32 = 25u32;
const FADE: u32 = 2u32;
const IM_GUI_WINDOW_FLAGS_NO_RESIZE: u32 = 2u32;
const IM_GUI_WINDOW_FLAGS_NO_TITLE_BAR: u32 = 1u32;
const IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS: u32 = 256u32;
const IM_GUI_WINDOW_FLAGS_NO_INPUTS: u32 = 786944u32;
const IM_GUI_WINDOW_FLAGS_NO_COLLAPSE: u32 = 32u32;
const IM_GUI_COL_WINDOW_BG: u32 = 2u32;
const IM_GUI_COL_BORDER: u32 = 5u32;
const IM_GUI_WINDOW_FLAGS_NO_NAV: u32 = 786432u32;
const IM_GUI_WINDOW_FLAGS_NO_DECORATION: u32 = 43u32;
const SDLK_RETURN: u32 = 13u32;
const KIMF_ANY: u32 = 268435455u32;
const IM_GUI_TABLE_FLAGS_BORDERS_OUTER: u32 = 1280u32;
const IM_GUI_TABLE_FLAGS_BORDERS_V: u32 = 1536u32;
const IM_GUI_TABLE_FLAGS_ROW_BG: u32 = 64u32;
const IM_GUI_TABLE_FLAGS_RESIZABLE: u32 = 1u32;
const IM_GUI_TABLE_FLAGS_REORDERABLE: u32 = 2u32;
const IM_GUI_TABLE_COLUMN_FLAGS_WIDTH_STRETCH: u32 = 8u32;
const IM_GUI_TABLE_COLUMN_FLAGS_WIDTH_FIXED: u32 = 16u32;
const IM_PLOT_COLORMAP_COOL: u32 = 7u32;
const ASSET_TYPE_FINAL: u32 = 29u32;
const SPAM: u32 = 1u32;
const DEBUG: u32 = 2u32;
const WARNING: u32 = 8u32;
const FATAL: u32 = 32u32;
const IM_GUI_INPUT_TEXT_FLAGS_READ_ONLY: u32 = 16384u32;
const IM_GUI_INPUT_TEXT_FLAGS_CALLBACK_ALWAYS: u32 = 256u32;
const IM_GUI_COL_BUTTON: u32 = 21u32;
const IM_GUI_STYLE_VAR_BUTTON_TEXT_ALIGN: u32 = 23u32;
const IM_GUI_STYLE_VAR_FRAME_PADDING: u32 = 11u32;
const IM_GUI_BUTTON_FLAGS_ALIGN_TEXT_BASE_LINE: u32 = 32768u32;
const IM_GUI_WINDOW_FLAGS_ALWAYS_VERTICAL_SCROLLBAR: u32 = 16384u32;
const IM_GUI_WINDOW_FLAGS_ALWAYS_HORIZONTAL_SCROLLBAR: u32 = 32768u32;

// operator*

// operator/

// operator+

// operator-
pub(crate) unsafe extern "C" fn sub(output: Ptr, lhs: Ptr, rhs: Ptr) -> Ptr {
    unsafe {
        ffi::init_im_vec2(
            output,
            *lhs.add(IM_VEC2_X).cast::<f32>() - *rhs.add(IM_VEC2_X).cast::<f32>(),
            *lhs.add(IM_VEC2_Y).cast::<f32>() - *rhs.add(IM_VEC2_Y).cast::<f32>(),
        );
        output
    }
}

// operator*

// operator/

// operator*=

// operator/=

// operator+=

// operator-=

// operator*=

// operator/=

// operator+

// operator-

// operator*

// IsWritingOnlineChat
pub(crate) unsafe extern "C" fn is_writing_online_chat() -> bool {
    unsafe {
        *ffi::global_show_chat().cast::<bool>() && *ffi::global_write_to_chat().cast::<bool>()
    }
}

// open_url
pub(crate) unsafe extern "C" fn open_url(_url: Ptr) {
    unsafe {
        ffi::display_error(
            c_text(c"Error"),
            c_text(c"Browser open is not yet implemented on this OS"),
        );
    }
}

// GetObjColor
pub(crate) unsafe fn get_obj_color(obj: Ptr) -> crate::view::Components<4> {
    unsafe {
        let color_storage = std::pin::pin!(Storage::<16>::new(None));
        let color = color_storage.create(|dst| {
            (view::Components::<4>::splat(1.0f32)).store(dst);
        });
        {
            match ffi::object_get_type(obj) as i32 {
                key if key == (ENV_OBJECT as i32) => {
                    let tmp = std::pin::pin!(Storage::<16>::new(None));
                    view::Components::<4>::load(tmp.create(|dst| {
                        (view::Components::<4>([0.8_f32, 0.8_f32, 1.0f32, 1.0f32])).store(dst);
                    }))
                    .store(color);
                }
                key if key == (MOVEMENT_OBJECT as i32) => {
                    let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                    view::Components::<4>::load(tmp_2.create(|dst| {
                        (view::Components::<4>([1.0f32, 0.8_f32, 0.8_f32, 1.0f32])).store(dst);
                    }))
                    .store(color);
                }
                key if key == (HOTSPOT_OBJECT as i32) => {
                    let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                    view::Components::<4>::load(tmp_3.create(|dst| {
                        (view::Components::<4>([1.0f32, 1.0f32, 0.8_f32, 1.0f32])).store(dst);
                    }))
                    .store(color);
                }
                key if key == (DECAL_OBJECT as i32) => {
                    let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                    view::Components::<4>::load(tmp_4.create(|dst| {
                        (view::Components::<4>([0.8_f32, 1.0f32, 0.8_f32, 1.0f32])).store(dst);
                    }))
                    .store(color);
                }
                _ => {
                    let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                    view::Components::<4>::load(tmp_5.create(|dst| {
                        (view::Components::<4>([0.9_f32, 0.9_f32, 0.9_f32, 1.0f32])).store(dst);
                    }))
                    .store(color);
                }
            }
        }
        if *obj.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>() {
            {
                let place = color.wrapping_offset((3i32 as isize).wrapping_mul(4));
                *place.cast::<f32>() = *place.cast::<f32>() * 0.5f32;
            };
        }
        crate::view::Components::<4>::load(color)
    }
}

// ParseDetails
pub(crate) unsafe extern "C" fn parse_details(str_value: Ptr, results: Ptr) -> i32 {
    unsafe {
        // return 0 on success, -1 on failure
        let mut last_break: i32 = 1i32.wrapping_neg();
        let mut last_colon: i32 = 1i32.wrapping_neg();
        {
            let mut index: i32 = 0i32;
            'cycle_1: loop {
                {
                    if (*(array_element::<1>(str_value, index as isize)).cast::<i8>() as i32)
                        == (58i8 as i32)
                    {
                        last_colon = index;
                    }
                    if ((*(array_element::<1>(str_value, index as isize)).cast::<i8>() as i32)
                        == (32i8 as i32))
                        && (index == last_break.wrapping_add(1i32))
                    {
                        last_break = index;
                    }
                    if ((*(array_element::<1>(str_value, index as isize)).cast::<i8>() as i32)
                        == (44i8 as i32))
                        || ((*(array_element::<1>(str_value, index as isize)).cast::<i8>() as i32)
                            == (0i8 as i32))
                    {
                        if last_colon <= last_break {
                            return 1i32.wrapping_neg();
                        }
                        let token: Ptr =
                            array_element::<1>(str_value, last_break.wrapping_add(1i32) as isize);
                        let token_len: i32 = last_colon.wrapping_sub(last_break).wrapping_sub(1i32);
                        let val: f32 = ffi::atof(array_element::<1>(
                            str_value,
                            last_colon.wrapping_add(1i32) as isize,
                        )) as f32;
                        {
                            match token_len {
                                3i32 => {
                                    if ffi::strncmp(token, c_text(c"min"), 3i32 as u64) == 0i32 {
                                        *results.cast::<f32>() = val;
                                    } else {
                                        if ffi::strncmp(token, c_text(c"max"), 3i32 as u64) == 0i32
                                        {
                                            *results.wrapping_add(4).cast::<f32>() = val;
                                        } else {
                                            return 1i32.wrapping_neg();
                                        }
                                    }
                                }
                                4i32 => {
                                    if ffi::strncmp(token, c_text(c"step"), 4i32 as u64) == 0i32 {
                                        *results.wrapping_add(8).cast::<f32>() = val;
                                    } else {
                                        return 1i32.wrapping_neg();
                                    }
                                }
                                9i32 => {
                                    if ffi::strncmp(token, c_text(c"text_mult"), 9i32 as u64)
                                        == 0i32
                                    {
                                        *results.wrapping_add(12).cast::<f32>() = val;
                                    } else {
                                        return 1i32.wrapping_neg();
                                    }
                                }
                                _ => {
                                    return 1i32.wrapping_neg();
                                }
                            }
                        }
                        last_break = index;
                    }
                    if (*(array_element::<1>(str_value, index as isize)).cast::<i8>() as i32)
                        == (0i8 as i32)
                    {
                        break 'cycle_1;
                    }
                }
                index = index.wrapping_add(1i32);
            }
        }
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    if *(array_element::<4>(results, i as isize)).cast::<f32>()
                        == 3.402_823_5E38_f32
                    {
                        return 1i32.wrapping_neg();
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        0i32
    }
}

// DrawColorPicker
pub(crate) unsafe extern "C" fn draw_color_picker(
    selected: Ptr,
    selected_count: u32,
    scenegraph: Ptr,
) {
    unsafe {
        let me: Ptr = *scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>();
        let mut color_changed: bool = false;
        let color_storage = std::pin::pin!(Storage::<16>::new(None));
        let color = color_storage.create(|dst| {
            (view::Components::<4>([0.0, 0.0, 0.0, 1.0])).store(dst);
        });
        crate::gui::dimgui::format::text("Color history");
        ffi::im_gui_begin_group();
        {
            let mut i: i32 = 0i32;
            while i < 20i32 {
                {
                    let col_storage = std::pin::pin!(Storage::<16>::new(None));
                    let col = col_storage.create(|dst| {
                        ffi::map_editor_get_color_history_index(dst, me, i);
                    });
                    let im_col_storage = std::pin::pin!(Storage::<16>::new(None));
                    let im_col = im_col_storage.create(|dst| {
                        ffi::init_im_vec4(
                            dst,
                            *col.wrapping_add(0).cast::<f32>(),
                            *col.wrapping_add(4).cast::<f32>(),
                            *col.wrapping_add(8).cast::<f32>(),
                            *col.wrapping_add(12).cast::<f32>(),
                        );
                    });
                    ffi::im_gui_push_id(i);
                    if ffi::im_gui_color_button(c_text(c"##histcolbutt"), im_col, false as i32) {
                        *color.wrapping_add(0).cast::<f32>() = *im_col.add(IM_VEC4_X).cast::<f32>();
                        *color.wrapping_add(4).cast::<f32>() = *im_col.add(IM_VEC4_Y).cast::<f32>();
                        *color.wrapping_add(8).cast::<f32>() = *im_col.add(IM_VEC4_Z).cast::<f32>();
                        color_changed = true;
                    }
                    ffi::im_gui_pop_id();
                    if (i == 0i32) || (i.wrapping_add(1i32).wrapping_rem(10i32) != 0i32) {
                        ffi::im_gui_same_line(0i32 as f32, 1i32.wrapping_neg() as f32);
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::im_gui_end_group();
        // Show color picker if no objects are selected
        let mut only_movement_objects_selected: bool = selected_count != (0i32 as u32);
        {
            let mut selected_i: u32 = 0i32 as u32;
            'cycle_2: while selected_i < selected_count {
                {
                    if (ffi::object_get_type(
                        *(array_element::<8>(selected, selected_i as isize)).cast::<Ptr>(),
                    ) as i32)
                        != (MOVEMENT_OBJECT as i32)
                    {
                        only_movement_objects_selected = false;
                        break 'cycle_2;
                    }
                }
                selected_i = selected_i.wrapping_add(1u32);
            }
        }
        let max_palettes: u64 = 24i32 as u64;
        let labeled_colors_storage = std::pin::pin!(Storage::<192>::new(None));
        let labeled_colors = labeled_colors_storage.zeroed();
        let mut labeled_color_count: u32 = 0i32 as u32;
        if only_movement_objects_selected {
            static mut palette_index: i32 = 0i32;
            let _max_palette_index: i32 = 0i32;
            {
                let mut selected_i_2: u32 = 0i32 as u32;
                while selected_i_2 < selected_count {
                    {
                        let mo: Ptr =
                            *(array_element::<8>(selected, selected_i_2 as isize)).cast::<Ptr>();
                        let palette: Ptr = ffi::movement_object_get_palette(mo);
                        {
                            let range3: Ptr = palette;
                            let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3 = begin3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<48>(range3).first);
                            });
                            let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3 = end3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<48>(range3).last);
                            });
                            while view::cursor(begin3) != view::cursor(end3) {
                                {
                                    let i_2: Ptr = view::cursor(begin3);
                                    {
                                        let labeled_color: Ptr = i_2;
                                        let mut found: bool = false;
                                        {
                                            let mut palette_i: u32 = 0i32 as u32;
                                            'cycle_5: while palette_i < labeled_color_count {
                                                {
                                                    if ffi::strcmp(
                                                        *(array_element::<8>(
                                                            labeled_colors,
                                                            palette_i as isize,
                                                        ))
                                                        .cast::<Ptr>(),
                                                        view::characters(
                                                            labeled_color.add(LABELED_COLOR_LABEL),
                                                        )
                                                        .first,
                                                    ) == 0i32
                                                    {
                                                        found = true;
                                                        break 'cycle_5;
                                                    }
                                                }
                                                palette_i = palette_i.wrapping_add(1u32);
                                            }
                                        }
                                        if !found {
                                            if (labeled_color_count as u64) < max_palettes {
                                                *(array_element::<8>(
                                                    labeled_colors,
                                                    labeled_color_count as isize,
                                                ))
                                                .cast::<Ptr>() = view::characters(
                                                    labeled_color.add(LABELED_COLOR_LABEL),
                                                )
                                                .first;
                                                labeled_color_count =
                                                    labeled_color_count.wrapping_add(1u32);
                                            }
                                        }
                                    }
                                }
                                view::advance_cursor(begin3, 48);
                            }
                        }
                    }
                    selected_i_2 = selected_i_2.wrapping_add(1u32);
                }
            }
            if labeled_color_count != (0i32 as u32) {
                {
                    palette_index = crate::math::scalar::minimum::<i32>(
                        palette_index,
                        (labeled_color_count as i32).wrapping_sub(1i32),
                    );
                }
                let dropdown_text_storage = std::pin::pin!(Storage::<512>::new(None));
                let dropdown_text = dropdown_text_storage.zeroed();
                let mut dropdown_text_length: u64 = 0i32 as u64;
                {
                    let mut i_3: u32 = 0i32 as u32;
                    while i_3 < labeled_color_count {
                        {
                            ffi::strcpy(
                                array_element::<1>(dropdown_text, dropdown_text_length as isize),
                                *(array_element::<8>(labeled_colors, i_3 as isize)).cast::<Ptr>(),
                            );
                            dropdown_text_length = dropdown_text_length.wrapping_add(
                                (ffi::strlen(
                                    *(array_element::<8>(labeled_colors, i_3 as isize))
                                        .cast::<Ptr>(),
                                ))
                                .wrapping_add(1i32 as u64),
                            );
                        }
                        i_3 = i_3.wrapping_add(1u32);
                    }
                }
                *(array_element::<1>(dropdown_text, dropdown_text_length as isize)).cast::<i8>() =
                    0i8;
                ffi::im_gui_combo(
                    c_text(c"Palette"),
                    (&raw mut palette_index).cast::<u8>(),
                    dropdown_text,
                );
                'nested_palette_search: {
                    if !color_changed {
                        {
                            let mut selected_i_3: u32 = 0i32 as u32;
                            while selected_i_3 < selected_count {
                                {
                                    let mo_2: Ptr =
                                        *(array_element::<8>(selected, selected_i_3 as isize))
                                            .cast::<Ptr>();
                                    let palette_2: Ptr = ffi::movement_object_get_palette(mo_2);
                                    {
                                        let range5: Ptr = palette_2;
                                        let begin5_storage =
                                            std::pin::pin!(Storage::<8>::new(None));
                                        let begin5 = begin5_storage.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<48>(range5).first,
                                            );
                                        });
                                        let end5_storage = std::pin::pin!(Storage::<8>::new(None));
                                        let end5 = end5_storage.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<48>(range5).last,
                                            );
                                        });
                                        while view::cursor(begin5) != view::cursor(end5) {
                                            {
                                                let i_4: Ptr = view::cursor(begin5);
                                                {
                                                    let labeled_color_2: Ptr = i_4;
                                                    let _found_2: bool = false;
                                                    if ffi::strcmp(
                                                        *(array_element::<8>(
                                                            labeled_colors,
                                                            palette_index as isize,
                                                        ))
                                                        .cast::<Ptr>(),
                                                        view::characters(
                                                            labeled_color_2
                                                                .add(LABELED_COLOR_LABEL),
                                                        )
                                                        .first,
                                                    ) == 0i32
                                                    {
                                                        ffi::vec4_assign(
                                                            color,
                                                            labeled_color_2
                                                                .add(LABELED_COLOR_COLOR),
                                                        );
                                                        break 'nested_palette_search;
                                                    }
                                                }
                                            }
                                            view::advance_cursor(begin5, 48);
                                        }
                                    }
                                }
                                selected_i_3 = selected_i_3.wrapping_add(1u32);
                            }
                        }
                    }
                }
                if ffi::color_picker(
                    color.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                    NULL,
                    false,
                    false,
                ) || color_changed
                {
                    if !color_changed {
                        {
                            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::map_editor_add_color_to_history(
                                me,
                                crate::view::Components::<4>::load(tmp_2.create(|dst| {
                                    copy_bytes(color, dst, 16);
                                })),
                            );
                        }
                    }
                    {
                        let mut selected_i_4: u32 = 0i32 as u32;
                        while selected_i_4 < selected_count {
                            {
                                let mo_3: Ptr =
                                    *(array_element::<8>(selected, selected_i_4 as isize))
                                        .cast::<Ptr>();
                                let palette_3: Ptr = ffi::movement_object_get_palette(mo_3);
                                let _found_3: bool = false;
                                {
                                    let mut i_5: u64 = 0i32 as u64;
                                    let len: u64 = view::elements::<48>(palette_3).len();
                                    'cycle_10: while i_5 < len {
                                        {
                                            let labeled_color_3: Ptr =
                                                ffi::vector_at(palette_3, i_5);
                                            if ffi::strcmp(
                                                *(array_element::<8>(
                                                    labeled_colors,
                                                    palette_index as isize,
                                                ))
                                                .cast::<Ptr>(),
                                                view::characters(
                                                    labeled_color_3.add(LABELED_COLOR_LABEL),
                                                )
                                                .first,
                                            ) == 0i32
                                            {
                                                {
                                                    let tmp_3 =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    view::Components::<3>::load(tmp_3.create(|dst|{ffi::vec4_xyz(dst, color);})).store(labeled_color_3.add(LABELED_COLOR_COLOR));
                                                }
                                                ffi::movement_object_apply_palette(mo_3, palette_3);
                                                break 'cycle_10;
                                            }
                                        }
                                        i_5 = i_5.wrapping_add(1u64);
                                    }
                                }
                            }
                            selected_i_4 = selected_i_4.wrapping_add(1u32);
                        }
                    }
                }
            }
        } else {
            let mut overbright: f32 = 0.0f32;
            if !color_changed {
                {
                    let mut i_6: u32 = 0i32 as u32;
                    'cycle_11: while i_6 < selected_count {
                        {
                            if (ffi::object_get_type(
                                *(array_element::<8>(selected, i_6 as isize)).cast::<Ptr>(),
                            ) as i32)
                                == (ENV_OBJECT as i32)
                            {
                                ffi::vec4_assign(
                                    color,
                                    ffi::env_object_get_color_tint(
                                        *(array_element::<8>(selected, i_6 as isize)).cast::<Ptr>(),
                                    ),
                                );
                                overbright = *(ffi::env_object_get_overbright(
                                    *(array_element::<8>(selected, i_6 as isize)).cast::<Ptr>(),
                                ))
                                .cast::<f32>();
                                break 'cycle_11;
                            } else {
                                if (ffi::object_get_type(
                                    *(array_element::<8>(selected, i_6 as isize)).cast::<Ptr>(),
                                ) as i32)
                                    == (ITEM_OBJECT as i32)
                                {
                                    ffi::vec4_assign(
                                        color,
                                        ffi::item_object_get_color_tint(
                                            *(array_element::<8>(selected, i_6 as isize))
                                                .cast::<Ptr>(),
                                        ),
                                    );
                                    overbright = *(ffi::item_object_get_overbright(
                                        *(array_element::<8>(selected, i_6 as isize)).cast::<Ptr>(),
                                    ))
                                    .cast::<f32>();
                                    break 'cycle_11;
                                } else {
                                    if (ffi::object_get_type(
                                        *(array_element::<8>(selected, i_6 as isize)).cast::<Ptr>(),
                                    ) as i32)
                                        == (DECAL_OBJECT as i32)
                                    {
                                        ffi::vec4_assign(
                                            color,
                                            ((*(array_element::<8>(selected, i_6 as isize))
                                                .cast::<Ptr>())
                                            .add(DECAL_OBJECT_COLOR_TINT_COMPONENT))
                                            .add(COLOR_TINT_COMPONENT_TINT),
                                        );
                                        overbright =
                                            *(((*(array_element::<8>(selected, i_6 as isize))
                                                .cast::<Ptr>())
                                            .add(DECAL_OBJECT_COLOR_TINT_COMPONENT))
                                            .add(COLOR_TINT_COMPONENT_OVERBRIGHT))
                                            .cast::<f32>();
                                        break 'cycle_11;
                                    } else {
                                        if (ffi::object_get_type(
                                            *(array_element::<8>(selected, i_6 as isize))
                                                .cast::<Ptr>(),
                                        ) as i32)
                                            == (DYNAMIC_LIGHT_OBJECT as i32)
                                        {
                                            {
                                                let tmp_4 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                ffi::vec4_assign(
                                                    color,
                                                    tmp_4.create(|dst| {
                                                        ffi::dynamic_light_object_get_tint(
                                                            *(array_element::<8>(
                                                                selected,
                                                                i_6 as isize,
                                                            ))
                                                            .cast::<Ptr>(),
                                                        )
                                                        .store(dst);
                                                    }),
                                                );
                                            }
                                            overbright = ffi::dynamic_light_object_get_overbright(
                                                *(array_element::<8>(selected, i_6 as isize))
                                                    .cast::<Ptr>(),
                                            );
                                        }
                                    }
                                }
                            }
                        }
                        i_6 = i_6.wrapping_add(1u32);
                    }
                }
            }
            if ffi::color_picker(
                color.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                (&raw mut overbright).cast::<u8>(),
                false,
                true,
            ) || color_changed
            {
                if !color_changed {
                    {
                        let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::map_editor_add_color_to_history(
                            me,
                            crate::view::Components::<4>::load(tmp_5.create(|dst| {
                                copy_bytes(color, dst, 16);
                            })),
                        );
                    }
                }
                {
                    let range3_2: Ptr = scenegraph.add(SCENE_GRAPH_OBJECTS);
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
                                if ffi::object_selected(obj) != 0u32 {
                                    if (ffi::object_get_type(obj) as i32) == (ENV_OBJECT as i32) {
                                        let eo: Ptr = obj;
                                        ffi::object_receive_object_message(eo, SET_COLOR, color);
                                        ffi::object_receive_object_message_2(
                                            eo,
                                            SET_OVERBRIGHT,
                                            (&raw mut overbright).cast::<u8>(),
                                        );
                                    }
                                    if (ffi::object_get_type(obj) as i32) == (ITEM_OBJECT as i32) {
                                        let io: Ptr = obj;
                                        ffi::object_receive_object_message(io, SET_COLOR, color);
                                        ffi::object_receive_object_message_2(
                                            io,
                                            SET_OVERBRIGHT,
                                            (&raw mut overbright).cast::<u8>(),
                                        );
                                    }
                                    if (ffi::object_get_type(obj) as i32) == (DECAL_OBJECT as i32) {
                                        let decalo: Ptr = obj;
                                        ffi::object_receive_object_message(
                                            decalo, SET_COLOR, color,
                                        );
                                        ffi::object_receive_object_message_2(
                                            decalo,
                                            SET_OVERBRIGHT,
                                            (&raw mut overbright).cast::<u8>(),
                                        );
                                    }
                                    if (ffi::object_get_type(obj) as i32)
                                        == (DYNAMIC_LIGHT_OBJECT as i32)
                                    {
                                        let dlo: Ptr = obj;
                                        ffi::object_receive_object_message(dlo, SET_COLOR, color);
                                        ffi::object_receive_object_message_2(
                                            dlo,
                                            SET_OVERBRIGHT,
                                            (&raw mut overbright).cast::<u8>(),
                                        );
                                    }
                                }
                            }
                        }
                        view::advance_cursor(begin3_2, 8);
                    }
                }
                ffi::map_editor_queue_save_history_state(
                    *scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                );
            }
        }
    }
}

// DrawAudioDebug
pub(crate) unsafe extern "C" fn draw_audio_debug() {
    unsafe {
        let sound_sources_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let sound_sources = sound_sources_storage.create(|dst| {
            ffi::threaded_sound_get_current_sound_sources(
                dst,
                ffi::engine_get_sound(ffi::engine_instance()),
            );
        });
        if crate::gui::dimgui::format::tree(
            c_text(c"Sounds"),
            format!(
                "Sounds: {}",
                view::elements::<140>(sound_sources).len() as i32
            ),
        ) {
            {
                let range2: Ptr = sound_sources;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<140>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<140>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let ss: Ptr = view::cursor(begin2);
                        {
                            crate::gui::dimgui::format::text(format!(
                                "{} :{:.6} {:.6} {:.6}",
                                crate::gui::controls::string(ss.add(SOUND_SOURCE_INFO_NAME)),
                                *(ss.add(SOUND_SOURCE_INFO_POS)
                                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                .cast::<f32>() as f64,
                                *(ss.add(SOUND_SOURCE_INFO_POS)
                                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                .cast::<f32>() as f64,
                                *(ss.add(SOUND_SOURCE_INFO_POS)
                                    .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                .cast::<f32>() as f64
                            ));
                        }
                    }
                    view::advance_cursor(begin2, 140);
                }
            }
            ffi::im_gui_tree_pop();
        }
        if crate::gui::dimgui::format::tree(
            c_text(c"Handle Count"),
            format!(
                "Handle Count: {}",
                ffi::threaded_sound_get_sound_handle_count(ffi::engine_get_sound(
                    ffi::engine_instance()
                ),) as i32
            ),
        ) {
            let handles_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
            let handles = handles_storage.create(|dst| {
                ffi::threaded_sound_get_all_handles(
                    dst,
                    ffi::engine_get_sound(ffi::engine_instance()),
                );
            });
            let hit_storage = std::pin::pin!(Storage::<8>::new(None));
            let hit = hit_storage.create(|dst| {
                ffi::map_begin(dst, handles);
            });
            while {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    hit,
                    tmp_2.create(|dst| {
                        ffi::map_end(dst, handles);
                    }),
                )
            } {
                {
                    {
                        let tmp_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_4 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_5 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        crate::gui::dimgui::format::text(format!(
                            "{} {}: {}",
                            crate::gui::controls::string(
                                view::characters(tmp_3.create(|dst| {
                                    ffi::threaded_sound_get_id(
                                        dst,
                                        ffi::engine_get_sound(ffi::engine_instance()),
                                        ffi::rb_tree_iterator_get(hit).add(PAIR_FIRST),
                                    );
                                }))
                                .first
                            ),
                            crate::gui::controls::string(
                                view::characters(tmp_4.create(|dst| {
                                    ffi::threaded_sound_get_name(
                                        dst,
                                        ffi::engine_get_sound(ffi::engine_instance()),
                                        ffi::rb_tree_iterator_get(hit).add(PAIR_FIRST),
                                    );
                                }))
                                .first
                            ),
                            crate::gui::controls::string(
                                view::characters(tmp_5.create(|dst| {
                                    ffi::threaded_sound_get_type(
                                        dst,
                                        ffi::engine_get_sound(ffi::engine_instance()),
                                        ffi::rb_tree_iterator_get(hit).add(PAIR_FIRST),
                                    );
                                }))
                                .first
                            )
                        ));
                    }
                }
                {
                    let tmp = std::pin::pin!(Storage::<8>::new(None));
                    tmp.create(|dst| {
                        ffi::rb_tree_iterator_next(dst, hit, 0i32);
                    });
                }
            }
            ffi::im_gui_tree_pop();
        }
        crate::gui::dimgui::format::text(format!(
            "Sound Instances: {}",
            ffi::threaded_sound_get_sound_instance_count(ffi::engine_get_sound(
                ffi::engine_instance(),
            )) as i32
        ));
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            crate::gui::dimgui::format::text(format!(
                "Current Song: {}",
                crate::gui::controls::string(
                    view::characters(tmp_6.create(|dst| {
                        ffi::threaded_sound_get_song_name(
                            dst,
                            ffi::engine_get_sound(ffi::engine_instance()),
                        );
                    }))
                    .first
                )
            ));
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            crate::gui::dimgui::format::text(format!(
                "Current Song Type: {}",
                crate::gui::controls::string(
                    view::characters(tmp_7.create(|dst| {
                        ffi::threaded_sound_get_song_type(
                            dst,
                            ffi::engine_get_sound(ffi::engine_instance()),
                        );
                    }))
                    .first
                )
            ));
        }
        if {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::strmtch(
                view::characters(tmp_8.create(|dst| {
                    ffi::threaded_sound_get_song_type(
                        dst,
                        ffi::engine_get_sound(ffi::engine_instance()),
                    );
                }))
                .first,
                c_text(c"layered"),
            )
        } {
            let layers_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let layers = layers_storage.create(|dst| {
                ffi::threaded_sound_get_layer_names(
                    dst,
                    ffi::engine_get_sound(ffi::engine_instance()),
                );
            });
            if crate::gui::dimgui::format::tree(
                c_text(c"Layers"),
                format!("Layers: {}", view::elements::<32>(layers).len() as i32),
            ) {
                static mut v: f32 = 0.0f32;
                static ONCE_SELECTED_LAYER_NAME: OnceValue<32> =
                    OnceValue::new(Some(ffi::drop_basic_string));
                let selected_layer_name = ONCE_SELECTED_LAYER_NAME.get(|dst| {
                    ffi::init_basic_string(dst, c_text(c""));
                });
                {
                    let range3: Ptr = layers;
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<32>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<32>(range3).last);
                    });
                    while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let layer: Ptr = view::cursor(begin3);
                            {
                                let layer_gain: f32 = ffi::threaded_sound_get_layer_gain(
                                    ffi::engine_get_sound(ffi::engine_instance()),
                                    layer,
                                );
                                crate::gui::dimgui::format::text(format!(
                                    "{} {:.6}",
                                    crate::gui::controls::string(view::characters(layer).first),
                                    layer_gain as f64
                                ));
                                if ffi::im_gui_is_item_clicked() {
                                    if ffi::std_equal(selected_layer_name, layer) {
                                        ffi::basic_string_assign(selected_layer_name, c_text(c""));
                                    } else {
                                        ffi::basic_string_assign_2(selected_layer_name, layer);
                                        v = layer_gain;
                                    }
                                }
                                if ffi::std_equal(selected_layer_name, layer) {
                                    if ffi::im_gui_drag_float(
                                        view::characters(layer).first,
                                        (&raw mut v).cast::<u8>(),
                                        0.01_f32,
                                        0.0f32,
                                        1.0f32,
                                    ) {
                                        {
                                            crate::logging::Line::new(
                                                INFO,
                                                b"__",
                                                b"dimgui.cpp",
                                                617,
                                            )
                                            .bytes(b"Settings layer gain")
                                            .newline();
                                        }
                                        ffi::threaded_sound_set_layer_gain(
                                            ffi::engine_get_sound(ffi::engine_instance()),
                                            layer,
                                            v,
                                        );
                                    }
                                }
                            }
                        }
                        view::advance_cursor(begin3, 32);
                    }
                }
                ffi::im_gui_tree_pop();
            }
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            crate::gui::dimgui::format::text(format!(
                "Next Song: {}",
                crate::gui::controls::string(
                    view::characters(tmp_10.create(|dst| {
                        ffi::threaded_sound_get_next_song_name(
                            dst,
                            ffi::engine_get_sound(ffi::engine_instance()),
                        );
                    }))
                    .first
                )
            ));
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            crate::gui::dimgui::format::text(format!(
                "Next Song Type: {}",
                crate::gui::controls::string(
                    view::characters(tmp_11.create(|dst| {
                        ffi::threaded_sound_get_next_song_type(
                            dst,
                            ffi::engine_get_sound(ffi::engine_instance()),
                        );
                    }))
                    .first
                )
            ));
        }
    }
}

const PERFORMANCE_LABELS: [&std::ffi::CStr; 3] = [c"_framerate", c"_frametime", c"_network"];

// DrawDebugText
pub(crate) unsafe extern "C" fn draw_debug_text(gui: Ptr) {
    unsafe {
        let performance = crate::internal::config::lookup::boolean("fps_label");
        let curr_ticks: u32 = ffi::sdl_ts_get_ticks();
        {
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = iter_storage.create(|dst| {
                ffi::map_begin_2(dst, gui.add(GUI_DEBUG_TEXT));
            });
            while {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_2(
                    iter,
                    tmp.create(|dst| {
                        ffi::map_end_2(dst, gui.add(GUI_DEBUG_TEXT));
                    }),
                )
            } {
                let pair = ffi::rb_tree_iterator_get_2(iter);
                let debug_text_entry: Ptr = pair.add(PAIR_SECOND);
                // The full debug panel also reads the HUD cache. Drop hidden
                // samples immediately, even before their normal expiry.
                let hidden = !performance
                    && PERFORMANCE_LABELS
                        .iter()
                        .any(|key| key.to_bytes() == crate::text::bytes(pair.add(PAIR_FIRST)));
                if !hidden
                    && *debug_text_entry
                        .add(DEBUG_TEXT_ENTRY_DELETE_TIME)
                        .cast::<u32>()
                        >= curr_ticks
                {
                    crate::gui::dimgui::format::text(crate::gui::controls::string(
                        view::characters(debug_text_entry.add(DEBUG_TEXT_ENTRY_TEXT)).first,
                    ));
                    ffi::rb_tree_iterator_next_2(iter);
                } else {
                    {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        tmp_3.create(|dst| {
                            ffi::map_erase(
                                dst,
                                gui.add(GUI_DEBUG_TEXT),
                                tmp_2.create(|dst| {
                                    ffi::rb_tree_iterator_next_3(dst, iter, 0i32);
                                }),
                            );
                        });
                    }
                }
            }
        }
    }
}

unsafe fn draw_performance_stats(gui: Ptr) {
    for key in PERFORMANCE_LABELS {
        let name = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        unsafe {
            ffi::draw_debug_text_2(
                gui,
                name.create(|dst| ffi::init_basic_string(dst, c_text(key))),
            );
        }
    }
}

// DrawDebugText
pub(crate) unsafe extern "C" fn draw_debug_text_2(gui: Ptr, text: Ptr) {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find(dst, gui.add(GUI_DEBUG_TEXT), text);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                iter,
                tmp.create(|dst| {
                    ffi::map_end_2(dst, gui.add(GUI_DEBUG_TEXT));
                }),
            )
        } {
            crate::gui::dimgui::format::text(crate::gui::controls::string(
                view::characters(
                    ffi::rb_tree_iterator_get_2(iter)
                        .add(PAIR_SECOND)
                        .add(DEBUG_TEXT_ENTRY_TEXT),
                )
                .first,
            ));
        }
    }
}

// DrawScriptParamsEditor

// Return true if anything was changed
pub(crate) unsafe extern "C" fn draw_script_params_editor(params: Ptr) -> bool {
    unsafe {
        let online: Ptr = ffi::online_instance();
        let k_buf_size: i32 = 256i32;
        let buf_storage = std::pin::pin!(Storage::<256>::new(None));
        let buf = buf_storage.zeroed();
        let mut changed: bool = false;
        let mut rename: bool = false;
        let mut to_delete: bool = false;
        let rename_buf_storage = std::pin::pin!(Storage::<512>::new(None));
        let rename_buf = rename_buf_storage.zeroed();
        let spm: Ptr = ffi::script_params_get_parameter_map(params);
        ffi::im_gui_columns(3i32);
        let mut id: i32 = 0i32;
        {
            let range1: Ptr = spm;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin_3(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_3(dst, range1);
            });
            while ffi::std_different_3(begin1, end1) {
                {
                    let iter: Ptr = ffi::rb_tree_const_iterator_star(begin1);
                    {
                        let sp: Ptr = iter.add(PAIR_SECOND_2);
                        let editor: Ptr = ffi::script_param_editor(sp);
                        ffi::format_string(
                            buf,
                            k_buf_size,
                            c_text(c"%s"),
                            view::characters(iter.add(PAIR_FIRST_2)).first,
                        );
                        ffi::im_gui_push_item_width(1i32.wrapping_neg() as f32);
                        ffi::im_gui_push_id({
                            let previous = id;
                            id = id.wrapping_add(1i32);
                            previous
                        });
                        if ffi::im_gui_input_text(
                            c_text(c"###inputnamething"),
                            buf,
                            k_buf_size as u64,
                            IM_GUI_INPUT_TEXT_FLAGS_ENTER_RETURNS_TRUE as i32,
                        ) {
                            ffi::format_string(
                                rename_buf,
                                k_buf_size,
                                c_text(c"%s"),
                                view::characters(iter.add(PAIR_FIRST_2)).first,
                            );
                            ffi::format_string_2(
                                rename_buf.wrapping_add(256),
                                k_buf_size,
                                c_text(c"%s"),
                                buf,
                            );
                            rename = true;
                        }
                        ffi::im_gui_pop_id();
                        ffi::im_gui_pop_item_width();
                        ffi::im_gui_next_column();
                        ffi::im_gui_push_item_width(1i32.wrapping_neg() as f32);
                        ffi::im_gui_push_id({
                            let previous = id;
                            id = id.wrapping_add(1i32);
                            previous
                        });
                        'choice_2: {
                            match ffi::editor_type(editor) as i32 {
                                key if key == (CHECKBOX as i32) => {
                                    {
                                        let mut checked: bool =
                                            ffi::script_param_get_int(sp) == 1i32;
                                        if ffi::im_gui_checkbox(
                                            c_text(c""),
                                            (&raw mut checked).cast::<u8>(),
                                        ) {
                                            ffi::script_params_as_set_int(
                                                params,
                                                iter.add(PAIR_FIRST_2),
                                                if checked { 1i32 } else { 0i32 },
                                            );
                                            changed = true;
                                        }
                                        break 'choice_2;
                                    }
                                    {
                                        let color_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let color = color_storage.create(|dst| {
                                            ffi::color_from_string(
                                                view::characters(ffi::script_param_get_string(sp))
                                                    .first,
                                            )
                                            .store(dst);
                                        });
                                        if ffi::im_gui_color_edit3(
                                            c_text(c""),
                                            color.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                                        ) {
                                            ffi::format_string_3(
                                                buf,
                                                k_buf_size,
                                                c_text(c"%d, %d, %d"),
                                                (*(color.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * 255_f32)
                                                    as i32,
                                                (*(color.wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * 255_f32)
                                                    as i32,
                                                (*(color.wrapping_offset(
                                                    (2i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * 255_f32)
                                                    as i32,
                                            );
                                            {
                                                let tmp = std::pin::pin!(Storage::<32>::new(Some(
                                                    ffi::drop_basic_string,
                                                )));
                                                ffi::script_params_as_set_string(
                                                    params,
                                                    iter.add(PAIR_FIRST_2),
                                                    tmp.create(|dst| {
                                                        ffi::init_basic_string(dst, buf);
                                                    }),
                                                );
                                            }
                                            changed = true;
                                        }
                                        break 'choice_2;
                                    }
                                    {
                                        let mut details: Ptr =
                                            view::characters(ffi::editor_get_details(editor)).first;
                                        let details_flt_storage =
                                            std::pin::pin!(Storage::<16>::new(None));
                                        let details_flt = details_flt_storage.create(|dst| {
                                            {
                                                zero_bytes(dst, 16);
                                                *dst.add(0).cast::<f32>() = 3.402_823_5E38_f32;
                                                *dst.add(4).cast::<f32>() = 3.402_823_5E38_f32;
                                                *dst.add(8).cast::<f32>() = 1.0f32;
                                                *dst.add(12).cast::<f32>() = 1.0f32;
                                            };
                                        });
                                        if ffi::parse_details(details, details_flt) == 0i32 {
                                            let mut is_float: bool = false;
                                            if ((((ffi::script_param_get_float(sp)
                                                != ((ffi::script_param_get_float(sp) as i32)
                                                    as f32))
                                                || (*details_flt.cast::<f32>()
                                                    != ((*details_flt.cast::<f32>() as i32)
                                                        as f32)))
                                                || (*details_flt.wrapping_add(4).cast::<f32>()
                                                    != ((*details_flt.wrapping_add(4).cast::<f32>()
                                                        as i32)
                                                        as f32)))
                                                || (*details_flt.wrapping_add(8).cast::<f32>()
                                                    != ((*details_flt.wrapping_add(8).cast::<f32>()
                                                        as i32)
                                                        as f32)))
                                                || (*details_flt.wrapping_add(12).cast::<f32>()
                                                    != ((*details_flt.wrapping_add(12).cast::<f32>()
                                                        as i32)
                                                        as f32))
                                            {
                                                is_float = true;
                                            }
                                            if is_float {
                                                let mut val: f32 = ffi::script_param_get_float(sp)
                                                    * *details_flt.wrapping_add(12).cast::<f32>();
                                                if ffi::im_gui_slider_float(
                                                    c_text(c""),
                                                    (&raw mut val).cast::<u8>(),
                                                    *details_flt.cast::<f32>()
                                                        * *details_flt
                                                            .wrapping_add(12)
                                                            .cast::<f32>(),
                                                    *details_flt.wrapping_add(4).cast::<f32>()
                                                        * *details_flt
                                                            .wrapping_add(12)
                                                            .cast::<f32>(),
                                                ) {
                                                    ffi::script_params_as_set_float(
                                                        params,
                                                        iter.add(PAIR_FIRST_2),
                                                        val / *details_flt
                                                            .wrapping_add(12)
                                                            .cast::<f32>(),
                                                    );
                                                    changed = true;
                                                }
                                            } else {
                                                let mut val_2: i32 = ((ffi::script_param_get_int(sp)
                                                    as f32)
                                                    * *details_flt.wrapping_add(12).cast::<f32>())
                                                    as i32;
                                                if ffi::im_gui_slider_int(
                                                    c_text(c""),
                                                    (&raw mut val_2).cast::<u8>(),
                                                    (*details_flt.cast::<f32>()
                                                        * *details_flt
                                                            .wrapping_add(12)
                                                            .cast::<f32>())
                                                        as i32,
                                                    (*details_flt.wrapping_add(4).cast::<f32>()
                                                        * *details_flt
                                                            .wrapping_add(12)
                                                            .cast::<f32>())
                                                        as i32,
                                                ) {
                                                    ffi::script_params_as_set_int(
                                                        params,
                                                        iter.add(PAIR_FIRST_2),
                                                        ((val_2 as f32)
                                                            / *details_flt
                                                                .wrapping_add(12)
                                                                .cast::<f32>())
                                                            as i32,
                                                    );
                                                    changed = true;
                                                }
                                            }
                                        }
                                        break 'choice_2;
                                    }
                                    {
                                        if ffi::script_param_is_string(sp) {
                                            // Due to some problem in ImGUI this value can't grow during runtime. Limits input.
                                            let mut k_larger_buf_size: u64 =
                                                1024i32.wrapping_mul(16i32) as u64;
                                            if view::characters(ffi::script_param_get_string(sp))
                                                .len()
                                                < (k_buf_size.wrapping_sub(1i32) as u64)
                                            {
                                                ffi::format_string(
                                                    buf,
                                                    k_buf_size,
                                                    c_text(c"%s"),
                                                    view::characters(ffi::script_param_get_string(
                                                        sp,
                                                    ))
                                                    .first,
                                                );
                                                if ffi::im_gui_input_text_2(
                                                    c_text(c"##smallertextfield"),
                                                    buf,
                                                    k_buf_size as u64,
                                                ) {
                                                    {
                                                        let tmp_2 =
                                                            std::pin::pin!(Storage::<32>::new(
                                                                Some(ffi::drop_basic_string,)
                                                            ));
                                                        ffi::script_params_as_set_string(
                                                            params,
                                                            iter.add(PAIR_FIRST_2),
                                                            tmp_2.create(|dst| {
                                                                ffi::init_basic_string(dst, buf);
                                                            }),
                                                        );
                                                    }
                                                    changed = true;
                                                }
                                            } else {
                                                if view::characters(ffi::script_param_get_string(
                                                    sp,
                                                ))
                                                .len()
                                                    < k_larger_buf_size
                                                {
                                                    let mut larger_buf: Ptr =
                                                        ffi::stack_allocator_alloc(
                                                            ffi::global_alloc()
                                                                .add(ALLOCATION_STACK),
                                                            k_larger_buf_size,
                                                        );
                                                    ffi::format_string(
                                                        larger_buf,
                                                        k_larger_buf_size as i32,
                                                        c_text(c"%s"),
                                                        view::characters(
                                                            ffi::script_param_get_string(sp),
                                                        )
                                                        .first,
                                                    );
                                                    if ffi::im_gui_input_text_multiline(
                                                        c_text(c"##largertextfield"),
                                                        larger_buf,
                                                        k_larger_buf_size,
                                                    ) {
                                                        {
                                                            let tmp_3 =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string),
                                                                ));
                                                            ffi::script_params_as_set_string(
                                                                params,
                                                                iter.add(PAIR_FIRST_2),
                                                                tmp_3.create(|dst| {
                                                                    ffi::init_basic_string(
                                                                        dst, larger_buf,
                                                                    );
                                                                }),
                                                            );
                                                        }
                                                        changed = true;
                                                    }
                                                    ffi::stack_allocator_free(
                                                        ffi::global_alloc().add(ALLOCATION_STACK),
                                                        larger_buf,
                                                    );
                                                } else {
                                                    crate::gui::dimgui::format::wrapped(
                                                        "String is too large to display",
                                                    );
                                                }
                                            }
                                        } else {
                                            if ffi::script_param_is_int(sp) {
                                                let mut val_3: i32 = ffi::script_param_get_int(sp);
                                                if ffi::im_gui_input_int(
                                                    c_text(c""),
                                                    (&raw mut val_3).cast::<u8>(),
                                                ) {
                                                    ffi::script_params_as_set_int(
                                                        params,
                                                        iter.add(PAIR_FIRST_2),
                                                        val_3,
                                                    );
                                                    changed = true;
                                                }
                                            } else {
                                                if ffi::script_param_is_float(sp) {
                                                    let mut val_4: i32 =
                                                        ffi::script_param_get_float(sp) as i32;
                                                    if ffi::im_gui_input_int(
                                                        c_text(c""),
                                                        (&raw mut val_4).cast::<u8>(),
                                                    ) {
                                                        ffi::script_params_as_set_float(
                                                            params,
                                                            iter.add(PAIR_FIRST_2),
                                                            val_4 as f32,
                                                        );
                                                        changed = true;
                                                    }
                                                }
                                            }
                                        }
                                        break 'choice_2;
                                    }
                                    {
                                        let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        crate::gui::dimgui::format::label(
                                            c_text(c""),
                                            crate::gui::controls::string(
                                                view::characters(tmp_4.create(|dst| {
                                                    ffi::script_param_as_string(dst, sp);
                                                }))
                                                .first,
                                            ),
                                        );
                                    }
                                }
                                key if key == (COLOR_PICKER as i32) => {
                                    {
                                        let color_storage_2 =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let color = color_storage_2.create(|dst| {
                                            ffi::color_from_string(
                                                view::characters(ffi::script_param_get_string(sp))
                                                    .first,
                                            )
                                            .store(dst);
                                        });
                                        if ffi::im_gui_color_edit3(
                                            c_text(c""),
                                            color.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                                        ) {
                                            ffi::format_string_3(
                                                buf,
                                                k_buf_size,
                                                c_text(c"%d, %d, %d"),
                                                (*(color.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * 255_f32)
                                                    as i32,
                                                (*(color.wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * 255_f32)
                                                    as i32,
                                                (*(color.wrapping_offset(
                                                    (2i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * 255_f32)
                                                    as i32,
                                            );
                                            {
                                                let tmp_5 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::script_params_as_set_string(
                                                    params,
                                                    iter.add(PAIR_FIRST_2),
                                                    tmp_5.create(|dst| {
                                                        ffi::init_basic_string(dst, buf);
                                                    }),
                                                );
                                            }
                                            changed = true;
                                        }
                                        break 'choice_2;
                                    }
                                    {
                                        let mut details: Ptr =
                                            view::characters(ffi::editor_get_details(editor)).first;
                                        let details_flt_storage_2 =
                                            std::pin::pin!(Storage::<16>::new(None));
                                        let details_flt = details_flt_storage_2.create(|dst| {
                                            {
                                                zero_bytes(dst, 16);
                                                *dst.add(0).cast::<f32>() = 3.402_823_5E38_f32;
                                                *dst.add(4).cast::<f32>() = 3.402_823_5E38_f32;
                                                *dst.add(8).cast::<f32>() = 1.0f32;
                                                *dst.add(12).cast::<f32>() = 1.0f32;
                                            };
                                        });
                                        if ffi::parse_details(details, details_flt) == 0i32 {
                                            let mut is_float: bool = false;
                                            if ((((ffi::script_param_get_float(sp)
                                                != ((ffi::script_param_get_float(sp) as i32)
                                                    as f32))
                                                || (*details_flt.cast::<f32>()
                                                    != ((*details_flt.cast::<f32>() as i32)
                                                        as f32)))
                                                || (*details_flt.wrapping_add(4).cast::<f32>()
                                                    != ((*details_flt.wrapping_add(4).cast::<f32>()
                                                        as i32)
                                                        as f32)))
                                                || (*details_flt.wrapping_add(8).cast::<f32>()
                                                    != ((*details_flt.wrapping_add(8).cast::<f32>()
                                                        as i32)
                                                        as f32)))
                                                || (*details_flt.wrapping_add(12).cast::<f32>()
                                                    != ((*details_flt.wrapping_add(12).cast::<f32>()
                                                        as i32)
                                                        as f32))
                                            {
                                                is_float = true;
                                            }
                                            if is_float {
                                                let mut val: f32 = ffi::script_param_get_float(sp)
                                                    * *details_flt.wrapping_add(12).cast::<f32>();
                                                if ffi::im_gui_slider_float(
                                                    c_text(c""),
                                                    (&raw mut val).cast::<u8>(),
                                                    *details_flt.cast::<f32>()
                                                        * *details_flt
                                                            .wrapping_add(12)
                                                            .cast::<f32>(),
                                                    *details_flt.wrapping_add(4).cast::<f32>()
                                                        * *details_flt
                                                            .wrapping_add(12)
                                                            .cast::<f32>(),
                                                ) {
                                                    ffi::script_params_as_set_float(
                                                        params,
                                                        iter.add(PAIR_FIRST_2),
                                                        val / *details_flt
                                                            .wrapping_add(12)
                                                            .cast::<f32>(),
                                                    );
                                                    changed = true;
                                                }
                                            } else {
                                                let mut val_2: i32 = ((ffi::script_param_get_int(sp)
                                                    as f32)
                                                    * *details_flt.wrapping_add(12).cast::<f32>())
                                                    as i32;
                                                if ffi::im_gui_slider_int(
                                                    c_text(c""),
                                                    (&raw mut val_2).cast::<u8>(),
                                                    (*details_flt.cast::<f32>()
                                                        * *details_flt
                                                            .wrapping_add(12)
                                                            .cast::<f32>())
                                                        as i32,
                                                    (*details_flt.wrapping_add(4).cast::<f32>()
                                                        * *details_flt
                                                            .wrapping_add(12)
                                                            .cast::<f32>())
                                                        as i32,
                                                ) {
                                                    ffi::script_params_as_set_int(
                                                        params,
                                                        iter.add(PAIR_FIRST_2),
                                                        ((val_2 as f32)
                                                            / *details_flt
                                                                .wrapping_add(12)
                                                                .cast::<f32>())
                                                            as i32,
                                                    );
                                                    changed = true;
                                                }
                                            }
                                        }
                                        break 'choice_2;
                                    }
                                    {
                                        if ffi::script_param_is_string(sp) {
                                            // Due to some problem in ImGUI this value can't grow during runtime. Limits input.
                                            let mut k_larger_buf_size: u64 =
                                                1024i32.wrapping_mul(16i32) as u64;
                                            if view::characters(ffi::script_param_get_string(sp))
                                                .len()
                                                < (k_buf_size.wrapping_sub(1i32) as u64)
                                            {
                                                ffi::format_string(
                                                    buf,
                                                    k_buf_size,
                                                    c_text(c"%s"),
                                                    view::characters(ffi::script_param_get_string(
                                                        sp,
                                                    ))
                                                    .first,
                                                );
                                                if ffi::im_gui_input_text_2(
                                                    c_text(c"##smallertextfield"),
                                                    buf,
                                                    k_buf_size as u64,
                                                ) {
                                                    {
                                                        let tmp_6 =
                                                            std::pin::pin!(Storage::<32>::new(
                                                                Some(ffi::drop_basic_string,)
                                                            ));
                                                        ffi::script_params_as_set_string(
                                                            params,
                                                            iter.add(PAIR_FIRST_2),
                                                            tmp_6.create(|dst| {
                                                                ffi::init_basic_string(dst, buf);
                                                            }),
                                                        );
                                                    }
                                                    changed = true;
                                                }
                                            } else {
                                                if view::characters(ffi::script_param_get_string(
                                                    sp,
                                                ))
                                                .len()
                                                    < k_larger_buf_size
                                                {
                                                    let mut larger_buf: Ptr =
                                                        ffi::stack_allocator_alloc(
                                                            ffi::global_alloc()
                                                                .add(ALLOCATION_STACK),
                                                            k_larger_buf_size,
                                                        );
                                                    ffi::format_string(
                                                        larger_buf,
                                                        k_larger_buf_size as i32,
                                                        c_text(c"%s"),
                                                        view::characters(
                                                            ffi::script_param_get_string(sp),
                                                        )
                                                        .first,
                                                    );
                                                    if ffi::im_gui_input_text_multiline(
                                                        c_text(c"##largertextfield"),
                                                        larger_buf,
                                                        k_larger_buf_size,
                                                    ) {
                                                        {
                                                            let tmp_7 =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string),
                                                                ));
                                                            ffi::script_params_as_set_string(
                                                                params,
                                                                iter.add(PAIR_FIRST_2),
                                                                tmp_7.create(|dst| {
                                                                    ffi::init_basic_string(
                                                                        dst, larger_buf,
                                                                    );
                                                                }),
                                                            );
                                                        }
                                                        changed = true;
                                                    }
                                                    ffi::stack_allocator_free(
                                                        ffi::global_alloc().add(ALLOCATION_STACK),
                                                        larger_buf,
                                                    );
                                                } else {
                                                    crate::gui::dimgui::format::wrapped(
                                                        "String is too large to display",
                                                    );
                                                }
                                            }
                                        } else {
                                            if ffi::script_param_is_int(sp) {
                                                let mut val_3: i32 = ffi::script_param_get_int(sp);
                                                if ffi::im_gui_input_int(
                                                    c_text(c""),
                                                    (&raw mut val_3).cast::<u8>(),
                                                ) {
                                                    ffi::script_params_as_set_int(
                                                        params,
                                                        iter.add(PAIR_FIRST_2),
                                                        val_3,
                                                    );
                                                    changed = true;
                                                }
                                            } else {
                                                if ffi::script_param_is_float(sp) {
                                                    let mut val_4: i32 =
                                                        ffi::script_param_get_float(sp) as i32;
                                                    if ffi::im_gui_input_int(
                                                        c_text(c""),
                                                        (&raw mut val_4).cast::<u8>(),
                                                    ) {
                                                        ffi::script_params_as_set_float(
                                                            params,
                                                            iter.add(PAIR_FIRST_2),
                                                            val_4 as f32,
                                                        );
                                                        changed = true;
                                                    }
                                                }
                                            }
                                        }
                                        break 'choice_2;
                                    }
                                    {
                                        let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        crate::gui::dimgui::format::label(
                                            c_text(c""),
                                            crate::gui::controls::string(
                                                view::characters(tmp_8.create(|dst| {
                                                    ffi::script_param_as_string(dst, sp);
                                                }))
                                                .first,
                                            ),
                                        );
                                    }
                                }
                                key if key == (DISPLAY_SLIDER as i32) => {
                                    {
                                        let details: Ptr =
                                            view::characters(ffi::editor_get_details(editor)).first;
                                        let details_flt_storage_3 =
                                            std::pin::pin!(Storage::<16>::new(None));
                                        let details_flt = details_flt_storage_3.create(|dst| {
                                            {
                                                zero_bytes(dst, 16);
                                                *dst.add(0).cast::<f32>() = 3.402_823_5E38_f32;
                                                *dst.add(4).cast::<f32>() = 3.402_823_5E38_f32;
                                                *dst.add(8).cast::<f32>() = 1.0f32;
                                                *dst.add(12).cast::<f32>() = 1.0f32;
                                            };
                                        });
                                        if ffi::parse_details(details, details_flt) == 0i32 {
                                            let mut is_float: bool = false;
                                            if ((((ffi::script_param_get_float(sp)
                                                != ((ffi::script_param_get_float(sp) as i32)
                                                    as f32))
                                                || (*details_flt.cast::<f32>()
                                                    != ((*details_flt.cast::<f32>() as i32)
                                                        as f32)))
                                                || (*details_flt.wrapping_add(4).cast::<f32>()
                                                    != ((*details_flt.wrapping_add(4).cast::<f32>()
                                                        as i32)
                                                        as f32)))
                                                || (*details_flt.wrapping_add(8).cast::<f32>()
                                                    != ((*details_flt.wrapping_add(8).cast::<f32>()
                                                        as i32)
                                                        as f32)))
                                                || (*details_flt.wrapping_add(12).cast::<f32>()
                                                    != ((*details_flt.wrapping_add(12).cast::<f32>()
                                                        as i32)
                                                        as f32))
                                            {
                                                is_float = true;
                                            }
                                            if is_float {
                                                let mut val: f32 = ffi::script_param_get_float(sp)
                                                    * *details_flt.wrapping_add(12).cast::<f32>();
                                                if ffi::im_gui_slider_float(
                                                    c_text(c""),
                                                    (&raw mut val).cast::<u8>(),
                                                    *details_flt.cast::<f32>()
                                                        * *details_flt
                                                            .wrapping_add(12)
                                                            .cast::<f32>(),
                                                    *details_flt.wrapping_add(4).cast::<f32>()
                                                        * *details_flt
                                                            .wrapping_add(12)
                                                            .cast::<f32>(),
                                                ) {
                                                    ffi::script_params_as_set_float(
                                                        params,
                                                        iter.add(PAIR_FIRST_2),
                                                        val / *details_flt
                                                            .wrapping_add(12)
                                                            .cast::<f32>(),
                                                    );
                                                    changed = true;
                                                }
                                            } else {
                                                let mut val_2: i32 = ((ffi::script_param_get_int(sp)
                                                    as f32)
                                                    * *details_flt.wrapping_add(12).cast::<f32>())
                                                    as i32;
                                                if ffi::im_gui_slider_int(
                                                    c_text(c""),
                                                    (&raw mut val_2).cast::<u8>(),
                                                    (*details_flt.cast::<f32>()
                                                        * *details_flt
                                                            .wrapping_add(12)
                                                            .cast::<f32>())
                                                        as i32,
                                                    (*details_flt.wrapping_add(4).cast::<f32>()
                                                        * *details_flt
                                                            .wrapping_add(12)
                                                            .cast::<f32>())
                                                        as i32,
                                                ) {
                                                    ffi::script_params_as_set_int(
                                                        params,
                                                        iter.add(PAIR_FIRST_2),
                                                        ((val_2 as f32)
                                                            / *details_flt
                                                                .wrapping_add(12)
                                                                .cast::<f32>())
                                                            as i32,
                                                    );
                                                    changed = true;
                                                }
                                            }
                                        }
                                        break 'choice_2;
                                    }
                                    {
                                        if ffi::script_param_is_string(sp) {
                                            // Due to some problem in ImGUI this value can't grow during runtime. Limits input.
                                            let mut k_larger_buf_size: u64 =
                                                1024i32.wrapping_mul(16i32) as u64;
                                            if view::characters(ffi::script_param_get_string(sp))
                                                .len()
                                                < (k_buf_size.wrapping_sub(1i32) as u64)
                                            {
                                                ffi::format_string(
                                                    buf,
                                                    k_buf_size,
                                                    c_text(c"%s"),
                                                    view::characters(ffi::script_param_get_string(
                                                        sp,
                                                    ))
                                                    .first,
                                                );
                                                if ffi::im_gui_input_text_2(
                                                    c_text(c"##smallertextfield"),
                                                    buf,
                                                    k_buf_size as u64,
                                                ) {
                                                    {
                                                        let tmp_9 =
                                                            std::pin::pin!(Storage::<32>::new(
                                                                Some(ffi::drop_basic_string,)
                                                            ));
                                                        ffi::script_params_as_set_string(
                                                            params,
                                                            iter.add(PAIR_FIRST_2),
                                                            tmp_9.create(|dst| {
                                                                ffi::init_basic_string(dst, buf);
                                                            }),
                                                        );
                                                    }
                                                    changed = true;
                                                }
                                            } else {
                                                if view::characters(ffi::script_param_get_string(
                                                    sp,
                                                ))
                                                .len()
                                                    < k_larger_buf_size
                                                {
                                                    let mut larger_buf: Ptr =
                                                        ffi::stack_allocator_alloc(
                                                            ffi::global_alloc()
                                                                .add(ALLOCATION_STACK),
                                                            k_larger_buf_size,
                                                        );
                                                    ffi::format_string(
                                                        larger_buf,
                                                        k_larger_buf_size as i32,
                                                        c_text(c"%s"),
                                                        view::characters(
                                                            ffi::script_param_get_string(sp),
                                                        )
                                                        .first,
                                                    );
                                                    if ffi::im_gui_input_text_multiline(
                                                        c_text(c"##largertextfield"),
                                                        larger_buf,
                                                        k_larger_buf_size,
                                                    ) {
                                                        {
                                                            let tmp_10 =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string),
                                                                ));
                                                            ffi::script_params_as_set_string(
                                                                params,
                                                                iter.add(PAIR_FIRST_2),
                                                                tmp_10.create(|dst| {
                                                                    ffi::init_basic_string(
                                                                        dst, larger_buf,
                                                                    );
                                                                }),
                                                            );
                                                        }
                                                        changed = true;
                                                    }
                                                    ffi::stack_allocator_free(
                                                        ffi::global_alloc().add(ALLOCATION_STACK),
                                                        larger_buf,
                                                    );
                                                } else {
                                                    crate::gui::dimgui::format::wrapped(
                                                        "String is too large to display",
                                                    );
                                                }
                                            }
                                        } else {
                                            if ffi::script_param_is_int(sp) {
                                                let mut val_3: i32 = ffi::script_param_get_int(sp);
                                                if ffi::im_gui_input_int(
                                                    c_text(c""),
                                                    (&raw mut val_3).cast::<u8>(),
                                                ) {
                                                    ffi::script_params_as_set_int(
                                                        params,
                                                        iter.add(PAIR_FIRST_2),
                                                        val_3,
                                                    );
                                                    changed = true;
                                                }
                                            } else {
                                                if ffi::script_param_is_float(sp) {
                                                    let mut val_4: i32 =
                                                        ffi::script_param_get_float(sp) as i32;
                                                    if ffi::im_gui_input_int(
                                                        c_text(c""),
                                                        (&raw mut val_4).cast::<u8>(),
                                                    ) {
                                                        ffi::script_params_as_set_float(
                                                            params,
                                                            iter.add(PAIR_FIRST_2),
                                                            val_4 as f32,
                                                        );
                                                        changed = true;
                                                    }
                                                }
                                            }
                                        }
                                        break 'choice_2;
                                    }
                                    {
                                        let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        crate::gui::dimgui::format::label(
                                            c_text(c""),
                                            crate::gui::controls::string(
                                                view::characters(tmp_11.create(|dst| {
                                                    ffi::script_param_as_string(dst, sp);
                                                }))
                                                .first,
                                            ),
                                        );
                                    }
                                }
                                key if key == (TEXTFIELD as i32) => {
                                    {
                                        if ffi::script_param_is_string(sp) {
                                            // Due to some problem in ImGUI this value can't grow during runtime. Limits input.
                                            let k_larger_buf_size: u64 =
                                                1024i32.wrapping_mul(16i32) as u64;
                                            if view::characters(ffi::script_param_get_string(sp))
                                                .len()
                                                < (k_buf_size.wrapping_sub(1i32) as u64)
                                            {
                                                ffi::format_string(
                                                    buf,
                                                    k_buf_size,
                                                    c_text(c"%s"),
                                                    view::characters(ffi::script_param_get_string(
                                                        sp,
                                                    ))
                                                    .first,
                                                );
                                                if ffi::im_gui_input_text_2(
                                                    c_text(c"##smallertextfield"),
                                                    buf,
                                                    k_buf_size as u64,
                                                ) {
                                                    {
                                                        let tmp_12 =
                                                            std::pin::pin!(Storage::<32>::new(
                                                                Some(ffi::drop_basic_string,)
                                                            ));
                                                        ffi::script_params_as_set_string(
                                                            params,
                                                            iter.add(PAIR_FIRST_2),
                                                            tmp_12.create(|dst| {
                                                                ffi::init_basic_string(dst, buf);
                                                            }),
                                                        );
                                                    }
                                                    changed = true;
                                                }
                                            } else {
                                                if view::characters(ffi::script_param_get_string(
                                                    sp,
                                                ))
                                                .len()
                                                    < k_larger_buf_size
                                                {
                                                    let larger_buf: Ptr =
                                                        ffi::stack_allocator_alloc(
                                                            ffi::global_alloc()
                                                                .add(ALLOCATION_STACK),
                                                            k_larger_buf_size,
                                                        );
                                                    ffi::format_string(
                                                        larger_buf,
                                                        k_larger_buf_size as i32,
                                                        c_text(c"%s"),
                                                        view::characters(
                                                            ffi::script_param_get_string(sp),
                                                        )
                                                        .first,
                                                    );
                                                    if ffi::im_gui_input_text_multiline(
                                                        c_text(c"##largertextfield"),
                                                        larger_buf,
                                                        k_larger_buf_size,
                                                    ) {
                                                        {
                                                            let tmp_13 =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string),
                                                                ));
                                                            ffi::script_params_as_set_string(
                                                                params,
                                                                iter.add(PAIR_FIRST_2),
                                                                tmp_13.create(|dst| {
                                                                    ffi::init_basic_string(
                                                                        dst, larger_buf,
                                                                    );
                                                                }),
                                                            );
                                                        }
                                                        changed = true;
                                                    }
                                                    ffi::stack_allocator_free(
                                                        ffi::global_alloc().add(ALLOCATION_STACK),
                                                        larger_buf,
                                                    );
                                                } else {
                                                    crate::gui::dimgui::format::wrapped(
                                                        "String is too large to display",
                                                    );
                                                }
                                            }
                                        } else {
                                            if ffi::script_param_is_int(sp) {
                                                let mut val_3: i32 = ffi::script_param_get_int(sp);
                                                if ffi::im_gui_input_int(
                                                    c_text(c""),
                                                    (&raw mut val_3).cast::<u8>(),
                                                ) {
                                                    ffi::script_params_as_set_int(
                                                        params,
                                                        iter.add(PAIR_FIRST_2),
                                                        val_3,
                                                    );
                                                    changed = true;
                                                }
                                            } else {
                                                if ffi::script_param_is_float(sp) {
                                                    let mut val_4: i32 =
                                                        ffi::script_param_get_float(sp) as i32;
                                                    if ffi::im_gui_input_int(
                                                        c_text(c""),
                                                        (&raw mut val_4).cast::<u8>(),
                                                    ) {
                                                        ffi::script_params_as_set_float(
                                                            params,
                                                            iter.add(PAIR_FIRST_2),
                                                            val_4 as f32,
                                                        );
                                                        changed = true;
                                                    }
                                                }
                                            }
                                        }
                                        break 'choice_2;
                                    }
                                    {
                                        let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        crate::gui::dimgui::format::label(
                                            c_text(c""),
                                            crate::gui::controls::string(
                                                view::characters(tmp_14.create(|dst| {
                                                    ffi::script_param_as_string(dst, sp);
                                                }))
                                                .first,
                                            ),
                                        );
                                    }
                                }
                                _ => {
                                    let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    crate::gui::dimgui::format::label(
                                        c_text(c""),
                                        crate::gui::controls::string(
                                            view::characters(tmp_15.create(|dst| {
                                                ffi::script_param_as_string(dst, sp);
                                            }))
                                            .first,
                                        ),
                                    );
                                }
                            }
                        }
                        ffi::im_gui_pop_id();
                        ffi::im_gui_pop_item_width();
                        ffi::im_gui_next_column();
                        ffi::im_gui_push_id({
                            let previous = id;
                            id = id.wrapping_add(1i32);
                            previous
                        });
                        if ffi::im_gui_button(c_text(c"x")) {
                            to_delete = true;
                            ffi::format_string(
                                rename_buf,
                                k_buf_size,
                                c_text(c"%s"),
                                view::characters(iter.add(PAIR_FIRST_2)).first,
                            );
                        }
                        ffi::im_gui_pop_id();
                        ffi::im_gui_next_column();
                    }
                }
                ffi::rb_tree_const_iterator_next(begin1);
            }
        }
        ffi::im_gui_columns(1i32);
        if ffi::im_gui_button(c_text(c"New parameter")) {
            let spm_2_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_2)));
            let _spm_2 = spm_2_storage.create(|dst| {
                ffi::init_map(dst, ffi::script_params_get_parameter_map(params));
            });
            let sp_2_storage = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
            let sp_2 = sp_2_storage.create(|dst| {
                ffi::init_script_param(dst);
            });
            {
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::script_param_set_string(
                    sp_2,
                    tmp_16.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c""));
                    }),
                );
            }
            {
                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::script_params_insert_new_script_param(
                    params,
                    tmp_17.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Untitled parameter"));
                    }),
                    sp_2,
                );
            }
            changed = true;
        }
        if rename {
            let spm_3_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_2)));
            let spm_3 = spm_3_storage.create(|dst| {
                ffi::init_map(dst, ffi::script_params_get_parameter_map(params));
            });
            let iter_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter_2 = {
                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                iter_2_storage.create(|dst| {
                    ffi::map_find_2(
                        dst,
                        spm_3,
                        tmp_18.create(|dst| {
                            ffi::init_basic_string(dst, rename_buf);
                        }),
                    );
                })
            };
            if {
                let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_4(
                    iter_2,
                    tmp_19.create(|dst| {
                        ffi::map_end_4(dst, spm_3);
                    }),
                )
            } {
                let sp_3_storage = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
                let sp_3 = sp_3_storage.create(|dst| {
                    ffi::init_script_param_2(
                        dst,
                        ffi::rb_tree_iterator_get_3(iter_2).add(PAIR_SECOND_2),
                    );
                });
                {
                    let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_21.create(|dst| {
                        ffi::map_erase_2(
                            dst,
                            spm_3,
                            tmp_20.create(|dst| {
                                copy_bytes(iter_2, dst, 8);
                            }),
                        );
                    });
                }
                {
                    let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::script_param_assign(
                        ffi::map_at(
                            spm_3,
                            tmp_22.create(|dst| {
                                ffi::init_basic_string(dst, rename_buf.wrapping_add(256));
                            }),
                        ),
                        sp_3,
                    );
                }
                ffi::script_params_set_parameter_map(params, spm_3);
                changed = true;
                if ffi::online_is_active(online) {
                    {
                        let tmp_23 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_24 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::online_send(
                            online,
                            ffi::script_params_get_object_id(params),
                            tmp_23.create(|dst| {
                                ffi::init_basic_string(dst, rename_buf.wrapping_add(256));
                            }),
                            tmp_24.create(|dst| {
                                ffi::init_basic_string(dst, rename_buf);
                            }),
                        );
                    }
                }
            }
        }
        if to_delete {
            let spm_4_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_2)));
            let spm_4 = spm_4_storage.create(|dst| {
                ffi::init_map(dst, ffi::script_params_get_parameter_map(params));
            });
            let iter_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter_3 = {
                let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                iter_3_storage.create(|dst| {
                    ffi::map_find_2(
                        dst,
                        spm_4,
                        tmp_25.create(|dst| {
                            ffi::init_basic_string(dst, rename_buf);
                        }),
                    );
                })
            };
            if {
                let tmp_26 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_4(
                    iter_3,
                    tmp_26.create(|dst| {
                        ffi::map_end_4(dst, spm_4);
                    }),
                )
            } {
                {
                    let tmp_27 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_28 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_28.create(|dst| {
                        ffi::map_erase_2(
                            dst,
                            spm_4,
                            tmp_27.create(|dst| {
                                copy_bytes(iter_3, dst, 8);
                            }),
                        );
                    });
                }
                ffi::script_params_set_parameter_map(params, spm_4);
                changed = true;
                if ffi::online_is_active(online) {
                    {
                        let tmp_29 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::online_send_2(
                            online,
                            ffi::script_params_get_object_id(params),
                            tmp_29.create(|dst| {
                                ffi::init_basic_string(dst, rename_buf);
                            }),
                        );
                    }
                }
            }
        }
        changed
    }
}

// GetDisplayName
pub(crate) unsafe extern "C" fn get_display_name(obj: Ptr, buffer: Ptr) {
    unsafe {
        let temp_2_storage = std::pin::pin!(Storage::<512>::new(None));
        let temp_2 = temp_2_storage.zeroed();
        *temp_2.cast::<i8>() = 0i8;
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(view::characters(tmp.create(|dst| {
                ffi::object_get_name(dst, obj);
            }))
            .is_empty())
        } {
            ffi::sprintf(temp_2, c_text(c"%d, "), ffi::object_get_id(obj));
        }
        ffi::object_get_display_name(
            obj,
            temp_2.wrapping_offset(ffi::strlen(temp_2) as isize),
            512i32,
        );
        let length: u64 = ffi::strlen(temp_2).wrapping_add(1i32 as u64);
        let old_size: u64 = view::elements::<1>(buffer).len();
        ffi::vector_resize(buffer, old_size.wrapping_add(length));
        ffi::memcpy(
            (view::elements::<1>(buffer).first).wrapping_offset(old_size as isize),
            temp_2,
            length,
        );
    }
}

// PrintConnections
pub(crate) unsafe extern "C" fn print_connections(
    mov: Ptr,
    name: Ptr,
    list: Ptr,
    type_value: u32,
    mirrored: bool,
    show_connected: bool,
    only_named: bool,
) {
    unsafe {
        if ffi::im_gui_tree_node_ex(name) {
            if ffi::im_gui_begin_list_box(c_text(c"Connected")) {
                {
                    let range3: Ptr = list;
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        ffi::list_begin(dst, range3);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        ffi::list_end(dst, range3);
                    });
                    while ffi::std_different_5(begin3, end3) {
                        {
                            let it: Ptr = ffi::list_const_iterator_star(begin3);
                            {
                                if ((*it
                                    .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE)
                                    .cast::<u32>() as i32)
                                    == (type_value as i32))
                                    && ((*it
                                        .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR)
                                        .cast::<bool>()
                                        as i32)
                                        == (mirrored as i32))
                                {
                                    let obj: Ptr =
                                        *it.add(ITEM_OBJECT_SCRIPT_READER_OBJ).cast::<Ptr>();
                                    let buffer_storage = std::pin::pin!(Storage::<512>::new(None));
                                    let buffer = buffer_storage.zeroed();
                                    ffi::object_get_display_name(obj, buffer, 512i32);
                                    if ffi::im_gui_selectable(buffer, false) {
                                        ffi::movement_object_disconnect(mov, obj);
                                    }
                                }
                            }
                        }
                        ffi::list_const_iterator_next(begin3);
                    }
                }
                ffi::im_gui_end_list_box();
            }
            if ffi::im_gui_begin_list_box(c_text(c"Available")) {
                {
                    let mut i: u64 = 0i32 as u64;
                    while i < view::elements::<8>(
                        (*mov.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_ITEM_OBJECTS),
                    )
                    .len()
                    {
                        'body_2: {
                            let obj_2: Ptr = *(view::elements::<8>(
                                (*mov.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_ITEM_OBJECTS),
                            )
                            .get(i))
                            .cast::<Ptr>();
                            if {
                                let tmp = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                (!show_connected
                                    && (ffi::item_object_held_by_whom(obj_2)
                                        != 1i32.wrapping_neg()))
                                    || (only_named
                                        && view::characters(tmp.create(|dst| {
                                            ffi::object_get_name(dst, obj_2);
                                        }))
                                        .is_empty())
                            } {
                                break 'body_2;
                            }
                            let mut found: bool = false;
                            {
                                let range4: Ptr = list;
                                let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin4 = begin4_storage.create(|dst| {
                                    ffi::list_begin(dst, range4);
                                });
                                let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end4 = end4_storage.create(|dst| {
                                    ffi::list_end(dst, range4);
                                });
                                'cycle_3: while ffi::std_different_5(begin4, end4) {
                                    {
                                        let it_2: Ptr = ffi::list_const_iterator_star(begin4);
                                        {
                                            if ((ffi::object_get_id(obj_2)
                                                == ffi::object_get_id(
                                                    ffi::item_object_script_reader_get(it_2),
                                                ))
                                                && ((*it_2
                                                    .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE)
                                                    .cast::<u32>()
                                                    as i32)
                                                    == (type_value as i32)))
                                                && ((*it_2
                                                    .add(
                                                        ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR,
                                                    )
                                                    .cast::<bool>()
                                                    as i32)
                                                    == (mirrored as i32))
                                            {
                                                found = true;
                                                break 'cycle_3;
                                            }
                                        }
                                    }
                                    ffi::list_const_iterator_next(begin4);
                                }
                            }
                            if !found {
                                let ref_value: Ptr = ffi::item_object_item_ref(obj_2);
                                if ffi::item_has_attachment(
                                    ffi::asset_ref_get(ref_value),
                                    type_value,
                                ) {
                                    let held_by_id: i32 = ffi::item_object_held_by_whom(obj_2);
                                    let mut held_by: Ptr = NULL;
                                    if held_by_id != 1i32.wrapping_neg() {
                                        held_by = ffi::scene_graph_get_object_from_id(
                                            *obj_2.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                                            held_by_id,
                                        );
                                    }
                                    let buffer_2_storage =
                                        std::pin::pin!(Storage::<512>::new(None));
                                    let buffer_2 = buffer_2_storage.zeroed();
                                    ffi::object_get_display_name(obj_2, buffer_2, 512i32);
                                    let mut length: u64 = ffi::strlen(buffer_2);
                                    if held_by != NULL {
                                        if {
                                            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            view::characters(tmp_2.create(|dst| {
                                                ffi::object_get_name(dst, held_by);
                                            }))
                                            .is_empty()
                                        } {
                                            length = length.wrapping_add(ffi::sprintf(
                                                buffer_2.wrapping_offset(length as isize),
                                                c_text(c" held by %d"),
                                                ffi::object_get_id(held_by),
                                            )
                                                as u64);
                                        } else {
                                            {
                                                let tmp_3 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                length = length.wrapping_add(ffi::sprintf_2(
                                                    buffer_2.wrapping_offset(length as isize),
                                                    c_text(c" held by %d (%s)"),
                                                    ffi::object_get_id(held_by),
                                                    view::characters(tmp_3.create(|dst| {
                                                        ffi::object_get_name(dst, held_by);
                                                    }))
                                                    .first,
                                                )
                                                    as u64);
                                            }
                                        }
                                    }
                                    if ffi::im_gui_selectable(buffer_2, false) {
                                        let attachment_ref_storage = std::pin::pin!(
                                            Storage::<16>::new(Some(ffi::drop_asset_ref))
                                        );
                                        let attachment_ref = attachment_ref_storage.create(|dst| {
                                            ffi::init_asset_ref(dst);
                                        });
                                        ffi::movement_object_attach_item_to_slot_editor(
                                            mov,
                                            ffi::object_get_id(obj_2),
                                            type_value,
                                            mirrored,
                                            attachment_ref,
                                        );
                                    }
                                }
                            }
                        }
                        i = i.wrapping_add(1u64);
                    }
                }
                ffi::im_gui_end_list_box();
            }
            ffi::im_gui_tree_pop();
        }
    }
}

// DrawLaunchCustomGuiButton
pub(crate) unsafe extern "C" fn draw_launch_custom_gui_button(
    obj: Ptr,
    are_script_params_read_only: Ptr,
    button_instance_id: i32,
) {
    unsafe {
        if button_instance_id != 1i32.wrapping_neg() {
            ffi::im_gui_push_id(button_instance_id);
        }
        if (ffi::object_get_type(obj) as i32) == (HOTSPOT_OBJECT as i32) {
            let hotspot: Ptr = obj;
            if ffi::hotspot_has_custom_gui(hotspot)
                && ffi::im_gui_button(c_text(c"Open custom editor"))
            {
                ffi::hotspot_launch_custom_gui(hotspot);
            }
            *are_script_params_read_only.cast::<bool>() =
                ffi::hotspot_object_inspector_read_only(hotspot);
        } else {
            if (ffi::object_get_type(obj) as i32) == (PLACEHOLDER_OBJECT as i32) {
                let placeholder: Ptr = obj;
                if {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::script_params_has_param(
                        ffi::object_get_script_params(placeholder),
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Dialogue"));
                        }),
                    )
                } {
                    if ffi::im_gui_button(c_text(c"Launch dialogue editor")) {
                        let buffer_storage = std::pin::pin!(Storage::<64>::new(None));
                        let buffer = buffer_storage.zeroed();
                        ffi::sprintf(
                            buffer,
                            c_text(c"edit_dialogue_id%i"),
                            ffi::object_get_id(placeholder),
                        );
                        {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::level_message(
                                *((*placeholder.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_LEVEL))
                                .cast::<Ptr>(),
                                tmp_2.create(|dst| {
                                    ffi::init_basic_string(dst, buffer);
                                }),
                            );
                        }
                    }
                    *are_script_params_read_only.cast::<bool>() = true;
                }
            }
        }
        if button_instance_id != 1i32.wrapping_neg() {
            ffi::im_gui_pop_id();
        }
    }
}

// DrawObjectInfoFlat
pub(crate) unsafe extern "C" fn draw_object_info_flat(mut obj: Ptr) {
    unsafe {
        ffi::im_gui_indent(ffi::im_gui_get_tree_node_to_label_spacing());
        ffi::object_draw_im_gui_editor(obj);
        ffi::im_gui_unindent(ffi::im_gui_get_tree_node_to_label_spacing());
        let mut are_script_params_read_only: bool = false;
        ffi::draw_launch_custom_gui_button(
            obj,
            (&raw mut are_script_params_read_only).cast::<u8>(),
        );
        let mut temp_enabled: bool = *obj.add(OBJECT_ENABLED).cast::<bool>();
        if ffi::im_gui_checkbox(c_text(c"Enabled"), (&raw mut temp_enabled).cast::<u8>()) {
            ffi::object_set_enabled(obj, temp_enabled);
        }
        let name_len: u64 = 64i32 as u64;
        let name_storage = std::pin::pin!(Storage::<64>::new(None));
        let name = name_storage.zeroed();
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::strscpy(
                name,
                view::characters(tmp.create(|dst| {
                    ffi::object_get_name(dst, obj);
                }))
                .first,
                name_len,
            );
        }
        if ffi::im_gui_input_text_2(c_text(c"Name"), name, name_len) {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::object_set_name(
                    obj,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, name);
                    }),
                );
            }
            ffi::map_editor_queue_save_history_state(
                *((*obj.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                    .cast::<Ptr>(),
            );
        }
        if (ffi::object_get_type(obj) as i32) == (PREFAB as i32) {
            let prefab: Ptr = obj;
            let mut prefab_locked: bool = false;
            prefab_locked = *prefab.add(PREFAB_PREFAB_LOCKED).cast::<bool>();
            if ffi::im_gui_checkbox(
                c_text(c"Prefab Locked"),
                (&raw mut prefab_locked).cast::<u8>(),
            ) {
                *prefab.add(PREFAB_PREFAB_LOCKED).cast::<bool>() = prefab_locked;
                ffi::map_editor_queue_save_history_state(
                    *((*prefab.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                        .cast::<Ptr>(),
                );
            }
            crate::gui::dimgui::format::text(format!(
                "Prefab Source: {}",
                crate::gui::controls::string(ffi::path_get_original_path(
                    prefab.add(PREFAB_PREFAB_PATH)
                ))
            ));
        }
        let mut changed: bool = false;
        let translation_storage = std::pin::pin!(Storage::<12>::new(None));
        let translation = translation_storage.create(|dst| {
            copy_bytes(ffi::object_get_translation(obj), dst, 12);
        });
        if ffi::im_gui_drag_float3(
            c_text(c"Translation"),
            translation.wrapping_offset((0i32 as isize).wrapping_mul(4)),
            0.01_f32,
        ) || ffi::im_gui_is_item_active()
        {
            ffi::object_set_translation(obj, translation);
            changed = true;
        }
        let scale_storage = std::pin::pin!(Storage::<12>::new(None));
        let scale = scale_storage.create(|dst| {
            copy_bytes(ffi::object_get_scale(obj), dst, 12);
        });
        if ffi::im_gui_drag_float3(
            c_text(c"Scale"),
            scale.wrapping_offset((0i32 as isize).wrapping_mul(4)),
            0.01_f32,
        ) || ffi::im_gui_is_item_active()
        {
            ffi::object_set_scale(obj, scale);
            changed = true;
        }
        let euler_angles_storage = std::pin::pin!(Storage::<12>::new(None));
        let euler_angles = euler_angles_storage.create(|dst| {
            ffi::object_get_rotation_euler(obj).store(dst);
        });
        {
            let target = euler_angles;
            view::Components::<3>::load(target)
                .mul(view::Components::<3>::splat(
                    180.0f32 / (3.141_592_653_589_793_f64 as f32),
                ))
                .store(target)
        };
        if ffi::im_gui_drag_float3_2(
            c_text(c"Rotation"),
            euler_angles.wrapping_offset((0i32 as isize).wrapping_mul(4)),
            1.0f32,
            0.0f32,
            0.0f32,
            c_text(c"%.0f"),
        ) || ffi::im_gui_is_item_active()
        {
            {
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                ffi::object_set_rotation_euler(
                    obj,
                    tmp_4.create(|dst| {
                        ffi::div(
                            dst,
                            tmp_3.create(|dst| {
                                ffi::star(dst, euler_angles, 3.141_592_653_589_793_f64 as f32);
                            }),
                            180.0f32,
                        );
                    }),
                );
            }
            changed = true;
        }
        if ffi::im_gui_button(c_text(c"Reset Rotation")) {
            {
                let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                ffi::object_set_rotation(
                    obj,
                    tmp_5.create(|dst| {
                        ffi::init_quaternion(dst);
                    }),
                );
            }
            changed = true;
        }
        if changed {
            ffi::scene_graph_update_physics_transforms(*obj.add(OBJECT_SCENEGRAPH).cast::<Ptr>());
            ffi::map_editor_queue_save_history_state(
                *((*obj.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                    .cast::<Ptr>(),
            );
        }
        let scenegraph: Ptr = *obj.add(OBJECT_SCENEGRAPH).cast::<Ptr>();
        ffi::im_gui_separator();
        let mut show_connections: bool = false;
        'choice_1: {
            match ffi::object_get_type(obj) as i32 {
                key if key == (MOVEMENT_OBJECT as i32) => {
                    {
                        static mut only_named: bool = false;
                        crate::gui::dimgui::format::text("Connected objects");
                        ffi::im_gui_checkbox(
                            c_text(c"Show only named items in available list"),
                            (&raw mut only_named).cast::<u8>(),
                        );
                        static mut show_connected: bool = true;
                        ffi::im_gui_checkbox(
                            c_text(c"Show items with connections in available list"),
                            (&raw mut show_connected).cast::<u8>(),
                        );
                        let mov: Ptr = obj;
                        let text_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                        let text = text_storage.create(|dst| {
                            ffi::init_vector(dst);
                        });
                        ffi::vector_reserve(text, 1024i32 as u64);
                        {
                            let tmp_6 = std::pin::pin!(Storage::<1>::new(None));
                            ffi::vector_resize_2(
                                text,
                                (ffi::strlen(c_text(c"Nothing"))).wrapping_add(1i32 as u64),
                                tmp_6.put(0i8),
                            );
                        }
                        ffi::strcpy(view::elements::<1>(text).first, c_text(c"Nothing"));
                        let mut item_index: i32 = 0i32;
                        let mut path_point_count: i32 = 0i32;
                        {
                            let range2: Ptr = scenegraph.add(SCENE_GRAPH_PATH_POINTS);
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
                                    let obj_2: Ptr = *view::cursor(begin2).cast::<Ptr>();
                                    {
                                        if {
                                            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            !(only_named
                                                && view::characters(tmp_7.create(|dst| {
                                                    ffi::object_get_name(dst, obj_2);
                                                }))
                                                .is_empty())
                                        } {
                                            ffi::get_display_name(obj_2, text);
                                            if ffi::object_get_id(obj_2)
                                                == *mov
                                                    .add(MOVEMENT_OBJECT_CONNECTED_PATHPOINT_ID)
                                                    .cast::<i32>()
                                            {
                                                item_index = path_point_count.wrapping_add(1i32);
                                            }
                                            path_point_count = path_point_count.wrapping_add(1i32);
                                        }
                                    }
                                }
                                view::advance_cursor(begin2, 8);
                            }
                        }
                        let mut movement_object_count: i32 = 0i32;
                        {
                            let range2_2: Ptr = scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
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
                                    let obj_3: Ptr = *view::cursor(begin2_2).cast::<Ptr>();
                                    {
                                        if {
                                            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            !(only_named
                                                && view::characters(tmp_8.create(|dst| {
                                                    ffi::object_get_name(dst, obj_3);
                                                }))
                                                .is_empty())
                                                && (ffi::object_get_id(mov)
                                                    != ffi::object_get_id(obj_3))
                                        } {
                                            ffi::get_display_name(obj_3, text);
                                            if ffi::object_get_id(obj_3)
                                                == *mov
                                                    .add(MOVEMENT_OBJECT_CONNECTED_PATHPOINT_ID)
                                                    .cast::<i32>()
                                            {
                                                item_index = path_point_count
                                                    .wrapping_add(movement_object_count)
                                                    .wrapping_add(1i32);
                                            }
                                            movement_object_count =
                                                movement_object_count.wrapping_add(1i32);
                                        }
                                    }
                                }
                                view::advance_cursor(begin2_2, 8);
                            }
                        }
                        {
                            let tmp_9 = std::pin::pin!(Storage::<1>::new(None));
                            ffi::vector_push_back(text, tmp_9.put(0i8));
                        }
                        if ffi::im_gui_combo(
                            c_text(c"Path object"),
                            (&raw mut item_index).cast::<u8>(),
                            view::elements::<1>(text).first,
                        ) {
                            if (item_index == 0i32)
                                && (*mov
                                    .add(MOVEMENT_OBJECT_CONNECTED_PATHPOINT_ID)
                                    .cast::<i32>()
                                    != 1i32.wrapping_neg())
                            {
                                ffi::movement_object_disconnect(
                                    mov,
                                    ffi::scene_graph_get_object_from_id(
                                        scenegraph,
                                        *mov.add(MOVEMENT_OBJECT_CONNECTED_PATHPOINT_ID)
                                            .cast::<i32>(),
                                    ),
                                );
                            } else {
                                let mut offset: u64 = 0i32 as u64;
                                {
                                    let mut i: i32 = 0i32;
                                    while i < item_index {
                                        {
                                            offset = offset.wrapping_add(
                                                (ffi::strlen(
                                                    (view::elements::<1>(text).first)
                                                        .wrapping_offset(offset as isize),
                                                ))
                                                .wrapping_add(1i32 as u64),
                                            );
                                        }
                                        i = i.wrapping_add(1i32);
                                    }
                                }
                                let id: i32 = ffi::atoi(
                                    (view::elements::<1>(text).first)
                                        .wrapping_offset(offset as isize),
                                );
                                ffi::movement_object_connect_to(
                                    mov,
                                    ffi::scene_graph_get_object_from_id(scenegraph, id),
                                );
                            }
                        }
                        let list_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_list)));
                        let list = list_storage.create(|dst| {
                            ffi::init_list(dst, mov.add(MOVEMENT_OBJECT_ITEM_CONNECTIONS));
                        });
                        ffi::print_connections(
                            mov,
                            c_text(c"Grip"),
                            list,
                            AT_GRIP,
                            false,
                            show_connected,
                            only_named,
                        );
                        ffi::print_connections(
                            mov,
                            c_text(c"Mirrored grip"),
                            list,
                            AT_GRIP,
                            true,
                            show_connected,
                            only_named,
                        );
                        ffi::print_connections(
                            mov,
                            c_text(c"Sheathe"),
                            list,
                            AT_SHEATHE,
                            false,
                            show_connected,
                            only_named,
                        );
                        ffi::print_connections(
                            mov,
                            c_text(c"Mirrored sheathe"),
                            list,
                            AT_SHEATHE,
                            true,
                            show_connected,
                            only_named,
                        );
                        if ffi::im_gui_tree_node_2(c_text(c"Connected objects")) {
                            show_connections = true;
                            let rig: Ptr = ffi::movement_object_rigged_object(mov);
                            if !rig.is_null()
                                && !(view::elements::<312>(rig.add(RIGGED_OBJECT_CHILDREN))
                                    .is_empty())
                            {
                                if ffi::im_gui_begin_list_box(c_text(c"Attached objects")) {
                                    {
                                        let range5: Ptr = rig.add(RIGGED_OBJECT_CHILDREN);
                                        let begin5_storage =
                                            std::pin::pin!(Storage::<8>::new(None));
                                        let begin5 = begin5_storage.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<312>(range5).first,
                                            );
                                        });
                                        let end5_storage = std::pin::pin!(Storage::<8>::new(None));
                                        let end5 = end5_storage.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<312>(range5).last,
                                            );
                                        });
                                        while view::cursor(begin5) != view::cursor(end5) {
                                            {
                                                let i_2: Ptr = view::cursor(begin5);
                                                {
                                                    let ptr_2: Ptr = *i_2
                                                        .add(ATTACHED_ENV_OBJECT_DIRECT_PTR)
                                                        .cast::<Ptr>();
                                                    let buffer_storage =
                                                        std::pin::pin!(Storage::<512>::new(None));
                                                    let buffer = buffer_storage.zeroed();
                                                    ffi::object_get_display_name(
                                                        ptr_2, buffer, 512i32,
                                                    );
                                                    if ffi::im_gui_selectable(buffer, false) {
                                                        ffi::object_set_parent(ptr_2, NULL);
                                                    }
                                                }
                                            }
                                            view::advance_cursor(begin5, 312);
                                        }
                                    }
                                    ffi::im_gui_end_list_box();
                                }
                            }
                        }
                        break 'choice_1;
                    }
                    {
                        let mut item: Ptr = obj;
                        let mut held_by: Ptr = NULL;
                        if ffi::item_object_held_by_whom(item) != 1i32.wrapping_neg() {
                            held_by = ffi::scene_graph_get_object_from_id(
                                scenegraph,
                                ffi::item_object_held_by_whom(item),
                            );
                            if ffi::im_gui_button(c_text(c"X")) {
                                ffi::item_object_disconnect(item, held_by);
                            } else {
                                ffi::im_gui_same_line_2();
                                if {
                                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    view::characters(tmp_10.create(|dst| {
                                        ffi::object_get_name(dst, held_by);
                                    }))
                                    .is_empty()
                                } {
                                    crate::gui::dimgui::format::text(format!(
                                        "Held by {}",
                                        ffi::object_get_id(held_by)
                                    ));
                                } else {
                                    {
                                        let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        crate::gui::dimgui::format::text(format!(
                                            "Held by {} ({})",
                                            ffi::object_get_id(held_by),
                                            crate::gui::controls::string(
                                                view::characters(tmp_11.create(|dst| {
                                                    ffi::object_get_name(dst, held_by);
                                                }))
                                                .first
                                            )
                                        ));
                                    }
                                }
                            }
                        } else {
                            crate::gui::dimgui::format::text("Not held by anyone");
                        }
                        if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    {
                        let mut path_obj: Ptr = obj;
                        if ffi::im_gui_begin_list_box(c_text(c"Connected")) {
                            {
                                let mut range3: Ptr = scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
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
                                        let mut movement_object: Ptr = view::cursor(begin3);
                                        {
                                            let mut mov_obj: Ptr = *movement_object.cast::<Ptr>();
                                            if *mov_obj
                                                .add(MOVEMENT_OBJECT_CONNECTED_PATHPOINT_ID)
                                                .cast::<i32>()
                                                == ffi::object_get_id(path_obj)
                                            {
                                                let buffer_2_storage =
                                                    std::pin::pin!(Storage::<512>::new(None));
                                                let buffer_2 = buffer_2_storage.zeroed();
                                                ffi::movement_object_get_display_name(
                                                    mov_obj, buffer_2, 512i32,
                                                );
                                                if ffi::im_gui_selectable(buffer_2, false) {
                                                    ffi::movement_object_disconnect(
                                                        mov_obj, path_obj,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3, 8);
                                }
                            }
                            {
                                let mut i_3: u64 = 0i32 as u64;
                                while i_3
                                    < view::elements::<4>(
                                        path_obj.add(PATH_POINT_OBJECT_CONNECTION_IDS),
                                    )
                                    .len()
                                {
                                    {
                                        let mut obj_4: Ptr = ffi::scene_graph_get_object_from_id(
                                            scenegraph,
                                            *(view::elements::<4>(
                                                path_obj.add(PATH_POINT_OBJECT_CONNECTION_IDS),
                                            )
                                            .get(i_3))
                                            .cast::<i32>(),
                                        );
                                        let buffer_3_storage =
                                            std::pin::pin!(Storage::<512>::new(None));
                                        let buffer_3 = buffer_3_storage.zeroed();
                                        ffi::object_get_display_name(obj_4, buffer_3, 512i32);
                                        if ffi::im_gui_selectable(buffer_3, false) {
                                            ffi::path_point_object_disconnect(path_obj, obj_4);
                                        }
                                    }
                                    i_3 = i_3.wrapping_add(1u64);
                                }
                            }
                            ffi::im_gui_end_list_box();
                        }
                        if ffi::im_gui_begin_list_box(c_text(c"Available characters")) {
                            {
                                let mut range3_2: Ptr =
                                    scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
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
                                        let mut movement_object_2: Ptr = view::cursor(begin3_2);
                                        {
                                            let mut obj_5: Ptr = *movement_object_2.cast::<Ptr>();
                                            if *obj_5
                                                .add(MOVEMENT_OBJECT_CONNECTED_PATHPOINT_ID)
                                                .cast::<i32>()
                                                != ffi::object_get_id(path_obj)
                                            {
                                                let buffer_4_storage =
                                                    std::pin::pin!(Storage::<512>::new(None));
                                                let buffer_4 = buffer_4_storage.zeroed();
                                                ffi::movement_object_get_display_name(
                                                    obj_5, buffer_4, 512i32,
                                                );
                                                if ffi::im_gui_selectable(buffer_4, false) {
                                                    ffi::movement_object_connect_to(
                                                        obj_5, path_obj,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_2, 8);
                                }
                            }
                            ffi::im_gui_end_list_box();
                        }
                        if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    {
                        static mut only_named_2: bool = false;
                        crate::gui::dimgui::format::text("Connected objects");
                        ffi::im_gui_checkbox(
                            c_text(c"Show only named items in available list"),
                            (&raw mut only_named_2).cast::<u8>(),
                        );
                        static mut show_connected_2: bool = true;
                        ffi::im_gui_checkbox(
                            c_text(c"Show items with connections in available list"),
                            (&raw mut show_connected_2).cast::<u8>(),
                        );
                        let mut nav_con: Ptr = obj;
                        if ffi::im_gui_begin_list_box(c_text(c"Connected")) {
                            {
                                let mut i_4: u64 = 0i32 as u64;
                                while i_4
                                    < view::elements::<12>(
                                        nav_con.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS),
                                    )
                                    .len()
                                {
                                    {
                                        let mut obj_6: Ptr = ffi::scene_graph_get_object_from_id(
                                            scenegraph,
                                            *((view::elements::<12>(
                                                nav_con.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS),
                                            )
                                            .get(i_4))
                                            .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID))
                                            .cast::<i32>(),
                                        );
                                        let buffer_5_storage =
                                            std::pin::pin!(Storage::<512>::new(None));
                                        let buffer_5 = buffer_5_storage.zeroed();
                                        ffi::object_get_display_name(obj_6, buffer_5, 512i32);
                                        if ffi::im_gui_selectable(buffer_5, false) {
                                            ffi::navmesh_connection_object_disconnect(
                                                nav_con, obj_6,
                                            );
                                        }
                                    }
                                    i_4 = i_4.wrapping_add(1u64);
                                }
                            }
                            ffi::im_gui_end_list_box();
                        }
                        if ffi::im_gui_begin_list_box(c_text(c"Available")) {
                            {
                                let mut range3_3: Ptr =
                                    scenegraph.add(SCENE_GRAPH_NAVMESH_CONNECTIONS);
                                let begin3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_3 = begin3_3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3_3).first);
                                });
                                let end3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_3 = end3_3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3_3).last);
                                });
                                while view::cursor(begin3_3) != view::cursor(end3_3) {
                                    'body_10: {
                                        let mut navmesh_connection: Ptr = view::cursor(begin3_3);
                                        {
                                            let mut obj_7: Ptr = *navmesh_connection.cast::<Ptr>();
                                            if (ffi::object_get_id(obj_7)
                                                == ffi::object_get_id(nav_con))
                                                || (!show_connected_2
                                                    && !(view::elements::<12>(obj_7.add(
                                                        NAVMESH_CONNECTION_OBJECT_CONNECTIONS,
                                                    ))
                                                    .is_empty()))
                                            {
                                                break 'body_10;
                                            }
                                            let mut connected: bool = false;
                                            {
                                                let mut range4: Ptr = nav_con
                                                    .add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS);
                                                let begin4_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin4 = begin4_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<12>(range4).first,
                                                    );
                                                });
                                                let end4_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end4 = end4_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<12>(range4).last,
                                                    );
                                                });
                                                'cycle_11: while view::cursor(begin4)
                                                    != view::cursor(end4)
                                                {
                                                    {
                                                        let mut connection: Ptr =
                                                            view::cursor(begin4);
                                                        {
                                                            if ffi::object_get_id(obj_7) == *connection.add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID).cast::<i32>() {connected = true;break 'cycle_11;}
                                                        }
                                                    }
                                                    view::advance_cursor(begin4, 12);
                                                }
                                            }
                                            if {
                                                let tmp_12 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                !connected
                                                    && !(only_named_2
                                                        && view::characters(tmp_12.create(|dst| {
                                                            ffi::object_get_name(dst, obj_7);
                                                        }))
                                                        .is_empty())
                                            } {
                                                let buffer_6_storage =
                                                    std::pin::pin!(Storage::<512>::new(None));
                                                let buffer_6 = buffer_6_storage.zeroed();
                                                ffi::object_get_display_name(
                                                    obj_7, buffer_6, 512i32,
                                                );
                                                if ffi::im_gui_selectable(buffer_6, false) {
                                                    ffi::navmesh_connection_object_connect_to(
                                                        nav_con, obj_7,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_3, 8);
                                }
                            }
                            ffi::im_gui_end_list_box();
                        }
                        if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    {
                        let mut place_obj: Ptr = obj;
                        let mut item_index_2: i32 = 0i32;
                        let text_2_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                        let text_2 = text_2_storage.create(|dst| {
                            ffi::init_vector(dst);
                        });
                        ffi::vector_reserve(text_2, 1024i32 as u64);
                        {
                            let tmp_13 = std::pin::pin!(Storage::<1>::new(None));
                            ffi::vector_resize_2(
                                text_2,
                                (ffi::strlen(c_text(c"Nothing"))).wrapping_add(1i32 as u64),
                                tmp_13.put(0i8),
                            );
                        }
                        ffi::strcpy(view::elements::<1>(text_2).first, c_text(c"Nothing"));
                        {
                            let mut i_5: u64 = 0i32 as u64;
                            while i_5
                                < view::elements::<8>(scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS))
                                    .len()
                            {
                                {
                                    let mut mov_obj_2: Ptr = *(view::elements::<8>(
                                        scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS),
                                    )
                                    .get(i_5))
                                    .cast::<Ptr>();
                                    ffi::get_display_name(mov_obj_2, text_2);
                                    if ffi::object_get_id(mov_obj_2)
                                        == ffi::placeholder_object_get_connect_id(place_obj)
                                    {
                                        item_index_2 = (i_5 as i32).wrapping_add(1i32);
                                    }
                                }
                                i_5 = i_5.wrapping_add(1u64);
                            }
                        }
                        {
                            let tmp_14 = std::pin::pin!(Storage::<1>::new(None));
                            ffi::vector_push_back(text_2, tmp_14.put(0i8));
                        }
                        if ffi::im_gui_combo(
                            c_text(c"##setcon"),
                            (&raw mut item_index_2).cast::<u8>(),
                            view::elements::<1>(text_2).first,
                        ) {
                            if (item_index_2 == 0i32)
                                && (ffi::placeholder_object_get_connect_id(place_obj)
                                    != 1i32.wrapping_neg())
                            {
                                ffi::placeholder_object_disconnect(
                                    place_obj,
                                    ffi::scene_graph_get_object_from_id(
                                        scenegraph,
                                        ffi::placeholder_object_get_connect_id(place_obj),
                                    ),
                                );
                            } else {
                                let mut offset_2: u64 = 0i32 as u64;
                                {
                                    let mut i_6: i32 = 0i32;
                                    while i_6 < item_index_2 {
                                        {
                                            offset_2 = offset_2.wrapping_add(
                                                (ffi::strlen(
                                                    (view::elements::<1>(text_2).first)
                                                        .wrapping_offset(offset_2 as isize),
                                                ))
                                                .wrapping_add(1i32 as u64),
                                            );
                                        }
                                        i_6 = i_6.wrapping_add(1i32);
                                    }
                                }
                                let mut id_2: i32 = ffi::atoi(
                                    (view::elements::<1>(text_2).first)
                                        .wrapping_offset(offset_2 as isize),
                                );
                                ffi::placeholder_object_connect_to(
                                    place_obj,
                                    ffi::scene_graph_get_object_from_id(scenegraph, id_2),
                                );
                            }
                        }
                        if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    {
                        if ffi::im_gui_tree_node_2(c_text(c"Connected objects")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                        show_connections = true;
                    }
                }
                key if key == (ITEM_OBJECT as i32) => {
                    {
                        let item: Ptr = obj;
                        let mut held_by: Ptr = NULL;
                        if ffi::item_object_held_by_whom(item) != 1i32.wrapping_neg() {
                            held_by = ffi::scene_graph_get_object_from_id(
                                scenegraph,
                                ffi::item_object_held_by_whom(item),
                            );
                            if ffi::im_gui_button(c_text(c"X")) {
                                ffi::item_object_disconnect(item, held_by);
                            } else {
                                ffi::im_gui_same_line_2();
                                if {
                                    let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    view::characters(tmp_15.create(|dst| {
                                        ffi::object_get_name(dst, held_by);
                                    }))
                                    .is_empty()
                                } {
                                    crate::gui::dimgui::format::text(format!(
                                        "Held by {}",
                                        ffi::object_get_id(held_by)
                                    ));
                                } else {
                                    {
                                        let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        crate::gui::dimgui::format::text(format!(
                                            "Held by {} ({})",
                                            ffi::object_get_id(held_by),
                                            crate::gui::controls::string(
                                                view::characters(tmp_16.create(|dst| {
                                                    ffi::object_get_name(dst, held_by);
                                                }))
                                                .first
                                            )
                                        ));
                                    }
                                }
                            }
                        } else {
                            crate::gui::dimgui::format::text("Not held by anyone");
                        }
                        if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    {
                        let mut path_obj: Ptr = obj;
                        if ffi::im_gui_begin_list_box(c_text(c"Connected")) {
                            {
                                let mut range3: Ptr = scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                                let begin3_storage_2 = std::pin::pin!(Storage::<8>::new(None));
                                let begin3 = begin3_storage_2.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3).first);
                                });
                                let end3_storage_2 = std::pin::pin!(Storage::<8>::new(None));
                                let end3 = end3_storage_2.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3).last);
                                });
                                while view::cursor(begin3) != view::cursor(end3) {
                                    {
                                        let mut movement_object: Ptr = view::cursor(begin3);
                                        {
                                            let mut mov_obj: Ptr = *movement_object.cast::<Ptr>();
                                            if *mov_obj
                                                .add(MOVEMENT_OBJECT_CONNECTED_PATHPOINT_ID)
                                                .cast::<i32>()
                                                == ffi::object_get_id(path_obj)
                                            {
                                                let buffer_2_storage_2 =
                                                    std::pin::pin!(Storage::<512>::new(None));
                                                let buffer_2 = buffer_2_storage_2.zeroed();
                                                ffi::movement_object_get_display_name(
                                                    mov_obj, buffer_2, 512i32,
                                                );
                                                if ffi::im_gui_selectable(buffer_2, false) {
                                                    ffi::movement_object_disconnect(
                                                        mov_obj, path_obj,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3, 8);
                                }
                            }
                            {
                                let mut i_3: u64 = 0i32 as u64;
                                while i_3
                                    < view::elements::<4>(
                                        path_obj.add(PATH_POINT_OBJECT_CONNECTION_IDS),
                                    )
                                    .len()
                                {
                                    {
                                        let mut obj_4: Ptr = ffi::scene_graph_get_object_from_id(
                                            scenegraph,
                                            *(view::elements::<4>(
                                                path_obj.add(PATH_POINT_OBJECT_CONNECTION_IDS),
                                            )
                                            .get(i_3))
                                            .cast::<i32>(),
                                        );
                                        let buffer_3_storage_2 =
                                            std::pin::pin!(Storage::<512>::new(None));
                                        let buffer_3 = buffer_3_storage_2.zeroed();
                                        ffi::object_get_display_name(obj_4, buffer_3, 512i32);
                                        if ffi::im_gui_selectable(buffer_3, false) {
                                            ffi::path_point_object_disconnect(path_obj, obj_4);
                                        }
                                    }
                                    i_3 = i_3.wrapping_add(1u64);
                                }
                            }
                            ffi::im_gui_end_list_box();
                        }
                        if ffi::im_gui_begin_list_box(c_text(c"Available characters")) {
                            {
                                let mut range3_2: Ptr =
                                    scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                                let begin3_2_storage_2 = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_2 = begin3_2_storage_2.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3_2).first);
                                });
                                let end3_2_storage_2 = std::pin::pin!(Storage::<8>::new(None));
                                let end3_2 = end3_2_storage_2.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3_2).last);
                                });
                                while view::cursor(begin3_2) != view::cursor(end3_2) {
                                    {
                                        let mut movement_object_2: Ptr = view::cursor(begin3_2);
                                        {
                                            let mut obj_5: Ptr = *movement_object_2.cast::<Ptr>();
                                            if *obj_5
                                                .add(MOVEMENT_OBJECT_CONNECTED_PATHPOINT_ID)
                                                .cast::<i32>()
                                                != ffi::object_get_id(path_obj)
                                            {
                                                let buffer_4_storage_2 =
                                                    std::pin::pin!(Storage::<512>::new(None));
                                                let buffer_4 = buffer_4_storage_2.zeroed();
                                                ffi::movement_object_get_display_name(
                                                    obj_5, buffer_4, 512i32,
                                                );
                                                if ffi::im_gui_selectable(buffer_4, false) {
                                                    ffi::movement_object_connect_to(
                                                        obj_5, path_obj,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_2, 8);
                                }
                            }
                            ffi::im_gui_end_list_box();
                        }
                        if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    {
                        static mut only_named_2: bool = false;
                        crate::gui::dimgui::format::text("Connected objects");
                        ffi::im_gui_checkbox(
                            c_text(c"Show only named items in available list"),
                            (&raw mut only_named_2).cast::<u8>(),
                        );
                        static mut show_connected_2: bool = true;
                        ffi::im_gui_checkbox(
                            c_text(c"Show items with connections in available list"),
                            (&raw mut show_connected_2).cast::<u8>(),
                        );
                        let mut nav_con: Ptr = obj;
                        if ffi::im_gui_begin_list_box(c_text(c"Connected")) {
                            {
                                let mut i_4: u64 = 0i32 as u64;
                                while i_4
                                    < view::elements::<12>(
                                        nav_con.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS),
                                    )
                                    .len()
                                {
                                    {
                                        let mut obj_6: Ptr = ffi::scene_graph_get_object_from_id(
                                            scenegraph,
                                            *((view::elements::<12>(
                                                nav_con.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS),
                                            )
                                            .get(i_4))
                                            .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID))
                                            .cast::<i32>(),
                                        );
                                        let buffer_5_storage_2 =
                                            std::pin::pin!(Storage::<512>::new(None));
                                        let buffer_5 = buffer_5_storage_2.zeroed();
                                        ffi::object_get_display_name(obj_6, buffer_5, 512i32);
                                        if ffi::im_gui_selectable(buffer_5, false) {
                                            ffi::navmesh_connection_object_disconnect(
                                                nav_con, obj_6,
                                            );
                                        }
                                    }
                                    i_4 = i_4.wrapping_add(1u64);
                                }
                            }
                            ffi::im_gui_end_list_box();
                        }
                        if ffi::im_gui_begin_list_box(c_text(c"Available")) {
                            {
                                let mut range3_3: Ptr =
                                    scenegraph.add(SCENE_GRAPH_NAVMESH_CONNECTIONS);
                                let begin3_3_storage_2 = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_3 = begin3_3_storage_2.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3_3).first);
                                });
                                let end3_3_storage_2 = std::pin::pin!(Storage::<8>::new(None));
                                let end3_3 = end3_3_storage_2.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3_3).last);
                                });
                                while view::cursor(begin3_3) != view::cursor(end3_3) {
                                    'body_18: {
                                        let mut navmesh_connection: Ptr = view::cursor(begin3_3);
                                        {
                                            let mut obj_7: Ptr = *navmesh_connection.cast::<Ptr>();
                                            if (ffi::object_get_id(obj_7)
                                                == ffi::object_get_id(nav_con))
                                                || (!show_connected_2
                                                    && !(view::elements::<12>(obj_7.add(
                                                        NAVMESH_CONNECTION_OBJECT_CONNECTIONS,
                                                    ))
                                                    .is_empty()))
                                            {
                                                break 'body_18;
                                            }
                                            let mut connected: bool = false;
                                            {
                                                let mut range4: Ptr = nav_con
                                                    .add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS);
                                                let begin4_storage_2 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin4 = begin4_storage_2.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<12>(range4).first,
                                                    );
                                                });
                                                let end4_storage_2 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end4 = end4_storage_2.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<12>(range4).last,
                                                    );
                                                });
                                                'cycle_19: while view::cursor(begin4)
                                                    != view::cursor(end4)
                                                {
                                                    {
                                                        let mut connection: Ptr =
                                                            view::cursor(begin4);
                                                        {
                                                            if ffi::object_get_id(obj_7) == *connection.add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID).cast::<i32>() {connected = true;break 'cycle_19;}
                                                        }
                                                    }
                                                    view::advance_cursor(begin4, 12);
                                                }
                                            }
                                            if {
                                                let tmp_17 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                !connected
                                                    && !(only_named_2
                                                        && view::characters(tmp_17.create(|dst| {
                                                            ffi::object_get_name(dst, obj_7);
                                                        }))
                                                        .is_empty())
                                            } {
                                                let buffer_6_storage_2 =
                                                    std::pin::pin!(Storage::<512>::new(None));
                                                let buffer_6 = buffer_6_storage_2.zeroed();
                                                ffi::object_get_display_name(
                                                    obj_7, buffer_6, 512i32,
                                                );
                                                if ffi::im_gui_selectable(buffer_6, false) {
                                                    ffi::navmesh_connection_object_connect_to(
                                                        nav_con, obj_7,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_3, 8);
                                }
                            }
                            ffi::im_gui_end_list_box();
                        }
                        if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    {
                        let mut place_obj: Ptr = obj;
                        let mut item_index_2: i32 = 0i32;
                        let text_2_storage_2 =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                        let text_2 = text_2_storage_2.create(|dst| {
                            ffi::init_vector(dst);
                        });
                        ffi::vector_reserve(text_2, 1024i32 as u64);
                        {
                            let tmp_18 = std::pin::pin!(Storage::<1>::new(None));
                            ffi::vector_resize_2(
                                text_2,
                                (ffi::strlen(c_text(c"Nothing"))).wrapping_add(1i32 as u64),
                                tmp_18.put(0i8),
                            );
                        }
                        ffi::strcpy(view::elements::<1>(text_2).first, c_text(c"Nothing"));
                        {
                            let mut i_5: u64 = 0i32 as u64;
                            while i_5
                                < view::elements::<8>(scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS))
                                    .len()
                            {
                                {
                                    let mut mov_obj_2: Ptr = *(view::elements::<8>(
                                        scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS),
                                    )
                                    .get(i_5))
                                    .cast::<Ptr>();
                                    ffi::get_display_name(mov_obj_2, text_2);
                                    if ffi::object_get_id(mov_obj_2)
                                        == ffi::placeholder_object_get_connect_id(place_obj)
                                    {
                                        item_index_2 = (i_5 as i32).wrapping_add(1i32);
                                    }
                                }
                                i_5 = i_5.wrapping_add(1u64);
                            }
                        }
                        {
                            let tmp_19 = std::pin::pin!(Storage::<1>::new(None));
                            ffi::vector_push_back(text_2, tmp_19.put(0i8));
                        }
                        if ffi::im_gui_combo(
                            c_text(c"##setcon"),
                            (&raw mut item_index_2).cast::<u8>(),
                            view::elements::<1>(text_2).first,
                        ) {
                            if (item_index_2 == 0i32)
                                && (ffi::placeholder_object_get_connect_id(place_obj)
                                    != 1i32.wrapping_neg())
                            {
                                ffi::placeholder_object_disconnect(
                                    place_obj,
                                    ffi::scene_graph_get_object_from_id(
                                        scenegraph,
                                        ffi::placeholder_object_get_connect_id(place_obj),
                                    ),
                                );
                            } else {
                                let mut offset_2: u64 = 0i32 as u64;
                                {
                                    let mut i_6: i32 = 0i32;
                                    while i_6 < item_index_2 {
                                        {
                                            offset_2 = offset_2.wrapping_add(
                                                (ffi::strlen(
                                                    (view::elements::<1>(text_2).first)
                                                        .wrapping_offset(offset_2 as isize),
                                                ))
                                                .wrapping_add(1i32 as u64),
                                            );
                                        }
                                        i_6 = i_6.wrapping_add(1i32);
                                    }
                                }
                                let mut id_2: i32 = ffi::atoi(
                                    (view::elements::<1>(text_2).first)
                                        .wrapping_offset(offset_2 as isize),
                                );
                                ffi::placeholder_object_connect_to(
                                    place_obj,
                                    ffi::scene_graph_get_object_from_id(scenegraph, id_2),
                                );
                            }
                        }
                        if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    {
                        if ffi::im_gui_tree_node_2(c_text(c"Connected objects")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                        show_connections = true;
                    }
                }
                key if key == (PATH_POINT_OBJECT as i32) => {
                    {
                        let path_obj: Ptr = obj;
                        if ffi::im_gui_begin_list_box(c_text(c"Connected")) {
                            {
                                let range3: Ptr = scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                                let begin3_storage_3 = std::pin::pin!(Storage::<8>::new(None));
                                let begin3 = begin3_storage_3.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3).first);
                                });
                                let end3_storage_3 = std::pin::pin!(Storage::<8>::new(None));
                                let end3 = end3_storage_3.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3).last);
                                });
                                while view::cursor(begin3) != view::cursor(end3) {
                                    {
                                        let movement_object: Ptr = view::cursor(begin3);
                                        {
                                            let mov_obj: Ptr = *movement_object.cast::<Ptr>();
                                            if *mov_obj
                                                .add(MOVEMENT_OBJECT_CONNECTED_PATHPOINT_ID)
                                                .cast::<i32>()
                                                == ffi::object_get_id(path_obj)
                                            {
                                                let buffer_2_storage_3 =
                                                    std::pin::pin!(Storage::<512>::new(None));
                                                let buffer_2 = buffer_2_storage_3.zeroed();
                                                ffi::movement_object_get_display_name(
                                                    mov_obj, buffer_2, 512i32,
                                                );
                                                if ffi::im_gui_selectable(buffer_2, false) {
                                                    ffi::movement_object_disconnect(
                                                        mov_obj, path_obj,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3, 8);
                                }
                            }
                            {
                                let mut i_3: u64 = 0i32 as u64;
                                while i_3
                                    < view::elements::<4>(
                                        path_obj.add(PATH_POINT_OBJECT_CONNECTION_IDS),
                                    )
                                    .len()
                                {
                                    {
                                        let obj_4: Ptr = ffi::scene_graph_get_object_from_id(
                                            scenegraph,
                                            *(view::elements::<4>(
                                                path_obj.add(PATH_POINT_OBJECT_CONNECTION_IDS),
                                            )
                                            .get(i_3))
                                            .cast::<i32>(),
                                        );
                                        let buffer_3_storage_3 =
                                            std::pin::pin!(Storage::<512>::new(None));
                                        let buffer_3 = buffer_3_storage_3.zeroed();
                                        ffi::object_get_display_name(obj_4, buffer_3, 512i32);
                                        if ffi::im_gui_selectable(buffer_3, false) {
                                            ffi::path_point_object_disconnect(path_obj, obj_4);
                                        }
                                    }
                                    i_3 = i_3.wrapping_add(1u64);
                                }
                            }
                            ffi::im_gui_end_list_box();
                        }
                        if ffi::im_gui_begin_list_box(c_text(c"Available characters")) {
                            {
                                let range3_2: Ptr = scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                                let begin3_2_storage_3 = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_2 = begin3_2_storage_3.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3_2).first);
                                });
                                let end3_2_storage_3 = std::pin::pin!(Storage::<8>::new(None));
                                let end3_2 = end3_2_storage_3.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3_2).last);
                                });
                                while view::cursor(begin3_2) != view::cursor(end3_2) {
                                    {
                                        let movement_object_2: Ptr = view::cursor(begin3_2);
                                        {
                                            let obj_5: Ptr = *movement_object_2.cast::<Ptr>();
                                            if *obj_5
                                                .add(MOVEMENT_OBJECT_CONNECTED_PATHPOINT_ID)
                                                .cast::<i32>()
                                                != ffi::object_get_id(path_obj)
                                            {
                                                let buffer_4_storage_3 =
                                                    std::pin::pin!(Storage::<512>::new(None));
                                                let buffer_4 = buffer_4_storage_3.zeroed();
                                                ffi::movement_object_get_display_name(
                                                    obj_5, buffer_4, 512i32,
                                                );
                                                if ffi::im_gui_selectable(buffer_4, false) {
                                                    ffi::movement_object_connect_to(
                                                        obj_5, path_obj,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_2, 8);
                                }
                            }
                            ffi::im_gui_end_list_box();
                        }
                        if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    {
                        static mut only_named_2: bool = false;
                        crate::gui::dimgui::format::text("Connected objects");
                        ffi::im_gui_checkbox(
                            c_text(c"Show only named items in available list"),
                            (&raw mut only_named_2).cast::<u8>(),
                        );
                        static mut show_connected_2: bool = true;
                        ffi::im_gui_checkbox(
                            c_text(c"Show items with connections in available list"),
                            (&raw mut show_connected_2).cast::<u8>(),
                        );
                        let mut nav_con: Ptr = obj;
                        if ffi::im_gui_begin_list_box(c_text(c"Connected")) {
                            {
                                let mut i_4: u64 = 0i32 as u64;
                                while i_4
                                    < view::elements::<12>(
                                        nav_con.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS),
                                    )
                                    .len()
                                {
                                    {
                                        let mut obj_6: Ptr = ffi::scene_graph_get_object_from_id(
                                            scenegraph,
                                            *((view::elements::<12>(
                                                nav_con.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS),
                                            )
                                            .get(i_4))
                                            .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID))
                                            .cast::<i32>(),
                                        );
                                        let buffer_5_storage_3 =
                                            std::pin::pin!(Storage::<512>::new(None));
                                        let buffer_5 = buffer_5_storage_3.zeroed();
                                        ffi::object_get_display_name(obj_6, buffer_5, 512i32);
                                        if ffi::im_gui_selectable(buffer_5, false) {
                                            ffi::navmesh_connection_object_disconnect(
                                                nav_con, obj_6,
                                            );
                                        }
                                    }
                                    i_4 = i_4.wrapping_add(1u64);
                                }
                            }
                            ffi::im_gui_end_list_box();
                        }
                        if ffi::im_gui_begin_list_box(c_text(c"Available")) {
                            {
                                let mut range3_3: Ptr =
                                    scenegraph.add(SCENE_GRAPH_NAVMESH_CONNECTIONS);
                                let begin3_3_storage_3 = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_3 = begin3_3_storage_3.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3_3).first);
                                });
                                let end3_3_storage_3 = std::pin::pin!(Storage::<8>::new(None));
                                let end3_3 = end3_3_storage_3.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3_3).last);
                                });
                                while view::cursor(begin3_3) != view::cursor(end3_3) {
                                    'body_26: {
                                        let mut navmesh_connection: Ptr = view::cursor(begin3_3);
                                        {
                                            let mut obj_7: Ptr = *navmesh_connection.cast::<Ptr>();
                                            if (ffi::object_get_id(obj_7)
                                                == ffi::object_get_id(nav_con))
                                                || (!show_connected_2
                                                    && !(view::elements::<12>(obj_7.add(
                                                        NAVMESH_CONNECTION_OBJECT_CONNECTIONS,
                                                    ))
                                                    .is_empty()))
                                            {
                                                break 'body_26;
                                            }
                                            let mut connected: bool = false;
                                            {
                                                let mut range4: Ptr = nav_con
                                                    .add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS);
                                                let begin4_storage_3 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin4 = begin4_storage_3.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<12>(range4).first,
                                                    );
                                                });
                                                let end4_storage_3 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end4 = end4_storage_3.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<12>(range4).last,
                                                    );
                                                });
                                                'cycle_27: while view::cursor(begin4)
                                                    != view::cursor(end4)
                                                {
                                                    {
                                                        let mut connection: Ptr =
                                                            view::cursor(begin4);
                                                        {
                                                            if ffi::object_get_id(obj_7) == *connection.add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID).cast::<i32>() {connected = true;break 'cycle_27;}
                                                        }
                                                    }
                                                    view::advance_cursor(begin4, 12);
                                                }
                                            }
                                            if {
                                                let tmp_20 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                !connected
                                                    && !(only_named_2
                                                        && view::characters(tmp_20.create(|dst| {
                                                            ffi::object_get_name(dst, obj_7);
                                                        }))
                                                        .is_empty())
                                            } {
                                                let buffer_6_storage_3 =
                                                    std::pin::pin!(Storage::<512>::new(None));
                                                let buffer_6 = buffer_6_storage_3.zeroed();
                                                ffi::object_get_display_name(
                                                    obj_7, buffer_6, 512i32,
                                                );
                                                if ffi::im_gui_selectable(buffer_6, false) {
                                                    ffi::navmesh_connection_object_connect_to(
                                                        nav_con, obj_7,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_3, 8);
                                }
                            }
                            ffi::im_gui_end_list_box();
                        }
                        if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    {
                        let mut place_obj: Ptr = obj;
                        let mut item_index_2: i32 = 0i32;
                        let text_2_storage_3 =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                        let text_2 = text_2_storage_3.create(|dst| {
                            ffi::init_vector(dst);
                        });
                        ffi::vector_reserve(text_2, 1024i32 as u64);
                        {
                            let tmp_21 = std::pin::pin!(Storage::<1>::new(None));
                            ffi::vector_resize_2(
                                text_2,
                                (ffi::strlen(c_text(c"Nothing"))).wrapping_add(1i32 as u64),
                                tmp_21.put(0i8),
                            );
                        }
                        ffi::strcpy(view::elements::<1>(text_2).first, c_text(c"Nothing"));
                        {
                            let mut i_5: u64 = 0i32 as u64;
                            while i_5
                                < view::elements::<8>(scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS))
                                    .len()
                            {
                                {
                                    let mut mov_obj_2: Ptr = *(view::elements::<8>(
                                        scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS),
                                    )
                                    .get(i_5))
                                    .cast::<Ptr>();
                                    ffi::get_display_name(mov_obj_2, text_2);
                                    if ffi::object_get_id(mov_obj_2)
                                        == ffi::placeholder_object_get_connect_id(place_obj)
                                    {
                                        item_index_2 = (i_5 as i32).wrapping_add(1i32);
                                    }
                                }
                                i_5 = i_5.wrapping_add(1u64);
                            }
                        }
                        {
                            let tmp_22 = std::pin::pin!(Storage::<1>::new(None));
                            ffi::vector_push_back(text_2, tmp_22.put(0i8));
                        }
                        if ffi::im_gui_combo(
                            c_text(c"##setcon"),
                            (&raw mut item_index_2).cast::<u8>(),
                            view::elements::<1>(text_2).first,
                        ) {
                            if (item_index_2 == 0i32)
                                && (ffi::placeholder_object_get_connect_id(place_obj)
                                    != 1i32.wrapping_neg())
                            {
                                ffi::placeholder_object_disconnect(
                                    place_obj,
                                    ffi::scene_graph_get_object_from_id(
                                        scenegraph,
                                        ffi::placeholder_object_get_connect_id(place_obj),
                                    ),
                                );
                            } else {
                                let mut offset_2: u64 = 0i32 as u64;
                                {
                                    let mut i_6: i32 = 0i32;
                                    while i_6 < item_index_2 {
                                        {
                                            offset_2 = offset_2.wrapping_add(
                                                (ffi::strlen(
                                                    (view::elements::<1>(text_2).first)
                                                        .wrapping_offset(offset_2 as isize),
                                                ))
                                                .wrapping_add(1i32 as u64),
                                            );
                                        }
                                        i_6 = i_6.wrapping_add(1i32);
                                    }
                                }
                                let mut id_2: i32 = ffi::atoi(
                                    (view::elements::<1>(text_2).first)
                                        .wrapping_offset(offset_2 as isize),
                                );
                                ffi::placeholder_object_connect_to(
                                    place_obj,
                                    ffi::scene_graph_get_object_from_id(scenegraph, id_2),
                                );
                            }
                        }
                        if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    {
                        if ffi::im_gui_tree_node_2(c_text(c"Connected objects")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                        show_connections = true;
                    }
                }
                key if key == (NAVMESH_CONNECTION_OBJECT as i32) => {
                    {
                        static mut only_named_2: bool = false;
                        crate::gui::dimgui::format::text("Connected objects");
                        ffi::im_gui_checkbox(
                            c_text(c"Show only named items in available list"),
                            (&raw mut only_named_2).cast::<u8>(),
                        );
                        static mut show_connected_2: bool = true;
                        ffi::im_gui_checkbox(
                            c_text(c"Show items with connections in available list"),
                            (&raw mut show_connected_2).cast::<u8>(),
                        );
                        let nav_con: Ptr = obj;
                        if ffi::im_gui_begin_list_box(c_text(c"Connected")) {
                            {
                                let mut i_4: u64 = 0i32 as u64;
                                while i_4
                                    < view::elements::<12>(
                                        nav_con.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS),
                                    )
                                    .len()
                                {
                                    {
                                        let obj_6: Ptr = ffi::scene_graph_get_object_from_id(
                                            scenegraph,
                                            *((view::elements::<12>(
                                                nav_con.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS),
                                            )
                                            .get(i_4))
                                            .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID))
                                            .cast::<i32>(),
                                        );
                                        let buffer_5_storage_4 =
                                            std::pin::pin!(Storage::<512>::new(None));
                                        let buffer_5 = buffer_5_storage_4.zeroed();
                                        ffi::object_get_display_name(obj_6, buffer_5, 512i32);
                                        if ffi::im_gui_selectable(buffer_5, false) {
                                            ffi::navmesh_connection_object_disconnect(
                                                nav_con, obj_6,
                                            );
                                        }
                                    }
                                    i_4 = i_4.wrapping_add(1u64);
                                }
                            }
                            ffi::im_gui_end_list_box();
                        }
                        if ffi::im_gui_begin_list_box(c_text(c"Available")) {
                            {
                                let range3_3: Ptr = scenegraph.add(SCENE_GRAPH_NAVMESH_CONNECTIONS);
                                let begin3_3_storage_4 = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_3 = begin3_3_storage_4.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3_3).first);
                                });
                                let end3_3_storage_4 = std::pin::pin!(Storage::<8>::new(None));
                                let end3_3 = end3_3_storage_4.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range3_3).last);
                                });
                                while view::cursor(begin3_3) != view::cursor(end3_3) {
                                    'body_31: {
                                        let navmesh_connection: Ptr = view::cursor(begin3_3);
                                        {
                                            let obj_7: Ptr = *navmesh_connection.cast::<Ptr>();
                                            if (ffi::object_get_id(obj_7)
                                                == ffi::object_get_id(nav_con))
                                                || (!show_connected_2
                                                    && !(view::elements::<12>(obj_7.add(
                                                        NAVMESH_CONNECTION_OBJECT_CONNECTIONS,
                                                    ))
                                                    .is_empty()))
                                            {
                                                break 'body_31;
                                            }
                                            let mut connected: bool = false;
                                            {
                                                let range4: Ptr = nav_con
                                                    .add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS);
                                                let begin4_storage_4 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin4 = begin4_storage_4.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<12>(range4).first,
                                                    );
                                                });
                                                let end4_storage_4 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end4 = end4_storage_4.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<12>(range4).last,
                                                    );
                                                });
                                                'cycle_32: while view::cursor(begin4)
                                                    != view::cursor(end4)
                                                {
                                                    {
                                                        let connection: Ptr = view::cursor(begin4);
                                                        {
                                                            if ffi::object_get_id(obj_7) == *connection.add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID).cast::<i32>() {connected = true;break 'cycle_32;}
                                                        }
                                                    }
                                                    view::advance_cursor(begin4, 12);
                                                }
                                            }
                                            if {
                                                let tmp_23 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                !connected
                                                    && !(only_named_2
                                                        && view::characters(tmp_23.create(|dst| {
                                                            ffi::object_get_name(dst, obj_7);
                                                        }))
                                                        .is_empty())
                                            } {
                                                let buffer_6_storage_4 =
                                                    std::pin::pin!(Storage::<512>::new(None));
                                                let buffer_6 = buffer_6_storage_4.zeroed();
                                                ffi::object_get_display_name(
                                                    obj_7, buffer_6, 512i32,
                                                );
                                                if ffi::im_gui_selectable(buffer_6, false) {
                                                    ffi::navmesh_connection_object_connect_to(
                                                        nav_con, obj_7,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_3, 8);
                                }
                            }
                            ffi::im_gui_end_list_box();
                        }
                        if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    {
                        let mut place_obj: Ptr = obj;
                        let mut item_index_2: i32 = 0i32;
                        let text_2_storage_4 =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                        let text_2 = text_2_storage_4.create(|dst| {
                            ffi::init_vector(dst);
                        });
                        ffi::vector_reserve(text_2, 1024i32 as u64);
                        {
                            let tmp_24 = std::pin::pin!(Storage::<1>::new(None));
                            ffi::vector_resize_2(
                                text_2,
                                (ffi::strlen(c_text(c"Nothing"))).wrapping_add(1i32 as u64),
                                tmp_24.put(0i8),
                            );
                        }
                        ffi::strcpy(view::elements::<1>(text_2).first, c_text(c"Nothing"));
                        {
                            let mut i_5: u64 = 0i32 as u64;
                            while i_5
                                < view::elements::<8>(scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS))
                                    .len()
                            {
                                {
                                    let mut mov_obj_2: Ptr = *(view::elements::<8>(
                                        scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS),
                                    )
                                    .get(i_5))
                                    .cast::<Ptr>();
                                    ffi::get_display_name(mov_obj_2, text_2);
                                    if ffi::object_get_id(mov_obj_2)
                                        == ffi::placeholder_object_get_connect_id(place_obj)
                                    {
                                        item_index_2 = (i_5 as i32).wrapping_add(1i32);
                                    }
                                }
                                i_5 = i_5.wrapping_add(1u64);
                            }
                        }
                        {
                            let tmp_25 = std::pin::pin!(Storage::<1>::new(None));
                            ffi::vector_push_back(text_2, tmp_25.put(0i8));
                        }
                        if ffi::im_gui_combo(
                            c_text(c"##setcon"),
                            (&raw mut item_index_2).cast::<u8>(),
                            view::elements::<1>(text_2).first,
                        ) {
                            if (item_index_2 == 0i32)
                                && (ffi::placeholder_object_get_connect_id(place_obj)
                                    != 1i32.wrapping_neg())
                            {
                                ffi::placeholder_object_disconnect(
                                    place_obj,
                                    ffi::scene_graph_get_object_from_id(
                                        scenegraph,
                                        ffi::placeholder_object_get_connect_id(place_obj),
                                    ),
                                );
                            } else {
                                let mut offset_2: u64 = 0i32 as u64;
                                {
                                    let mut i_6: i32 = 0i32;
                                    while i_6 < item_index_2 {
                                        {
                                            offset_2 = offset_2.wrapping_add(
                                                (ffi::strlen(
                                                    (view::elements::<1>(text_2).first)
                                                        .wrapping_offset(offset_2 as isize),
                                                ))
                                                .wrapping_add(1i32 as u64),
                                            );
                                        }
                                        i_6 = i_6.wrapping_add(1i32);
                                    }
                                }
                                let mut id_2: i32 = ffi::atoi(
                                    (view::elements::<1>(text_2).first)
                                        .wrapping_offset(offset_2 as isize),
                                );
                                ffi::placeholder_object_connect_to(
                                    place_obj,
                                    ffi::scene_graph_get_object_from_id(scenegraph, id_2),
                                );
                            }
                        }
                        if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    {
                        if ffi::im_gui_tree_node_2(c_text(c"Connected objects")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                        show_connections = true;
                    }
                }
                key if key == (PLACEHOLDER_OBJECT as i32) => {
                    {
                        let place_obj: Ptr = obj;
                        let mut item_index_2: i32 = 0i32;
                        let text_2_storage_5 =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                        let text_2 = text_2_storage_5.create(|dst| {
                            ffi::init_vector(dst);
                        });
                        ffi::vector_reserve(text_2, 1024i32 as u64);
                        {
                            let tmp_26 = std::pin::pin!(Storage::<1>::new(None));
                            ffi::vector_resize_2(
                                text_2,
                                (ffi::strlen(c_text(c"Nothing"))).wrapping_add(1i32 as u64),
                                tmp_26.put(0i8),
                            );
                        }
                        ffi::strcpy(view::elements::<1>(text_2).first, c_text(c"Nothing"));
                        {
                            let mut i_5: u64 = 0i32 as u64;
                            while i_5
                                < view::elements::<8>(scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS))
                                    .len()
                            {
                                {
                                    let mov_obj_2: Ptr = *(view::elements::<8>(
                                        scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS),
                                    )
                                    .get(i_5))
                                    .cast::<Ptr>();
                                    ffi::get_display_name(mov_obj_2, text_2);
                                    if ffi::object_get_id(mov_obj_2)
                                        == ffi::placeholder_object_get_connect_id(place_obj)
                                    {
                                        item_index_2 = (i_5 as i32).wrapping_add(1i32);
                                    }
                                }
                                i_5 = i_5.wrapping_add(1u64);
                            }
                        }
                        {
                            let tmp_27 = std::pin::pin!(Storage::<1>::new(None));
                            ffi::vector_push_back(text_2, tmp_27.put(0i8));
                        }
                        if ffi::im_gui_combo(
                            c_text(c"##setcon"),
                            (&raw mut item_index_2).cast::<u8>(),
                            view::elements::<1>(text_2).first,
                        ) {
                            if (item_index_2 == 0i32)
                                && (ffi::placeholder_object_get_connect_id(place_obj)
                                    != 1i32.wrapping_neg())
                            {
                                ffi::placeholder_object_disconnect(
                                    place_obj,
                                    ffi::scene_graph_get_object_from_id(
                                        scenegraph,
                                        ffi::placeholder_object_get_connect_id(place_obj),
                                    ),
                                );
                            } else {
                                let mut offset_2: u64 = 0i32 as u64;
                                {
                                    let mut i_6: i32 = 0i32;
                                    while i_6 < item_index_2 {
                                        {
                                            offset_2 = offset_2.wrapping_add(
                                                (ffi::strlen(
                                                    (view::elements::<1>(text_2).first)
                                                        .wrapping_offset(offset_2 as isize),
                                                ))
                                                .wrapping_add(1i32 as u64),
                                            );
                                        }
                                        i_6 = i_6.wrapping_add(1i32);
                                    }
                                }
                                let id_2: i32 = ffi::atoi(
                                    (view::elements::<1>(text_2).first)
                                        .wrapping_offset(offset_2 as isize),
                                );
                                ffi::placeholder_object_connect_to(
                                    place_obj,
                                    ffi::scene_graph_get_object_from_id(scenegraph, id_2),
                                );
                            }
                        }
                        if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    {
                        if ffi::im_gui_tree_node_2(c_text(c"Connected objects")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                        show_connections = true;
                    }
                }
                key if key == (HOTSPOT_OBJECT as i32) => {
                    {
                        if ffi::im_gui_tree_node_2(c_text(c"Connected objects")) {
                            show_connections = true;
                        }
                        break 'choice_1;
                    }
                    if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                        show_connections = true;
                    }
                }
                _ => {
                    if ffi::im_gui_tree_node_2(c_text(c"Hotspots connected to this")) {
                        show_connections = true;
                    }
                }
            }
        }
        if show_connections {
            if !(view::elements::<4>(obj.add(OBJECT_CONNECTED_TO)).is_empty()) {
                if ffi::im_gui_begin_list_box(c_text(c"Hotspots")) {
                    {
                        let mut i_7: u64 = 0i32 as u64;
                        while i_7 < view::elements::<4>(obj.add(OBJECT_CONNECTED_TO)).len() {
                            {
                                let ptr_3: Ptr = ffi::scene_graph_get_object_from_id(
                                    scenegraph,
                                    *(view::elements::<4>(obj.add(OBJECT_CONNECTED_TO)).get(i_7))
                                        .cast::<i32>(),
                                );
                                let buffer_7_storage = std::pin::pin!(Storage::<512>::new(None));
                                let buffer_7 = buffer_7_storage.zeroed();
                                ffi::object_get_display_name(ptr_3, buffer_7, 512i32);
                                if ffi::im_gui_selectable_2(buffer_7) {
                                    ffi::object_disconnect(obj, ptr_3);
                                }
                            }
                            i_7 = i_7.wrapping_add(1u64);
                        }
                    }
                    ffi::im_gui_end_list_box();
                }
            }
            ffi::im_gui_tree_pop();
        }
        ffi::im_gui_separator();
        ffi::draw_color_picker(
            (&raw mut obj).cast::<u8>(),
            1i32 as u32,
            *obj.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
        );
        if (ffi::object_get_type(obj) as i32) == (ENV_OBJECT as i32) {
            let eo: Ptr = obj;
            ffi::im_gui_separator();
            ffi::im_gui_checkbox(c_text(c"no_navmesh"), eo.add(ENV_OBJECT_NO_NAVMESH));
        }
        ffi::im_gui_separator();
        if (ffi::object_get_type(obj) as i32) == (MOVEMENT_OBJECT as i32) {
            let mov_obj_3: Ptr = obj;
            crate::gui::dimgui::format::text(format!(
                "NPC control script: {}",
                crate::gui::controls::string(
                    view::characters(ffi::movement_object_get_current_control_script(mov_obj_3))
                        .first
                )
            ));
            ffi::im_gui_same_line_2();
            if ffi::im_gui_button(c_text(c"Preview script")) {
                *ffi::global_show_script().cast::<bool>() = if ffi::std_equal(
                    ffi::global_preview_script_name(),
                    ffi::movement_object_get_current_control_script(mov_obj_3),
                ) {
                    !(*ffi::global_show_script().cast::<bool>())
                } else {
                    true
                };
                ffi::basic_string_assign_2(
                    ffi::global_preview_script_name(),
                    ffi::movement_object_get_current_control_script(mov_obj_3),
                );
            }
            if ffi::im_gui_button(c_text(c"Set NPC script...")) {
                let buf_size: i32 = 512i32;
                let buffer_8_storage = std::pin::pin!(Storage::<512>::new(None));
                let buffer_8 = buffer_8_storage.zeroed();
                let err: u32 = ffi::dialog_read_file(
                    c_text(c"as"),
                    1i32,
                    c_text(c"Data/Scripts"),
                    buffer_8,
                    buf_size,
                );
                if (err as i32) != (NO_ERR as i32) {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"dimgui.cpp", 1279)
                            .c_string(ffi::dialog_dialog_err_string(err))
                            .newline();
                    }
                } else {
                    let script_name_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let script_name = {
                        let tmp_29 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                        script_name_storage.create(|dst| {
                            ffi::init_basic_string_2(
                                dst,
                                (tmp_29.create(|dst| {
                                    ffi::split_path_file_name(dst, buffer_8);
                                }))
                                .add(PAIR_SECOND_3),
                            );
                        })
                    };
                    ffi::basic_string_assign_2(
                        mov_obj_3.add(MOVEMENT_OBJECT_OBJECT_NPC_SCRIPT_PATH),
                        script_name,
                    );
                    ffi::movement_object_change_control_script(mov_obj_3, script_name);
                }
            }
            if !(view::characters(mov_obj_3.add(MOVEMENT_OBJECT_OBJECT_NPC_SCRIPT_PATH)).is_empty())
            {
                ffi::im_gui_same_line_2();
                if ffi::im_gui_button(c_text(c"Remove control script")) {
                    ffi::basic_string_clear(mov_obj_3.add(MOVEMENT_OBJECT_OBJECT_NPC_SCRIPT_PATH));
                    {
                        let tmp_30 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::movement_object_change_control_script(
                            mov_obj_3,
                            tmp_30.create(|dst| {
                                ffi::level_get_npc_script(
                                    dst,
                                    *((*mov_obj_3.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                        .add(SCENE_GRAPH_LEVEL))
                                    .cast::<Ptr>(),
                                    mov_obj_3,
                                );
                            }),
                        );
                    }
                }
            }
            if *mov_obj_3.add(MOVEMENT_OBJECT_IS_PLAYER).cast::<bool>() {
                {
                    let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    crate::gui::dimgui::format::text(format!(
                        "PC control script: {}",
                        crate::gui::controls::string(
                            view::characters(tmp_31.create(|dst| {
                                ffi::level_get_pc_script(
                                    dst,
                                    *((*mov_obj_3.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                        .add(SCENE_GRAPH_LEVEL))
                                    .cast::<Ptr>(),
                                    mov_obj_3,
                                );
                            }))
                            .first
                        )
                    ));
                }
                ffi::im_gui_same_line_2();
                if ffi::im_gui_button(c_text(c"Preview script##1")) {
                    {
                        let tmp_32 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        *ffi::global_show_script().cast::<bool>() = if ffi::std_equal(
                            ffi::global_preview_script_name(),
                            tmp_32.create(|dst| {
                                ffi::level_get_pc_script(
                                    dst,
                                    *((*mov_obj_3.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                        .add(SCENE_GRAPH_LEVEL))
                                    .cast::<Ptr>(),
                                    mov_obj_3,
                                );
                            }),
                        ) {
                            !(*ffi::global_show_script().cast::<bool>())
                        } else {
                            true
                        };
                    }
                    {
                        let tmp_33 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::basic_string_assign_3(
                            ffi::global_preview_script_name(),
                            tmp_33.create(|dst| {
                                ffi::level_get_pc_script(
                                    dst,
                                    *((*mov_obj_3.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                                        .add(SCENE_GRAPH_LEVEL))
                                    .cast::<Ptr>(),
                                    mov_obj_3,
                                );
                            }),
                        );
                    }
                }
                if ffi::im_gui_button(c_text(c"Set PC script...")) {
                    let buf_size_2: i32 = 512i32;
                    let buffer_9_storage = std::pin::pin!(Storage::<512>::new(None));
                    let buffer_9 = buffer_9_storage.zeroed();
                    let err_2: u32 = ffi::dialog_read_file(
                        c_text(c"as"),
                        1i32,
                        c_text(c"Data/Scripts"),
                        buffer_9,
                        buf_size_2,
                    );
                    if (err_2 as i32) != (NO_ERR as i32) {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"dimgui.cpp", 1306)
                                .c_string(ffi::dialog_dialog_err_string(err_2))
                                .newline();
                        }
                    } else {
                        let script_name_2_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let script_name_2 = {
                            let tmp_35 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            script_name_2_storage.create(|dst| {
                                ffi::init_basic_string_2(
                                    dst,
                                    (tmp_35.create(|dst| {
                                        ffi::split_path_file_name(dst, buffer_9);
                                    }))
                                    .add(PAIR_SECOND_3),
                                );
                            })
                        };
                        ffi::basic_string_assign_2(
                            mov_obj_3.add(MOVEMENT_OBJECT_OBJECT_PC_SCRIPT_PATH),
                            script_name_2,
                        );
                    }
                }
                if !(view::characters(mov_obj_3.add(MOVEMENT_OBJECT_OBJECT_PC_SCRIPT_PATH))
                    .is_empty())
                {
                    ffi::im_gui_same_line_2();
                    if ffi::im_gui_button(c_text(c"Remove control script")) {
                        ffi::basic_string_clear(
                            mov_obj_3.add(MOVEMENT_OBJECT_OBJECT_PC_SCRIPT_PATH),
                        );
                    }
                }
            }
        }
        crate::gui::dimgui::format::text("Script Params");
        let k_second_launch_custom_gui_instance_id: i32 = 1i32;
        ffi::draw_launch_custom_gui_button_2(
            obj,
            (&raw mut are_script_params_read_only).cast::<u8>(),
            k_second_launch_custom_gui_instance_id,
        );
        ffi::im_gui_begin_disabled(are_script_params_read_only);
        if ffi::draw_script_params_editor(ffi::object_get_script_params(obj)) {
            ffi::map_editor_queue_save_history_state(
                *((*obj.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                    .cast::<Ptr>(),
            );
            ffi::object_update_script_params(obj);
        }
        ffi::im_gui_end_disabled();
        ffi::im_gui_separator();
        crate::gui::dimgui::format::text("Debug");
        crate::gui::dimgui::format::text(format!(
            "Selectable: {}",
            crate::gui::controls::string(if *obj.add(OBJECT_SELECTABLE).cast::<bool>() {
                c_text(c"true")
            } else {
                c_text(c"false")
            })
        ));
        if !(*obj.add(OBJECT_PARENT).cast::<Ptr>()).is_null() {
            crate::gui::dimgui::format::text(format!(
                "Parent: {}",
                ffi::object_get_id(*obj.add(OBJECT_PARENT).cast::<Ptr>())
            ));
        } else {
            crate::gui::dimgui::format::text("No Parent");
        }
    }
}

// DrawObjectInfo
pub(crate) unsafe extern "C" fn draw_object_info(mut obj: Ptr, force_expand_script_params: bool) {
    unsafe {
        ffi::im_gui_indent(ffi::im_gui_get_tree_node_to_label_spacing());
        ffi::object_draw_im_gui_editor(obj);
        ffi::im_gui_unindent(ffi::im_gui_get_tree_node_to_label_spacing());
        let mut are_script_params_read_only: bool = false;
        ffi::draw_launch_custom_gui_button(
            obj,
            (&raw mut are_script_params_read_only).cast::<u8>(),
        );
        let mut temp_enabled: bool = *obj.add(OBJECT_ENABLED).cast::<bool>();
        if ffi::im_gui_checkbox(c_text(c"Enabled"), (&raw mut temp_enabled).cast::<u8>()) {
            ffi::object_set_enabled(obj, temp_enabled);
        }
        if ffi::im_gui_tree_node_2(c_text(c"Name")) {
            let name_len: u64 = 64i32 as u64;
            let name_storage = std::pin::pin!(Storage::<64>::new(None));
            let name = name_storage.zeroed();
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::strscpy(
                    name,
                    view::characters(tmp.create(|dst| {
                        ffi::object_get_name(dst, obj);
                    }))
                    .first,
                    name_len,
                );
            }
            if ffi::im_gui_input_text_2(c_text(c"Name"), name, name_len) {
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::object_set_name(
                        obj,
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, name);
                        }),
                    );
                }
                ffi::map_editor_queue_save_history_state(
                    *((*obj.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                        .cast::<Ptr>(),
                );
            }
            if (ffi::object_get_type(obj) as i32) == (PREFAB as i32) {
                let prefab: Ptr = obj;
                let mut prefab_locked: bool = false;
                prefab_locked = *prefab.add(PREFAB_PREFAB_LOCKED).cast::<bool>();
                if ffi::im_gui_checkbox(
                    c_text(c"Prefab Locked"),
                    (&raw mut prefab_locked).cast::<u8>(),
                ) {
                    *prefab.add(PREFAB_PREFAB_LOCKED).cast::<bool>() = prefab_locked;
                    ffi::map_editor_queue_save_history_state(
                        *((*prefab.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_MAP_EDITOR))
                        .cast::<Ptr>(),
                    );
                }
                crate::gui::dimgui::format::text(format!(
                    "Prefab Source: {}",
                    crate::gui::controls::string(ffi::path_get_original_path(
                        prefab.add(PREFAB_PREFAB_PATH)
                    ))
                ));
            }
            ffi::im_gui_tree_pop();
        }
        if ffi::im_gui_tree_node_2(c_text(c"Transform")) {
            let mut changed: bool = false;
            let translation_storage = std::pin::pin!(Storage::<12>::new(None));
            let translation = translation_storage.create(|dst| {
                copy_bytes(ffi::object_get_translation(obj), dst, 12);
            });
            if ffi::im_gui_drag_float3(
                c_text(c"Translation"),
                translation.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                0.01_f32,
            ) || ffi::im_gui_is_item_active()
            {
                ffi::object_set_translation(obj, translation);
                changed = true;
            }
            let scale_storage = std::pin::pin!(Storage::<12>::new(None));
            let scale = scale_storage.create(|dst| {
                copy_bytes(ffi::object_get_scale(obj), dst, 12);
            });
            if ffi::im_gui_drag_float3(
                c_text(c"Scale"),
                scale.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                0.01_f32,
            ) || ffi::im_gui_is_item_active()
            {
                ffi::object_set_scale(obj, scale);
                changed = true;
            }
            let euler_angles_storage = std::pin::pin!(Storage::<12>::new(None));
            let euler_angles = euler_angles_storage.create(|dst| {
                ffi::object_get_rotation_euler(obj).store(dst);
            });
            {
                let target = euler_angles;
                view::Components::<3>::load(target)
                    .mul(view::Components::<3>::splat(
                        180.0f32 / (3.141_592_653_589_793_f64 as f32),
                    ))
                    .store(target)
            };
            if ffi::im_gui_drag_float3_2(
                c_text(c"Rotation"),
                euler_angles.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                1.0f32,
                0.0f32,
                0.0f32,
                c_text(c"%.0f"),
            ) || ffi::im_gui_is_item_active()
            {
                {
                    let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                    ffi::object_set_rotation_euler(
                        obj,
                        tmp_4.create(|dst| {
                            ffi::div(
                                dst,
                                tmp_3.create(|dst| {
                                    ffi::star(dst, euler_angles, 3.141_592_653_589_793_f64 as f32);
                                }),
                                180.0f32,
                            );
                        }),
                    );
                }
                changed = true;
            }
            if ffi::im_gui_button(c_text(c"Reset Rotation")) {
                {
                    let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::object_set_rotation(
                        obj,
                        tmp_5.create(|dst| {
                            ffi::init_quaternion(dst);
                        }),
                    );
                }
                changed = true;
            }
            if changed {
                ffi::scene_graph_update_physics_transforms(
                    *obj.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                );
                ffi::map_editor_queue_save_history_state(
                    *((*obj.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                        .cast::<Ptr>(),
                );
            }
            ffi::im_gui_tree_pop();
        }
        if (ffi::object_get_type(obj) as i32) == (ENV_OBJECT as i32) {
            let eo: Ptr = obj;
            let color_storage = std::pin::pin!(Storage::<12>::new(None));
            let color = color_storage.create(|dst| {
                copy_bytes(ffi::env_object_get_color_tint(eo), dst, 12);
            });
            if ffi::im_gui_tree_node_2(c_text(c"Tint")) {
                if ffi::color_picker(
                    color.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                    NULL,
                    false,
                    false,
                ) {
                    ffi::object_receive_object_message_3(eo, SET_COLOR, color);
                    ffi::map_editor_queue_save_history_state(
                        *((*obj.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                            .cast::<Ptr>(),
                    );
                }
                ffi::im_gui_tree_pop();
            }
            if ffi::im_gui_tree_node_2(c_text(c"Flags")) {
                ffi::im_gui_checkbox(c_text(c"no_navmesh"), eo.add(ENV_OBJECT_NO_NAVMESH));
                ffi::im_gui_tree_pop();
            }
        }
        if (ffi::object_get_type(obj) as i32) == (MOVEMENT_OBJECT as i32) {
            let _mo: Ptr = obj;
            if ffi::im_gui_tree_node_2(c_text(c"Color Palette")) {
                ffi::draw_color_picker(
                    (&raw mut obj).cast::<u8>(),
                    1i32 as u32,
                    *obj.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                );
                ffi::im_gui_tree_pop();
            }
        }
        if force_expand_script_params {
            ffi::im_gui_set_next_item_open(true);
        }
        if ffi::im_gui_tree_node_2(c_text(c"Script Params")) {
            ffi::draw_launch_custom_gui_button(
                obj,
                (&raw mut are_script_params_read_only).cast::<u8>(),
            );
            ffi::im_gui_begin_disabled(are_script_params_read_only);
            if ffi::draw_script_params_editor(ffi::object_get_script_params(obj)) {
                ffi::map_editor_queue_save_history_state(
                    *((*obj.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                        .cast::<Ptr>(),
                );
                ffi::object_update_script_params(obj);
            }
            ffi::im_gui_end_disabled();
            ffi::im_gui_tree_pop();
        }
        if ffi::im_gui_tree_node_2(c_text(c"Debug")) {
            crate::gui::dimgui::format::text(format!(
                "Selectable: {}",
                crate::gui::controls::string(if *obj.add(OBJECT_SELECTABLE).cast::<bool>() {
                    c_text(c"true")
                } else {
                    c_text(c"false")
                })
            ));
            if !(*obj.add(OBJECT_PARENT).cast::<Ptr>()).is_null() {
                crate::gui::dimgui::format::text(format!(
                    "Parent: {}",
                    ffi::object_get_id(*obj.add(OBJECT_PARENT).cast::<Ptr>())
                ));
            } else {
                crate::gui::dimgui::format::text("No Parent");
            }
            ffi::im_gui_tree_pop();
        }
    }
}

// IsCharacterSelceted
pub(crate) unsafe extern "C" fn is_character_selceted(item: Ptr) -> bool {
    unsafe {
        let mut return_value: bool = false;
        if ffi::im_gui_menu_item(view::characters(item.add(SPAWNER_ITEM_DISPLAY_NAME)).first) {
            return_value = true;
        }
        if ffi::im_gui_is_item_hovered() {
            let thumbnail_full_path_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let thumbnail_full_path = thumbnail_full_path_storage.create(|dst| {
                ffi::init_basic_string_3(dst, item.add(SPAWNER_ITEM_THUMBNAIL_PATH));
            });
            if ffi::std_different_6(
                thumbnail_full_path,
                ffi::engine_instance().add(ENGINE_CURRENT_SPAWNER_THUMBNAIL),
            ) {
                if ffi::file_exists(
                    thumbnail_full_path,
                    (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
                ) {
                    {
                        let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                        ffi::asset_ref_assign(
                            ffi::engine_instance().add(ENGINE_SPAWNER_THUMBNAIL),
                            tmp.create(|dst| {
                                ffi::asset_manager_load_sync(
                                    dst,
                                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                                    thumbnail_full_path,
                                    (((PX_NOMIPMAP as i32) | (PX_NOREDUCE as i32))
                                        | (PX_NOCONVERT as i32))
                                        as u32,
                                    0i32 as u32,
                                );
                            }),
                        );
                    }
                } else {
                    ffi::asset_ref_clear(ffi::engine_instance().add(ENGINE_SPAWNER_THUMBNAIL));
                }
                ffi::basic_string_assign_2(
                    ffi::engine_instance().add(ENGINE_CURRENT_SPAWNER_THUMBNAIL),
                    thumbnail_full_path,
                );
            }
            if ffi::asset_ref_valid(ffi::engine_instance().add(ENGINE_SPAWNER_THUMBNAIL)) {
                {
                    let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::im_gui_push_style_color(
                        IM_GUI_COL_POPUP_BG as i32,
                        tmp_2.create(|dst| {
                            ffi::init_im_vec4(
                                dst,
                                0.5f64 as f32,
                                0.5f64 as f32,
                                1.0f64 as f32,
                                0.5f64 as f32,
                            );
                        }),
                    );
                }
                ffi::im_gui_begin_tooltip();
                ffi::im_gui_push_text_wrap_pos(450.0f32);
                ffi::textures_ensure_in_vram(
                    ffi::textures_instance(),
                    ffi::engine_instance().add(ENGINE_SPAWNER_THUMBNAIL),
                );
                {
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_gui_image(
                        ffi::textures_im_gui_texture_id(
                            ffi::textures_instance(),
                            ffi::engine_instance().add(ENGINE_SPAWNER_THUMBNAIL),
                        ),
                        tmp_3.create(|dst| {
                            ffi::init_im_vec2(dst, 128_f32, 128_f32);
                        }),
                        tmp_4.create(|dst| {
                            ffi::init_im_vec2(dst, 0i32 as f32, 0i32 as f32);
                        }),
                        tmp_5.create(|dst| {
                            ffi::init_im_vec2(dst, 1_f32, 1_f32);
                        }),
                    );
                }
                ffi::im_gui_pop_text_wrap_pos();
                ffi::im_gui_end_tooltip();
                ffi::im_gui_pop_style_color();
            }
        }
        return_value
    }
}

// AddSpawnerItem
pub(crate) unsafe extern "C" fn add_spawner_item(item: Ptr, scenegraph: Ptr) -> bool {
    unsafe {
        let mut return_value: bool = false;
        if ffi::im_gui_menu_item(view::characters(item.add(SPAWNER_ITEM_DISPLAY_NAME)).first) {
            if ((*((*scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).add(MAP_EDITOR_STATE))
                .cast::<u32>() as i32)
                == (K_IDLE as i32))
                && (ffi::map_editor_load_entities_from_file(
                    *scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                    item.add(SPAWNER_ITEM_PATH),
                ) == 0i32)
            {
                ffi::level_push_spawner_item_recent(
                    *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                    item,
                );
                *((*scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>())
                    .add(MAP_EDITOR_ACTIVE_TOOL))
                .cast::<u32>() = ADD_ONCE;
                return_value = true;
            }
        }
        if ffi::im_gui_is_item_hovered() {
            let thumbnail_full_path_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let thumbnail_full_path = thumbnail_full_path_storage.create(|dst| {
                ffi::init_basic_string_3(dst, item.add(SPAWNER_ITEM_THUMBNAIL_PATH));
            });
            if ffi::std_different_6(
                thumbnail_full_path,
                ffi::engine_instance().add(ENGINE_CURRENT_SPAWNER_THUMBNAIL),
            ) {
                if ffi::file_exists(
                    thumbnail_full_path,
                    (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
                ) {
                    {
                        let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                        ffi::asset_ref_assign(
                            ffi::engine_instance().add(ENGINE_SPAWNER_THUMBNAIL),
                            tmp.create(|dst| {
                                ffi::asset_manager_load_sync(
                                    dst,
                                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                                    thumbnail_full_path,
                                    (((PX_NOMIPMAP as i32) | (PX_NOREDUCE as i32))
                                        | (PX_NOCONVERT as i32))
                                        as u32,
                                    0i32 as u32,
                                );
                            }),
                        );
                    }
                } else {
                    ffi::asset_ref_clear(ffi::engine_instance().add(ENGINE_SPAWNER_THUMBNAIL));
                }
                ffi::basic_string_assign_2(
                    ffi::engine_instance().add(ENGINE_CURRENT_SPAWNER_THUMBNAIL),
                    thumbnail_full_path,
                );
            }
            if ffi::asset_ref_valid(ffi::engine_instance().add(ENGINE_SPAWNER_THUMBNAIL)) {
                {
                    let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::im_gui_push_style_color(
                        IM_GUI_COL_POPUP_BG as i32,
                        tmp_2.create(|dst| {
                            ffi::init_im_vec4(
                                dst,
                                0.5f64 as f32,
                                0.5f64 as f32,
                                1.0f64 as f32,
                                0.5f64 as f32,
                            );
                        }),
                    );
                }
                ffi::im_gui_begin_tooltip();
                ffi::im_gui_push_text_wrap_pos(450.0f32);
                ffi::textures_ensure_in_vram(
                    ffi::textures_instance(),
                    ffi::engine_instance().add(ENGINE_SPAWNER_THUMBNAIL),
                );
                {
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_gui_image(
                        ffi::textures_im_gui_texture_id(
                            ffi::textures_instance(),
                            ffi::engine_instance().add(ENGINE_SPAWNER_THUMBNAIL),
                        ),
                        tmp_3.create(|dst| {
                            ffi::init_im_vec2(dst, 128_f32, 128_f32);
                        }),
                        tmp_4.create(|dst| {
                            ffi::init_im_vec2(dst, 0i32 as f32, 0i32 as f32);
                        }),
                        tmp_5.create(|dst| {
                            ffi::init_im_vec2(dst, 1_f32, 1_f32);
                        }),
                    );
                }
                ffi::im_gui_pop_text_wrap_pos();
                ffi::im_gui_end_tooltip();
                ffi::im_gui_pop_style_color();
            }
        }
        return_value
    }
}

// LevelMenuItem
pub(crate) unsafe extern "C" fn level_menu_item(campaign: Ptr, level: Ptr) {
    unsafe {
        let level_name: Ptr = ffi::fixed_string_as_const_char(level.add(LEVEL_TITLE));
        let level_path: Ptr = ffi::fixed_string_as_const_char_2(level.add(LEVEL_PATH));
        let level_id: Ptr = ffi::fixed_string_as_const_char_3(level.add(LEVEL_ID));
        if ffi::im_gui_menu_item_2(
            level_name,
            NULL,
            false,
            (*level_name.cast::<i8>() as i32) != (42i8 as i32),
        ) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::engine_scriptable_ui_callback(
                    ffi::engine_instance(),
                    tmp_2.create(|dst| {
                        ffi::std_add(
                            dst,
                            c_text(c"set_campaign "),
                            tmp.create(|dst| {
                                ffi::fixed_string_str(dst, campaign.add(CAMPAIGN_ID));
                            }),
                        );
                    }),
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::engine_scriptable_ui_callback(
                    ffi::engine_instance(),
                    tmp_4.create(|dst| {
                        ffi::std_add(
                            dst,
                            c_text(c"load_campaign_level "),
                            tmp_3.create(|dst| {
                                ffi::init_basic_string(dst, level_id);
                            }),
                        );
                    }),
                );
            }
        }
        if ffi::im_gui_is_item_hovered() {
            ffi::im_gui_begin_tooltip();
            ffi::im_gui_push_text_wrap_pos(450.0f32);
            crate::gui::dimgui::format::text(format!(
                "Path: {}",
                crate::gui::controls::string(level_path)
            ));
            ffi::im_gui_pop_text_wrap_pos();
            ffi::im_gui_end_tooltip();
        }
    }
}

// OpenLevelMenu
pub(crate) unsafe extern "C" fn open_level_menu() {
    unsafe {
        if ffi::im_gui_begin_menu(c_text(c"Open")) {
            let mod_loading: Ptr = ffi::mod_loading_instance();
            let campaigns_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
            let campaigns = campaigns_storage.create(|dst| {
                ffi::mod_loading_get_campaigns(dst, mod_loading);
            });
            {
                let range2: Ptr = campaigns;
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<1168>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<1168>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let campaign: Ptr = view::cursor(begin2);
                        {
                            if ffi::im_gui_begin_menu(ffi::fixed_string_c_str(
                                campaign.add(CAMPAIGN_ID),
                            )) {
                                {
                                    let range4: Ptr = campaign.add(CAMPAIGN_LEVELS);
                                    let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin4 = begin4_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<824>(range4).first);
                                    });
                                    let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end4 = end4_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<824>(range4).last);
                                    });
                                    while view::cursor(begin4) != view::cursor(end4) {
                                        {
                                            let level: Ptr = view::cursor(begin4);
                                            {
                                                ffi::level_menu_item(campaign, level);
                                            }
                                        }
                                        view::advance_cursor(begin4, 824);
                                    }
                                }
                                ffi::im_gui_end_menu();
                            }
                        }
                    }
                    view::advance_cursor(begin2, 1168);
                }
            }
            ffi::im_gui_end_menu();
        }
    }
}

// OpenRecentMenu
pub(crate) unsafe extern "C" fn open_recent_menu() {
    unsafe {
        if ffi::im_gui_begin_menu(c_text(c"Open Recent")) {
            {
                let mut i: i32 = 0i32;
                while i < 10i32 {
                    {
                        let k_buf_size: i32 = 128i32;
                        let buf_storage = std::pin::pin!(Storage::<128>::new(None));
                        let buf = buf_storage.zeroed();
                        ffi::format_string_4(
                            buf,
                            k_buf_size,
                            c_text(c"level_history%d"),
                            i.wrapping_add(1i32),
                        );
                        if {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::config_has_key(ffi::global_config(), buf)
                                && ffi::std_different_7(
                                    tmp_2.create(|dst| {
                                        ffi::string_variant_str(
                                            dst,
                                            ffi::config_at(
                                                ffi::global_config(),
                                                tmp.create(|dst| {
                                                    ffi::init_basic_string(dst, buf);
                                                }),
                                            ),
                                        );
                                    }),
                                    c_text(c""),
                                )
                        } {
                            if {
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::im_gui_menu_item(
                                    view::characters(tmp_4.create(|dst| {
                                        ffi::string_variant_str(
                                            dst,
                                            ffi::config_at(
                                                ffi::global_config(),
                                                tmp_3.create(|dst| {
                                                    ffi::init_basic_string(dst, buf);
                                                }),
                                            ),
                                        );
                                    }))
                                    .first,
                                )
                            } {
                                if {
                                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::file_exists(
                                        tmp_6.create(|dst| {
                                            ffi::string_variant_str(
                                                dst,
                                                ffi::config_at(
                                                    ffi::global_config(),
                                                    tmp_5.create(|dst| {
                                                        ffi::init_basic_string(dst, buf);
                                                    }),
                                                ),
                                            );
                                        }),
                                        K_ANY_PATH as i32,
                                    )
                                } {
                                    let levelinfo_storage = std::pin::pin!(Storage::<16>::new(
                                        Some(ffi::drop_asset_ref_3)
                                    ));
                                    let levelinfo = {
                                        let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        levelinfo_storage.create(|dst| {
                                            ffi::asset_manager_load_sync_2(
                                                dst,
                                                ffi::engine_get_asset_manager(
                                                    ffi::engine_instance(),
                                                ),
                                                tmp_8.create(|dst| {
                                                    ffi::string_variant_str(
                                                        dst,
                                                        ffi::config_at(
                                                            ffi::global_config(),
                                                            tmp_7.create(|dst| {
                                                                ffi::init_basic_string(dst, buf);
                                                            }),
                                                        ),
                                                    );
                                                }),
                                            );
                                        })
                                    };
                                    let p_storage = std::pin::pin!(Storage::<4108>::new(None));
                                    let p = {
                                        let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        p_storage.create(|dst| {
                                            ffi::find_file_path(
                                                dst,
                                                tmp_10.create(|dst| {
                                                    ffi::string_variant_str(
                                                        dst,
                                                        ffi::config_at(
                                                            ffi::global_config(),
                                                            tmp_9.create(|dst| {
                                                                ffi::init_basic_string(dst, buf);
                                                            }),
                                                        ),
                                                    );
                                                }),
                                                K_ANY_PATH as i32,
                                            );
                                        })
                                    };
                                    {
                                        let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_12 = std::pin::pin!(Storage::<4108>::new(None));
                                        let tmp_13 = std::pin::pin!(Storage::<4168>::new(Some(
                                            ffi::drop_engine_state
                                        )));
                                        ffi::engine_queue_state(
                                            ffi::engine_instance(),
                                            tmp_13.create(|dst| {
                                                ffi::init_engine_state(
                                                    dst,
                                                    tmp_11.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            ffi::asset_get_name(
                                                                ffi::asset_ref_get_2(levelinfo),
                                                            ),
                                                        );
                                                    }),
                                                    K_ENGINE_EDITOR_LEVEL_STATE,
                                                    tmp_12.create(|dst| {
                                                        copy_bytes(p, dst, 4108);
                                                    }),
                                                );
                                            }),
                                        );
                                    }
                                } else {
                                    {
                                        let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"dimgui.cpp",
                                            1592,
                                        )
                                        .bytes(b"Level missing: ")
                                        .text(tmp_16.create(|dst| {
                                            ffi::string_variant_str(
                                                dst,
                                                ffi::config_at(
                                                    ffi::global_config(),
                                                    tmp_15.create(|dst| {
                                                        ffi::init_basic_string(dst, buf);
                                                    }),
                                                ),
                                            );
                                        }))
                                        .newline();
                                    }
                                }
                            }
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            ffi::im_gui_end_menu();
        }
    }
}

// TreeScenegraphElementVisible
pub(crate) unsafe extern "C" fn tree_scenegraph_element_visible(
    obj: Ptr,
    root: Ptr,
    buf: Ptr,
) -> bool {
    unsafe {
        let k_buf_size: i32 = 512i32;
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            (((*ffi::global_show_named_only_scenegraph().cast::<bool>() as i32) == (false as i32))
                || ((view::characters(tmp.create(|dst| {
                    ffi::object_get_name(dst, obj);
                }))
                .is_empty() as i32)
                    == (false as i32)))
                && *obj.add(OBJECT_SELECTABLE).cast::<bool>()
        } {
            if *obj.add(OBJECT_PARENT).cast::<Ptr>() == root {
                ffi::object_get_display_name(obj, buf, k_buf_size);
                if ffi::im_gui_text_filter_is_active(ffi::global_scenegraph_filter())
                    && !(ffi::im_gui_text_filter_pass_filter(ffi::global_scenegraph_filter(), buf))
                {
                    if *ffi::global_search_children_scenegraph().cast::<bool>()
                        && ffi::object_is_group_derived(obj)
                    {
                        let child_buf_storage = std::pin::pin!(Storage::<512>::new(None));
                        let child_buf = child_buf_storage.zeroed();
                        let group: Ptr = obj;
                        {
                            let range5: Ptr = group.add(GROUP_CHILDREN);
                            let begin5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin5 = begin5_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<48>(range5).first);
                            });
                            let end5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end5 = end5_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<48>(range5).last);
                            });
                            while view::cursor(begin5) != view::cursor(end5) {
                                {
                                    let i: Ptr = view::cursor(begin5);
                                    {
                                        ffi::object_get_display_name(
                                            *i.add(CHILD_DIRECT_PTR).cast::<Ptr>(),
                                            child_buf,
                                            k_buf_size,
                                        );
                                        if ffi::im_gui_text_filter_pass_filter(
                                            ffi::global_scenegraph_filter(),
                                            child_buf,
                                        ) {
                                            return true;
                                        }
                                    }
                                }
                                view::advance_cursor(begin5, 48);
                            }
                        }
                    }
                    return false;
                }
                return true;
            }
        }
        false
    }
}

// DrawTreeScenegraphElement
pub(crate) unsafe extern "C" fn draw_tree_scenegraph_element(
    scenegraph: Ptr,
    gui: Ptr,
    parent: Ptr,
    obj: Ptr,
    index: i32,
    force: bool,
) {
    unsafe {
        static mut select_elements: bool = false;
        let k_buf_size: i32 = 512i32;
        let buf_storage = std::pin::pin!(Storage::<512>::new(None));
        let buf = buf_storage.zeroed();
        if !force {
            if !ffi::tree_scenegraph_element_visible(obj, parent, buf) {
                return;
            }
        } else {
            ffi::object_get_display_name(obj, buf, k_buf_size);
        }
        let mut node_flags: i32 = (IM_GUI_TREE_NODE_FLAGS_OPEN_ON_ARROW as i32)
            | (IM_GUI_TREE_NODE_FLAGS_OPEN_ON_DOUBLE_CLICK as i32);
        if ffi::object_selected(obj) != 0u32 {
            node_flags = node_flags | (IM_GUI_TREE_NODE_FLAGS_SELECTED as i32);
        }
        if ((ffi::object_get_type(obj) as i32) != (GROUP as i32))
            && ((ffi::object_get_type(obj) as i32) != (PREFAB as i32))
        {
            node_flags = node_flags | (IM_GUI_TREE_NODE_FLAGS_LEAF as i32);
        }
        ffi::im_gui_push_id(ffi::object_get_id(obj));
        let color_storage = std::pin::pin!(Storage::<16>::new(None));
        let color = color_storage.create(|dst| {
            ffi::get_obj_color(obj).store(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::im_gui_push_style_color(
                IM_GUI_COL_TEXT as i32,
                tmp.create(|dst| {
                    ffi::init_im_vec4(
                        dst,
                        *(color.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>(),
                        *(color.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>(),
                        *(color.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>(),
                        *(color.wrapping_offset((3i32 as isize).wrapping_mul(4))).cast::<f32>(),
                    );
                }),
            );
        }
        let node_open: bool = crate::gui::dimgui::format::tree_flags(
            c_text(c""),
            node_flags,
            crate::gui::controls::string(buf),
        );
        ffi::im_gui_pop_style_color();
        ffi::im_gui_pop_id();
        if ffi::im_gui_is_item_clicked() {
            ffi::object_select(obj, !(ffi::object_selected(obj) != 0u32));
            let _keyboard: Ptr = ffi::input_get_keyboard(ffi::input_instance());
            if ffi::im_gui_is_key_down(ffi::im_gui_get_key_index(IM_GUI_KEY_L_SHIFT as i32))
                || ffi::im_gui_is_key_down(ffi::im_gui_get_key_index(IM_GUI_KEY_R_SHIFT as i32))
            {
                if *ffi::global_select_start_index().cast::<i32>() == 1i32.wrapping_neg() {
                    *ffi::global_select_start_index().cast::<i32>() = index;
                    select_elements = ffi::object_selected(obj) != 0u32;
                } else {
                    let temp_buf_storage = std::pin::pin!(Storage::<512>::new(None));
                    let temp_buf = temp_buf_storage.zeroed();
                    let low_index: i32 = crate::math::scalar::minimum::<i32>(
                        (ffi::global_select_start_index()).cast::<i32>().read(),
                        index,
                    );
                    let high_index: i32 = crate::math::scalar::maximum::<i32>(
                        (ffi::global_select_start_index()).cast::<i32>().read(),
                        index,
                    );
                    {
                        let mut j: i32 = 0i32;
                        let len: i32 =
                            view::elements::<8>(scenegraph.add(SCENE_GRAPH_OBJECTS)).len() as i32;
                        while j < len {
                            {
                                let temp_obj: Ptr =
                                    *(view::elements::<8>(scenegraph.add(SCENE_GRAPH_OBJECTS))
                                        .get(j as u64))
                                    .cast::<Ptr>();
                                if ffi::tree_scenegraph_element_visible(temp_obj, parent, temp_buf)
                                {
                                    if (j >= low_index) && (j <= high_index) {
                                        if ffi::object_selected(temp_obj)
                                            != (select_elements as u32)
                                        {
                                            ffi::object_select(temp_obj, select_elements);
                                        }
                                    }
                                }
                            }
                            j = j.wrapping_add(1i32);
                        }
                    }
                }
            } else {
                *ffi::global_select_start_index().cast::<i32>() = index;
                select_elements = ffi::object_selected(obj) != 0u32;
            }
        }
        if node_open {
            if (node_flags & (IM_GUI_TREE_NODE_FLAGS_LEAF as i32)) == 0i32 {
                ffi::draw_tree_scenegraph_for(scenegraph, gui, obj);
            }
            ffi::im_gui_tree_pop();
        }
    }
}

// DrawTreeScenegraphFor
pub(crate) unsafe extern "C" fn draw_tree_scenegraph_for(scenegraph: Ptr, gui: Ptr, root: Ptr) {
    unsafe {
        if !root.is_null() && ffi::object_is_group_derived(root) {
            let group: Ptr = root;
            {
                let mut i: i32 = 0i32;
                let len: i32 = view::elements::<48>(group.add(GROUP_CHILDREN)).len() as i32;
                while i < len {
                    {
                        ffi::draw_tree_scenegraph_element(
                            scenegraph,
                            gui,
                            root,
                            *((view::elements::<48>(group.add(GROUP_CHILDREN)).get(i as u64))
                                .add(CHILD_DIRECT_PTR))
                            .cast::<Ptr>(),
                            i,
                            true,
                        );
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        } else {
            {
                let mut i_2: i32 = 0i32;
                let len_2: i32 =
                    view::elements::<8>(scenegraph.add(SCENE_GRAPH_OBJECTS)).len() as i32;
                while i_2 < len_2 {
                    {
                        ffi::draw_tree_scenegraph_element(
                            scenegraph,
                            gui,
                            root,
                            *(view::elements::<8>(scenegraph.add(SCENE_GRAPH_OBJECTS))
                                .get(i_2 as u64))
                            .cast::<Ptr>(),
                            i_2,
                            false,
                        );
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
        }
    }
}

// FindFaces
pub(crate) unsafe extern "C" fn find_faces(
    model: Ptr,
    processed_model: Ptr,
    half_edges: Ptr,
    half_edge_face: Ptr,
    face_vert_equivalent: Ptr,
) {
    unsafe {
        let face_vert_sortable_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let face_vert_sortable = face_vert_sortable_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        ffi::vector_resize_3(
            face_vert_sortable,
            (view::elements::<4>(model.add(MODEL_VERTICES)).len()).wrapping_div(3i32 as u64),
        );
        {
            let mut vert_index: i32 = 0i32;
            let mut vert_id: i32 = 0i32;
            let len: i32 = view::elements::<4>(model.add(MODEL_VERTICES)).len() as i32;
            while vert_index < len {
                {
                    *((view::elements::<16>(face_vert_sortable).get(vert_id as u64))
                        .add(VERT_SORTABLE_ID))
                    .cast::<i32>() = vert_id;
                    ffi::memcpy(
                        (view::elements::<16>(face_vert_sortable).get(vert_id as u64))
                            .add(VERT_SORTABLE_VERT),
                        view::elements::<4>(model.add(MODEL_VERTICES)).get(vert_index as u64),
                        12u64,
                    );
                }
                {
                    {
                        vert_id = vert_id.wrapping_add(1i32);
                        vert_id
                    };
                    {
                        vert_index = vert_index.wrapping_add(3i32);
                        vert_index
                    }
                };
            }
        }
        let processed_vert_sortable_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let processed_vert_sortable = processed_vert_sortable_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        ffi::vector_resize_3(
            processed_vert_sortable,
            (view::elements::<4>(processed_model.add(SIMPLIFY_MODEL_VERTICES)).len())
                .wrapping_div(3i32 as u64),
        );
        {
            let mut vert_index_2: i32 = 0i32;
            let mut vert_id_2: i32 = 0i32;
            let len_2: i32 =
                view::elements::<4>(processed_model.add(SIMPLIFY_MODEL_VERTICES)).len() as i32;
            while vert_index_2 < len_2 {
                {
                    *((view::elements::<16>(processed_vert_sortable).get(vert_id_2 as u64))
                        .add(VERT_SORTABLE_ID))
                    .cast::<i32>() = vert_id_2;
                    ffi::memcpy(
                        (view::elements::<16>(processed_vert_sortable).get(vert_id_2 as u64))
                            .add(VERT_SORTABLE_VERT),
                        view::elements::<4>(processed_model.add(SIMPLIFY_MODEL_VERTICES))
                            .get(vert_index_2 as u64),
                        12u64,
                    );
                }
                {
                    {
                        vert_id_2 = vert_id_2.wrapping_add(1i32);
                        vert_id_2
                    };
                    {
                        vert_index_2 = vert_index_2.wrapping_add(3i32);
                        vert_index_2
                    }
                };
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_sort(
                tmp.create(|dst| {
                    view::set_pointer(dst, view::elements::<16>(face_vert_sortable).first);
                }),
                tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<16>(face_vert_sortable).last);
                }),
                crate::graphics::halfedge::sort_vert_sortable as *const () as Ptr,
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_sort(
                tmp_3.create(|dst| {
                    view::set_pointer(dst, view::elements::<16>(processed_vert_sortable).first);
                }),
                tmp_4.create(|dst| {
                    view::set_pointer(dst, view::elements::<16>(processed_vert_sortable).last);
                }),
                crate::graphics::halfedge::sort_vert_sortable as *const () as Ptr,
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<4>::new(None));
            ffi::vector_resize_4(
                face_vert_equivalent,
                view::elements::<16>(face_vert_sortable).len(),
                tmp_5.put(1i32.wrapping_neg()),
            );
        }
        let mut processed_vert_index: u32 = 0i32 as u32;
        {
            let mut i: u64 = 0i32 as u64;
            let len_3: u64 = view::elements::<4>(face_vert_equivalent).len();
            'cycle_3: while i < len_3 {
                if view::Components::<3>::load(
                    (view::elements::<16>(face_vert_sortable).get(i)).add(VERT_SORTABLE_VERT),
                )
                .0 == view::Components::<3>::load(
                    (view::elements::<16>(processed_vert_sortable)
                        .get(processed_vert_index as u64))
                    .add(VERT_SORTABLE_VERT),
                )
                .0
                {
                    *(view::elements::<4>(face_vert_equivalent).get(
                        *((view::elements::<16>(face_vert_sortable).get(i)).add(VERT_SORTABLE_ID))
                            .cast::<i32>() as u64,
                    ))
                    .cast::<i32>() = *((view::elements::<16>(processed_vert_sortable)
                        .get(processed_vert_index as u64))
                    .add(VERT_SORTABLE_ID))
                    .cast::<i32>();
                    i = i.wrapping_add(1u64);
                } else {
                    processed_vert_index = processed_vert_index.wrapping_add(1u32);
                }
                if (processed_vert_index as u64)
                    >= view::elements::<16>(processed_vert_sortable).len()
                {
                    break 'cycle_3;
                }
            }
        }
        let face_edge_sortable_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
        let face_edge_sortable = face_edge_sortable_storage.create(|dst| {
            ffi::init_vector_3(dst);
        });
        ffi::vector_resize_5(
            face_edge_sortable,
            view::elements::<4>(model.add(MODEL_FACES)).len(),
        );
        {
            let mut face_index: i32 = 0i32;
            let mut face_id: i32 = 0i32;
            let len_4: i32 = view::elements::<4>(model.add(MODEL_FACES)).len() as i32;
            while face_index < len_4 {
                {
                    {
                        let mut i_2: i32 = 0i32;
                        while i_2 < 3i32 {
                            {
                                *((view::elements::<12>(face_edge_sortable)
                                    .get(face_index.wrapping_add(i_2) as u64))
                                .add(EDGE_SORTABLE_ID))
                                .cast::<i32>() = face_id;
                                *((view::elements::<12>(face_edge_sortable)
                                    .get(face_index.wrapping_add(i_2) as u64))
                                .add(EDGE_SORTABLE_VERTS))
                                .cast::<i32>() = *(view::elements::<4>(face_vert_equivalent).get(
                                    *(view::elements::<4>(model.add(MODEL_FACES))
                                        .get(face_index.wrapping_add(i_2) as u64))
                                    .cast::<u32>() as u64,
                                ))
                                .cast::<i32>();
                                *(((view::elements::<12>(face_edge_sortable)
                                    .get(face_index.wrapping_add(i_2) as u64))
                                .add(EDGE_SORTABLE_VERTS))
                                .wrapping_add(4))
                                .cast::<i32>() = *(view::elements::<4>(face_vert_equivalent).get(
                                    *(view::elements::<4>(model.add(MODEL_FACES)).get(
                                        face_index
                                            .wrapping_add(i_2.wrapping_add(1i32).wrapping_rem(3i32))
                                            as u64,
                                    ))
                                    .cast::<u32>() as u64,
                                ))
                                .cast::<i32>();
                            }
                            i_2 = i_2.wrapping_add(1i32);
                        }
                    }
                }
                {
                    {
                        face_id = face_id.wrapping_add(1i32);
                        face_id
                    };
                    {
                        face_index = face_index.wrapping_add(3i32);
                        face_index
                    }
                };
            }
        }
        let half_edge_sortable_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
        let half_edge_sortable = half_edge_sortable_storage.create(|dst| {
            ffi::init_vector_3(dst);
        });
        ffi::vector_resize_5(half_edge_sortable, view::elements::<64>(half_edges).len());
        {
            let mut half_edge_id: i32 = 0i32;
            let len_5: i32 = view::elements::<64>(half_edges).len() as i32;
            while half_edge_id < len_5 {
                {
                    *((view::elements::<12>(half_edge_sortable).get(half_edge_id as u64))
                        .add(EDGE_SORTABLE_ID))
                    .cast::<i32>() = half_edge_id;
                    {
                        let mut i_3: i32 = 0i32;
                        while i_3 < 2i32 {
                            {
                                *(array_element::<4>(
                                    (view::elements::<12>(half_edge_sortable)
                                        .get(half_edge_id as u64))
                                    .add(EDGE_SORTABLE_VERTS),
                                    i_3 as isize,
                                ))
                                .cast::<i32>() = *(array_element::<4>(
                                    (view::elements::<64>(half_edges).get(half_edge_id as u64))
                                        .add(HALF_EDGE_VERT),
                                    i_3 as isize,
                                ))
                                .cast::<i32>();
                            }
                            i_3 = i_3.wrapping_add(1i32);
                        }
                    }
                }
                half_edge_id = half_edge_id.wrapping_add(1i32);
            }
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_sort_2(
                tmp_6.create(|dst| {
                    view::set_pointer(dst, view::elements::<12>(face_edge_sortable).first);
                }),
                tmp_7.create(|dst| {
                    view::set_pointer(dst, view::elements::<12>(face_edge_sortable).last);
                }),
                crate::graphics::halfedge::sort_edge_sortable as *const () as Ptr,
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_sort_2(
                tmp_8.create(|dst| {
                    view::set_pointer(dst, view::elements::<12>(half_edge_sortable).first);
                }),
                tmp_9.create(|dst| {
                    view::set_pointer(dst, view::elements::<12>(half_edge_sortable).last);
                }),
                crate::graphics::halfedge::sort_edge_sortable as *const () as Ptr,
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<4>::new(None));
            ffi::vector_resize_4(
                half_edge_face,
                view::elements::<64>(half_edges).len(),
                tmp_10.put(1i32.wrapping_neg()),
            );
        }
        let mut face_index_2: u32 = 0i32 as u32;
        {
            let mut i_4: u64 = 0i32 as u64;
            let len_6: u64 = view::elements::<64>(half_edges).len();
            'cycle_8: while i_4 < len_6 {
                if *((view::elements::<12>(half_edge_sortable).get(i_4)).add(EDGE_SORTABLE_VERTS))
                    .cast::<i32>()
                    == *((view::elements::<12>(face_edge_sortable).get(face_index_2 as u64))
                        .add(EDGE_SORTABLE_VERTS))
                    .cast::<i32>()
                {
                    if *(((view::elements::<12>(half_edge_sortable).get(i_4))
                        .add(EDGE_SORTABLE_VERTS))
                    .wrapping_add(4))
                    .cast::<i32>()
                        == *(((view::elements::<12>(face_edge_sortable).get(face_index_2 as u64))
                            .add(EDGE_SORTABLE_VERTS))
                        .wrapping_add(4))
                        .cast::<i32>()
                    {
                        *(view::elements::<4>(half_edge_face).get(
                            *((view::elements::<12>(half_edge_sortable).get(i_4))
                                .add(EDGE_SORTABLE_ID))
                            .cast::<i32>() as u64,
                        ))
                        .cast::<i32>() = *((view::elements::<12>(face_edge_sortable)
                            .get(face_index_2 as u64))
                        .add(EDGE_SORTABLE_ID))
                        .cast::<i32>();
                        i_4 = i_4.wrapping_add(1u64);
                    } else {
                        face_index_2 = face_index_2.wrapping_add(1u32);
                    }
                } else {
                    face_index_2 = face_index_2.wrapping_add(1u32);
                }
                if (face_index_2 as u64) >= view::elements::<12>(face_edge_sortable).len() {
                    break 'cycle_8;
                }
            }
        }
    }
}

// LogWindowCallback
pub(crate) unsafe extern "C" fn log_window_callback(data: Ptr) -> i32 {
    unsafe {
        let selection_out: Ptr = *data
            .add(IM_GUI_INPUT_TEXT_CALLBACK_DATA_USER_DATA)
            .cast::<Ptr>();
        *selection_out.cast::<u32>() = *data
            .add(IM_GUI_INPUT_TEXT_CALLBACK_DATA_SELECTION_START)
            .cast::<i32>() as u32;
        *selection_out.wrapping_add(4).cast::<u32>() = *data
            .add(IM_GUI_INPUT_TEXT_CALLBACK_DATA_SELECTION_END)
            .cast::<i32>() as u32;
        0i32
    }
}

// ParseSpawner
pub(crate) unsafe extern "C" fn parse_spawner() {
    unsafe {
        ffi::map_clear(ffi::global_spawner_tabs());
        let mods: Ptr = ffi::mod_loading_get_mods(ffi::mod_loading_instance());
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
                        if ffi::mod_instance_is_active(mod_value) {
                            {
                                let mut u: u32 = 0i32 as u32;
                                while (u as u64)
                                    < view::elements::<772>(mod_value.add(MOD_INSTANCE_ITEMS)).len()
                                {
                                    {
                                        let item: Ptr = view::elements::<772>(
                                            mod_value.add(MOD_INSTANCE_ITEMS),
                                        )
                                        .get(u as u64);
                                        let spawner_tab_ptr: Ptr = {
                                            let tmp = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::map_at_2(
                                                ffi::global_spawner_tabs(),
                                                tmp.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        ffi::fixed_string_as_const_char_4(
                                                            item.add(ITEM_CATEGORY),
                                                        ),
                                                    );
                                                }),
                                            )
                                        };
                                        ffi::vector_resize_6(
                                            spawner_tab_ptr,
                                            (view::elements::<128>(spawner_tab_ptr).len())
                                                .wrapping_add(1i32 as u64),
                                        );
                                        let new_item: Ptr =
                                            view::elements::<128>(spawner_tab_ptr).back();
                                        ffi::basic_string_assign(
                                            new_item.add(SPAWNER_ITEM_MOD_SOURCE_TITLE),
                                            ffi::fixed_string_as_const_char_4(
                                                mod_value.add(MOD_INSTANCE_NAME),
                                            ),
                                        );
                                        ffi::basic_string_assign(
                                            new_item.add(SPAWNER_ITEM_DISPLAY_NAME),
                                            ffi::fixed_string_as_const_char_4(item.add(ITEM_TITLE)),
                                        );
                                        ffi::basic_string_assign(
                                            new_item.add(SPAWNER_ITEM_PATH),
                                            ffi::fixed_string_as_const_char_2(item.add(ITEM_PATH)),
                                        );
                                        ffi::basic_string_assign(
                                            new_item.add(SPAWNER_ITEM_THUMBNAIL_PATH),
                                            ffi::fixed_string_as_const_char_2(
                                                item.add(ITEM_THUMBNAIL),
                                            ),
                                        );
                                        {
                                            // Create the filter in its final tree node. Multiple
                                            // items in one tab keep the existing search text.
                                            let category = std::pin::pin!(Storage::<32>::new(
                                                Some(ffi::drop_basic_string)
                                            ));
                                            let key = category.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    ffi::fixed_string_as_const_char_4(
                                                        item.add(ITEM_CATEGORY),
                                                    ),
                                                );
                                            });
                                            ffi::map_at_3(ffi::global_spawner_tab_filters(), key);
                                        }
                                    }
                                    u = u.wrapping_add(1u32);
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// InitImGui
pub(crate) unsafe extern "C" fn init_im_gui() {
    unsafe {
        crate::gui::controls::with(|_| ());
        ffi::im_gui_impl_sdl_gl3_init(
            *ffi::graphics_instance()
                .add(GRAPHICS_SDL_WINDOW)
                .cast::<Ptr>(),
        );
        *ffi::global_run_parse_spawner_flag().cast::<bool>() = true;
        ffi::initialize_mod_menu();
        *ffi::global_imgui_scale().cast::<f32>() = 1.0f32
            + (ffi::string_variant_to_number(ffi::config_get_ref(
                ffi::global_config(),
                c_text(c"imgui_scale"),
            )) / 4.0f32);
    }
}

// UpdateImGui
pub(crate) unsafe extern "C" fn update_im_gui() {
    unsafe {
        if *ffi::global_run_parse_spawner_flag().cast::<bool>() {
            ffi::parse_spawner();
            *ffi::global_run_parse_spawner_flag().cast::<bool>() = false;
        }
    }
}

// ReloadImGui
pub(crate) unsafe extern "C" fn reload_im_gui() {
    unsafe {
        *ffi::global_run_parse_spawner_flag().cast::<bool>() = true;
    }
}

// DisposeImGui
pub(crate) unsafe extern "C" fn dispose_im_gui() {
    unsafe {
        ffi::im_gui_impl_sdl_gl3_shutdown();
    }
}

// ProcessEventImGui
pub(crate) unsafe extern "C" fn process_event_im_gui(event: Ptr) {
    unsafe {
        ffi::im_gui_impl_sdl_gl3_process_event(event);
    }
}

// DrawImGuiCameraPreview
pub(crate) unsafe extern "C" fn draw_im_gui_camera_preview(
    engine: Ptr,
    scenegraph: Ptr,
    graphics: Ptr,
) {
    unsafe {
        let cam_object: Ptr = ffi::map_editor_get_selected_camera_object(
            *scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
        );
        if (!cam_object.is_null()
            && (!(*graphics.add(GRAPHICS_QUEUED_SCREENSHOT).cast::<i32>() != 0i32)
                || (ffi::object_selected(cam_object) != 0u32)))
            && (ffi::camera_get_flags(ffi::active_cameras_get()) != (K_PREVIEW_CAMERA as i32))
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_size_constraints(
                    tmp.create(|dst| {
                        ffi::init_im_vec2(dst, 320.0f32, 240.0f32);
                    }),
                    tmp_2.create(|dst| {
                        ffi::init_im_vec2(dst, 3.402_823_5E38_f32, 3.402_823_5E38_f32);
                    }),
                );
            }
            if ffi::im_gui_begin(
                c_text(c"Camera Preview"),
                NULL,
                (IM_GUI_WINDOW_FLAGS_NO_SCROLLBAR as i32)
                    | (IM_GUI_WINDOW_FLAGS_NO_FOCUS_ON_APPEARING as i32),
            ) {
                ffi::push_gpu_profile_range(c_text(c"Draw in-game camera"));
                let media_mode: bool = ffi::graphics_media_mode(graphics);
                ffi::graphics_set_media_mode(graphics, true);
                ffi::placeholder_object_set_visible(cam_object, false);
                *cam_object.add(OBJECT_EDITOR_VISIBLE).cast::<bool>() = false;
                let render = graphics.add(GRAPHICS_RENDER_DIMS).cast::<[i32; 2]>().read();
                let window = graphics.add(GRAPHICS_WINDOW_DIMS).cast::<[i32; 2]>().read();
                let screenshot = graphics
                    .add(GRAPHICS_QUEUED_SCREENSHOT)
                    .cast::<i32>()
                    .read()
                    != 0
                    && ffi::object_selected(cam_object) != 0;
                if let Some(preview) = preview::Preview::current(render, window, screenshot) {
                    let texture = ffi::textures_im_gui_texture_id_2(
                        ffi::textures_instance(),
                        graphics
                            .add(GRAPHICS_POST_EFFECTS)
                            .add(POST_EFFECTS_TEMP_SCREEN_TEX),
                    );
                    preview.draw(texture.addr() as u64);
                    let unit = |f| crate::math::scalar::clamp(f, 0.0, 1.0);
                    engine
                        .add(ENGINE_ACTIVE_SCREEN_START)
                        .cast::<[f32; 2]>()
                        .write(preview.start.map(unit));
                    engine
                        .add(ENGINE_ACTIVE_SCREEN_END)
                        .cast::<[f32; 2]>()
                        .write(preview.end.map(unit));
                    ffi::graphics_start_draw(
                        graphics,
                        view::Components(preview.start),
                        view::Components(preview.end),
                        K_WINDOW,
                    );
                    let previous_camera_id: i32 = ffi::active_cameras_get_id();
                    ffi::active_cameras_set_preview();
                    ffi::camera_set_flags(ffi::active_cameras_get(), K_PREVIEW_CAMERA as i32);
                    // Apply camera object settings to camera
                    let camera: Ptr = ffi::active_cameras_get();
                    // Set camera position
                    ffi::camera_set_pos(camera, ffi::object_get_translation(cam_object));
                    // Set camera euler angles from rotation matrix
                    let tmp_5 = std::pin::pin!(Storage::<64>::new(None));
                    let rot: Ptr = tmp_5.create(|dst| {
                        ffi::mat4_from_quaternion(dst, ffi::object_get_rotation(cam_object));
                    });
                    let front_storage = std::pin::pin!(Storage::<12>::new(None));
                    let front = {
                        let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                        front_storage.create(|dst| {
                            ffi::mat4_star(
                                rot,
                                tmp_6.create(|dst| {
                                    (view::Components::<3>([(0i32 as f32), (0i32 as f32), 1_f32]))
                                        .store(dst);
                                }),
                            )
                            .store(dst);
                        })
                    };
                    ffi::camera_set_y_rotation(
                        camera,
                        (ffi::atan2f(
                            *(front.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>(),
                            *(front.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>(),
                        ) * 180.0f32)
                            / std::f32::consts::PI,
                    );
                    ffi::camera_set_x_rotation(
                        camera,
                        (ffi::asinf(
                            *(front.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>(),
                        ) * -180.0f32)
                            / std::f32::consts::PI,
                    );
                    let up_storage = std::pin::pin!(Storage::<12>::new(None));
                    let up = {
                        let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                        up_storage.create(|dst| {
                            ffi::mat4_star(
                                rot,
                                tmp_7.create(|dst| {
                                    (view::Components::<3>([(0i32 as f32), 1_f32, (0i32 as f32)]))
                                        .store(dst);
                                }),
                            )
                            .store(dst);
                        })
                    };
                    let expected_right_storage = std::pin::pin!(Storage::<12>::new(None));
                    let expected_right = {
                        let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                        expected_right_storage.create(|dst| {
                            ffi::normalize(
                                dst,
                                tmp_9.create(|dst| {
                                    view::Components::<3>::load(front)
                                        .cross(view::Components::<3>::load(tmp_8.create(|dst| {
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
                        let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                        expected_up_storage.create(|dst| {
                            ffi::normalize(
                                dst,
                                tmp_10.create(|dst| {
                                    view::Components::<3>::load(expected_right)
                                        .cross(view::Components::<3>::load(front))
                                        .store(dst);
                                }),
                            );
                        })
                    };
                    ffi::camera_set_z_rotation(
                        camera,
                        (ffi::atan2f(
                            view::Components::<3>::load(up)
                                .dot(view::Components::<3>::load(expected_right)),
                            view::Components::<3>::load(up)
                                .dot(view::Components::<3>::load(expected_up)),
                        ) * 180.0f32)
                            / std::f32::consts::PI,
                    );
                    // Set camera zoom from scale
                    let zoom_sensitivity: f32 = 3.5f32;
                    {
                        ffi::camera_set_fov(
                            camera,
                            crate::math::scalar::minimum::<f32>(
                                150.0f32,
                                90.0f32
                                    / crate::math::scalar::maximum::<f32>(
                                        0.001_f32,
                                        1.0f32
                                            + ((*(ffi::object_get_scale(cam_object)
                                                .wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                            .cast::<f32>()
                                                - 1.0f32)
                                                * zoom_sensitivity),
                                    ),
                            ),
                        );
                    }
                    ffi::camera_set_distance(camera, 0.0f32);
                    {
                        let tmp_15 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::level_message(
                            *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                            tmp_15.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"request_preview_dof"));
                            }),
                        );
                    }
                    // Draw view
                    ffi::engine_draw_scene(engine, K_VIEWPORT, K_FINAL, K_STATIC_AND_DYNAMIC);
                    if !(*graphics.add(GRAPHICS_QUEUED_SCREENSHOT).cast::<i32>() != 0i32) {
                        ffi::camera_draw_safe_zone(camera);
                    }
                    // (Overgrowth Online stage 5.0: the window's back buffer into temp_screen_tex
                    // through BlitRenderTarget; the window stays bound)
                    ffi::graphics_bind_window(graphics);
                    {
                        let tmp_16 =
                            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                        let tmp_17 = std::pin::pin!(Storage::<16>::new(None));
                        let tmp_18 =
                            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                        let tmp_19 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::graphics_blit_render_target(
                            graphics,
                            tmp_16.create(|dst| {
                                ffi::init_render_target(dst);
                            }),
                            0i32,
                            tmp_17.create(|dst| {
                                ffi::init_pixel_rect(
                                    dst,
                                    0i32,
                                    0i32,
                                    *graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>(),
                                    *graphics
                                        .add(GRAPHICS_WINDOW_DIMS)
                                        .wrapping_add(4)
                                        .cast::<i32>(),
                                );
                            }),
                            ffi::render_target_color(
                                tmp_18.create(|dst| {
                                    ffi::init_render_target(dst);
                                }),
                                graphics
                                    .add(GRAPHICS_POST_EFFECTS)
                                    .add(POST_EFFECTS_TEMP_SCREEN_TEX),
                            ),
                            0i32,
                            tmp_19.create(|dst| {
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
                        );
                    }
                    ffi::placeholder_object_set_visible(cam_object, true);
                    *cam_object.add(OBJECT_EDITOR_VISIBLE).cast::<bool>() = true;
                    ffi::graphics_set_media_mode(graphics, media_mode);
                    ffi::active_cameras_set(previous_camera_id);
                    ffi::pop_gpu_profile_range();
                }
            }
            ffi::im_gui_end();
        }
    }
}

// ResizeCallback
pub(crate) unsafe extern "C" fn resize_callback(data: Ptr) {
    unsafe {
        static mut last_x: f32 = 0.0f32;
        static mut last_y: f32 = 0.0f32;
        let max_height: f32 = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            *(ffi::std_min_2(
                data.add(IM_GUI_SIZE_CALLBACK_DATA_CURRENT_SIZE)
                    .add(IM_VEC2_Y),
                tmp.put(
                    (*ffi::graphics_instance()
                        .add(GRAPHICS_WINDOW_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>() as f32)
                        - 29.0f32,
                ),
            ))
            .cast::<f32>()
        };
        let mut increase_x: f32 = (*data
            .add(IM_GUI_SIZE_CALLBACK_DATA_CURRENT_SIZE)
            .add(IM_VEC2_X)
            .cast::<f32>()
            - last_x)
            * 0.1_f32;
        let mut increase_y: f32 = (max_height - last_y) * 0.1_f32;
        if (increase_x < 1.0f32) && (increase_x > -1.0f32) {
            increase_x = *data
                .add(IM_GUI_SIZE_CALLBACK_DATA_CURRENT_SIZE)
                .add(IM_VEC2_X)
                .cast::<f32>()
                - last_x;
        }
        if (increase_y < 1.0f32) && (increase_y > -1.0f32) {
            increase_y = max_height - last_y;
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_vec2_assign(
                data.add(IM_GUI_SIZE_CALLBACK_DATA_DESIRED_SIZE),
                tmp_2.create(|dst| {
                    ffi::init_im_vec2(dst, last_x + increase_x, last_y + increase_y);
                }),
            );
        }
        last_x = *data
            .add(IM_GUI_SIZE_CALLBACK_DATA_DESIRED_SIZE)
            .add(IM_VEC2_X)
            .cast::<f32>();
        last_y = *data
            .add(IM_GUI_SIZE_CALLBACK_DATA_DESIRED_SIZE)
            .add(IM_VEC2_Y)
            .cast::<f32>();
    }
}

// DrawBuildControls

// Overgrowth Online: a build session's controls (the editor's Build session panel and the
// Multiplayer settings window). The host: building on or off, time, restart, the AI's paths, who
// builds, saving; a guest: what it may do and asking to save
pub(crate) unsafe extern "C" fn draw_build_controls(online: Ptr, scenegraph: Ptr, engine: Ptr) {
    unsafe {
        let editor_open: bool = (*engine
            .add(ENGINE_CURRENT_ENGINE_STATE)
            .add(ENGINE_STATE_TYPE)
            .cast::<u32>() as i32)
            == (K_ENGINE_EDITOR_LEVEL_STATE as i32);
        if ffi::online_is_hosting(online) {
            let mut session: bool = ffi::online_build_session(online);
            if ffi::im_gui_checkbox(
                c_text(c"Building in this session (players you allow use the editor; the game runs on)"),
                 (&raw mut session).cast::<u8>()
            ) {ffi::online_set_build_session(online, session);}
            if !session {
                return;
            }
            if ((scenegraph != NULL) && editor_open) && ffi::im_gui_button(c_text(c"Save (Ctrl+S)"))
            {
                ffi::map_editor_save_level(
                    *scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                    K_SAVE_IN_PLACE,
                );
            }
            if scenegraph != NULL {
                if editor_open {
                    ffi::im_gui_same_line_2();
                }
                if ffi::im_gui_button(c_text(c"Restart the level (everyone)")) {
                    ffi::online_restart_level(online, scenegraph);
                }
                if ffi::online_nav_mesh_out_of_date(online, scenegraph) {
                    ffi::im_gui_same_line_2();
                    if ffi::im_gui_button(c_text(c"Rebuild the AI's paths")) {
                        ffi::online_rebuild_nav_mesh(online, scenegraph);
                    }
                }
            }
            let mut frozen: bool = ffi::online_time_frozen(online);
            if ffi::im_gui_checkbox(
                c_text(c"Freeze time (for everyone)"),
                (&raw mut frozen).cast::<u8>(),
            ) {
                ffi::online_set_time_frozen(online, frozen);
            }
            ffi::im_gui_checkbox(
                c_text(c"Players who join may build"),
                online.add(ONLINE_EVERYONE_BUILDS),
            );
            ffi::im_gui_checkbox(
                c_text(c"Builders may save (Ctrl+S saves the level for everyone)"),
                online.add(ONLINE_BUILDERS_MAY_SAVE),
            );
            ffi::im_gui_checkbox(
                c_text(c"Edit lines in the chat"),
                online.add(ONLINE_EDIT_CHAT),
            );
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                crate::gui::dimgui::format::text(crate::gui::controls::string(
                    view::characters(tmp.create(|dst| {
                        ffi::online_save_state_text(dst, online);
                    }))
                    .first,
                ));
            }
            if (scenegraph != NULL) && ffi::online_nav_mesh_out_of_date(online, scenegraph) {
                crate::gui::dimgui::format::disabled(
                    "The AI's paths are from before the edits (restarting rebuilds them)",
                );
            }
            let players_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
            let players = players_storage.create(|dst| {
                ffi::init_vector_4(dst);
            });
            {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
                let range2: Ptr = tmp_2.create(|dst| {
                    ffi::online_api_player_i_ds(dst, online);
                });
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
                        let mut player: i32 = *view::cursor(begin2).cast::<i32>();
                        {
                            if player != 0i32 {
                                ffi::vector_push_back_2(players, (&raw mut player).cast::<u8>());
                            }
                        }
                    }
                    view::advance_cursor(begin2, 4);
                }
            }
            if view::elements::<4>(players).is_empty() {
                crate::gui::dimgui::format::disabled(
                    "No one has joined yet (Join a friend, the server list or your IP)",
                );
            } else {
                crate::gui::dimgui::format::text("Who may build:");
                {
                    let range3: Ptr = players;
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(range3).last);
                    });
                    while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let player_2: i32 = *view::cursor(begin3).cast::<i32>();
                            {
                                let mut builder: bool = ffi::online_is_builder(online, player_2);
                                let label_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let label = {
                                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    label_storage.create(|dst| {
                                        ffi::std_add_3(
                                            dst,
                                            tmp_4.create(|dst| {
                                                ffi::std_add_2(
                                                    dst,
                                                    tmp_3.create(|dst| {
                                                        ffi::online_api_player_name(
                                                            dst, online, player_2,
                                                        );
                                                    }),
                                                    c_text(c"##builder"),
                                                );
                                            }),
                                            tmp_5.create(|dst| {
                                                ffi::std_to_string(dst, player_2);
                                            }),
                                        );
                                    })
                                };
                                if ffi::im_gui_checkbox(
                                    view::characters(label).first,
                                    (&raw mut builder).cast::<u8>(),
                                ) {
                                    ffi::online_set_builder(online, player_2, builder);
                                }
                            }
                        }
                        view::advance_cursor(begin3, 4);
                    }
                }
            }
        } else {
            if ffi::online_is_active(online) {
                if !ffi::online_build_session(online) {
                    crate::gui::dimgui::format::text(
                        "Building is off in this session (the host turns it on)",
                    );
                    return;
                }
                let builder_2: bool =
                    ffi::online_is_builder(online, ffi::online_own_api_player_id(online));
                crate::gui::dimgui::format::text(crate::gui::controls::string(if builder_2 {
                    c_text(c"You may build (F1: the editor)")
                } else {
                    c_text(c"The host hasn't let you build")
                }));
                crate::gui::dimgui::format::text(crate::gui::controls::string(
                    if ffi::online_time_frozen(online) {
                        c_text(c"Time is frozen by the host")
                    } else {
                        c_text(c"Time runs")
                    },
                ));
                {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    crate::gui::dimgui::format::text(crate::gui::controls::string(
                        view::characters(tmp_6.create(|dst| {
                            ffi::online_save_state_text(dst, online);
                        }))
                        .first,
                    ));
                }
                if ((builder_2 && (scenegraph != NULL)) && editor_open)
                    && ffi::im_gui_button(c_text(c"Ask the host to save (Ctrl+S)"))
                {
                    ffi::map_editor_save_level(
                        *scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                        K_SAVE_IN_PLACE,
                    );
                }
            }
        }
    }
}

// DrawImGui
pub(crate) unsafe extern "C" fn draw_im_gui(
    graphics: Ptr,
    scenegraph: Ptr,
    gui: Ptr,
    assetmanager: Ptr,
    engine: Ptr,
    cursor_visible: bool,
) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        let scale = *ffi::global_imgui_scale().cast::<f32>();
        crate::gui::controls::with(|ui| ui.state.io.font_global_scale = scale);
        ffi::im_gui_impl_sdl_gl3_new_frame(
            *graphics.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
            ffi::input_get_grab_mouse(ffi::input_instance()),
        );
        let show_cursor = cursor_visible && ffi::want_mouse_im_gui();
        crate::gui::controls::with(|ui| ui.state.io.mouse_draw_cursor = show_cursor);
        if *engine
            .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING)
            .cast::<bool>()
        {
            let mut dialog_finished: bool = false;
            let mut execute_save: bool = false;
            let mut continue_action: bool = false;
            if crate::main::engine::level_has_edits(scenegraph) {
                ffi::im_gui_open_popup(c_text(c"Check Save Changes"));
                let center_storage = std::pin::pin!(Storage::<8>::new(None));
                let center = center_storage.create(|dst| {
                    ffi::init_im_vec2(
                        dst,
                        crate::gui::controls::display()[0] * 0.5f32,
                        crate::gui::controls::display()[1] * 0.5f32,
                    );
                });
                {
                    let tmp = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_gui_set_next_window_pos(
                        center,
                        IM_GUI_COND_APPEARING as i32,
                        tmp.create(|dst| {
                            ffi::init_im_vec2(dst, 0.5f32, 0.5f32);
                        }),
                    );
                }
                if ffi::im_gui_begin_popup_modal(
                    c_text(c"Check Save Changes"),
                    NULL,
                    (IM_GUI_WINDOW_FLAGS_NO_MOVE as i32)
                        | (IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE as i32),
                ) {
                    crate::gui::dimgui::format::text(
                        "Save changes to the level before closing it?",
                    );
                    ffi::im_gui_separator();
                    if {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_gui_button_2(
                            c_text(c"Yes"),
                            tmp_2.create(|dst| {
                                ffi::init_im_vec2(dst, 120_f32, 0i32 as f32);
                            }),
                        )
                    } {
                        ffi::im_gui_close_current_popup();
                        continue_action = true;
                        execute_save = true;
                        dialog_finished = true;
                    }
                    ffi::im_gui_set_item_default_focus();
                    ffi::im_gui_same_line_2();
                    if {
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_gui_button_2(
                            c_text(c"No"),
                            tmp_3.create(|dst| {
                                ffi::init_im_vec2(dst, 120_f32, 0i32 as f32);
                            }),
                        )
                    } {
                        ffi::im_gui_close_current_popup();
                        continue_action = true;
                        execute_save = false;
                        dialog_finished = true;
                    }
                    ffi::im_gui_same_line_2();
                    if {
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_gui_button_2(
                            c_text(c"Cancel"),
                            tmp_4.create(|dst| {
                                ffi::init_im_vec2(dst, 120_f32, 0i32 as f32);
                            }),
                        )
                    } {
                        ffi::im_gui_close_current_popup();
                        dialog_finished = true;
                    }
                    if ffi::im_gui_is_key_pressed(ffi::im_gui_get_key_index(
                        IM_GUI_KEY_ESCAPE as i32,
                    )) {
                        ffi::im_gui_close_current_popup();
                        dialog_finished = true;
                    }
                    ffi::im_gui_end_popup();
                } else {
                    dialog_finished = true;
                }
            } else {
                // Continue on immediately without showing dialog
                continue_action = true;
                dialog_finished = true;
            }
            if dialog_finished {
                if execute_save {
                    ffi::map_editor_execute_save_level_changes(
                        *scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                    );
                }
                *engine
                    .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_FINISHED)
                    .cast::<bool>() = true;
                *engine
                    .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING)
                    .cast::<bool>() = false;
                *engine
                    .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_LAST_RESULT)
                    .cast::<bool>() = continue_action;
            }
            return;
        }
        let k_display_keys: bool = false;
        if k_display_keys {
            {
                let k_buf_size: i32 = 256i32;
                let buf_storage = std::pin::pin!(Storage::<256>::new(None));
                let buf = buf_storage.create(|dst| {
                    {
                        zero_bytes(dst, 256);
                        *dst.add(0).cast::<i8>() = 0i8;
                    };
                });
                ffi::format_string_5(buf, k_buf_size, c_text(c"Keys(ImGui): "));
                let temp_2_storage = std::pin::pin!(Storage::<256>::new(None));
                let temp_2 = temp_2_storage.zeroed();
                {
                    let mut i: i32 = 0i32;
                    while i < 512i32 {
                        {
                            if ffi::im_gui_is_key_down(i) {
                                let mut val: i32 = i;
                                if val > (SDLK_Z as i32) {
                                    val = ((val.wrapping_add(SDLK_CAPSLOCK as i32))
                                        .wrapping_sub(1i32))
                                    .wrapping_sub(SDLK_Z as i32);
                                }
                                ffi::format_string_6(
                                    temp_2,
                                    k_buf_size,
                                    c_text(c"%s%s "),
                                    buf,
                                    ffi::sdl_keycode_to_string(val),
                                );
                                ffi::format_string_2(buf, k_buf_size, c_text(c"%s"), temp_2);
                            }
                        }
                        i = i.wrapping_add(1i32);
                    }
                }
                {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::gui_add_debug_text(
                        gui,
                        tmp_5.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"keys_imgui"));
                        }),
                        tmp_6.create(|dst| {
                            ffi::init_basic_string(dst, buf);
                        }),
                        0.5f32,
                    );
                }
            }
            {
                let k_buf_size_2: i32 = 256i32;
                let buf_2_storage = std::pin::pin!(Storage::<256>::new(None));
                let buf_2 = buf_2_storage.create(|dst| {
                    {
                        zero_bytes(dst, 256);
                        *dst.add(0).cast::<i8>() = 0i8;
                    };
                });
                let temp_3_storage = std::pin::pin!(Storage::<256>::new(None));
                let temp_3 = temp_3_storage.zeroed();
                ffi::format_string_5(buf_2, k_buf_size_2, c_text(c"Keys(game): "));
                let keys: Ptr = (ffi::input_get_keyboard(ffi::input_instance())).add(KEYBOARD_KEYS);
                {
                    let range2: Ptr = keys;
                    let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin2 = begin2_storage.create(|dst| {
                        ffi::map_begin_4(dst, range2);
                    });
                    let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end2 = end2_storage.create(|dst| {
                        ffi::map_end_5(dst, range2);
                    });
                    while ffi::std_different_8(begin2, end2) {
                        {
                            let key_value: Ptr = ffi::rb_tree_iterator_star(begin2);
                            {
                                if *key_value
                                    .add(PAIR_SECOND_4)
                                    .add(KEY_STATUS_DOWN)
                                    .cast::<bool>()
                                {
                                    ffi::format_string_6(
                                        temp_3,
                                        k_buf_size_2,
                                        c_text(c"%s%s "),
                                        buf_2,
                                        ffi::sdl_keycode_to_string(
                                            *key_value.add(PAIR_FIRST_3).cast::<u32>() as i32,
                                        ),
                                    );
                                    ffi::format_string_2(
                                        buf_2,
                                        k_buf_size_2,
                                        c_text(c"%s"),
                                        temp_3,
                                    );
                                }
                            }
                        }
                        ffi::rb_tree_iterator_next_4(begin2);
                    }
                }
                {
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::gui_add_debug_text(
                        gui,
                        tmp_7.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"keys_game"));
                        }),
                        tmp_8.create(|dst| {
                            ffi::init_basic_string(dst, buf_2);
                        }),
                        0.5f32,
                    );
                }
            }
        }
        if scenegraph.is_null()
            || ((*((*scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>()).add(MAP_EDITOR_STATE))
                .cast::<u32>() as i32)
                != (K_IN_GAME as i32))
        {
            if ffi::im_gui_begin_main_menu_bar() {
                if scenegraph.is_null() {
                    if ffi::im_gui_begin_menu(c_text(c"File")) {
                        if ffi::im_gui_menu_item_3(
                            c_text(c"New Level"),
                            ffi::key_command_get_display_text(K_NEW_LEVEL as i32),
                        ) {
                            ffi::engine_new_level();
                        }
                        if ffi::im_gui_menu_item_3(
                            c_text(c"Open Level..."),
                            ffi::key_command_get_display_text(K_OPEN_LEVEL as i32),
                        ) {
                            ffi::load_level(false);
                        }
                        if ffi::im_gui_menu_item_3(c_text(c"Open Local Level..."), c_text(c"")) {
                            ffi::load_level(true);
                        }
                        ffi::open_level_menu();
                        ffi::open_recent_menu();
                        ffi::im_gui_separator();
                        if ffi::im_gui_menu_item_3(
                            c_text(c"Quit"),
                            ffi::key_command_get_display_text(K_QUIT as i32),
                        ) {
                            ffi::input_request_quit(ffi::input_instance());
                        }
                        ffi::im_gui_end_menu();
                    }
                    if ffi::im_gui_begin_menu(c_text(c"Settings")) {
                        ffi::draw_settings_im_gui(scenegraph, IMGST_MENU);
                        ffi::im_gui_end_menu();
                    }
                }
                if !scenegraph.is_null() {
                    let me: Ptr = *scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>();
                    if ffi::im_gui_begin_menu(c_text(c"File")) {
                        if ffi::im_gui_menu_item_3(
                            c_text(c"New Level"),
                            ffi::key_command_get_display_text(K_NEW_LEVEL as i32),
                        ) {
                            ffi::engine_new_level();
                        }
                        if ffi::im_gui_menu_item_3(
                            c_text(c"Open Level..."),
                            ffi::key_command_get_display_text(K_OPEN_LEVEL as i32),
                        ) {
                            ffi::load_level(false);
                        }
                        if ffi::im_gui_menu_item(c_text(c"Open Local Level...")) {
                            ffi::load_level(true);
                        }
                        ffi::open_level_menu();
                        ffi::open_recent_menu();
                        if ffi::im_gui_menu_item_2(
                            c_text(c"Save"),
                            ffi::key_command_get_display_text(K_SAVE_LEVEL as i32),
                            false,
                            !ffi::map_editor_get_terrain_preview_mode(me),
                        ) {
                            ffi::map_editor_save_level(me, K_SAVE_IN_PLACE);
                        }
                        if ffi::im_gui_menu_item_2(
                            c_text(c"Save As.."),
                            ffi::key_command_get_display_text(K_SAVE_LEVEL_AS as i32),
                            false,
                            !ffi::map_editor_get_terrain_preview_mode(me),
                        ) {
                            ffi::map_editor_save_level(me, K_SAVE_AS);
                        }
                        ffi::im_gui_separator();
                        if ffi::im_gui_menu_item(c_text(c"Back to main menu")) {
                            if !scenegraph.is_null() {
                                {
                                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::engine_scriptable_ui_callback(
                                        ffi::engine_instance(),
                                        tmp_9.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"back_to_main_menu"),
                                            );
                                        }),
                                    );
                                }
                            }
                        }
                        if ffi::im_gui_menu_item_3(
                            c_text(c"Quit"),
                            ffi::key_command_get_display_text(K_QUIT as i32),
                        ) {
                            ffi::input_request_quit(ffi::input_instance());
                        }
                        ffi::im_gui_end_menu();
                    }
                    if ffi::im_gui_begin_menu(c_text(c"Edit")) {
                        if ffi::im_gui_menu_item_2(
                            c_text(c"Undo"),
                            ffi::key_command_get_display_text(K_UNDO as i32),
                            false,
                            !ffi::map_editor_get_terrain_preview_mode(me),
                        ) {
                            ffi::map_editor_undo_here(me);
                        }
                        if ffi::im_gui_menu_item_2(
                            c_text(c"Redo"),
                            ffi::key_command_get_display_text(K_REDO as i32),
                            false,
                            !ffi::map_editor_get_terrain_preview_mode(me),
                        ) {
                            ffi::map_editor_redo_here(me);
                        }
                        ffi::im_gui_separator();
                        if ffi::im_gui_menu_item_3(
                            c_text(c"Cut"),
                            ffi::key_command_get_display_text(K_CUT as i32),
                        ) {
                            ffi::map_editor_cut_selected(me);
                        }
                        if ffi::im_gui_menu_item_3(
                            c_text(c"Copy"),
                            ffi::key_command_get_display_text(K_COPY as i32),
                        ) {
                            ffi::map_editor_copy_selected(me);
                        }
                        if ffi::im_gui_menu_item_3(
                            c_text(c"Paste"),
                            ffi::key_command_get_display_text(K_PASTE as i32),
                        ) {
                            {
                                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::map_editor_ribbon_item_clicked(
                                    me,
                                    tmp_10.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"paste"));
                                    }),
                                    true,
                                );
                            }
                        }
                        ffi::im_gui_separator();
                        if ffi::im_gui_menu_item_3(
                            c_text(c"Select All"),
                            ffi::key_command_get_display_text(K_SELECT_ALL as i32),
                        ) {
                            ffi::map_editor_select_all(me);
                        }
                        if ffi::im_gui_tooltip_menu_item(
                            c_text(c"Deselect All"),
                            ffi::key_command_get_display_text(K_DESELECT_ALL as i32),
                            c_text(c"Deselect everything in the scenegraph"),
                        ) {
                            ffi::map_editor_deselect_all(scenegraph);
                        }
                        ffi::im_gui_separator();
                        if ffi::im_gui_tooltip_menu_item(
                            c_text(c"Reload All Prefabs"),
                             NULL,
                             c_text(c"Reload all prefabs from their source file, assuming they are locked")
                        ) {ffi::map_editor_reload_all_prefabs(me);}
                        ffi::im_gui_separator();
                        if ffi::im_gui_menu_item(c_text(c"Set Level Params...")) {
                            *ffi::global_show_scenegraph().cast::<bool>() = true;
                            *ffi::global_select_scenegraph_level_params().cast::<bool>() = true;
                        }
                        if ffi::im_gui_menu_item(c_text(c"Set Level Script...")) {
                            {
                                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::map_editor_ribbon_item_clicked(
                                    me,
                                    tmp_11.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"level_script"));
                                    }),
                                    true,
                                );
                            }
                        }
                        if ffi::im_gui_menu_item(c_text(c"Set Sky Texture...")) {
                            *ffi::input_instance()
                                .add(INPUT_IGNORE_MOUSE_FRAME)
                                .cast::<bool>() = true;
                            let buf_size: i32 = 512i32;
                            let buffer_storage = std::pin::pin!(Storage::<512>::new(None));
                            let buffer = buffer_storage.zeroed();
                            // Display a file dialog to the user
                            let err: u32 = ffi::dialog_read_file(
                                b"tga\x00png\x00jpg\x00dds\x00".as_ptr().cast_mut(),
                                4i32,
                                c_text(c"Data/Textures/skies/"),
                                buffer,
                                buf_size,
                            );
                            if (err as i32) != (NO_ERR as i32) {
                                {
                                    crate::logging::Line::new(ERROR, b"__", b"dimgui.cpp", 2334)
                                        .c_string(ffi::dialog_dialog_err_string(err))
                                        .newline();
                                }
                            } else {
                                let find_str_storage = std::pin::pin!(Storage::<16>::new(None));
                                let find_str = find_str_storage.create(|dst| {
                                    {
                                        zero_bytes(dst, 16);
                                        *dst.add(0).cast::<Ptr>() = c_text(c"data/");
                                        *dst.add(8).cast::<Ptr>() = c_text(c"DATA\x5c");
                                    };
                                });
                                let mut found_match: i32 = 1i32.wrapping_neg();
                                {
                                    let mut i_2: u64 = 0i32 as u64;
                                    let len: u64 = ffi::strlen(buffer);
                                    'cycle_3: while i_2 < len.wrapping_sub(5i32 as u64) {
                                        {
                                            let mut match_value: bool = true;
                                            {
                                                let mut j: u64 = 0i32 as u64;
                                                'cycle_4: while j < (5i32 as u64) {
                                                    {
                                                        if ((*(array_element::<1>(
                                                            buffer,
                                                            i_2.wrapping_add(j) as isize,
                                                        ))
                                                        .cast::<i8>()
                                                            as i32)
                                                            != (*(array_element::<1>(
                                                                *find_str.cast::<Ptr>(),
                                                                j as isize,
                                                            ))
                                                            .cast::<i8>()
                                                                as i32))
                                                            && ((*(array_element::<1>(
                                                                buffer,
                                                                i_2.wrapping_add(j) as isize,
                                                            ))
                                                            .cast::<i8>()
                                                                as i32)
                                                                != (*(array_element::<1>(
                                                                    *find_str
                                                                        .wrapping_add(8)
                                                                        .cast::<Ptr>(),
                                                                    j as isize,
                                                                ))
                                                                .cast::<i8>()
                                                                    as i32))
                                                        {
                                                            match_value = false;
                                                            break 'cycle_4;
                                                        }
                                                    }
                                                    j = j.wrapping_add(1u64);
                                                }
                                            }
                                            if match_value {
                                                found_match = i_2 as i32;
                                                break 'cycle_3;
                                            }
                                        }
                                        i_2 = i_2.wrapping_add(1u64);
                                    }
                                }
                                if found_match != 1i32.wrapping_neg() {
                                    ffi::basic_string_assign(
                                        (*scenegraph.add(SCENE_GRAPH_SKY).cast::<Ptr>())
                                            .add(SKY_DOME_TEXTURE_NAME),
                                        array_element::<1>(buffer, found_match as isize),
                                    );
                                    ffi::sky_lighting_changed(
                                        *scenegraph.add(SCENE_GRAPH_SKY).cast::<Ptr>(),
                                        *scenegraph.add(SCENE_GRAPH_TERRAIN_OBJECT).cast::<Ptr>()
                                            != NULL,
                                    );
                                } else {
                                    ffi::display_error(
                                        c_text(c"Error"),
                                        c_text(c"Path must include 'Data' folder"),
                                    );
                                }
                            }
                        }
                        if ffi::im_gui_menu_item(c_text(c"Set Player Control Script...")) {
                            let buf_size_2: i32 = 512i32;
                            let buffer_2_storage = std::pin::pin!(Storage::<512>::new(None));
                            let buffer_2 = buffer_2_storage.zeroed();
                            let err_2: u32 = ffi::dialog_read_file(
                                c_text(c"as"),
                                1i32,
                                c_text(c"Data/Scripts"),
                                buffer_2,
                                buf_size_2,
                            );
                            if (err_2 as i32) != (NO_ERR as i32) {
                                {
                                    crate::logging::Line::new(ERROR, b"__", b"dimgui.cpp", 2365)
                                        .c_string(ffi::dialog_dialog_err_string(err_2))
                                        .newline();
                                }
                            } else {
                                let script_name_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let script_name = {
                                    let tmp_14 =
                                        std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                                    script_name_storage.create(|dst| {
                                        ffi::init_basic_string_2(
                                            dst,
                                            (tmp_14.create(|dst| {
                                                ffi::split_path_file_name(dst, buffer_2);
                                            }))
                                            .add(PAIR_SECOND_3),
                                        );
                                    })
                                };
                                ffi::level_set_pc_script(
                                    *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                    script_name,
                                );
                            }
                        }
                        if ffi::im_gui_begin_menu(c_text(c"Player control script")) {
                            let pc_script_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let pc_script = pc_script_storage.create(|dst| {
                                ffi::level_get_pc_script(
                                    dst,
                                    *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                    NULL,
                                );
                            });
                            if ffi::std_equal_2(
                                pc_script,
                                *ffi::global_default_player_script().cast::<Ptr>(),
                            ) {
                                crate::gui::dimgui::format::text(format!(
                                    "{} (default)",
                                    crate::gui::controls::string(view::characters(pc_script).first)
                                ));
                            } else {
                                crate::gui::dimgui::format::text(format!(
                                    "{} (custom)",
                                    crate::gui::controls::string(view::characters(pc_script).first)
                                ));
                            }
                            if ffi::im_gui_menu_item(c_text(c"Change script...")) {
                                let buf_size_3: i32 = 512i32;
                                let buffer_3_storage = std::pin::pin!(Storage::<512>::new(None));
                                let buffer_3 = buffer_3_storage.zeroed();
                                let err_3: u32 = ffi::dialog_read_file(
                                    c_text(c"as"),
                                    1i32,
                                    c_text(c"Data/Scripts"),
                                    buffer_3,
                                    buf_size_3,
                                );
                                if (err_3 as i32) != (NO_ERR as i32) {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"dimgui.cpp",
                                            2383,
                                        )
                                        .c_string(ffi::dialog_dialog_err_string(err_3))
                                        .newline();
                                    }
                                } else {
                                    let script_name_2_storage = std::pin::pin!(Storage::<32>::new(
                                        Some(ffi::drop_basic_string)
                                    ));
                                    let script_name_2 = {
                                        let tmp_16 = std::pin::pin!(Storage::<64>::new(Some(
                                            ffi::drop_pair
                                        )));
                                        script_name_2_storage.create(|dst| {
                                            ffi::init_basic_string_2(
                                                dst,
                                                (tmp_16.create(|dst| {
                                                    ffi::split_path_file_name(dst, buffer_3);
                                                }))
                                                .add(PAIR_SECOND_3),
                                            );
                                        })
                                    };
                                    {
                                        let mut i_3: u64 = 0i32 as u64;
                                        while i_3
                                            < view::elements::<8>(
                                                scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS),
                                            )
                                            .len()
                                        {
                                            {
                                                let obj: Ptr = *(view::elements::<8>(
                                                    scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS),
                                                )
                                                .get(i_3))
                                                .cast::<Ptr>();
                                                let old_script_storage =
                                                    std::pin::pin!(Storage::<32>::new(Some(
                                                        ffi::drop_basic_string
                                                    ),));
                                                let old_script = old_script_storage.create(|dst| {
                                                    ffi::level_get_pc_script(
                                                        dst,
                                                        *scenegraph
                                                            .add(SCENE_GRAPH_LEVEL)
                                                            .cast::<Ptr>(),
                                                        obj,
                                                    );
                                                });
                                                if view::characters(obj.add(MOVEMENT_OBJECT_OBJECT_PC_SCRIPT_PATH)).is_empty() && ffi::std_equal(ffi::movement_object_get_current_control_script(obj), old_script) {
                                                    ffi::movement_object_change_control_script(obj, script_name_2);
                                                }
                                            }
                                            i_3 = i_3.wrapping_add(1u64);
                                        }
                                    }
                                    if ffi::std_different_7(
                                        script_name_2,
                                        *ffi::global_default_player_script().cast::<Ptr>(),
                                    ) {
                                        ffi::level_set_pc_script(
                                            *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                            script_name_2,
                                        );
                                    } else {
                                        ffi::level_clear_pc_script(
                                            *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                        );
                                    }
                                }
                            }
                            if ffi::im_gui_menu_item(c_text(c"Clear script")) {
                                {
                                    let mut i_4: u64 = 0i32 as u64;
                                    while i_4
                                        < view::elements::<8>(
                                            scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS),
                                        )
                                        .len()
                                    {
                                        {
                                            let obj_2: Ptr = *(view::elements::<8>(
                                                scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS),
                                            )
                                            .get(i_4))
                                            .cast::<Ptr>();
                                            let old_script_2_storage = std::pin::pin!(
                                                Storage::<32>::new(Some(ffi::drop_basic_string))
                                            );
                                            let old_script_2 = old_script_2_storage.create(|dst| {
                                                ffi::level_get_pc_script(
                                                    dst,
                                                    *scenegraph
                                                        .add(SCENE_GRAPH_LEVEL)
                                                        .cast::<Ptr>(),
                                                    obj_2,
                                                );
                                            });
                                            if view::characters(
                                                obj_2.add(MOVEMENT_OBJECT_OBJECT_PC_SCRIPT_PATH),
                                            )
                                            .is_empty()
                                                && ffi::std_equal(
                                                    ffi::movement_object_get_current_control_script(
                                                        obj_2,
                                                    ),
                                                    old_script_2,
                                                )
                                            {
                                                {
                                                    let tmp_17 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    let tmp_18 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    ffi::movement_object_change_control_script(
                                                        obj_2,
                                                        if view::characters(
                                                            ffi::movement_object_get_actor_script(
                                                                obj_2,
                                                            ),
                                                        )
                                                        .is_empty()
                                                        {
                                                            tmp_17.create(|dst|{
                                                                ffi::init_basic_string(dst, *ffi::global_default_player_script().cast::<Ptr>());
                                                            })
                                                        } else {
                                                            tmp_18.create(|dst|{
                                                                ffi::init_basic_string_3(dst, ffi::movement_object_get_actor_script(obj_2));
                                                            })
                                                        },
                                                    );
                                                }
                                            }
                                        }
                                        i_4 = i_4.wrapping_add(1u64);
                                    }
                                }
                                ffi::level_clear_pc_script(
                                    *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                );
                            }
                            ffi::im_gui_end_menu();
                        }
                        if ffi::im_gui_begin_menu(c_text(c"Enemy control script")) {
                            let npc_script_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let npc_script = npc_script_storage.create(|dst| {
                                ffi::level_get_npc_script(
                                    dst,
                                    *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                    NULL,
                                );
                            });
                            if ffi::std_equal_2(
                                npc_script,
                                *ffi::global_default_enemy_script().cast::<Ptr>(),
                            ) {
                                crate::gui::dimgui::format::text(format!(
                                    "{} (default)",
                                    crate::gui::controls::string(
                                        view::characters(npc_script).first
                                    )
                                ));
                            } else {
                                crate::gui::dimgui::format::text(format!(
                                    "{} (custom)",
                                    crate::gui::controls::string(
                                        view::characters(npc_script).first
                                    )
                                ));
                            }
                            if ffi::im_gui_menu_item(c_text(c"Change script...")) {
                                let buf_size_4: i32 = 512i32;
                                let buffer_4_storage = std::pin::pin!(Storage::<512>::new(None));
                                let buffer_4 = buffer_4_storage.zeroed();
                                let err_4: u32 = ffi::dialog_read_file(
                                    c_text(c"as"),
                                    1i32,
                                    c_text(c"Data/Scripts"),
                                    buffer_4,
                                    buf_size_4,
                                );
                                if (err_4 as i32) != (NO_ERR as i32) {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"dimgui.cpp",
                                            2423,
                                        )
                                        .c_string(ffi::dialog_dialog_err_string(err_4))
                                        .newline();
                                    }
                                } else {
                                    let script_name_3_storage = std::pin::pin!(Storage::<32>::new(
                                        Some(ffi::drop_basic_string)
                                    ));
                                    let script_name_3 = {
                                        let tmp_20 = std::pin::pin!(Storage::<64>::new(Some(
                                            ffi::drop_pair
                                        )));
                                        script_name_3_storage.create(|dst| {
                                            ffi::init_basic_string_2(
                                                dst,
                                                (tmp_20.create(|dst| {
                                                    ffi::split_path_file_name(dst, buffer_4);
                                                }))
                                                .add(PAIR_SECOND_3),
                                            );
                                        })
                                    };
                                    {
                                        let mut i_5: u64 = 0i32 as u64;
                                        while i_5
                                            < view::elements::<8>(
                                                scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS),
                                            )
                                            .len()
                                        {
                                            {
                                                let obj_3: Ptr = *(view::elements::<8>(
                                                    scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS),
                                                )
                                                .get(i_5))
                                                .cast::<Ptr>();
                                                let old_script_3_storage =
                                                    std::pin::pin!(Storage::<32>::new(Some(
                                                        ffi::drop_basic_string
                                                    ),));
                                                let old_script_3 =
                                                    old_script_3_storage.create(|dst| {
                                                        ffi::level_get_npc_script(
                                                            dst,
                                                            *scenegraph
                                                                .add(SCENE_GRAPH_LEVEL)
                                                                .cast::<Ptr>(),
                                                            obj_3,
                                                        );
                                                    });
                                                if view::characters(obj_3.add(MOVEMENT_OBJECT_OBJECT_NPC_SCRIPT_PATH)).is_empty() && ffi::std_equal(ffi::movement_object_get_current_control_script(obj_3), old_script_3) {
                                                    ffi::movement_object_change_control_script(obj_3, script_name_3);
                                                }
                                            }
                                            i_5 = i_5.wrapping_add(1u64);
                                        }
                                    }
                                    if ffi::std_different_7(
                                        script_name_3,
                                        *ffi::global_default_enemy_script().cast::<Ptr>(),
                                    ) {
                                        ffi::level_set_npc_script(
                                            *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                            script_name_3,
                                        );
                                    } else {
                                        ffi::level_clear_npc_script(
                                            *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                        );
                                    }
                                }
                            }
                            if ffi::im_gui_menu_item(c_text(c"Clear script")) {
                                {
                                    let mut i_6: u64 = 0i32 as u64;
                                    while i_6
                                        < view::elements::<8>(
                                            scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS),
                                        )
                                        .len()
                                    {
                                        {
                                            let obj_4: Ptr = *(view::elements::<8>(
                                                scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS),
                                            )
                                            .get(i_6))
                                            .cast::<Ptr>();
                                            let old_script_4_storage = std::pin::pin!(
                                                Storage::<32>::new(Some(ffi::drop_basic_string))
                                            );
                                            let old_script_4 = old_script_4_storage.create(|dst| {
                                                ffi::level_get_npc_script(
                                                    dst,
                                                    *scenegraph
                                                        .add(SCENE_GRAPH_LEVEL)
                                                        .cast::<Ptr>(),
                                                    obj_4,
                                                );
                                            });
                                            if view::characters(
                                                obj_4.add(MOVEMENT_OBJECT_OBJECT_NPC_SCRIPT_PATH),
                                            )
                                            .is_empty()
                                                && ffi::std_equal(
                                                    ffi::movement_object_get_current_control_script(
                                                        obj_4,
                                                    ),
                                                    old_script_4,
                                                )
                                            {
                                                {
                                                    let tmp_21 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    let tmp_22 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    ffi::movement_object_change_control_script(
                                                        obj_4,
                                                        if view::characters(
                                                            ffi::movement_object_get_actor_script(
                                                                obj_4,
                                                            ),
                                                        )
                                                        .is_empty()
                                                        {
                                                            tmp_21.create(|dst|{
                                                                ffi::init_basic_string(dst, *ffi::global_default_enemy_script().cast::<Ptr>());
                                                            })
                                                        } else {
                                                            tmp_22.create(|dst|{
                                                                ffi::init_basic_string_3(dst, ffi::movement_object_get_actor_script(obj_4));
                                                            })
                                                        },
                                                    );
                                                }
                                            }
                                        }
                                        i_6 = i_6.wrapping_add(1u64);
                                    }
                                }
                                ffi::level_clear_npc_script(
                                    *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                );
                            }
                            ffi::im_gui_end_menu();
                        }
                        ffi::im_gui_separator();
                        let mut temp_4: bool = ffi::map_editor_is_type_enabled(me, ENV_OBJECT);
                        if ffi::im_gui_checkbox(
                            c_text(c"Edit static meshes"),
                            (&raw mut temp_4).cast::<u8>(),
                        ) {
                            {
                                let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::map_editor_ribbon_item_clicked(
                                    me,
                                    tmp_23.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"objecteditoractive"));
                                    }),
                                    temp_4,
                                );
                            }
                        }
                        temp_4 = ffi::map_editor_is_type_enabled(me, DECAL_OBJECT);
                        if ffi::im_gui_checkbox(
                            c_text(c"Edit decals"),
                            (&raw mut temp_4).cast::<u8>(),
                        ) {
                            {
                                let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::map_editor_ribbon_item_clicked(
                                    me,
                                    tmp_24.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"decaleditoractive"));
                                    }),
                                    temp_4,
                                );
                            }
                        }
                        temp_4 = ffi::map_editor_is_type_enabled(me, HOTSPOT_OBJECT);
                        if ffi::im_gui_checkbox(
                            c_text(c"Edit gameplay objects"),
                            (&raw mut temp_4).cast::<u8>(),
                        ) {
                            {
                                let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::map_editor_ribbon_item_clicked(
                                    me,
                                    tmp_25.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"hotspoteditoractive"));
                                    }),
                                    temp_4,
                                );
                            }
                        }
                        temp_4 = ffi::map_editor_is_type_enabled(me, DYNAMIC_LIGHT_OBJECT);
                        if ffi::im_gui_checkbox(
                            c_text(c"Edit lighting"),
                            (&raw mut temp_4).cast::<u8>(),
                        ) {
                            {
                                let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::map_editor_ribbon_item_clicked(
                                    me,
                                    tmp_26.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"lighteditoractive"));
                                    }),
                                    temp_4,
                                );
                            }
                        }
                        ffi::im_gui_separator();
                        if ffi::im_gui_menu_item_3(c_text(c"Play level"), c_text(c"8")) {
                            {
                                let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::map_editor_ribbon_item_clicked(
                                    me,
                                    tmp_27.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"sendinrabbot"));
                                    }),
                                    true,
                                );
                            }
                        }
                        if ffi::im_gui_menu_item(c_text(c"Media mode")) {
                            ffi::graphics_set_media_mode(ffi::graphics_instance(), true);
                        }
                        ffi::im_gui_end_menu();
                    }
                    if ffi::im_gui_begin_menu(c_text(c"View")) {
                        let mut temp_5: bool = ffi::scene_graph_is_nav_mesh_visible(scenegraph);
                        if ffi::im_gui_checkbox(c_text(c"Nav mesh"), (&raw mut temp_5).cast::<u8>())
                        {
                            ffi::scene_graph_set_nav_mesh_visible(scenegraph, temp_5);
                        }
                        temp_5 = ffi::scene_graph_is_collision_nav_mesh_visible(scenegraph);
                        if ffi::im_gui_checkbox(
                            c_text(c"Nav mesh collision"),
                            (&raw mut temp_5).cast::<u8>(),
                        ) {
                            ffi::scene_graph_set_collision_nav_mesh_visible(scenegraph, temp_5);
                        }
                        ffi::im_gui_checkbox(
                            c_text(c"Collision paint visualization"),
                            ffi::global_g_draw_collision(),
                        );
                        ffi::im_gui_separator();
                        ffi::im_gui_begin_disabled(!ffi::map_editor_gameplay_objects_enabled(me));
                        temp_5 = ffi::map_editor_is_type_enabled(me, NAVMESH_HINT_OBJECT);
                        if ffi::im_gui_checkbox(
                            c_text(c"Nav hints"),
                            (&raw mut temp_5).cast::<u8>(),
                        ) {
                            ffi::map_editor_set_type_enabled(me, NAVMESH_HINT_OBJECT, temp_5);
                            ffi::map_editor_set_type_visible(me, NAVMESH_HINT_OBJECT, temp_5);
                        }
                        temp_5 = ffi::map_editor_is_type_enabled(me, NAVMESH_REGION_OBJECT);
                        if ffi::im_gui_checkbox(
                            c_text(c"Nav regions"),
                            (&raw mut temp_5).cast::<u8>(),
                        ) {
                            ffi::map_editor_set_type_enabled(me, NAVMESH_REGION_OBJECT, temp_5);
                            ffi::map_editor_set_type_visible(me, NAVMESH_REGION_OBJECT, temp_5);
                        }
                        temp_5 = ffi::map_editor_is_type_enabled(me, NAVMESH_CONNECTION_OBJECT);
                        if ffi::im_gui_checkbox(
                            c_text(c"Jump nodes"),
                            (&raw mut temp_5).cast::<u8>(),
                        ) {
                            ffi::map_editor_set_type_enabled(me, NAVMESH_CONNECTION_OBJECT, temp_5);
                            ffi::map_editor_set_type_visible(me, NAVMESH_CONNECTION_OBJECT, temp_5);
                        }
                        ffi::im_gui_end_disabled();
                        ffi::im_gui_separator();
                        ffi::im_gui_checkbox(
                            c_text(c"Invisible objects"),
                            ffi::global_g_make_invisible_visible(),
                        );
                        ffi::im_gui_checkbox(
                            c_text(c"Draw boxes around groups and prefabs"),
                            ffi::global_draw_group_and_prefab_boxes(),
                        );
                        ffi::im_gui_checkbox(
                            c_text(c"Always show hotspot connections"),
                            ffi::global_always_draw_hotspot_connections(),
                        );
                        ffi::im_gui_end_menu();
                    }
                    let selected_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
                    let selected = selected_storage.create(|dst| {
                        ffi::init_vector_5(dst);
                    });
                    ffi::scene_graph_return_selected(scenegraph, selected);
                    if ffi::im_gui_begin_menu_2(
                        c_text(c"Selected"),
                        view::elements::<8>(selected).len() > (0i32 as u64),
                    ) {
                        let selected_2_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
                        let selected_2 = selected_2_storage.create(|dst| {
                            ffi::init_vector_5(dst);
                        });
                        ffi::scene_graph_return_selected(scenegraph, selected_2);
                        let mut any_selected_object_has_custom_gui: bool = false;
                        let mut selected_items_changed: bool = false;
                        {
                            let range5: Ptr = selected_2;
                            let begin5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin5 = begin5_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range5).first);
                            });
                            let end5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end5 = end5_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range5).last);
                            });
                            'cycle_9: while view::cursor(begin5) != view::cursor(end5) {
                                {
                                    let selected_i: Ptr = view::cursor(begin5);
                                    {
                                        if (ffi::object_get_type(*selected_i.cast::<Ptr>()) as i32)
                                            == (HOTSPOT_OBJECT as i32)
                                        {
                                            let hotspot: Ptr = *selected_i.cast::<Ptr>();
                                            if ffi::hotspot_has_custom_gui(hotspot) {
                                                any_selected_object_has_custom_gui = true;
                                                break 'cycle_9;
                                            }
                                        } else {
                                            if (ffi::object_get_type(*selected_i.cast::<Ptr>())
                                                as i32)
                                                == (PLACEHOLDER_OBJECT as i32)
                                            {
                                                let placeholder: Ptr = *selected_i.cast::<Ptr>();
                                                if {
                                                    let tmp_28 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    ffi::script_params_has_param(
                                                        ffi::object_get_script_params(placeholder),
                                                        tmp_28.create(|dst| {
                                                            ffi::init_basic_string(
                                                                dst,
                                                                c_text(c"Dialogue"),
                                                            );
                                                        }),
                                                    )
                                                } {
                                                    any_selected_object_has_custom_gui = true;
                                                    break 'cycle_9;
                                                }
                                            }
                                        }
                                    }
                                }
                                view::advance_cursor(begin5, 8);
                            }
                        }
                        if !any_selected_object_has_custom_gui {
                            ffi::im_gui_push_item_flag(IM_GUI_ITEM_FLAGS_DISABLED as i32, true);
                            ffi::im_gui_push_style_var(
                                IM_GUI_STYLE_VAR_ALPHA as i32,
                                crate::gui::controls::with(|ui| ui.style.alpha) * 0.5f32,
                            );
                        }
                        if ffi::im_gui_menu_item_3(
                            c_text(c"Open Custom Editor"),
                            ffi::key_command_get_display_text(K_OPEN_CUSTOM_EDITOR as i32),
                        ) {
                            {
                                crate::logging::Line::new(INFO, b"__", b"dimgui.cpp", 2552)
                                    .bytes(b"Launch custom editor(s)")
                                    .newline();
                            }
                            {
                                let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::level_message(
                                    *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                    tmp_30.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"edit_selected_dialogue"),
                                        );
                                    }),
                                );
                            }
                            {
                                let range6: Ptr = selected_2;
                                let begin6_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin6 = begin6_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range6).first);
                                });
                                let end6_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end6 = end6_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(range6).last);
                                });
                                while view::cursor(begin6) != view::cursor(end6) {
                                    {
                                        let selected_i_2: Ptr = view::cursor(begin6);
                                        {
                                            if (ffi::object_get_type(*selected_i_2.cast::<Ptr>())
                                                as i32)
                                                == (HOTSPOT_OBJECT as i32)
                                            {
                                                let hotspot_2: Ptr = *selected_i_2.cast::<Ptr>();
                                                if ffi::hotspot_has_custom_gui(hotspot_2) {
                                                    ffi::hotspot_launch_custom_gui(hotspot_2);
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin6, 8);
                                }
                            }
                        }
                        if !any_selected_object_has_custom_gui {
                            ffi::im_gui_pop_item_flag();
                            ffi::im_gui_pop_style_var();
                        }
                        if ffi::im_gui_menu_item_3(
                            c_text(c"Go To Selected"),
                            ffi::key_command_get_display_text(K_FRAME_SELECTED as i32),
                        ) {
                            let co: Ptr = ffi::camera_get_camera_object(ffi::active_cameras_get());
                            if !co.is_null() {
                                ffi::camera_object_frame_selection(co, true);
                            }
                        }
                        ffi::im_gui_separator();
                        if ffi::im_gui_menu_item_3(c_text(c"Delete"), c_text(c"Backspace")) {
                            ffi::map_editor_delete_selected(me);
                            selected_items_changed = true;
                        }
                        if ffi::im_gui_menu_item(c_text(c"Replace mesh...")) {
                            *ffi::input_instance()
                                .add(INPUT_IGNORE_MOUSE_FRAME)
                                .cast::<bool>() = true;
                            let buf_size_5: i32 = 512i32;
                            let buf_3_storage = std::pin::pin!(Storage::<512>::new(None));
                            let buf_3 = buf_3_storage.zeroed();
                            let err_5: u32 = ffi::dialog_read_file(
                                c_text(c"xml"),
                                1i32,
                                c_text(c"Data/Objects"),
                                buf_3,
                                buf_size_5,
                            );
                            if !(err_5 != 0u32) {
                                // Un-absolute the file and make it relative to the "best" candidate for relative reference.
                                let shortened_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let shortened = {
                                    let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    shortened_storage.create(|dst| {
                                        ffi::find_shortest_path(
                                            dst,
                                            tmp_31.create(|dst| {
                                                ffi::init_basic_string(dst, buf_3);
                                            }),
                                        );
                                    })
                                };
                                ffi::map_editor_replace_objects(
                                    *scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                                    selected_2,
                                    shortened,
                                );
                            }
                            selected_items_changed = true;
                        }
                        ffi::im_gui_separator();
                        if ffi::im_gui_menu_item_3(
                            c_text(c"Group"),
                            ffi::key_command_get_display_text(K_GROUP as i32),
                        ) {
                            ffi::map_editor_group_selected(me);
                            selected_items_changed = true;
                        }
                        if ffi::im_gui_menu_item_3(
                            c_text(c"Ungroup"),
                            ffi::key_command_get_display_text(K_UNGROUP as i32),
                        ) {
                            {
                                let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::map_editor_ribbon_item_clicked(
                                    me,
                                    tmp_32.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"ungroup"));
                                    }),
                                    true,
                                );
                            }
                            selected_items_changed = true;
                        }
                        ffi::im_gui_separator();
                        if ffi::im_gui_tooltip_menu_item(
                            c_text(c"Save Selection..."),
                            ffi::key_command_get_display_text(K_SAVE_SELECTED_ITEMS as i32),
                            c_text(c"Save selection in to loadable file, not a prefab"),
                        ) {
                            ffi::map_editor_save_selected(me);
                        }
                        if ffi::im_gui_tooltip_menu_item(
                            c_text(c"Prefab Save"),
                            NULL,
                            c_text(c"Save selection as a prefab object"),
                        ) {
                            ffi::map_editor_save_prefab(me, true);
                            selected_items_changed = true;
                        }
                        if ffi::im_gui_tooltip_menu_item(
                            c_text(c"Prefab Save As..."),
                            NULL,
                            c_text(c"Save selection as a prefab object in an explicit path"),
                        ) {
                            ffi::map_editor_save_prefab(me, false);
                            selected_items_changed = true;
                        }
                        ffi::im_gui_separator();
                        if selected_items_changed {
                            ffi::vector_clear(selected_2);
                            ffi::scene_graph_return_selected(scenegraph, selected_2);
                        }
                        let mut any_movement_objects_selected: bool = false;
                        {
                            let range5_2: Ptr = selected_2;
                            let begin5_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin5_2 = begin5_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range5_2).first);
                            });
                            let end5_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end5_2 = end5_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range5_2).last);
                            });
                            'cycle_11: while view::cursor(begin5_2) != view::cursor(end5_2) {
                                {
                                    let selected_i_3: Ptr = view::cursor(begin5_2);
                                    {
                                        if (ffi::object_get_type(*selected_i_3.cast::<Ptr>())
                                            as i32)
                                            == (MOVEMENT_OBJECT as i32)
                                        {
                                            any_movement_objects_selected = true;
                                            break 'cycle_11;
                                        }
                                    }
                                }
                                view::advance_cursor(begin5_2, 8);
                            }
                        }
                        if !any_movement_objects_selected {
                            ffi::im_gui_push_item_flag(IM_GUI_ITEM_FLAGS_DISABLED as i32, true);
                            ffi::im_gui_push_style_var(
                                IM_GUI_STYLE_VAR_ALPHA as i32,
                                crate::gui::controls::with(|ui| ui.style.alpha) * 0.5f32,
                            );
                        }
                        if ffi::im_gui_tooltip_menu_item(
                            c_text(c"Make Character(s) Corpse"),
                             ffi::key_command_get_display_text(K_MAKE_SELECTED_CHARACTER_SAVED_CORPSE as i32),
                             c_text(
                                c"Save selected characters' current corpse positions (and knock them out, if awake)"
                            )
                        ) {
                            {
                                let tmp_33=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                ffi::level_message(
                                    *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                     tmp_33.create(|dst|{
                                        ffi::init_basic_string(dst, c_text(c"make_selected_character_saved_corpse"));
                                    })
                                );
                            }
                        }
                        if ffi::im_gui_tooltip_menu_item(
                            c_text(c"Revive Character Corpse(s)"),
                             ffi::key_command_get_display_text(K_REVIVE_SELECTED_CHARACTER_AND_UNSAVE_CORPSE as i32),
                             c_text(
                                c"Wipe selected characters' saved corpse positions (and revive them, if knocked out)"
                            )
                        ) {
                            {
                                let tmp_34=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                ffi::level_message(
                                    *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                     tmp_34.create(|dst|{
                                        ffi::init_basic_string(dst, c_text(c"revive_selected_character_and_unsave_corpse"));
                                    })
                                );
                            }
                        }
                        if !any_movement_objects_selected {
                            ffi::im_gui_pop_item_flag();
                            ffi::im_gui_pop_style_var();
                        }
                        ffi::im_gui_end_menu();
                    }
                    if ffi::im_gui_begin_menu_2(c_text(c"Load"), !c_text(c"").is_null()) {
                        if ffi::im_gui_menu_item_3(c_text(c"Load item..."), c_text(c"")) {
                            *ffi::input_instance()
                                .add(INPUT_IGNORE_MOUSE_FRAME)
                                .cast::<bool>() = true;
                            let buf_size_6: i32 = 512i32;
                            let buf_4_storage = std::pin::pin!(Storage::<512>::new(None));
                            let buf_4 = buf_4_storage.zeroed();
                            let err_6: u32 = ffi::dialog_read_file(
                                c_text(c"xml"),
                                1i32,
                                c_text(c"Data/Objects"),
                                buf_4,
                                buf_size_6,
                            );
                            if !(err_6 != 0u32) {
                                // Un-absolute the file and make it relative to the "best" candidate for relative reference.
                                let shortened_2_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let shortened_2 = {
                                    let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    shortened_2_storage.create(|dst| {
                                        ffi::find_shortest_path(
                                            dst,
                                            tmp_35.create(|dst| {
                                                ffi::init_basic_string(dst, buf_4);
                                            }),
                                        );
                                    })
                                };
                                if ((*((*scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>())
                                    .add(MAP_EDITOR_STATE))
                                .cast::<u32>() as i32)
                                    == (K_IDLE as i32))
                                    && (ffi::map_editor_load_entities_from_file(
                                        *scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                                        shortened_2,
                                    ) == 0i32)
                                {
                                    {
                                        let tmp_36 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_37 = std::pin::pin!(Storage::<64>::new(Some(
                                            ffi::drop_pair
                                        )));
                                        let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_39 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_40 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_41 = std::pin::pin!(Storage::<128>::new(Some(
                                            ffi::drop_spawner_item
                                        )));
                                        ffi::level_push_spawner_item_recent(
                                            *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                            tmp_41.create(|dst| {
                                                ffi::init_spawner_item(
                                                    dst,
                                                    tmp_36.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"Load Item"),
                                                        );
                                                    }),
                                                    tmp_38.create(|dst| {
                                                        ffi::init_basic_string_2(
                                                            dst,
                                                            (tmp_37.create(|dst| {
                                                                ffi::split_path_file_name_2(
                                                                    dst,
                                                                    shortened_2,
                                                                );
                                                            }))
                                                            .add(PAIR_SECOND_3),
                                                        );
                                                    }),
                                                    tmp_39.create(|dst| {
                                                        ffi::init_basic_string_3(dst, shortened_2);
                                                    }),
                                                    tmp_40.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"empty_placeholder.png"),
                                                        );
                                                    }),
                                                );
                                            }),
                                        );
                                    }
                                    *((*scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>())
                                        .add(MAP_EDITOR_ACTIVE_TOOL))
                                    .cast::<u32>() = ADD_ONCE;
                                }
                            }
                        }
                        if ffi::im_gui_begin_menu(c_text(c"Open Recent...")) {
                            let spawner_items_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_9)));
                            let spawner_items = spawner_items_storage.create(|dst| {
                                ffi::level_get_recently_created_items(
                                    dst,
                                    *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                );
                            });
                            {
                                let it_storage = std::pin::pin!(Storage::<8>::new(None));
                                let it = it_storage.create(|dst| {
                                    ffi::vector_rbegin(dst, spawner_items);
                                });
                                while {
                                    let tmp_43 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::std_different_9(
                                        it,
                                        tmp_43.create(|dst| {
                                            ffi::vector_rend(dst, spawner_items);
                                        }),
                                    )
                                } {
                                    {
                                        ffi::add_spawner_item(
                                            crate::view::iter::behind::<128>(it),
                                            scenegraph,
                                        );
                                    }
                                    {
                                        let tmp_42 = std::pin::pin!(Storage::<8>::new(None));
                                        tmp_42.create(|dst| {
                                            ffi::reverse_iterator_next(dst, it, 0i32);
                                        });
                                    }
                                }
                            }
                            ffi::im_gui_end_menu();
                        }
                        ffi::im_gui_separator();
                        // Not calling filter.Draw() so we can pass InputText flags
                        if ffi::im_gui_input_text(
                            c_text(c""),
                            ffi::global_spawner_global_filter().add(IM_GUI_TEXT_FILTER_INPUT_BUF),
                            (256u64.wrapping_div(1u64) as i32) as u64,
                            IM_GUI_INPUT_TEXT_FLAGS_AUTO_SELECT_ALL as i32,
                        ) {
                            ffi::im_gui_text_filter_build(ffi::global_spawner_global_filter());
                        }
                        if ffi::im_gui_text_filter_is_active(ffi::global_spawner_global_filter()) {
                            {
                                let range6_2: Ptr = ffi::global_spawner_tabs();
                                let begin6_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin6_2 = begin6_2_storage.create(|dst| {
                                    ffi::map_begin_5(dst, range6_2);
                                });
                                let end6_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end6_2 = end6_2_storage.create(|dst| {
                                    ffi::map_end_6(dst, range6_2);
                                });
                                while ffi::std_different_10(begin6_2, end6_2) {
                                    {
                                        let spawner_tab: Ptr =
                                            ffi::rb_tree_iterator_star_2(begin6_2);
                                        {
                                            let tab: Ptr = spawner_tab.add(PAIR_SECOND_5);
                                            {
                                                let range7: Ptr = tab;
                                                let begin7_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin7 = begin7_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<128>(range7).first,
                                                    );
                                                });
                                                let end7_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end7 = end7_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<128>(range7).last,
                                                    );
                                                });
                                                while view::cursor(begin7) != view::cursor(end7) {
                                                    {
                                                        let item_iter: Ptr = view::cursor(begin7);
                                                        {
                                                            let item_display_name_storage =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string,)
                                                                ));
                                                            let item_display_name = {
                                                                let tmp_44 = std::pin::pin!(
                                                                    Storage::<32>::new(Some(
                                                                        ffi::drop_basic_string
                                                                    ),)
                                                                );
                                                                item_display_name_storage.create(|dst|{
                                                                    ffi::std_add_5(
                                                                        dst,
                                                                         tmp_44.create(|dst|{
                                                                            ffi::std_add_4(dst, spawner_tab.add(PAIR_FIRST_4), c_text(c" -> "));
                                                                        }),
                                                                         item_iter.add(SPAWNER_ITEM_DISPLAY_NAME)
                                                                    );
                                                                })
                                                            };
                                                            if ffi::im_gui_text_filter_pass_filter(
                                                                ffi::global_spawner_global_filter(),
                                                                 view::characters(item_iter.add(SPAWNER_ITEM_MOD_SOURCE_TITLE)).first
                                                            ) || ffi::im_gui_text_filter_pass_filter(
                                                                ffi::global_spawner_global_filter(),
                                                                 view::characters(item_display_name).first
                                                            ) {ffi::add_spawner_item(item_iter, scenegraph);}
                                                        }
                                                    }
                                                    view::advance_cursor(begin7, 128);
                                                }
                                            }
                                        }
                                    }
                                    ffi::rb_tree_iterator_next_5(begin6_2);
                                }
                            }
                        } else {
                            {
                                let range6_3: Ptr = ffi::global_spawner_tabs();
                                let begin6_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin6_3 = begin6_3_storage.create(|dst| {
                                    ffi::map_begin_5(dst, range6_3);
                                });
                                let end6_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end6_3 = end6_3_storage.create(|dst| {
                                    ffi::map_end_6(dst, range6_3);
                                });
                                while ffi::std_different_10(begin6_3, end6_3) {
                                    {
                                        let spawner_tab_2: Ptr =
                                            ffi::rb_tree_iterator_star_2(begin6_3);
                                        {
                                            if ffi::im_gui_begin_menu(
                                                view::characters(spawner_tab_2.add(PAIR_FIRST_4))
                                                    .first,
                                            ) {
                                                let tab_2: Ptr = spawner_tab_2.add(PAIR_SECOND_5);
                                                let current_tab_filter: Ptr = ffi::map_at_3(
                                                    ffi::global_spawner_tab_filters(),
                                                    spawner_tab_2.add(PAIR_FIRST_4),
                                                );
                                                // Not calling filter.Draw() so we can pass InputText flags
                                                if ffi::im_gui_input_text(
                                                    c_text(c""),
                                                    current_tab_filter
                                                        .add(IM_GUI_TEXT_FILTER_INPUT_BUF),
                                                    (256u64.wrapping_div(1u64) as i32) as u64,
                                                    IM_GUI_INPUT_TEXT_FLAGS_AUTO_SELECT_ALL as i32,
                                                ) {
                                                    ffi::im_gui_text_filter_build(
                                                        current_tab_filter,
                                                    );
                                                }
                                                {
                                                    let range8: Ptr = tab_2;
                                                    let begin8_storage =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let begin8 = begin8_storage.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<128>(range8).first,
                                                        );
                                                    });
                                                    let end8_storage =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let end8 = end8_storage.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<128>(range8).last,
                                                        );
                                                    });
                                                    while view::cursor(begin8) != view::cursor(end8)
                                                    {
                                                        {
                                                            let item_iter_2: Ptr =
                                                                view::cursor(begin8);
                                                            {
                                                                if ffi::im_gui_text_filter_pass_filter(
                                                                    current_tab_filter,
                                                                     view::characters(item_iter_2.add(SPAWNER_ITEM_MOD_SOURCE_TITLE)).first
                                                                ) || ffi::im_gui_text_filter_pass_filter(
                                                                    current_tab_filter,
                                                                     view::characters(item_iter_2.add(SPAWNER_ITEM_DISPLAY_NAME)).first
                                                                ) {ffi::add_spawner_item(item_iter_2, scenegraph);}
                                                            }
                                                        }
                                                        view::advance_cursor(begin8, 128);
                                                    }
                                                }
                                                ffi::im_gui_end_menu();
                                            }
                                        }
                                    }
                                    ffi::rb_tree_iterator_next_5(begin6_3);
                                }
                            }
                        }
                        ffi::im_gui_end_menu();
                    }
                    if ffi::im_gui_begin_menu(c_text(c"Settings")) {
                        ffi::draw_settings_im_gui(scenegraph, IMGST_MENU);
                        ffi::im_gui_end_menu();
                    }
                    if ffi::im_gui_begin_menu_2(
                        c_text(c"Nav Mesh"),
                        !(ffi::map_editor_get_terrain_preview_mode(
                            *scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                        )),
                    ) {
                        let nmp: Ptr = (*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>())
                            .add(LEVEL_NAV_MESH_PARAMETERS);
                        ffi::im_gui_checkbox(
                            c_text(c"Automatically generate navmesh for this level"),
                            nmp.add(NAV_MESH_PARAMETERS_GENERATE),
                        );
                        ffi::im_gui_separator();
                        if ffi::im_gui_menu_item(c_text(c"Create")) {
                            ffi::scene_graph_create_nav_mesh(scenegraph);
                        }
                        if ffi::im_gui_menu_item(c_text(c"Save")) {
                            ffi::scene_graph_save_nav_mesh(scenegraph);
                        }
                        if ffi::im_gui_menu_item(c_text(c"Load")) {
                            ffi::scene_graph_load_nav_mesh(scenegraph);
                        }
                        ffi::im_gui_separator();
                        crate::gui::dimgui::format::text("Nav Mesh Parameters");
                        if ffi::im_gui_is_item_hovered() {
                            {
                                let tmp_45 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::im_gui_push_style_color(
                                    IM_GUI_COL_POPUP_BG as i32,
                                    tmp_45.create(|dst| {
                                        ffi::init_im_vec4(
                                            dst,
                                            0.5f64 as f32,
                                            0.5f64 as f32,
                                            1.0f64 as f32,
                                            0.5f64 as f32,
                                        );
                                    }),
                                );
                            }
                            ffi::im_gui_begin_tooltip();
                            ffi::im_gui_push_text_wrap_pos(450.0f32);
                            crate::gui::dimgui::format::text(crate::gui::controls::string(c_text(
                                    c"Don't change these parameters if the defaults work well for you. Changing these values will have an impact on how long generation take, and potential navigational ability of characters. If the initial coverage of the navmesh isn't good for you, i suggest you start off with changing the cell size and height to a lower value."
                                )));
                            ffi::im_gui_pop_text_wrap_pos();
                            ffi::im_gui_end_tooltip();
                            ffi::im_gui_pop_style_color_2(1i32);
                        }
                        if ffi::im_gui_slider_float_2(
                            c_text(c"Cell Size"),
                            nmp.add(NAV_MESH_PARAMETERS_M_CELL_SIZE),
                            0.1_f32,
                            0.5f32,
                            c_text(c"%.2f"),
                        ) {
                            *ffi::graphics_instance()
                                .add(GRAPHICS_NAV_MESH_OUT_OF_DATE)
                                .cast::<bool>() = true;
                        }
                        if ffi::im_gui_slider_float_2(
                            c_text(c"Cell Height"),
                            nmp.add(NAV_MESH_PARAMETERS_M_CELL_HEIGHT),
                            0.1_f32,
                            0.5f32,
                            c_text(c"%.2f"),
                        ) {
                            *ffi::graphics_instance()
                                .add(GRAPHICS_NAV_MESH_OUT_OF_DATE)
                                .cast::<bool>() = true;
                        }
                        if ffi::im_gui_slider_float_2(
                            c_text(c"Agent Height"),
                            nmp.add(NAV_MESH_PARAMETERS_M_AGENT_HEIGHT),
                            1.5f32,
                            2.0f32,
                            c_text(c"%.2f"),
                        ) {
                            *ffi::graphics_instance()
                                .add(GRAPHICS_NAV_MESH_OUT_OF_DATE)
                                .cast::<bool>() = true;
                        }
                        if ffi::im_gui_slider_float_2(
                            c_text(c"Agent Radius"),
                            nmp.add(NAV_MESH_PARAMETERS_M_AGENT_RADIUS),
                            0.2_f32,
                            1.0f32,
                            c_text(c"%.2f"),
                        ) {
                            *ffi::graphics_instance()
                                .add(GRAPHICS_NAV_MESH_OUT_OF_DATE)
                                .cast::<bool>() = true;
                        }
                        if ffi::im_gui_slider_float_2(
                            c_text(c"Agent Max Climb"),
                            nmp.add(NAV_MESH_PARAMETERS_M_AGENT_MAX_CLIMB),
                            1.0f32,
                            2.0f32,
                            c_text(c"%.2f"),
                        ) {
                            *ffi::graphics_instance()
                                .add(GRAPHICS_NAV_MESH_OUT_OF_DATE)
                                .cast::<bool>() = true;
                        }
                        if ffi::im_gui_slider_float_2(
                            c_text(c"Agent Max Slope"),
                            nmp.add(NAV_MESH_PARAMETERS_M_AGENT_MAX_SLOPE),
                            45.0f32,
                            70.0f32,
                            c_text(c"%.2f"),
                        ) {
                            *ffi::graphics_instance()
                                .add(GRAPHICS_NAV_MESH_OUT_OF_DATE)
                                .cast::<bool>() = true;
                        }
                        ffi::im_gui_end_menu();
                    }
                    if ffi::im_gui_begin_menu(c_text(c"Dialogue")) {
                        if ffi::im_gui_menu_item(c_text(c"Edit selected")) {
                            {
                                let tmp_46 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::map_editor_ribbon_item_clicked(
                                    me,
                                    tmp_46.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"edit_selected_dialogue"),
                                        );
                                    }),
                                    true,
                                );
                            }
                        }
                        if ffi::im_gui_menu_item(c_text(c"Load dialogue")) {
                            {
                                let tmp_47 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::map_editor_ribbon_item_clicked(
                                    me,
                                    tmp_47.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"load_dialogue"));
                                    }),
                                    true,
                                );
                            }
                        }
                        if ffi::im_gui_menu_item(c_text(c"New dialogue")) {
                            {
                                let tmp_48 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::map_editor_ribbon_item_clicked(
                                    me,
                                    tmp_48.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"create_empty_dialogue"),
                                        );
                                    }),
                                    true,
                                );
                            }
                        }
                        ffi::im_gui_end_menu();
                    }
                }
                if ffi::im_gui_begin_menu(c_text(c"Windows")) {
                    if !scenegraph.is_null() {
                        if ffi::im_gui_menu_item_4(
                            c_text(c"Scenegraph"),
                            ffi::key_command_get_display_text(K_SCENEGRAPH as i32),
                            ffi::global_show_scenegraph(),
                        ) {}
                        if ffi::im_gui_menu_item_4(
                            c_text(c"Selected"),
                            ffi::key_command_get_display_text(K_EDIT_SCRIPT_PARAMS as i32),
                            ffi::global_show_selected(),
                        ) {}
                        if ffi::im_gui_menu_item_4(
                            c_text(c"ColorPicker"),
                            ffi::key_command_get_display_text(K_EDIT_COLOR as i32),
                            ffi::global_show_color_picker(),
                        ) {}
                        if ffi::im_gui_menu_item_4(
                            c_text(c"Collision Paint"),
                            c_text(c""),
                            ffi::global_show_paintbrush(),
                        ) {}
                    } else {
                        if ffi::im_gui_menu_item_4(
                            c_text(c"Mods"),
                            NULL,
                            ffi::global_show_mod_menu(),
                        ) {}
                    }
                    if ffi::im_gui_menu_item_4(
                        c_text(c"Multiplayer debug"),
                        c_text(c""),
                        ffi::global_show_mp_debug(),
                    ) {}
                    if ffi::im_gui_menu_item_4(
                        c_text(c"Multiplayer settings"),
                        c_text(c""),
                        ffi::global_show_mp_settings(),
                    ) {}
                    if ffi::im_gui_menu_item_4(
                        c_text(c"Performance"),
                        c_text(c""),
                        ffi::global_show_performance(),
                    ) {}
                    if ffi::im_gui_menu_item_4(c_text(c"Log"), c_text(c""), ffi::global_show_log())
                    {
                    }
                    if ffi::im_gui_menu_item_4(
                        c_text(c"Warnings"),
                        c_text(c""),
                        ffi::global_show_warnings(),
                    ) {}
                    if ffi::im_gui_menu_item_4(
                        c_text(c"Save"),
                        c_text(c""),
                        ffi::global_show_save(),
                    ) {}
                    if ffi::im_gui_menu_item_4(
                        c_text(c"State"),
                        c_text(c""),
                        ffi::global_show_state(),
                    ) {}
                    if ffi::im_gui_menu_item_4(
                        c_text(c"Sound"),
                        c_text(c""),
                        ffi::global_show_sound(),
                    ) {}
                    if ffi::im_gui_menu_item_4(
                        c_text(c"Input"),
                        c_text(c""),
                        ffi::global_show_input_debug(),
                    ) {}
                    let mut val_2: bool =
                        { crate::internal::config::lookup::boolean("debug_draw_window") };
                    if ffi::im_gui_menu_item_4(
                        c_text(c"Debug Window"),
                        c_text(c""),
                        (&raw mut val_2).cast::<u8>(),
                    ) {
                        ffi::string_variant_assign(
                            ffi::config_get_ref(ffi::global_config(), c_text(c"debug_draw_window")),
                            val_2,
                        );
                    }
                    if ffi::im_gui_menu_item_4(
                        c_text(c"View scripts"),
                        c_text(c""),
                        ffi::global_show_select_script(),
                    ) {}
                    if ffi::im_gui_menu_item_4(
                        c_text(c"Test pose"),
                        c_text(c""),
                        ffi::global_show_pose(),
                    ) {}
                    if ffi::im_gui_menu_item_4(
                        c_text(c"ImGUI Demo"),
                        c_text(c""),
                        ffi::global_show_test_window(),
                    ) {}
                    ffi::im_gui_end_menu();
                }
                if ffi::im_gui_begin_menu(c_text(c"Debug")) {
                    if ffi::im_gui_menu_item_4(
                        c_text(c"Events"),
                        c_text(c""),
                        ffi::global_show_events(),
                    ) {}
                    if *ffi::global_asdebugger_enabled().cast::<bool>()
                        && ffi::im_gui_menu_item_4(
                            c_text(c"AS debugger contexts"),
                            c_text(c""),
                            ffi::global_show_asdebugger_contexts(),
                        )
                    {}
                    if *ffi::global_asprofiler_enabled().cast::<bool>()
                        && ffi::im_gui_menu_item_4(
                            c_text(c"AS profiler"),
                            c_text(c""),
                            ffi::global_show_asprofiler(),
                        )
                    {}
                    if ffi::im_gui_menu_item_4(
                        c_text(c"Graphics Debug Disable"),
                        c_text(c""),
                        ffi::global_show_graphics_debug_disable_menu(),
                    ) {}
                    ffi::im_gui_end_menu();
                }
                if ffi::im_gui_begin_menu(c_text(c"Help")) {
                    if ffi::im_gui_begin_menu(c_text(c"Web Links")) {
                        if ffi::im_gui_menu_item(c_text(c"Contact us...")) {
                            ffi::open_url(c_text(c"http://www.wolfire.com/contact"));
                        }
                        if ffi::im_gui_menu_item(c_text(c"Overgrowth wiki...")) {
                            ffi::open_url(c_text(
                                c"http://wiki.wolfire.com/index.php/Portal:Overgrowth",
                            ));
                        }
                        if ffi::im_gui_menu_item(c_text(c"Wolfire discussion board...")) {
                            ffi::open_url(c_text(c"http://forums.wolfire.com/"));
                        }
                        ffi::im_gui_end_menu();
                    }
                    if ffi::im_gui_begin_menu(c_text(c"Hardware Info")) {
                        static mut first: bool = true;
                        static ONCE_OUTPUT_2: OnceValue<32> =
                            OnceValue::new(Some(ffi::drop_basic_string));
                        let output_2 = ONCE_OUTPUT_2.get(|dst| {
                            ffi::init_basic_string_4(dst);
                        });
                        if first {
                            ffi::print_gpu(output_2, true);
                            first = false;
                        }
                        crate::gui::dimgui::format::text(crate::gui::controls::string(
                            view::characters(output_2).first,
                        ));
                        ffi::im_gui_end_menu();
                    }
                    if ffi::im_gui_menu_item_2(
                        c_text(c"Open Write Directory..."),
                        NULL,
                        false,
                        false,
                    ) {}
                    ffi::im_gui_separator();
                    if ffi::im_gui_begin_menu(c_text(c"Credits...")) {
                        crate::gui::dimgui::format::text(
                            "Kylie Allen\x0aMicah J Best\x0aJimmy Chi\x0aMax Danielsson\x0aJosh Goheen\x0aJohn Graham\x0aPhillip Isola\x0aTuro Lamminen\x0aTapio Liukkonen\x0aRyan Mapa\x0aBrendan Mauro\x0aGyrth McMulin\x0aMerlyn Morgan-Graham\x0aTuomas Narvainen\x0aJillian Ogle\x0aLukas Orsvarn\x0aConstance Paige\x0aWes Platt\x0aTim Pratt\x0aAnton Riehl\x0aDavid Rosen\x0aJeffrey Rosen\x0aAubrey Serr\x0aCarl Söyseth\x0aMark Stockton\x0aMikko Tarmia\x0aDavid Lyhed Danielsson",
                        );
                        ffi::im_gui_end_menu();
                    }
                    if ffi::im_gui_begin_menu(c_text(c"About...")) {
                        crate::gui::dimgui::format::text(crate::gui::controls::string(
                            ffi::get_platform(),
                        ));
                        crate::gui::dimgui::format::text(crate::gui::controls::string(
                            ffi::get_arch(),
                        ));
                        crate::gui::dimgui::format::text(crate::gui::controls::string(
                            ffi::get_build_version(),
                        ));
                        crate::gui::dimgui::format::text(crate::gui::controls::string(
                            ffi::get_build_timestamp(),
                        ));
                        ffi::im_gui_end_menu();
                    }
                    ffi::im_gui_end_menu();
                }
                if !scenegraph.is_null()
                    && !(*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null()
                {
                    let mut draw_menu: bool = false;
                    let _contexts: Ptr =
                        (*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).add(LEVEL_AS_CONTEXTS);
                    {
                        let range4: Ptr = (*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>())
                            .add(LEVEL_AS_CONTEXTS);
                        let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4 = begin4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<4280>(range4).first);
                        });
                        let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4 = end4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<4280>(range4).last);
                        });
                        'cycle_17: while view::cursor(begin4) != view::cursor(end4) {
                            {
                                let as_context: Ptr = view::cursor(begin4);
                                {
                                    if ffi::std_equal_2(
                                        as_context.add(HOOKED_AS_CONTEXT_CONTEXT_NAME),
                                        c_text(c"mod_level_hook"),
                                    ) {
                                        if ffi::as_context_has_function(
                                            *as_context.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>(),
                                            *as_context
                                                .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                                .add(MENU)
                                                .cast::<i32>(),
                                        ) {
                                            draw_menu = true;
                                            break 'cycle_17;
                                        }
                                    }
                                }
                            }
                            view::advance_cursor(begin4, 4280);
                        }
                    }
                    if draw_menu && ffi::im_gui_begin_menu(c_text(c"Mods")) {
                        let _contexts_2: Ptr = (*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>())
                            .add(LEVEL_AS_CONTEXTS);
                        {
                            let range5_3: Ptr = (*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>())
                                .add(LEVEL_AS_CONTEXTS);
                            let begin5_3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin5_3 = begin5_3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4280>(range5_3).first);
                            });
                            let end5_3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end5_3 = end5_3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4280>(range5_3).last);
                            });
                            while view::cursor(begin5_3) != view::cursor(end5_3) {
                                {
                                    let as_context_2: Ptr = view::cursor(begin5_3);
                                    {
                                        if ffi::std_equal_2(
                                            as_context_2.add(HOOKED_AS_CONTEXT_CONTEXT_NAME),
                                            c_text(c"mod_level_hook"),
                                        ) {
                                            ffi::as_context_call_script_function(
                                                *as_context_2
                                                    .add(HOOKED_AS_CONTEXT_CTX)
                                                    .cast::<Ptr>(),
                                                *as_context_2
                                                    .add(HOOKED_AS_CONTEXT_AS_FUNCS)
                                                    .add(MENU)
                                                    .cast::<i32>(),
                                            );
                                        }
                                    }
                                }
                                view::advance_cursor(begin5_3, 4280);
                            }
                        }
                        ffi::im_gui_end_menu();
                    }
                }
                ffi::im_gui_end_main_menu_bar();
            }
            if *ffi::global_show_load_item_search().cast::<bool>() {
                ffi::im_gui_open_popup(c_text(c"loaditemsearch"));
                *ffi::global_show_load_item_search().cast::<bool>() = false;
            }
            {
                let tmp_50 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_51 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_pos(
                    tmp_50.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            crate::gui::controls::display()[0] * 0.5f32,
                            19.0f32,
                        );
                    }),
                    IM_GUI_COND_ALWAYS as i32,
                    tmp_51.create(|dst| {
                        ffi::init_im_vec2(dst, 0.5f32, 0.0f32);
                    }),
                );
            }
            {
                let tmp_52 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_53 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_size_constraints_2(
                    tmp_52.create(|dst| {
                        ffi::init_im_vec2(dst, -1.0f32, -1.0f32);
                    }),
                    tmp_53.create(|dst| {
                        ffi::init_im_vec2(dst, -1.0f32, -1.0f32);
                    }),
                    crate::gui::dimgui::dimgui::resize_callback as *const () as Ptr,
                );
            }
            // This stupid counter has to be here, because otherwise the SetKeyboardFocusHere
            // call does nothing the first time the popup is opened if it isn't called
            // like 30 times
            static mut counter: i32 = 0i32;
            if ffi::im_gui_begin_popup(c_text(c"loaditemsearch")) {
                static mut available_numbers: i32 = 0i32;
                let mut pressed_number: i32 = 1i32.wrapping_neg();
                {
                    let mut i_7: i32 = SDLK_1 as i32;
                    'cycle_19: while i_7 < (SDLK_9 as i32) {
                        {
                            let _keyboard: Ptr = ffi::input_get_keyboard(ffi::input_instance());
                            if crate::gui::controls::with(|ui| ui.state.io.key_ctrl)
                                && ffi::im_gui_is_key_pressed(i_7)
                            {
                                pressed_number =
                                    (i_7.wrapping_sub(SDLK_1 as i32)).wrapping_add(1i32);
                                break 'cycle_19;
                            }
                        }
                        i_7 = i_7.wrapping_add(1i32);
                    }
                }
                if ffi::im_gui_is_key_pressed(ffi::im_gui_get_key_index(IM_GUI_KEY_ENTER as i32)) {
                    pressed_number = 1i32;
                }
                if pressed_number >= available_numbers {
                    pressed_number = 1i32.wrapping_neg();
                }
                if pressed_number == 1i32.wrapping_neg() {
                    crate::gui::dimgui::format::text("Press CTRL + number to spawn items");
                    if counter < 60i32 {
                        ffi::im_gui_set_keyboard_focus_here(0i32);
                    }
                    if ffi::im_gui_input_text(
                        c_text(c"Search for item"),
                        ffi::global_spawner_global_filter().add(IM_GUI_TEXT_FILTER_INPUT_BUF),
                        (256u64.wrapping_div(1u64) as i32) as u64,
                        IM_GUI_INPUT_TEXT_FLAGS_AUTO_SELECT_ALL as i32,
                    ) {
                        ffi::im_gui_text_filter_build(ffi::global_spawner_global_filter());
                    }
                }
                let mut item_clicked: bool = false;
                if pressed_number != 1i32.wrapping_neg() {
                    let mut items: i32 = 0i32;
                    {
                        let tab_iter_storage = std::pin::pin!(Storage::<8>::new(None));
                        let tab_iter = tab_iter_storage.create(|dst| {
                            ffi::map_begin_5(dst, ffi::global_spawner_tabs());
                        });
                        while {
                            let tmp_54 = std::pin::pin!(Storage::<8>::new(None));
                            !item_clicked
                                && ffi::std_different_10(
                                    tab_iter,
                                    tmp_54.create(|dst| {
                                        ffi::map_end_6(dst, ffi::global_spawner_tabs());
                                    }),
                                )
                        } {
                            {
                                let tab_3: Ptr =
                                    ffi::rb_tree_iterator_get_4(tab_iter).add(PAIR_SECOND_5);
                                {
                                    let range5_4: Ptr = tab_3;
                                    let begin5_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin5_4 = begin5_4_storage.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<128>(range5_4).first,
                                        );
                                    });
                                    let end5_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end5_4 = end5_4_storage.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<128>(range5_4).last,
                                        );
                                    });
                                    'cycle_21: while view::cursor(begin5_4) != view::cursor(end5_4)
                                    {
                                        {
                                            let item_iter_3: Ptr = view::cursor(begin5_4);
                                            {
                                                let item_display_name_2_storage =
                                                    std::pin::pin!(Storage::<32>::new(Some(
                                                        ffi::drop_basic_string,
                                                    )));
                                                let item_display_name_2 = {
                                                    let tmp_55 =
                                                        std::pin::pin!(Storage::<32>::new(Some(
                                                            ffi::drop_basic_string,
                                                        )));
                                                    item_display_name_2_storage.create(|dst| {
                                                        ffi::std_add_5(
                                                            dst,
                                                            tmp_55.create(|dst| {
                                                                ffi::std_add_4(
                                                                    dst,
                                                                    ffi::rb_tree_iterator_get_4(
                                                                        tab_iter,
                                                                    )
                                                                    .add(PAIR_FIRST_4),
                                                                    c_text(c" -> "),
                                                                );
                                                            }),
                                                            item_iter_3
                                                                .add(SPAWNER_ITEM_DISPLAY_NAME),
                                                        );
                                                    })
                                                };
                                                if ffi::im_gui_text_filter_pass_filter(
                                                    ffi::global_spawner_global_filter(),
                                                    view::characters(
                                                        item_iter_3
                                                            .add(SPAWNER_ITEM_MOD_SOURCE_TITLE),
                                                    )
                                                    .first,
                                                ) || ffi::im_gui_text_filter_pass_filter(
                                                    ffi::global_spawner_global_filter(),
                                                    view::characters(item_display_name_2).first,
                                                ) {
                                                    if ((pressed_number
                                                        == items.wrapping_add(1i32))
                                                        && ((*((*scenegraph
                                                            .add(SCENE_GRAPH_MAP_EDITOR)
                                                            .cast::<Ptr>())
                                                        .add(MAP_EDITOR_STATE))
                                                        .cast::<u32>()
                                                            as i32)
                                                            == (K_IDLE as i32)))
                                                        && (ffi::map_editor_load_entities_from_file(
                                                            *scenegraph
                                                                .add(SCENE_GRAPH_MAP_EDITOR)
                                                                .cast::<Ptr>(),
                                                            item_iter_3.add(SPAWNER_ITEM_PATH),
                                                        ) == 0i32)
                                                    {
                                                        ffi::level_push_spawner_item_recent(
                                                            *scenegraph
                                                                .add(SCENE_GRAPH_LEVEL)
                                                                .cast::<Ptr>(),
                                                            item_iter_3,
                                                        );
                                                        *((*scenegraph
                                                            .add(SCENE_GRAPH_MAP_EDITOR)
                                                            .cast::<Ptr>())
                                                        .add(MAP_EDITOR_ACTIVE_TOOL))
                                                        .cast::<u32>() = ADD_ONCE;
                                                        item_clicked = true;
                                                        break 'cycle_21;
                                                    }
                                                    items = items.wrapping_add(1i32);
                                                }
                                            }
                                        }
                                        view::advance_cursor(begin5_4, 128);
                                    }
                                }
                            }
                            ffi::rb_tree_iterator_next_5(tab_iter);
                        }
                    }
                } else {
                    let mut items_2: i32 = 0i32;
                    if ffi::im_gui_text_filter_is_active(ffi::global_spawner_global_filter()) {
                        {
                            let range5_5: Ptr = ffi::global_spawner_tabs();
                            let begin5_5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin5_5 = begin5_5_storage.create(|dst| {
                                ffi::map_begin_5(dst, range5_5);
                            });
                            let end5_5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end5_5 = end5_5_storage.create(|dst| {
                                ffi::map_end_6(dst, range5_5);
                            });
                            while ffi::std_different_10(begin5_5, end5_5) {
                                {
                                    let spawner_tab_3: Ptr = ffi::rb_tree_iterator_star_2(begin5_5);
                                    {
                                        let tab_4: Ptr = spawner_tab_3.add(PAIR_SECOND_5);
                                        {
                                            let range6_4: Ptr = tab_4;
                                            let begin6_4_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let begin6_4 = begin6_4_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<128>(range6_4).first,
                                                );
                                            });
                                            let end6_4_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let end6_4 = end6_4_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<128>(range6_4).last,
                                                );
                                            });
                                            while view::cursor(begin6_4) != view::cursor(end6_4) {
                                                {
                                                    let item_iter_4: Ptr = view::cursor(begin6_4);
                                                    {
                                                        let item_display_name_3_storage =
                                                            std::pin::pin!(Storage::<32>::new(
                                                                Some(ffi::drop_basic_string,)
                                                            ));
                                                        let item_display_name_3 = {
                                                            let tmp_56 =
                                                                std::pin::pin!(Storage::<32>::new(
                                                                    Some(ffi::drop_basic_string),
                                                                ));
                                                            item_display_name_3_storage.create(|dst|{
                                                                ffi::std_add_5(
                                                                    dst,
                                                                     tmp_56.create(|dst|{
                                                                        ffi::std_add_4(dst, spawner_tab_3.add(PAIR_FIRST_4), c_text(c" -> "));
                                                                    }),
                                                                     item_iter_4.add(SPAWNER_ITEM_DISPLAY_NAME)
                                                                );
                                                            })
                                                        };
                                                        if ffi::im_gui_text_filter_pass_filter(
                                                            ffi::global_spawner_global_filter(),
                                                            view::characters(item_iter_4.add(
                                                                SPAWNER_ITEM_MOD_SOURCE_TITLE,
                                                            ))
                                                            .first,
                                                        ) || ffi::im_gui_text_filter_pass_filter(
                                                            ffi::global_spawner_global_filter(),
                                                            view::characters(item_display_name_3)
                                                                .first,
                                                        ) {
                                                            if items_2 < 9i32 {
                                                                let buffer_5_storage = std::pin::pin!(
                                                                    Storage::<32>::new(None)
                                                                );
                                                                let buffer_5 =
                                                                    buffer_5_storage.zeroed();
                                                                ffi::sprintf(
                                                                    buffer_5,
                                                                    c_text(c"%i"),
                                                                    items_2.wrapping_add(1i32),
                                                                );
                                                                crate::gui::dimgui::format::text(
                                                                    crate::gui::controls::string(
                                                                        buffer_5,
                                                                    ),
                                                                );
                                                                ffi::im_gui_same_line(
                                                                    0.0f32, 16.0f32,
                                                                );
                                                                if ffi::add_spawner_item(
                                                                    item_iter_4,
                                                                    scenegraph,
                                                                ) {
                                                                    item_clicked = true;
                                                                }
                                                            } else {
                                                                if ffi::add_spawner_item(
                                                                    item_iter_4,
                                                                    scenegraph,
                                                                ) {
                                                                    item_clicked = true;
                                                                }
                                                            }
                                                            items_2 = items_2.wrapping_add(1i32);
                                                        }
                                                    }
                                                }
                                                view::advance_cursor(begin6_4, 128);
                                            }
                                        }
                                    }
                                }
                                ffi::rb_tree_iterator_next_5(begin5_5);
                            }
                        }
                    }
                    available_numbers = items_2.wrapping_add(1i32);
                }
                if item_clicked {
                    ffi::im_gui_close_current_popup();
                }
                ffi::im_gui_end_popup();
                counter = counter.wrapping_add(1i32);
            } else {
                counter = 0i32;
            }
            if !scenegraph.is_null() && *ffi::global_show_scenegraph().cast::<bool>() {
                {
                    let tmp_57 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_gui_set_next_window_size(
                        tmp_57.create(|dst| {
                            ffi::init_im_vec2(dst, 640.0f32, 480.0f32);
                        }),
                        IM_GUI_COND_FIRST_USE_EVER as i32,
                    );
                }
                ffi::im_gui_begin_2(c_text(c"Scenegraph"), ffi::global_show_scenegraph());
                if *ffi::global_select_scenegraph_level_params().cast::<bool>() {
                    ffi::im_gui_set_next_item_open(true);
                }
                if ffi::im_gui_tree_node_2(c_text(c"Level")) {
                    let input_text_buf_storage = std::pin::pin!(Storage::<2048>::new(None));
                    let input_text_buf = input_text_buf_storage.zeroed();
                    ffi::strscpy(
                        input_text_buf,
                        view::characters(
                            ((*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>())
                                .add(LEVEL_LOADING_SCREEN))
                            .add(LOADING_SCREEN_IMAGE),
                        )
                        .first,
                        2048i32 as u64,
                    );
                    static ONCE_LAST_CHECKED_SCREENSHOT_PATH: OnceValue<2048> =
                        OnceValue::new(None);
                    let last_checked_screenshot_path =
                        ONCE_LAST_CHECKED_SCREENSHOT_PATH.get(|_dst| {});
                    static mut last_checked_screenshot_path_color: i32 = 0i32;
                    if (ffi::strmtch(last_checked_screenshot_path, input_text_buf) as i32)
                        == (false as i32)
                    {
                        if ffi::file_exists_2(
                            input_text_buf,
                            (K_MOD_PATHS as i32) | (K_DATA_PATHS as i32),
                        ) {
                            last_checked_screenshot_path_color = 1i32;
                        } else {
                            last_checked_screenshot_path_color = 2i32;
                        }
                        ffi::strscpy(last_checked_screenshot_path, input_text_buf, 2048i32 as u64);
                    }
                    if last_checked_screenshot_path_color == 1i32 {
                        {
                            let tmp_58 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::im_gui_push_style_color(
                                IM_GUI_COL_TEXT as i32,
                                tmp_58.create(|dst| {
                                    ffi::init_im_vec4(dst, 0.1_f32, 0.9_f32, 0.1_f32, 1.0f32);
                                }),
                            );
                        }
                    } else {
                        {
                            let tmp_59 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::im_gui_push_style_color(
                                IM_GUI_COL_TEXT as i32,
                                tmp_59.create(|dst| {
                                    ffi::init_im_vec4(dst, 0.9_f32, 0.1_f32, 0.1_f32, 1.0f32);
                                }),
                            );
                        }
                    }
                    if ffi::im_gui_input_text_2(
                        c_text(c"Loading Screen Image"),
                        input_text_buf,
                        2048i32 as u64,
                    ) {
                        ffi::basic_string_assign(
                            ((*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>())
                                .add(LEVEL_LOADING_SCREEN))
                            .add(LOADING_SCREEN_IMAGE),
                            input_text_buf,
                        );
                    }
                    ffi::im_gui_pop_style_color();
                    let pos_storage = std::pin::pin!(Storage::<12>::new(None));
                    let pos = pos_storage.create(|dst| {
                        copy_bytes(
                            scenegraph
                                .add(SCENE_GRAPH_PRIMARY_LIGHT)
                                .add(SCENE_LIGHT_POS),
                            dst,
                            12,
                        );
                    });
                    if ffi::im_gui_drag_float3_3(
                        c_text(c"Sun Position"),
                        pos.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                        0.1_f32,
                        -1.0f32,
                        1.0f32,
                    ) {
                        {
                            let tmp_60 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::sky_editor_place_sun(
                                *((*scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>())
                                    .add(MAP_EDITOR_SKY_EDITOR))
                                .cast::<Ptr>(),
                                tmp_60.create(|dst| {
                                    ffi::normalize(dst, pos);
                                }),
                            );
                        }
                        *ffi::global_shadow_cache_dirty().cast::<bool>() = true;
                        *ffi::global_shadow_cache_dirty_sun_moved().cast::<bool>() = true;
                    }
                    let mut color: f32 =
                        *((*((*scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>())
                            .add(MAP_EDITOR_SKY_EDITOR))
                        .cast::<Ptr>())
                        .add(SKY_EDITOR_M_SUN_COLOR_ANGLE))
                        .cast::<f32>();
                    if ffi::im_gui_drag_float_2(
                        c_text(c"Sun Color"),
                        (&raw mut color).cast::<u8>(),
                        1.0f32,
                    ) {
                        *((*((*scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>())
                            .add(MAP_EDITOR_SKY_EDITOR))
                        .cast::<Ptr>())
                        .add(SKY_EDITOR_M_SUN_COLOR_ANGLE))
                        .cast::<f32>() = 0.0f32;
                        ffi::sky_editor_rotate_sun(
                            *((*scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>())
                                .add(MAP_EDITOR_SKY_EDITOR))
                            .cast::<Ptr>(),
                            color,
                        );
                    }
                    let mut sun_intensity: f32 =
                        *((*((*scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>())
                            .add(MAP_EDITOR_SKY_EDITOR))
                        .cast::<Ptr>())
                        .add(SKY_EDITOR_M_SUN_ANGULAR_RAD))
                        .cast::<f32>();
                    if ffi::im_gui_drag_float(
                        c_text(c"Sun Intensity"),
                        (&raw mut sun_intensity).cast::<u8>(),
                        0.001_f32,
                        0.0f32,
                        0.314_f32,
                    ) {
                        *((*((*scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>())
                            .add(MAP_EDITOR_SKY_EDITOR))
                        .cast::<Ptr>())
                        .add(SKY_EDITOR_M_SUN_ANGULAR_RAD))
                        .cast::<f32>() = sun_intensity;
                        ffi::sky_editor_scale_sun(
                            *((*scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>())
                                .add(MAP_EDITOR_SKY_EDITOR))
                            .cast::<Ptr>(),
                            1.0f32,
                        );
                    }
                    if *ffi::global_select_scenegraph_level_params().cast::<bool>() {
                        ffi::im_gui_set_scroll_here_y();
                        ffi::im_gui_set_next_item_open(true);
                        *ffi::global_select_scenegraph_level_params().cast::<bool>() = false;
                    }
                    if ffi::im_gui_checkbox(
                        c_text(c"Enable dynamic shadows for this level"),
                        ffi::global_g_level_shadows(),
                    ) {
                        ffi::graphics_set_simple_shadows(
                            ffi::graphics_instance(),
                            *ffi::global_g_simple_shadows().cast::<bool>(),
                        );
                        ffi::level_set_meta_data_dirty(
                            *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                        );
                    }
                    if *ffi::global_g_simple_shadows().cast::<bool>() {
                        crate::gui::dimgui::format::text(
                            "Note: disable \x22Simple shadows\x22 in the settings menu to see dynamic shadows",
                        );
                    }
                    ffi::im_gui_separator();
                    if ffi::im_gui_tree_node_2(c_text(c"Script Params")) {
                        let spm_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map_2)));
                        let spm = spm_storage.create(|dst| {
                            ffi::init_map(
                                dst,
                                ffi::script_params_get_parameter_map(ffi::level_script_params(
                                    *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                )),
                            );
                        });
                        {
                            let tmp_61 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let sp: Ptr = ffi::map_at(
                                spm,
                                tmp_61.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Sky Rotation"));
                                }),
                            );
                            ffi::script_param_set_float(
                                sp,
                                *((*scenegraph.add(SCENE_GRAPH_SKY).cast::<Ptr>())
                                    .add(SKY_SKY_ROTATION))
                                .cast::<f32>(),
                            );
                            {
                                let tmp_62 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::editor_set_display_slider(
                                    ffi::script_param_editor_2(sp),
                                    tmp_62.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"min:-360,max:360,step:1,text_mult:1"),
                                        );
                                    }),
                                );
                            }
                        }
                        {
                            let tmp_63 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let sp_2: Ptr = ffi::map_at(
                                spm,
                                tmp_63.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Level Boundaries"));
                                }),
                            );
                            {
                                let tmp_64 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::script_param_set_int(
                                    sp_2,
                                    ffi::script_params_as_get_int(
                                        ffi::level_script_params(
                                            *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                        ),
                                        tmp_64.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"Level Boundaries"),
                                            );
                                        }),
                                    ),
                                );
                            }
                            ffi::editor_set_checkbox(ffi::script_param_editor_2(sp_2));
                        }
                        {
                            let tmp_65 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let sp_3: Ptr = ffi::map_at(
                                spm,
                                tmp_65.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Shared Camera"));
                                }),
                            );
                            {
                                let tmp_66 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::script_param_set_int(
                                    sp_3,
                                    ffi::script_params_as_get_int(
                                        ffi::level_script_params(
                                            *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                        ),
                                        tmp_66.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"Shared Camera"));
                                        }),
                                    ),
                                );
                            }
                            ffi::editor_set_checkbox(ffi::script_param_editor_2(sp_3));
                        }
                        {
                            let tmp_67 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let sp_4: Ptr = ffi::map_at(
                                spm,
                                tmp_67.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"HDR White point"));
                                }),
                            );
                            ffi::script_param_set_float(
                                sp_4,
                                *ffi::graphics_instance()
                                    .add(GRAPHICS_HDR_WHITE_POINT)
                                    .cast::<f32>(),
                            );
                            {
                                let tmp_68 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::editor_set_display_slider(
                                    ffi::script_param_editor_2(sp_4),
                                    tmp_68.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"min:0,max:2,step:0.001,text_mult:100"),
                                        );
                                    }),
                                );
                            }
                        }
                        {
                            let tmp_69 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let sp_5: Ptr = ffi::map_at(
                                spm,
                                tmp_69.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"HDR Black point"));
                                }),
                            );
                            ffi::script_param_set_float(
                                sp_5,
                                *ffi::graphics_instance()
                                    .add(GRAPHICS_HDR_BLACK_POINT)
                                    .cast::<f32>(),
                            );
                            {
                                let tmp_70 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::editor_set_display_slider(
                                    ffi::script_param_editor_2(sp_5),
                                    tmp_70.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"min:0,max:2,step:0.001,text_mult:100"),
                                        );
                                    }),
                                );
                            }
                        }
                        {
                            let tmp_71 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let sp_6: Ptr = ffi::map_at(
                                spm,
                                tmp_71.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"HDR Bloom multiplier"));
                                }),
                            );
                            ffi::script_param_set_float(
                                sp_6,
                                *ffi::graphics_instance()
                                    .add(GRAPHICS_HDR_BLOOM_MULT)
                                    .cast::<f32>(),
                            );
                            {
                                let tmp_72 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::editor_set_display_slider(
                                    ffi::script_param_editor_2(sp_6),
                                    tmp_72.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"min:0,max:5,step:0.001,text_mult:100"),
                                        );
                                    }),
                                );
                            }
                        }
                        {
                            let tmp_73 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let sp_7: Ptr = ffi::map_at(
                                spm,
                                tmp_73.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Saturation"));
                                }),
                            );
                            {
                                let tmp_74 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::script_param_set_float(
                                    sp_7,
                                    ffi::script_params_as_get_float(
                                        ffi::level_script_params(
                                            *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                        ),
                                        tmp_74.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"Saturation"));
                                        }),
                                    ),
                                );
                            }
                            {
                                let tmp_75 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::editor_set_display_slider(
                                    ffi::script_param_editor_2(sp_7),
                                    tmp_75.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"min:0,max:2,step:0.001,text_mult:100"),
                                        );
                                    }),
                                );
                            }
                        }
                        {
                            let tmp_76 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let sp_8: Ptr = ffi::map_at(
                                spm,
                                tmp_76.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"Fog amount"));
                                }),
                            );
                            ffi::script_param_set_float(
                                sp_8,
                                *scenegraph.add(SCENE_GRAPH_FOG_AMOUNT).cast::<f32>(),
                            );
                            {
                                let tmp_77 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::editor_set_display_slider(
                                    ffi::script_param_editor_2(sp_8),
                                    tmp_77.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"min:0,max:5s,step:0.1,text_mult:10"),
                                        );
                                    }),
                                );
                            }
                        }
                        {
                            {
                                let tmp_78 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_79 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::script_params_as_add_string(
                                    ffi::level_script_params(
                                        *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                    ),
                                    tmp_78.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"Sky Tint"));
                                    }),
                                    tmp_79.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"255, 255, 255"));
                                    }),
                                );
                            }
                            {
                                let tmp_80 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_81 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::script_param_set_string(
                                    ffi::map_at(
                                        spm,
                                        tmp_80.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"Sky Tint"));
                                        }),
                                    ),
                                    ffi::script_params_get_string_val(
                                        ffi::level_script_params(
                                            *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                        ),
                                        tmp_81.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"Sky Tint"));
                                        }),
                                    ),
                                );
                            }
                            {
                                let tmp_82 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::editor_set_color_picker(ffi::script_param_editor_2(
                                    ffi::map_at(
                                        spm,
                                        tmp_82.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"Sky Tint"));
                                        }),
                                    ),
                                ));
                            }
                        }
                        {
                            {
                                let tmp_83 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::script_params_as_add_float(
                                    ffi::level_script_params(
                                        *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                    ),
                                    tmp_83.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"Sky Brightness"));
                                    }),
                                    1.0f32,
                                );
                            }
                            {
                                let tmp_84 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_85 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::script_param_set_float(
                                    ffi::map_at(
                                        spm,
                                        tmp_84.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"Sky Brightness"));
                                        }),
                                    ),
                                    ffi::script_params_as_get_float(
                                        ffi::level_script_params(
                                            *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                        ),
                                        tmp_85.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"Sky Brightness"));
                                        }),
                                    ),
                                );
                            }
                            {
                                let tmp_86 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_87 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::editor_set_display_slider(
                                    ffi::script_param_editor_2(ffi::map_at(
                                        spm,
                                        tmp_86.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"Sky Brightness"));
                                        }),
                                    )),
                                    tmp_87.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"min:0,max:5,step:0.01,text_mult:100"),
                                        );
                                    }),
                                );
                            }
                        }
                        ffi::script_params_set_parameter_map(
                            ffi::level_script_params(
                                *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                            ),
                            spm,
                        );
                        if ffi::draw_script_params_editor(ffi::level_script_params(
                            *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                        )) {
                            ffi::scene_graph_apply_script_params(
                                scenegraph,
                                ffi::script_params_get_parameter_map(ffi::level_script_params(
                                    *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                )),
                            );
                            ffi::map_editor_queue_save_history_state(
                                *scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
                            );
                        }
                        ffi::im_gui_tree_pop();
                    }
                    ffi::im_gui_tree_pop();
                }
                ffi::im_gui_separator();
                if *ffi::global_select_scenegraph_search().cast::<bool>() {
                    ffi::im_gui_set_keyboard_focus_here_2();
                    *ffi::global_select_scenegraph_search().cast::<bool>() = false;
                }
                if ffi::im_gui_input_text(
                    c_text(c""),
                    ffi::global_scenegraph_filter().add(IM_GUI_TEXT_FILTER_INPUT_BUF),
                    (256u64.wrapping_div(1u64) as i32) as u64,
                    IM_GUI_INPUT_TEXT_FLAGS_AUTO_SELECT_ALL as i32,
                ) {
                    ffi::im_gui_text_filter_build(ffi::global_scenegraph_filter());
                    *ffi::global_select_start_index().cast::<i32>() = 1i32.wrapping_neg();
                }
                ffi::im_gui_checkbox(c_text(c"Flat"), ffi::global_show_flat_scenegraph());
                ffi::im_gui_checkbox(
                    c_text(c"Search children"),
                    ffi::global_search_children_scenegraph(),
                );
                ffi::im_gui_checkbox(
                    c_text(c"Named Only"),
                    ffi::global_show_named_only_scenegraph(),
                );
                if *ffi::global_show_flat_scenegraph().cast::<bool>() {
                    {
                        let range4_2: Ptr = scenegraph.add(SCENE_GRAPH_OBJECTS);
                        let begin4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4_2 = begin4_2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range4_2).first);
                        });
                        let end4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4_2 = end4_2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range4_2).last);
                        });
                        while view::cursor(begin4_2) != view::cursor(end4_2) {
                            'body_24: {
                                let obj_5: Ptr = *view::cursor(begin4_2).cast::<Ptr>();
                                {
                                    let k_buf_size_3: i32 = 512i32;
                                    let buf_5_storage = std::pin::pin!(Storage::<512>::new(None));
                                    let buf_5 = buf_5_storage.zeroed();
                                    if {
                                        let tmp_88 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        (((*ffi::global_show_named_only_scenegraph().cast::<bool>()
                                            as i32)
                                            == (false as i32))
                                            || ((view::characters(tmp_88.create(|dst| {
                                                ffi::object_get_name(dst, obj_5);
                                            }))
                                            .is_empty()
                                                as i32)
                                                == (false as i32)))
                                            && *obj_5.add(OBJECT_SELECTABLE).cast::<bool>()
                                    } {
                                        ffi::object_get_display_name(obj_5, buf_5, k_buf_size_3);
                                        if ffi::im_gui_text_filter_is_active(
                                            ffi::global_scenegraph_filter(),
                                        ) && !(ffi::im_gui_text_filter_pass_filter(
                                            ffi::global_scenegraph_filter(),
                                            buf_5,
                                        )) {
                                            let mut pass: bool = false;
                                            if *ffi::global_search_children_scenegraph()
                                                .cast::<bool>()
                                            {
                                                if ffi::object_is_group_derived(obj_5) {
                                                    let child_buf_storage =
                                                        std::pin::pin!(Storage::<512>::new(None));
                                                    let child_buf = child_buf_storage.zeroed();
                                                    let group: Ptr = obj_5;
                                                    {
                                                        let range9: Ptr = group.add(GROUP_CHILDREN);
                                                        let begin9_storage =
                                                            std::pin::pin!(Storage::<8>::new(None));
                                                        let begin9 = begin9_storage.create(|dst| {
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<48>(range9).first,
                                                            );
                                                        });
                                                        let end9_storage =
                                                            std::pin::pin!(Storage::<8>::new(None));
                                                        let end9 = end9_storage.create(|dst| {
                                                            view::set_pointer(
                                                                dst,
                                                                view::elements::<48>(range9).last,
                                                            );
                                                        });
                                                        'cycle_25: while view::cursor(begin9)
                                                            != view::cursor(end9)
                                                        {
                                                            {
                                                                let i_8: Ptr = view::cursor(begin9);
                                                                {
                                                                    ffi::object_get_display_name(
                                                                        *i_8.add(CHILD_DIRECT_PTR)
                                                                            .cast::<Ptr>(),
                                                                        child_buf,
                                                                        k_buf_size_3,
                                                                    );
                                                                    if ffi::im_gui_text_filter_pass_filter(ffi::global_scenegraph_filter(), child_buf) {pass = true;break 'cycle_25;}
                                                                }
                                                            }
                                                            view::advance_cursor(begin9, 48);
                                                        }
                                                    }
                                                }
                                            }
                                            if !pass {
                                                break 'body_24;
                                            }
                                        }
                                        let mut node_flags: i32 =
                                            (IM_GUI_TREE_NODE_FLAGS_OPEN_ON_ARROW as i32)
                                                | (IM_GUI_TREE_NODE_FLAGS_OPEN_ON_DOUBLE_CLICK
                                                    as i32);
                                        if ffi::object_selected(obj_5) != 0u32 {
                                            node_flags = node_flags
                                                | (IM_GUI_TREE_NODE_FLAGS_SELECTED as i32);
                                        }
                                        ffi::im_gui_push_id(ffi::object_get_id(obj_5));
                                        let color_2_storage =
                                            std::pin::pin!(Storage::<16>::new(None));
                                        let color_2 = color_2_storage.create(|dst| {
                                            ffi::get_obj_color(obj_5).store(dst);
                                        });
                                        {
                                            let tmp_89 = std::pin::pin!(Storage::<16>::new(None));
                                            ffi::im_gui_push_style_color(
                                                IM_GUI_COL_TEXT as i32,
                                                tmp_89.create(|dst| {
                                                    ffi::init_im_vec4(
                                                        dst,
                                                        *(color_2.wrapping_offset(
                                                            (0i32 as isize).wrapping_mul(4),
                                                        ))
                                                        .cast::<f32>(),
                                                        *(color_2.wrapping_offset(
                                                            (1i32 as isize).wrapping_mul(4),
                                                        ))
                                                        .cast::<f32>(),
                                                        *(color_2.wrapping_offset(
                                                            (2i32 as isize).wrapping_mul(4),
                                                        ))
                                                        .cast::<f32>(),
                                                        *(color_2.wrapping_offset(
                                                            (3i32 as isize).wrapping_mul(4),
                                                        ))
                                                        .cast::<f32>(),
                                                    );
                                                }),
                                            );
                                        }
                                        let node_open: bool =
                                            crate::gui::dimgui::format::tree_flags(
                                                c_text(c""),
                                                node_flags,
                                                crate::gui::controls::string(buf_5),
                                            );
                                        ffi::im_gui_pop_style_color_2(1i32);
                                        ffi::im_gui_pop_id();
                                        if ffi::im_gui_is_item_clicked() {
                                            ffi::object_select(
                                                obj_5,
                                                !(ffi::object_selected(obj_5) != 0u32),
                                            );
                                        }
                                        if node_open {
                                            ffi::draw_object_info(obj_5, false);
                                            ffi::im_gui_tree_pop();
                                        }
                                    }
                                }
                            }
                            view::advance_cursor(begin4_2, 8);
                        }
                    }
                } else {
                    ffi::draw_tree_scenegraph_for(scenegraph, gui, NULL);
                }
                ffi::im_gui_end();
            }
            if !scenegraph.is_null() && *ffi::global_show_selected().cast::<bool>() {
                {
                    let tmp_90 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_gui_set_next_window_size(
                        tmp_90.create(|dst| {
                            ffi::init_im_vec2(dst, 640.0f32, 480.0f32);
                        }),
                        IM_GUI_COND_FIRST_USE_EVER as i32,
                    );
                }
                ffi::im_gui_begin_2(c_text(c"Selected"), ffi::global_show_selected());
                let selected_3_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
                let selected_3 = selected_3_storage.create(|dst| {
                    ffi::init_vector_5(dst);
                });
                ffi::scene_graph_return_selected(scenegraph, selected_3);
                {
                    let tmp_91 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::im_gui_push_style_color(
                        IM_GUI_COL_TEXT as i32,
                        tmp_91.create(|dst| {
                            ffi::init_im_vec4(dst, 1.0f32, 1.0f32, 1.0f32, 0.5f32);
                        }),
                    );
                }
                crate::gui::dimgui::format::text({
                    let count = view::elements::<8>(selected_3).len();
                    format!(
                        "{count} object{} selected",
                        if count == 1 { "" } else { "s" }
                    )
                });
                ffi::im_gui_pop_style_color_2(1i32);
                {
                    let mut i_9: u64 = 0i32 as u64;
                    let len_2: u64 = view::elements::<8>(selected_3).len();
                    while i_9 < len_2 {
                        {
                            let k_buf_size_4: i32 = 512i32;
                            let buf_6_storage = std::pin::pin!(Storage::<512>::new(None));
                            let buf_6 = buf_6_storage.zeroed();
                            let obj_6: Ptr =
                                *(view::elements::<8>(selected_3).get(i_9)).cast::<Ptr>();
                            ffi::object_get_display_name(obj_6, buf_6, k_buf_size_4);
                            if len_2 > (1i32 as u64) {
                                ffi::im_gui_push_id(ffi::object_get_id(obj_6));
                                let color_3_storage = std::pin::pin!(Storage::<16>::new(None));
                                let color_3 = color_3_storage.create(|dst| {
                                    ffi::get_obj_color(obj_6).store(dst);
                                });
                                {
                                    let tmp_92 = std::pin::pin!(Storage::<16>::new(None));
                                    ffi::im_gui_push_style_color(
                                        IM_GUI_COL_TEXT as i32,
                                        tmp_92.create(|dst| {
                                            ffi::init_im_vec4(
                                                dst,
                                                *(color_3.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>(),
                                                *(color_3.wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>(),
                                                *(color_3.wrapping_offset(
                                                    (2i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>(),
                                                *(color_3.wrapping_offset(
                                                    (3i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>(),
                                            );
                                        }),
                                    );
                                }
                                let node_open_2: bool = crate::gui::dimgui::format::tree(
                                    c_text(c""),
                                    crate::gui::controls::string(buf_6),
                                );
                                ffi::im_gui_pop_style_color_2(1i32);
                                ffi::im_gui_same_line_2();
                                ffi::im_gui_small_button(c_text(c"copy"));
                                if ffi::im_gui_begin_popup_context_item(
                                    c_text(c"copy object info"),
                                    0i32,
                                ) {
                                    crate::gui::dimgui::format::text("Copy to clipboard");
                                    ffi::im_gui_separator();
                                    if ffi::im_gui_button(c_text(c"copy object id")) {
                                        let copy_buf_storage =
                                            std::pin::pin!(Storage::<512>::new(None));
                                        let copy_buf = copy_buf_storage.zeroed();
                                        ffi::format_string_4(
                                            copy_buf,
                                            k_buf_size_4,
                                            c_text(c"%i"),
                                            ffi::object_get_id(obj_6),
                                        );
                                        ffi::im_gui_set_clipboard_text(copy_buf);
                                        ffi::im_gui_close_current_popup();
                                    }
                                    if ffi::im_gui_button(c_text(c"copy object path")) {
                                        let copy_buf_2_storage =
                                            std::pin::pin!(Storage::<512>::new(None));
                                        let copy_buf_2 = copy_buf_2_storage.zeroed();
                                        ffi::format_string(
                                            copy_buf_2,
                                            k_buf_size_4,
                                            c_text(c"%s"),
                                            view::characters(obj_6.add(OBJECT_OBJ_FILE)).first,
                                        );
                                        ffi::im_gui_set_clipboard_text(copy_buf_2);
                                        ffi::im_gui_close_current_popup();
                                    }
                                    if ffi::im_gui_button(c_text(c"copy all")) {
                                        ffi::im_gui_set_clipboard_text(buf_6);
                                        ffi::im_gui_close_current_popup();
                                    }
                                    ffi::im_gui_end_popup();
                                }
                                ffi::im_gui_pop_id();
                                if node_open_2 {
                                    ffi::draw_object_info_flat(obj_6);
                                    ffi::im_gui_tree_pop();
                                }
                            } else {
                                let color_4_storage = std::pin::pin!(Storage::<16>::new(None));
                                let color_4 = color_4_storage.create(|dst| {
                                    ffi::get_obj_color(obj_6).store(dst);
                                });
                                {
                                    let tmp_93 = std::pin::pin!(Storage::<16>::new(None));
                                    ffi::im_gui_push_style_color(
                                        IM_GUI_COL_TEXT as i32,
                                        tmp_93.create(|dst| {
                                            ffi::init_im_vec4(
                                                dst,
                                                *(color_4.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>(),
                                                *(color_4.wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>(),
                                                *(color_4.wrapping_offset(
                                                    (2i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>(),
                                                *(color_4.wrapping_offset(
                                                    (3i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>(),
                                            );
                                        }),
                                    );
                                }
                                crate::gui::dimgui::format::text(crate::gui::controls::string(
                                    buf_6,
                                ));
                                ffi::im_gui_pop_style_color_2(1i32);
                                ffi::im_gui_same_line_2();
                                ffi::im_gui_small_button(c_text(c"copy"));
                                if ffi::im_gui_begin_popup_context_item(
                                    c_text(c"copy object info"),
                                    0i32,
                                ) {
                                    crate::gui::dimgui::format::text("Copy to clipboard");
                                    ffi::im_gui_separator();
                                    if ffi::im_gui_button(c_text(c"copy object id")) {
                                        let copy_buf_3_storage =
                                            std::pin::pin!(Storage::<512>::new(None));
                                        let copy_buf_3 = copy_buf_3_storage.zeroed();
                                        ffi::format_string_4(
                                            copy_buf_3,
                                            k_buf_size_4,
                                            c_text(c"%i"),
                                            ffi::object_get_id(obj_6),
                                        );
                                        ffi::im_gui_set_clipboard_text(copy_buf_3);
                                        ffi::im_gui_close_current_popup();
                                    }
                                    if ffi::im_gui_button(c_text(c"copy object path")) {
                                        let copy_buf_4_storage =
                                            std::pin::pin!(Storage::<512>::new(None));
                                        let copy_buf_4 = copy_buf_4_storage.zeroed();
                                        ffi::format_string(
                                            copy_buf_4,
                                            k_buf_size_4,
                                            c_text(c"%s"),
                                            view::characters(obj_6.add(OBJECT_OBJ_FILE)).first,
                                        );
                                        ffi::im_gui_set_clipboard_text(copy_buf_4);
                                        ffi::im_gui_close_current_popup();
                                    }
                                    if ffi::im_gui_button(c_text(c"copy all")) {
                                        ffi::im_gui_set_clipboard_text(buf_6);
                                        ffi::im_gui_close_current_popup();
                                    }
                                    ffi::im_gui_end_popup();
                                }
                                ffi::draw_object_info_flat(obj_6);
                            }
                        }
                        i_9 = i_9.wrapping_add(1u64);
                    }
                }
                *ffi::global_select_object_script_params().cast::<bool>() = false;
                ffi::im_gui_end();
            }
            if !scenegraph.is_null() && *ffi::global_show_paintbrush().cast::<bool>() {
                ffi::im_gui_begin(
                    c_text(c"Collision"),
                    ffi::global_show_paintbrush(),
                    IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE as i32,
                );
                static mut paint_type: i32 = 0i32;
                ffi::im_gui_radio_button(
                    c_text(c"Per-object"),
                    (&raw mut paint_type).cast::<u8>(),
                    0i32,
                );
                ffi::im_gui_same_line_2();
                ffi::im_gui_radio_button(
                    c_text(c"Per-triangle"),
                    (&raw mut paint_type).cast::<u8>(),
                    1i32,
                );
                static mut spread: i32 = 1i32;
                static ONCE_SPREAD_THRESHOLD: OnceValue<4> = OnceValue::new(None);
                let spread_threshold = ONCE_SPREAD_THRESHOLD.get(|dst| {
                    *dst.cast::<f32>() = 0.0f64 as f32;
                });
                if paint_type == 1i32 {
                    ffi::im_gui_radio_button(
                        c_text(c"Don't spread"),
                        (&raw mut spread).cast::<u8>(),
                        0i32,
                    );
                    ffi::im_gui_radio_button(
                        c_text(c"Spread across flat surfaces"),
                        (&raw mut spread).cast::<u8>(),
                        1i32,
                    );
                    ffi::im_gui_radio_button(
                        c_text(c"Spread across similar normals"),
                        (&raw mut spread).cast::<u8>(),
                        2i32,
                    );
                    if spread == 2i32 {
                        ffi::im_gui_drag_float(
                            c_text(c"Range"),
                            spread_threshold,
                            0.01_f32,
                            -1.0f32,
                            1.0f32,
                        );
                    }
                }
                if ffi::im_gui_button(c_text(c"Save")) {
                    ffi::save_collision_normals(scenegraph);
                }
                ffi::im_gui_same_line_2();
                if ffi::im_gui_button(c_text(c"Load")) {
                    ffi::load_collision_normals(scenegraph);
                }
                ffi::im_gui_separator();
                static mut paintbrush_type: i32 = 0i32;
                crate::gui::dimgui::format::text("Floor:");
                ffi::im_gui_radio_button(
                    c_text(c"Walkable"),
                    (&raw mut paintbrush_type).cast::<u8>(),
                    1i32,
                );
                ffi::im_gui_same_line_2();
                ffi::im_gui_radio_button(
                    c_text(c"Balance"),
                    (&raw mut paintbrush_type).cast::<u8>(),
                    2i32,
                );
                ffi::im_gui_same_line_2();
                ffi::im_gui_radio_button(
                    c_text(c"Slide"),
                    (&raw mut paintbrush_type).cast::<u8>(),
                    3i32,
                );
                crate::gui::dimgui::format::text("Wall:");
                ffi::im_gui_radio_button(
                    c_text(c"Wallrun"),
                    (&raw mut paintbrush_type).cast::<u8>(),
                    4i32,
                );
                ffi::im_gui_same_line_2();
                ffi::im_gui_radio_button(
                    c_text(c"No wallrun"),
                    (&raw mut paintbrush_type).cast::<u8>(),
                    5i32,
                );
                ffi::im_gui_same_line_2();
                ffi::im_gui_radio_button(
                    c_text(c"Ledge"),
                    (&raw mut paintbrush_type).cast::<u8>(),
                    6i32,
                );
                ffi::im_gui_same_line_2();
                ffi::im_gui_radio_button(
                    c_text(c"Ragdoll"),
                    (&raw mut paintbrush_type).cast::<u8>(),
                    10i32,
                );
                ffi::im_gui_same_line_2();
                ffi::im_gui_radio_button(
                    c_text(c"Ragdoll-death"),
                    (&raw mut paintbrush_type).cast::<u8>(),
                    11i32,
                );
                crate::gui::dimgui::format::text("Ceiling:");
                ffi::im_gui_radio_button(
                    c_text(c"Ceiling"),
                    (&raw mut paintbrush_type).cast::<u8>(),
                    7i32,
                );
                crate::gui::dimgui::format::text("Unlabeled:");
                ffi::im_gui_radio_button(
                    c_text(c"Clear"),
                    (&raw mut paintbrush_type).cast::<u8>(),
                    8i32,
                );
                ffi::im_gui_same_line_2();
                ffi::im_gui_radio_button(
                    c_text(c"No climb"),
                    (&raw mut paintbrush_type).cast::<u8>(),
                    9i32,
                );
                if paintbrush_type == 9i32 {
                    if ffi::im_gui_button(c_text(c"Apply 'no climb' to all unlabeled surfaces")) {
                        {
                            let range5_6: Ptr = scenegraph.add(SCENE_GRAPH_COLLIDE_OBJECTS);
                            let begin5_6_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin5_6 = begin5_6_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range5_6).first);
                            });
                            let end5_6_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end5_6 = end5_6_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range5_6).last);
                            });
                            while view::cursor(begin5_6) != view::cursor(end5_6) {
                                {
                                    let obj_7: Ptr = *view::cursor(begin5_6).cast::<Ptr>();
                                    {
                                        if (ffi::object_get_type(obj_7) as i32)
                                            == (ENV_OBJECT as i32)
                                        {
                                            let eo: Ptr = obj_7;
                                            {
                                                let range7_2: Ptr =
                                                    eo.add(ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM);
                                                let begin7_2_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin7_2 = begin7_2_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<16>(range7_2).first,
                                                    );
                                                });
                                                let end7_2_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end7_2 = end7_2_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<16>(range7_2).last,
                                                    );
                                                });
                                                while view::cursor(begin7_2) != view::cursor(end7_2)
                                                {
                                                    {
                                                        let i_10: Ptr = view::cursor(begin7_2);
                                                        {
                                                            if {
                                                                let tmp_94 = std::pin::pin!(
                                                                    Storage::<16>::new(None)
                                                                );
                                                                view::Components::<4>::load(i_10).0 == view::Components::<4>::load(
                                                                    tmp_94.create(|dst|{(view::Components::<4>::splat(0.0f32)).store(dst);})
                                                                ).0
                                                            } {
                                                                {
                                                                    let tmp_95 = std::pin::pin!(
                                                                        Storage::<16>::new(None)
                                                                    );
                                                                    view::Components::<4>::load(
                                                                        tmp_95.create(|dst| {
                                                                            (view::Components::<4>(
                                                                                [
                                                                                    0.0f32, 9.5f32,
                                                                                    0.0f32, 1.0f32,
                                                                                ],
                                                                            ))
                                                                            .store(dst);
                                                                        }),
                                                                    )
                                                                    .store(i_10);
                                                                }
                                                            }
                                                        }
                                                    }
                                                    view::advance_cursor(begin7_2, 16);
                                                }
                                            }
                                            *eo.add(ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY)
                                                .cast::<bool>() = true;
                                        }
                                    }
                                }
                                view::advance_cursor(begin5_6, 8);
                            }
                        }
                    }
                }
                let k_enable_brush_size: bool = false;
                static mut brush_size: f32 = 10.0f32;
                if k_enable_brush_size {
                    ffi::im_gui_drag_float_3(c_text(c"Size"), (&raw mut brush_size).cast::<u8>());
                    if brush_size < 1.0f32 {
                        brush_size = 1.0f32;
                    }
                    let cam: Ptr = ffi::active_cameras_get();
                    let cam_facing_storage = std::pin::pin!(Storage::<12>::new(None));
                    let cam_facing = cam_facing_storage.create(|dst| {
                        copy_bytes(ffi::camera_get_facing(cam), dst, 12);
                    });
                    let cam_up_storage = std::pin::pin!(Storage::<12>::new(None));
                    let cam_up = cam_up_storage.create(|dst| {
                        copy_bytes(ffi::camera_get_up_vector(cam), dst, 12);
                    });
                    let cam_right_storage = std::pin::pin!(Storage::<12>::new(None));
                    let cam_right = cam_right_storage.create(|dst| {
                        view::Components::<3>::load(cam_facing)
                            .cross(view::Components::<3>::load(cam_up))
                            .store(dst);
                    });
                    let old_scale_storage = std::pin::pin!(Storage::<64>::new(None));
                    let old_scale = old_scale_storage.create(|dst| {
                        ffi::init_mat4(dst);
                    });
                    ffi::mat4_set_uniform_scale(old_scale, brush_size);
                    let circle_transform_storage = std::pin::pin!(Storage::<64>::new(None));
                    let circle_transform = circle_transform_storage.create(|dst| {
                        ffi::init_mat4(dst);
                    });
                    ffi::mat4_set_column(circle_transform, 0i32, cam_right);
                    ffi::mat4_set_column(circle_transform, 1i32, cam_up);
                    ffi::mat4_set_column(circle_transform, 2i32, cam_facing);
                    {
                        let tmp_96 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_97 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_98 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_99 = std::pin::pin!(Storage::<12>::new(None));
                        ffi::mat4_set_translation_part(
                            circle_transform,
                            tmp_99.create(|dst| {
                                view::Components::<3>::load(tmp_96.create(|dst| {
                                    ffi::camera_get_pos(cam).store(dst);
                                }))
                                .add(view::Components::<3>::load(tmp_98.create(|dst| {
                                    ffi::star(
                                        dst,
                                        tmp_97.create(|dst| {
                                            ffi::normalize(dst, ffi::camera_get_mouse_ray(cam));
                                        }),
                                        100.0f32,
                                    );
                                })))
                                .store(dst);
                            }),
                        );
                    }
                    {
                        let tmp_100 = std::pin::pin!(Storage::<64>::new(None));
                        let tmp_101 = std::pin::pin!(Storage::<16>::new(None));
                        let tmp_102 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::debug_draw_add_circle(
                            ffi::debug_draw_instance(),
                            tmp_100.create(|dst| {
                                ffi::mat4_star_2(dst, circle_transform, old_scale);
                            }),
                            tmp_101.create(|dst| {
                                (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 0.5f32]))
                                    .store(dst);
                            }),
                            DELETE_ON_DRAW,
                            tmp_102.put(DD_XRAY),
                        );
                    }
                }
                ffi::im_gui_end();
                let _p3519 = crate::graphics::frame_timers::zone(c"Normal override paint");
                let mouseray_collision_selected_storage = std::pin::pin!(Storage::<48>::new(None));
                let mouseray_collision_selected =
                    mouseray_collision_selected_storage.create(|dst| {
                        ffi::init_collision(dst);
                    });
                let actually_painting: bool = ffi::keyboard_is_scancode_down(
                    ffi::input_get_keyboard(ffi::input_instance()),
                    SDL_SCANCODE_B,
                    KIMF_LEVEL_EDITOR_GENERAL,
                );
                let actually_edge_painting: bool = ffi::keyboard_is_scancode_down(
                    ffi::input_get_keyboard(ffi::input_instance()),
                    SDL_SCANCODE_V,
                    KIMF_LEVEL_EDITOR_GENERAL,
                );
                let cb_storage = std::pin::pin!(Storage::<72>::new(Some(
                    ffi::drop_simple_ray_tri_result_callback
                )));
                let cb = cb_storage.create(|dst| {
                    ffi::init_simple_ray_tri_result_callback(dst);
                });
                let mut num_samples: i32 = 1i32;
                if (paint_type == 1i32) && k_enable_brush_size {
                    num_samples = 20i32;
                }
                {
                    let mut i_11: i32 = 0i32;
                    while i_11 < num_samples {
                        {
                            let mut rand_amount: f32 = 0.0f32;
                            if (paint_type == 1i32) && k_enable_brush_size {
                                rand_amount = brush_size * 0.01_f32;
                            }
                            let jitter_storage = std::pin::pin!(Storage::<12>::new(None));
                            let jitter = jitter_storage.create(|dst| {
                                (view::Components::<3>([
                                    ffi::ranged_random_float(-rand_amount, rand_amount),
                                    ffi::ranged_random_float(-rand_amount, rand_amount),
                                    ffi::ranged_random_float(-rand_amount, rand_amount),
                                ]))
                                .store(dst);
                            });
                            let dir_storage = std::pin::pin!(Storage::<12>::new(None));
                            let dir = dir_storage.create(|dst| {
                                copy_bytes(
                                    ffi::camera_get_mouse_ray(ffi::active_cameras_get()),
                                    dst,
                                    12,
                                );
                            });
                            *cb.add(RAY_RESULT_CALLBACK_M_COLLISION_OBJECT).cast::<Ptr>() = NULL;
                            let mut dist: f32 = 10.0f32;
                            while (*cb.add(RAY_RESULT_CALLBACK_M_COLLISION_OBJECT).cast::<Ptr>())
                                .is_null()
                                && (dist < 1000.0f32)
                            {
                                {
                                    let tmp_103 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_104 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_105 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_106 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_107 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_108 = std::pin::pin!(Storage::<12>::new(None));
                                    ffi::bullet_world_check_ray_tri_collision_info(
                                        *scenegraph.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>(),
                                        tmp_103.create(|dst| {
                                            ffi::camera_get_pos(ffi::active_cameras_get())
                                                .store(dst);
                                        }),
                                        tmp_108.create(|dst| {
                                            view::Components::<3>::load(tmp_104.create(|dst| {
                                                ffi::camera_get_pos(ffi::active_cameras_get())
                                                    .store(dst);
                                            }))
                                            .add(view::Components::<3>::load(tmp_107.create(
                                                |dst| {
                                                    ffi::star(
                                                        dst,
                                                        tmp_106.create(|dst| {
                                                            ffi::normalize(
                                                                dst,
                                                                tmp_105.create(|dst| {
                                                                    view::Components::<3>::load(
                                                                        dir,
                                                                    )
                                                                    .add(
                                                                        view::Components::<3>::load(
                                                                            jitter,
                                                                        ),
                                                                    )
                                                                    .store(dst);
                                                                }),
                                                            );
                                                        }),
                                                        dist,
                                                    );
                                                },
                                            )))
                                            .store(dst);
                                        }),
                                        cb,
                                        true,
                                    );
                                }
                                dist = dist * 2.0f32;
                            }
                            if ffi::ray_result_callback_has_hit(cb)
                                && !(*cb
                                    .add(SIMPLE_RAY_TRI_RESULT_CALLBACK_M_OBJECT)
                                    .cast::<Ptr>())
                                .is_null()
                            {
                                *mouseray_collision_selected
                                    .add(COLLISION_HIT_WHAT)
                                    .cast::<Ptr>() = *((*cb
                                    .add(SIMPLE_RAY_TRI_RESULT_CALLBACK_M_OBJECT)
                                    .cast::<Ptr>())
                                .add(BULLET_OBJECT_OWNER_OBJECT))
                                .cast::<Ptr>();
                                view::Components::<3>::load(
                                    cb.add(SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_POS),
                                )
                                .store(mouseray_collision_selected.add(COLLISION_HIT_WHERE));
                                *mouseray_collision_selected
                                    .add(COLLISION_HIT_HOW)
                                    .cast::<i32>() =
                                    *cb.add(SIMPLE_RAY_TRI_RESULT_CALLBACK_M_TRI).cast::<i32>();
                            } else {
                                *mouseray_collision_selected
                                    .add(COLLISION_HIT_WHAT)
                                    .cast::<Ptr>() = NULL;
                            }
                            if !(*mouseray_collision_selected
                                .add(COLLISION_HIT_WHAT)
                                .cast::<Ptr>())
                            .is_null()
                            {
                                if (ffi::object_get_type(
                                    *mouseray_collision_selected
                                        .add(COLLISION_HIT_WHAT)
                                        .cast::<Ptr>(),
                                ) as i32)
                                    == (ENV_OBJECT as i32)
                                {
                                    let eo_2: Ptr = *mouseray_collision_selected
                                        .add(COLLISION_HIT_WHAT)
                                        .cast::<Ptr>();
                                    let norm_storage = std::pin::pin!(Storage::<16>::new(None));
                                    let norm = norm_storage.create(|dst| {
                                        (view::Components::<4>([0.0, 0.0, 0.0, 1.0])).store(dst);
                                    });
                                    if paintbrush_type != 8i32 {
                                        {
                                            let tmp_109 = std::pin::pin!(Storage::<16>::new(None));
                                            view::Components::<4>::load(tmp_109.create(|dst| {
                                                (view::Components::<4>([
                                                    (0i32 as f32),
                                                    ((paintbrush_type as f32) + 0.5f32),
                                                    (0i32 as f32),
                                                    1.0f32,
                                                ]))
                                                .store(dst);
                                            }))
                                            .store(norm);
                                        }
                                    } else {
                                        {
                                            let tmp_110 = std::pin::pin!(Storage::<16>::new(None));
                                            view::Components::<4>::load(tmp_110.create(|dst| {
                                                (view::Components::<4>::splat(0.0f32)).store(dst);
                                            }))
                                            .store(norm);
                                        }
                                    }
                                    if paint_type == 0i32 {
                                        if actually_painting {
                                            {
                                                let range8_2: Ptr =
                                                    eo_2.add(ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM);
                                                let begin8_2_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin8_2 = begin8_2_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<16>(range8_2).first,
                                                    );
                                                });
                                                let end8_2_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end8_2 = end8_2_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<16>(range8_2).last,
                                                    );
                                                });
                                                while view::cursor(begin8_2) != view::cursor(end8_2)
                                                {
                                                    {
                                                        let i_12: Ptr = view::cursor(begin8_2);
                                                        {
                                                            view::Components::<4>::load(norm)
                                                                .store(i_12);
                                                        }
                                                    }
                                                    view::advance_cursor(begin8_2, 16);
                                                }
                                            }
                                            *eo_2
                                                .add(ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY)
                                                .cast::<bool>() = true;
                                        }
                                    } else {
                                        let model_id: i32 =
                                            ffi::env_object_get_collision_model_id(eo_2);
                                        if model_id != 1i32.wrapping_neg() {
                                            let model: Ptr = ffi::models_get_model(
                                                ffi::models_instance(),
                                                model_id,
                                            );
                                            let processed_model_storage = std::pin::pin!(
                                                Storage::<144>::new(Some(ffi::drop_simplify_model))
                                            );
                                            let processed_model =
                                                processed_model_storage.create(|dst| {
                                                    ffi::init_simplify_model(dst);
                                                });
                                            let half_edges_storage = std::pin::pin!(
                                                Storage::<24>::new(Some(ffi::drop_vector_10))
                                            );
                                            let half_edges = half_edges_storage.create(|dst| {
                                                ffi::init_vector_6(dst);
                                            });
                                            ffi::wolfire_simplify_process(
                                                model,
                                                processed_model,
                                                half_edges,
                                                true,
                                            );
                                            let half_edge_faces_storage = std::pin::pin!(
                                                Storage::<24>::new(Some(ffi::drop_vector_7))
                                            );
                                            let half_edge_faces =
                                                half_edge_faces_storage.create(|dst| {
                                                    ffi::init_vector_4(dst);
                                                });
                                            let face_vert_equivalent_storage = std::pin::pin!(
                                                Storage::<24>::new(Some(ffi::drop_vector_7))
                                            );
                                            let face_vert_equivalent = face_vert_equivalent_storage
                                                .create(|dst| {
                                                    ffi::init_vector_4(dst);
                                                });
                                            ffi::find_faces(
                                                model,
                                                processed_model,
                                                half_edges,
                                                half_edge_faces,
                                                face_vert_equivalent,
                                            );
                                            let verts_storage =
                                                std::pin::pin!(Storage::<36>::new(None));
                                            let verts = verts_storage
                                                .create(|dst| crate::math::values::clear::<9>(dst));
                                            let face_index: i32 = (*mouseray_collision_selected
                                                .add(COLLISION_HIT_HOW)
                                                .cast::<i32>())
                                            .wrapping_mul(3i32);
                                            let vert_translate_storage =
                                                std::pin::pin!(Storage::<12>::new(None));
                                            let vert_translate =
                                                vert_translate_storage.create(|dst| {
                                                    {
                                                        zero_bytes(dst, 12);
                                                        *dst.add(0).cast::<i32>() =
                                                            1i32.wrapping_neg();
                                                    };
                                                });
                                            {
                                                let mut index: u64 = 0i32 as u64;
                                                let len_3: u64 = view::elements::<4>(
                                                    processed_model.add(SIMPLIFY_MODEL_VERTICES),
                                                )
                                                .len();
                                                while index < len_3 {
                                                    {
                                                        {
                                                            let mut vert_id: i32 = 0i32;
                                                            while vert_id < 3i32 {
                                                                {
                                                                    let vert_index: i32 =
                                                                        (*(view::elements::<4>(
                                                                            model.add(MODEL_FACES),
                                                                        )
                                                                        .get(
                                                                            face_index.wrapping_add(
                                                                                vert_id,
                                                                            )
                                                                                as u64,
                                                                        ))
                                                                        .cast::<u32>())
                                                                        .wrapping_mul(3i32 as u32)
                                                                            as i32;
                                                                    if ((*(view::elements::<4>(processed_model.add(SIMPLIFY_MODEL_VERTICES)).get(index.wrapping_add(0i32 as u64))).cast::<f32>() == *(view::elements::<4>(model.add(MODEL_VERTICES)).get(vert_index.wrapping_add(0i32) as u64)).cast::<f32>()) && (*(view::elements::<4>(processed_model.add(SIMPLIFY_MODEL_VERTICES)).get(index.wrapping_add(1i32 as u64))).cast::<f32>() == *(view::elements::<4>(model.add(MODEL_VERTICES)).get(vert_index.wrapping_add(1i32) as u64)).cast::<f32>())) && (*(view::elements::<4>(processed_model.add(SIMPLIFY_MODEL_VERTICES)).get(index.wrapping_add(2i32 as u64))).cast::<f32>() == *(view::elements::<4>(model.add(MODEL_VERTICES)).get(vert_index.wrapping_add(2i32) as u64)).cast::<f32>()) {
                                                                        *(array_element::<4>(vert_translate, vert_id as isize)).cast::<i32>() = (index as i32).wrapping_div(3i32);
                                                                    }
                                                                }
                                                                vert_id =
                                                                    vert_id.wrapping_add(1i32);
                                                            }
                                                        }
                                                    }
                                                    index = index.wrapping_add(3i32 as u64);
                                                }
                                            }
                                            {
                                                let mut vert_id_2: i32 = 0i32;
                                                while vert_id_2 < 3i32 {
                                                    {
                                                        let vert_index_2: i32 =
                                                            (*(view::elements::<4>(
                                                                model.add(MODEL_FACES),
                                                            )
                                                            .get(face_index.wrapping_add(vert_id_2)
                                                                as u64))
                                                            .cast::<u32>())
                                                            .wrapping_mul(3i32 as u32)
                                                                as i32;
                                                        ffi::memcpy(
                                                            array_element::<12>(
                                                                verts,
                                                                vert_id_2 as isize,
                                                            ),
                                                            view::elements::<4>(
                                                                model.add(MODEL_VERTICES),
                                                            )
                                                            .get(vert_index_2 as u64),
                                                            12u64,
                                                        );
                                                        {
                                                            let tmp_111 = std::pin::pin!(
                                                                Storage::<12>::new(None)
                                                            );
                                                            view::Components::<3>::load(
                                                                tmp_111.create(|dst| {
                                                                    ffi::mat4_star(
                                                                        ffi::object_get_transform(
                                                                            eo_2,
                                                                        ),
                                                                        array_element::<12>(
                                                                            verts,
                                                                            vert_id_2 as isize,
                                                                        ),
                                                                    )
                                                                    .store(dst);
                                                                }),
                                                            )
                                                            .store(array_element::<12>(
                                                                verts,
                                                                vert_id_2 as isize,
                                                            ));
                                                        }
                                                    }
                                                    vert_id_2 = vert_id_2.wrapping_add(1i32);
                                                }
                                            }
                                            let checked_storage = std::pin::pin!(
                                                Storage::<24>::new(Some(ffi::drop_vector_7))
                                            );
                                            let checked = checked_storage.create(|dst| {
                                                ffi::init_vector_4(dst);
                                            });
                                            {
                                                let tmp_112 =
                                                    std::pin::pin!(Storage::<4>::new(None));
                                                ffi::vector_resize_4(
                                                    checked,
                                                    view::elements::<64>(half_edges).len(),
                                                    tmp_112.put(0i32),
                                                );
                                            }
                                            let to_check_storage = std::pin::pin!(
                                                Storage::<80>::new(Some(ffi::drop_queue))
                                            );
                                            let to_check = to_check_storage.create(|dst| {
                                                ffi::init_queue(dst);
                                            });
                                            {
                                                let range8_3: Ptr = half_edges;
                                                let begin8_3_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin8_3 = begin8_3_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<64>(range8_3).first,
                                                    );
                                                });
                                                let end8_3_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end8_3 = end8_3_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<64>(range8_3).last,
                                                    );
                                                });
                                                while view::cursor(begin8_3) != view::cursor(end8_3)
                                                {
                                                    {
                                                        let half_edge: Ptr = view::cursor(begin8_3);
                                                        {
                                                            if (*half_edge
                                                                .add(HALF_EDGE_VERT)
                                                                .cast::<i32>()
                                                                == *vert_translate.cast::<i32>())
                                                                && (*half_edge
                                                                    .add(HALF_EDGE_VERT)
                                                                    .wrapping_add(4)
                                                                    .cast::<i32>()
                                                                    == *vert_translate
                                                                        .wrapping_add(4)
                                                                        .cast::<i32>())
                                                            {
                                                                {
                                                                    let tmp_113 = std::pin::pin!(
                                                                        Storage::<8>::new(None)
                                                                    );
                                                                    ffi::queue_push(
                                                                        to_check,
                                                                        tmp_113.put(half_edge),
                                                                    );
                                                                }
                                                            }
                                                        }
                                                    }
                                                    view::advance_cursor(begin8_3, 64);
                                                }
                                            }
                                            let start_norm_storage =
                                                std::pin::pin!(Storage::<12>::new(None));
                                            let start_norm = start_norm_storage.create(|dst| {
                                                (view::Components::<3>::splat(0.0)).store(dst);
                                            });
                                            let mut norm_set: bool = false;
                                            while !ffi::queue_empty(to_check) {
                                                'body_36: {
                                                    let mut curr: Ptr =
                                                        *ffi::queue_front(to_check).cast::<Ptr>();
                                                    ffi::queue_pop(to_check);
                                                    if *(view::elements::<4>(checked)
                                                        .get(*curr.add(HALF_EDGE_ID).cast::<i32>()
                                                            as u64))
                                                    .cast::<i32>()
                                                        == 1i32
                                                    {
                                                        break 'body_36;
                                                    }
                                                    let verts_2_storage =
                                                        std::pin::pin!(Storage::<36>::new(None));
                                                    let verts_2 = verts_2_storage.create(|dst| {
                                                        crate::math::values::clear::<9>(dst)
                                                    });
                                                    {
                                                        let range9_2: Ptr = verts_2;
                                                        let mut begin9_2: Ptr = range9_2;
                                                        let end9_2: Ptr = range9_2
                                                            .wrapping_offset((3i64 as isize) * 12);
                                                        while begin9_2 != end9_2 {
                                                            {
                                                                let vert: Ptr = begin9_2;
                                                                {
                                                                    let vert_index_3:i32=(*(view::elements::<4>(processed_model.add(SIMPLIFY_MODEL_OLD_VERT_ID)).get(*curr.add(HALF_EDGE_VERT).cast::<i32>() as u64)).cast::<i32>()).wrapping_mul(3i32);
                                                                    ffi::memcpy(
                                                                        vert,
                                                                        view::elements::<4>(
                                                                            model.add(
                                                                                MODEL_VERTICES,
                                                                            ),
                                                                        )
                                                                        .get(vert_index_3 as u64),
                                                                        12u64,
                                                                    );
                                                                    curr = *curr
                                                                        .add(HALF_EDGE_NEXT)
                                                                        .cast::<Ptr>();
                                                                }
                                                            }
                                                            begin9_2 = begin9_2.wrapping_offset(
                                                                (1i32 as isize) * 12,
                                                            );
                                                        }
                                                    }
                                                    let curr_norm_storage =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    let curr_norm = {
                                                        let tmp_114 = std::pin::pin!(
                                                            Storage::<12>::new(None)
                                                        );
                                                        let tmp_115 = std::pin::pin!(
                                                            Storage::<12>::new(None)
                                                        );
                                                        let tmp_116 = std::pin::pin!(
                                                            Storage::<12>::new(None)
                                                        );
                                                        curr_norm_storage.create(|dst|{
                                                            ffi::normalize(
                                                                dst,
                                                                 tmp_116.create(|dst|{
                                                                    view::Components::<3>::load(
                                                                        tmp_114.create(|dst|{
                                                                            view::Components::<3>::load(verts_2.wrapping_add(12)).sub(view::Components::<3>::load(verts_2)).store(dst);
                                                                        })
                                                                    ).cross(view::Components::<3>::load(
                                                                        tmp_115.create(|dst|{
                                                                            view::Components::<3>::load(verts_2.wrapping_add(24)).sub(view::Components::<3>::load(verts_2)).store(dst);
                                                                        })
                                                                    )).store(dst);
                                                                })
                                                            );
                                                        })
                                                    };
                                                    if !norm_set {
                                                        norm_set = true;
                                                        view::Components::<3>::load(curr_norm)
                                                            .store(start_norm);
                                                        let mut shortest_dist: f32 =
                                                            3.402_823_5E38_f32;
                                                        let mut closest_edge: i32 = 0i32;
                                                        {
                                                            let mut edge: i32 = 0i32;
                                                            while edge < 3i32 {
                                                                {
                                                                    let perp_dir_storage = std::pin::pin!(
                                                                        Storage::<12>::new(None)
                                                                    );
                                                                    let perp_dir = {
                                                                        let tmp_117 = std::pin::pin!(
                                                                            Storage::<12>::new(
                                                                                None,
                                                                            )
                                                                        );
                                                                        let tmp_118 = std::pin::pin!(
                                                                            Storage::<12>::new(
                                                                                None,
                                                                            )
                                                                        );
                                                                        let tmp_119 = std::pin::pin!(
                                                                            Storage::<12>::new(
                                                                                None,
                                                                            )
                                                                        );
                                                                        let tmp_120 = std::pin::pin!(
                                                                            Storage::<12>::new(
                                                                                None,
                                                                            )
                                                                        );
                                                                        perp_dir_storage.create(|dst|{
                                                                            ffi::normalize(
                                                                                dst,
                                                                                 tmp_120.create(|dst|{
                                                                                    view::Components::<3>::load(dir).cross(view::Components::<3>::load(
                                                                                        tmp_119.create(|dst|{
                                                                                            view::Components::<3>::load(
                                                                                                tmp_117.create(|dst|{
                                                                                                    ffi::mat4_star(ffi::object_get_transform(eo_2), array_element::<12>(verts_2, edge.wrapping_add(1i32).wrapping_rem(3i32) as isize)).store(dst);
                                                                                                })
                                                                                            ).sub(view::Components::<3>::load(
                                                                                                tmp_118.create(|dst|{
                                                                                                    ffi::mat4_star(ffi::object_get_transform(eo_2), array_element::<12>(verts_2, edge as isize)).store(dst);
                                                                                                })
                                                                                            )).store(dst);
                                                                                        })
                                                                                    )).store(dst);
                                                                                })
                                                                            );
                                                                        })
                                                                    };
                                                                    let dist_2: f32 = {
                                                                        let tmp_121 = std::pin::pin!(
                                                                            Storage::<12>::new(
                                                                                None,
                                                                            )
                                                                        );
                                                                        ffi::std_fabs(
                                                                            view::Components::<3>::load(perp_dir).dot(view::Components::<3>::load(
                                                                                tmp_121.create(|dst|{
                                                                                    ffi::mat4_star(ffi::object_get_transform(eo_2), array_element::<12>(verts_2, edge as isize)).store(dst);
                                                                                })
                                                                            )) - view::Components::<3>::load(perp_dir).dot(view::Components::<3>::load(mouseray_collision_selected.add(COLLISION_HIT_WHERE)))
                                                                        )
                                                                    };
                                                                    if dist_2 < shortest_dist {
                                                                        shortest_dist = dist_2;
                                                                        closest_edge = edge;
                                                                    }
                                                                }
                                                                edge = edge.wrapping_add(1i32);
                                                            }
                                                        }
                                                        {
                                                            let mut edge_2: i32 = 0i32;
                                                            while edge_2 < 3i32 {
                                                                {
                                                                    let color_5_storage = std::pin::pin!(
                                                                        Storage::<16>::new(None)
                                                                    );
                                                                    let color_5=color_5_storage.create(|dst|{
                                                                        (view::Components::<4>::splat(1.0f64 as f32)).store(dst);
                                                                    });
                                                                    if edge_2 == closest_edge {
                                                                        {
                                                                            let tmp_122 = std::pin::pin!(
                                                                                Storage::<16>::new(
                                                                                    None,
                                                                                )
                                                                            );
                                                                            view::Components::<4>::load(
                                                                                tmp_122.create(|dst|{
                                                                                    (view::Components::<4>([(0i32 as f32), 1_f32, (0i32 as f32), 1_f32])).store(dst);
                                                                                })
                                                                            ).store(color_5);
                                                                        }
                                                                        if actually_edge_painting {
                                                                            {
                                                                                let tmp_123=std::pin::pin!(Storage::<12>::new(None));
                                                                                let tmp_124=std::pin::pin!(Storage::<12>::new(None));
                                                                                let tmp_125=std::pin::pin!(Storage::<4>::new(None));
                                                                                ffi::debug_draw_add_line(
                                                                                    ffi::debug_draw_instance(),
                                                                                     tmp_123.create(|dst|{
                                                                                        ffi::mat4_star(ffi::object_get_transform(eo_2), array_element::<12>(verts_2, edge_2 as isize)).store(dst);
                                                                                    }),
                                                                                     tmp_124.create(|dst|{
                                                                                        ffi::mat4_star(ffi::object_get_transform(eo_2), array_element::<12>(verts_2, edge_2.wrapping_add(1i32).wrapping_rem(3i32) as isize)).store(dst);
                                                                                    }),
                                                                                     color_5,
                                                                                     FADE,
                                                                                     tmp_125.put(DD_XRAY)
                                                                                );
                                                                            }
                                                                        }
                                                                    }
                                                                    {
                                                                        let tmp_126 = std::pin::pin!(
                                                                            Storage::<12>::new(
                                                                                None,
                                                                            )
                                                                        );
                                                                        let tmp_127 = std::pin::pin!(
                                                                            Storage::<12>::new(
                                                                                None,
                                                                            )
                                                                        );
                                                                        let tmp_128 = std::pin::pin!(
                                                                            Storage::<4>::new(None)
                                                                        );
                                                                        ffi::debug_draw_add_line(
                                                                            ffi::debug_draw_instance(),
                                                                             tmp_126.create(|dst|{
                                                                                ffi::mat4_star(ffi::object_get_transform(eo_2), array_element::<12>(verts_2, edge_2 as isize)).store(dst);
                                                                            }),
                                                                             tmp_127.create(|dst|{
                                                                                ffi::mat4_star(ffi::object_get_transform(eo_2), array_element::<12>(verts_2, edge_2.wrapping_add(1i32).wrapping_rem(3i32) as isize)).store(dst);
                                                                            }),
                                                                             color_5,
                                                                             DELETE_ON_DRAW,
                                                                             tmp_128.put(DD_XRAY)
                                                                        );
                                                                    }
                                                                }
                                                                edge_2 = edge_2.wrapping_add(1i32);
                                                            }
                                                        }
                                                    }
                                                    let mut can_spread: bool = false;
                                                    if spread == 1i32 {
                                                        can_spread =
                                                            ffi::distance(start_norm, curr_norm)
                                                                < 0.1_f32;
                                                    } else {
                                                        if spread == 2i32 {
                                                            can_spread =
                                                                view::Components::<3>::load(
                                                                    start_norm,
                                                                )
                                                                .dot(view::Components::<3>::load(
                                                                    curr_norm,
                                                                )) > *spread_threshold
                                                                    .cast::<f32>();
                                                        }
                                                    }
                                                    if (actually_painting
                                                        && (*(view::elements::<4>(
                                                            half_edge_faces,
                                                        )
                                                        .get(*curr.add(HALF_EDGE_ID).cast::<i32>()
                                                            as u64))
                                                        .cast::<i32>()
                                                            != 1i32.wrapping_neg()))
                                                        && ((spread == 0i32) || can_spread)
                                                    {
                                                        if (view::elements::<16>(
                                                            eo_2.add(
                                                                ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM,
                                                            ),
                                                        )
                                                        .len()
                                                            as i32)
                                                            > *(view::elements::<4>(
                                                                half_edge_faces,
                                                            )
                                                            .get(
                                                                *curr
                                                                    .add(HALF_EDGE_ID)
                                                                    .cast::<i32>()
                                                                    as u64,
                                                            ))
                                                            .cast::<i32>()
                                                        {
                                                            view::Components::<4>::load(norm).store(view::elements::<16>(eo_2.add(ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM)).get(*(view::elements::<4>(half_edge_faces).get(*curr.add(HALF_EDGE_ID).cast::<i32>() as u64)).cast::<i32>() as u64));
                                                        }
                                                        *eo_2.add(ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY).cast::<bool>() = true;
                                                    }
                                                    if can_spread {
                                                        {
                                                            let mut i_13: i32 = 0i32;
                                                            while i_13 < 3i32 {
                                                                {
                                                                    *(view::elements::<4>(
                                                                        checked,
                                                                    )
                                                                    .get(
                                                                        *curr
                                                                            .add(HALF_EDGE_ID)
                                                                            .cast::<i32>()
                                                                            as u64,
                                                                    ))
                                                                    .cast::<i32>() = 1i32;
                                                                    if !(*curr
                                                                        .add(HALF_EDGE_TWIN)
                                                                        .cast::<Ptr>())
                                                                    .is_null()
                                                                        && (*(view::elements::<4>(
                                                                            checked,
                                                                        )
                                                                        .get(
                                                                            *((*curr
                                                                                .add(HALF_EDGE_TWIN)
                                                                                .cast::<Ptr>())
                                                                            .add(HALF_EDGE_ID))
                                                                            .cast::<i32>()
                                                                                as u64,
                                                                        ))
                                                                        .cast::<i32>()
                                                                            == 0i32)
                                                                    {
                                                                        ffi::queue_push_2(
                                                                            to_check,
                                                                            curr.add(
                                                                                HALF_EDGE_TWIN,
                                                                            ),
                                                                        );
                                                                    }
                                                                    curr = *curr
                                                                        .add(HALF_EDGE_NEXT)
                                                                        .cast::<Ptr>();
                                                                }
                                                                i_13 = i_13.wrapping_add(1i32);
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            ffi::vector_clear_2(eo_2.add(ENV_OBJECT_LEDGE_LINES));
                                            {
                                                let range8_4: Ptr = half_edges;
                                                let begin8_4_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin8_4 = begin8_4_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<64>(range8_4).first,
                                                    );
                                                });
                                                let end8_4_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end8_4 = end8_4_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<64>(range8_4).last,
                                                    );
                                                });
                                                while view::cursor(begin8_4) != view::cursor(end8_4)
                                                {
                                                    {
                                                        let half_edge_2: Ptr =
                                                            view::cursor(begin8_4);
                                                        {
                                                            let curr_2: Ptr = half_edge_2;
                                                            if !(*curr_2
                                                                .add(HALF_EDGE_TWIN)
                                                                .cast::<Ptr>())
                                                            .is_null()
                                                            {
                                                                if (view::elements::<16>(eo_2.add(ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM)).len() as i32) > *(view::elements::<4>(half_edge_faces).get(*curr_2.add(HALF_EDGE_ID).cast::<i32>() as u64)).cast::<i32>() {
                                                                    let curr_color:i32=*((view::elements::<16>(eo_2.add(ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM)).get(*(view::elements::<4>(half_edge_faces).get(*curr_2.add(HALF_EDGE_ID).cast::<i32>() as u64)).cast::<i32>() as u64)).wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>() as i32;
                                                                    let neighbor_color:i32=*((view::elements::<16>(eo_2.add(ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM)).get(*(view::elements::<4>(half_edge_faces).get(*((*curr_2.add(HALF_EDGE_TWIN).cast::<Ptr>()).add(HALF_EDGE_ID)).cast::<i32>() as u64)).cast::<i32>() as u64)).wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>() as i32;
                                                                    if (curr_color == 6i32) && (neighbor_color < 4i32) {
                                                                        {
                                                                            let range12:Ptr=curr_2.add(HALF_EDGE_VERT);
                                                                            let mut begin12:Ptr=range12;
                                                                            let end12:Ptr=range12.wrapping_offset((2i64 as isize) * 4);
                                                                            while begin12 != end12 {
                                                                                {
                                                                                    let j_2:i32=*begin12.cast::<i32>();
                                                                                    {
                                                                                        let mut vert_index_4:i32=(*(view::elements::<4>(processed_model.add(SIMPLIFY_MODEL_OLD_VERT_ID)).get(j_2 as u64)).cast::<i32>()).wrapping_mul(3i32);
                                                                                        ffi::vector_push_back_2(
                                                                                            eo_2.add(ENV_OBJECT_LEDGE_LINES),
                                                                                             (&raw mut vert_index_4).cast::<u8>()
                                                                                        );
                                                                                    }
                                                                                }
                                                                                begin12 = begin12.wrapping_offset((1i32 as isize) * 4);
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    view::advance_cursor(begin8_4, 64);
                                                }
                                            }
                                            {
                                                let mut index_2: u64 = 1i32 as u64;
                                                let len_4: u64 = view::elements::<4>(
                                                    eo_2.add(ENV_OBJECT_LEDGE_LINES),
                                                )
                                                .len();
                                                while index_2 < len_4 {
                                                    {
                                                        {
                                                            let tmp_129 = std::pin::pin!(
                                                                Storage::<12>::new(None)
                                                            );
                                                            let tmp_130 = std::pin::pin!(
                                                                Storage::<12>::new(None)
                                                            );
                                                            let tmp_131 = std::pin::pin!(
                                                                Storage::<16>::new(None)
                                                            );
                                                            let tmp_132 = std::pin::pin!(
                                                                Storage::<16>::new(None)
                                                            );
                                                            let tmp_133 = std::pin::pin!(
                                                                Storage::<4>::new(None)
                                                            );
                                                            ffi::debug_draw_add_line_2(
                                                                ffi::debug_draw_instance(),
                                                                 tmp_129.create(|dst|{
                                                                    ffi::mat4_star(ffi::object_get_transform(eo_2), view::elements::<4>(model.add(MODEL_VERTICES)).get(*(view::elements::<4>(eo_2.add(ENV_OBJECT_LEDGE_LINES)).get(index_2.wrapping_sub(1i32 as u64))).cast::<i32>() as u64)).store(dst);
                                                                }),
                                                                 tmp_130.create(|dst|{
                                                                    ffi::mat4_star(ffi::object_get_transform(eo_2), view::elements::<4>(model.add(MODEL_VERTICES)).get(*(view::elements::<4>(eo_2.add(ENV_OBJECT_LEDGE_LINES)).get(index_2)).cast::<i32>() as u64)).store(dst);
                                                                }),
                                                                 tmp_131.create(|dst|{
                                                                    (view::Components::<4>::splat(1.0f64 as f32)).store(dst);
                                                                }),
                                                                 tmp_132.create(|dst|{
                                                                    (view::Components::<4>::splat(1.0f64 as f32)).store(dst);
                                                                }),
                                                                 FADE,
                                                                 tmp_133.put(DD_XRAY)
                                                            );
                                                        }
                                                    }
                                                    index_2 = index_2.wrapping_add(2i32 as u64);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        i_11 = i_11.wrapping_add(1i32);
                    }
                }
            }
            if *ffi::global_show_mod_menu().cast::<bool>() {
                *ffi::global_show_mod_menu_previous().cast::<bool>() = true;
                ffi::draw_mod_menu(engine);
            }
            if *ffi::global_show_mod_menu_previous().cast::<bool>()
                && !(*ffi::global_show_mod_menu().cast::<bool>())
            {
                *ffi::global_show_mod_menu_previous().cast::<bool>() = false;
                ffi::cleanup_mod_menu();
            }
            if !scenegraph.is_null() && *ffi::global_show_color_picker().cast::<bool>() {
                let selected_4_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
                let selected_4 = selected_4_storage.create(|dst| {
                    ffi::init_vector_5(dst);
                });
                ffi::scene_graph_return_selected(scenegraph, selected_4);
                {
                    let tmp_134 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_gui_set_next_window_size(
                        tmp_134.create(|dst| {
                            ffi::init_im_vec2(dst, 0.0f32, 0.0f32);
                        }),
                        IM_GUI_COND_FIRST_USE_EVER as i32,
                    );
                }
                ffi::im_gui_begin(
                    c_text(c"Color picker"),
                    ffi::global_show_color_picker(),
                    IM_GUI_WINDOW_FLAGS_NO_RESIZE as i32,
                );
                ffi::draw_color_picker(
                    view::elements::<8>(selected_4).first,
                    (view::elements::<8>(selected_4).len() as i32) as u32,
                    scenegraph,
                );
                ffi::im_gui_end();
            }
            if !(ffi::map_empty(gui.add(GUI_DEBUG_TEXT))) {
                if crate::internal::config::lookup::boolean("debug_draw_window") {
                    {
                        let tmp_136 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_gui_set_next_window_pos_2(tmp_136.create(|dst| {
                            ffi::init_im_vec2(dst, 10_f32, 30_f32);
                        }));
                    }
                    ffi::im_gui_begin(
                        c_text(c"##debug_text_overlay"),
                        NULL,
                        (((((IM_GUI_WINDOW_FLAGS_NO_TITLE_BAR as i32)
                            | (IM_GUI_WINDOW_FLAGS_NO_RESIZE as i32))
                            | (IM_GUI_WINDOW_FLAGS_NO_MOVE as i32))
                            | (IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS as i32))
                            | (IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE as i32))
                            | (IM_GUI_WINDOW_FLAGS_NO_INPUTS as i32),
                    );
                    ffi::draw_debug_text(gui);
                    ffi::im_gui_end();
                } else {
                    if crate::internal::config::lookup::boolean("fps_label") {
                        {
                            let tmp_138 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_gui_set_next_window_pos_2(tmp_138.create(|dst| {
                                ffi::init_im_vec2(dst, 10_f32, 30_f32);
                            }));
                        }
                        ffi::im_gui_begin(
                            c_text(c"##debug_text_overlay"),
                            NULL,
                            (((((IM_GUI_WINDOW_FLAGS_NO_TITLE_BAR as i32)
                                | (IM_GUI_WINDOW_FLAGS_NO_RESIZE as i32))
                                | (IM_GUI_WINDOW_FLAGS_NO_MOVE as i32))
                                | (IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS as i32))
                                | (IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE as i32))
                                | (IM_GUI_WINDOW_FLAGS_NO_INPUTS as i32),
                        );
                        draw_performance_stats(gui);
                        ffi::im_gui_end();
                    }
                }
            }
            if *ffi::global_show_test_window().cast::<bool>() {
                {
                    let tmp_141 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_gui_set_next_window_pos_3(
                        tmp_141.create(|dst| {
                            ffi::init_im_vec2(dst, 650_f32, 20_f32);
                        }),
                        IM_GUI_COND_FIRST_USE_EVER as i32,
                    );
                }
                ffi::im_gui_show_demo_window(ffi::global_show_test_window());
            }
        } else {
            if (!scenegraph.is_null()
                && ((*((*scenegraph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>())
                    .add(MAP_EDITOR_STATE))
                .cast::<u32>() as i32)
                    == (K_IN_GAME as i32)))
                && !(ffi::map_empty(gui.add(GUI_DEBUG_TEXT)))
            {
                if {
                    ((*engine
                        .add(ENGINE_CURRENT_ENGINE_STATE)
                        .add(ENGINE_STATE_TYPE)
                        .cast::<u32>() as i32)
                        == (K_ENGINE_EDITOR_LEVEL_STATE as i32))
                        && crate::internal::config::lookup::boolean("debug_draw_window")
                } {
                    {
                        let tmp_143 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_gui_set_next_window_pos_2(tmp_143.create(|dst| {
                            ffi::init_im_vec2(dst, 10_f32, 10_f32);
                        }));
                    }
                    ffi::im_gui_begin(
                        c_text(c"##debug_text_overlay"),
                        NULL,
                        (((((IM_GUI_WINDOW_FLAGS_NO_TITLE_BAR as i32)
                            | (IM_GUI_WINDOW_FLAGS_NO_RESIZE as i32))
                            | (IM_GUI_WINDOW_FLAGS_NO_MOVE as i32))
                            | (IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS as i32))
                            | (IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE as i32))
                            | (IM_GUI_WINDOW_FLAGS_NO_INPUTS as i32),
                    );
                    ffi::draw_debug_text(gui);
                    ffi::im_gui_end();
                } else {
                    if crate::internal::config::lookup::boolean("fps_label") {
                        {
                            let tmp_145 = std::pin::pin!(Storage::<8>::new(None));
                            let [x, y] = crate::gui::progression_ui::performance_hud_position(
                                ffi::im_gui_get_text_line_height(),
                            );
                            ffi::im_gui_set_next_window_pos_2(tmp_145.create(|dst| {
                                ffi::init_im_vec2(dst, x, y);
                            }));
                        }
                        ffi::im_gui_begin(
                            c_text(c"##debug_text_overlay"),
                            NULL,
                            (((((IM_GUI_WINDOW_FLAGS_NO_TITLE_BAR as i32)
                                | (IM_GUI_WINDOW_FLAGS_NO_RESIZE as i32))
                                | (IM_GUI_WINDOW_FLAGS_NO_MOVE as i32))
                                | (IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS as i32))
                                | (IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE as i32))
                                | (IM_GUI_WINDOW_FLAGS_NO_INPUTS as i32),
                        );
                        draw_performance_stats(gui);
                        ffi::im_gui_end();
                    }
                }
            }
        }
        // Overgrowth Online: a builder asked the host to save
        if ffi::online_is_hosting(online) && (ffi::online_save_request_from(online) >= 0i32) {
            let who_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let who = who_storage.create(|dst| {
                ffi::online_api_player_name(dst, online, ffi::online_save_request_from(online));
            });
            {
                let tmp_148 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_149 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_pos(
                    tmp_148.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            (*ffi::graphics_instance()
                                .add(GRAPHICS_RENDER_DIMS)
                                .cast::<i32>() as f32)
                                * 0.5f32,
                            80.0f32,
                        );
                    }),
                    IM_GUI_COND_ALWAYS as i32,
                    tmp_149.create(|dst| {
                        ffi::init_im_vec2(dst, 0.5f32, 0.0f32);
                    }),
                );
            }
            ffi::im_gui_begin(
                c_text(c"Save request"),
                NULL,
                ((((IM_GUI_WINDOW_FLAGS_NO_TITLE_BAR as i32)
                    | (IM_GUI_WINDOW_FLAGS_NO_RESIZE as i32))
                    | (IM_GUI_WINDOW_FLAGS_NO_MOVE as i32))
                    | (IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS as i32))
                    | (IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE as i32),
            );
            crate::gui::dimgui::format::text(format!(
                "{} asks you to save the level",
                crate::gui::controls::string(if view::characters(who).is_empty() {
                    c_text(c"A builder")
                } else {
                    view::characters(who).first
                })
            ));
            if ffi::im_gui_button(c_text(c"Save")) {
                ffi::online_answer_save_request(online, true);
            }
            ffi::im_gui_same_line_2();
            if ffi::im_gui_button(c_text(c"Not now")) {
                ffi::online_answer_save_request(online, false);
            }
            ffi::im_gui_end();
        }
        // Overgrowth Online: a build session's line at the top of every screen: building or playing,
        // and what the keys do for this player
        let banner_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let banner = banner_storage.create(|dst| {
            (if ((scenegraph != NULL) && ffi::engine_is_level_loaded(engine))
                && !(*engine.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>())
            {
                {
                    ffi::online_session_banner(dst, online);
                }
            } else {
                ffi::init_basic_string_4(dst)
            });
        });
        if !view::characters(banner).is_empty() && !ffi::graphics_media_mode(graphics) {
            let editor_open: bool = (*engine
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_EDITOR_LEVEL_STATE as i32);
            {
                let tmp_150 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_151 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_pos(
                    tmp_150.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            (*graphics.add(GRAPHICS_RENDER_DIMS).cast::<i32>() as f32) * 0.5f32,
                            if editor_open { 28.0f32 } else { 10.0f32 },
                        );
                    }),
                    IM_GUI_COND_ALWAYS as i32,
                    tmp_151.create(|dst| {
                        ffi::init_im_vec2(dst, 0.5f32, 0.0f32);
                    }),
                );
            }
            ffi::im_gui_set_next_window_bg_alpha(0.6_f32);
            ffi::im_gui_begin(
                c_text(c"##build_session_banner"),
                NULL,
                ((((((IM_GUI_WINDOW_FLAGS_NO_TITLE_BAR as i32)
                    | (IM_GUI_WINDOW_FLAGS_NO_RESIZE as i32))
                    | (IM_GUI_WINDOW_FLAGS_NO_MOVE as i32))
                    | (IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS as i32))
                    | (IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE as i32))
                    | (IM_GUI_WINDOW_FLAGS_NO_INPUTS as i32))
                    | (IM_GUI_WINDOW_FLAGS_NO_FOCUS_ON_APPEARING as i32),
            );
            let color_6_storage = std::pin::pin!(Storage::<16>::new(None));
            let color_6 = color_6_storage.create(|dst| {
                (if ffi::online_time_frozen(online) {
                    ffi::init_im_vec4(dst, 0.6_f32, 0.85_f32, 1.0f32, 1.0f32)
                } else {
                    ffi::init_im_vec4(dst, 1.0f32, 0.82_f32, 0.45_f32, 1.0f32)
                });
            });
            crate::gui::dimgui::format::colored(
                color_6,
                crate::gui::controls::string(view::characters(banner).first),
            );
            ffi::im_gui_end();
        }
        // ...and in the editor its controls, always in view (top right)
        if ((((scenegraph != NULL) && ffi::online_is_active(online))
            && ffi::online_build_session(online))
            && ((*engine
                .add(ENGINE_CURRENT_ENGINE_STATE)
                .add(ENGINE_STATE_TYPE)
                .cast::<u32>() as i32)
                == (K_ENGINE_EDITOR_LEVEL_STATE as i32)))
            && !ffi::graphics_media_mode(graphics)
        {
            {
                let tmp_152 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_153 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_pos(
                    tmp_152.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            (*graphics.add(GRAPHICS_RENDER_DIMS).cast::<i32>() as f32) - 10.0f32,
                            56.0f32,
                        );
                    }),
                    IM_GUI_COND_ALWAYS as i32,
                    tmp_153.create(|dst| {
                        ffi::init_im_vec2(dst, 1.0f32, 0.0f32);
                    }),
                );
            }
            ffi::im_gui_set_next_window_bg_alpha(0.85_f32);
            ffi::im_gui_begin(
                c_text(c"Build session"),
                NULL,
                ((((IM_GUI_WINDOW_FLAGS_NO_RESIZE as i32) | (IM_GUI_WINDOW_FLAGS_NO_MOVE as i32))
                    | (IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS as i32))
                    | (IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE as i32))
                    | (IM_GUI_WINDOW_FLAGS_NO_COLLAPSE as i32),
            );
            ffi::draw_build_controls(online, scenegraph, engine);
            ffi::im_gui_end();
        }
        if *ffi::global_show_mp_settings().cast::<bool>() {
            {
                let tmp_154 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_pos_2(tmp_154.create(|dst| {
                    ffi::init_im_vec2(dst, 0.0f32, 200.0f32);
                }));
            }
            ffi::im_gui_begin(
                c_text(c"Multiplayer Settings"),
                ffi::global_show_mp_info(),
                ((((IM_GUI_WINDOW_FLAGS_NO_TITLE_BAR as i32)
                    | (IM_GUI_WINDOW_FLAGS_NO_RESIZE as i32))
                    | (IM_GUI_WINDOW_FLAGS_NO_MOVE as i32))
                    | (IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS as i32))
                    | (IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE as i32),
            );
            // Overgrowth Online: building a level together (docs_mp_editing_plan.md)
            ffi::draw_build_controls(online, scenegraph, engine);
            if {
                let tmp_155 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_156 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_157 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_10(
                    tmp_156.create(|dst| {
                        ffi::map_find_3(
                            dst,
                            ffi::global_spawner_tabs(),
                            tmp_155.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"Character"));
                            }),
                        );
                    }),
                    tmp_157.create(|dst| {
                        ffi::map_end_6(dst, ffi::global_spawner_tabs());
                    }),
                )
            } {
                let character_tab: Ptr = {
                    let tmp_158 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::map_at_2(
                        ffi::global_spawner_tabs(),
                        tmp_158.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Character"));
                        }),
                    )
                };
                let current_hot_join_char_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let current_hot_join_char = current_hot_join_char_storage.create(|dst| {
                    ffi::online_get_default_hot_join_character(dst, online);
                });
                {
                    let tmp_159 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    crate::gui::dimgui::format::text(crate::gui::controls::string(
                        view::characters(tmp_159.create(|dst| {
                            ffi::std_add_6(
                                dst,
                                c_text(c"Hot join character: "),
                                current_hot_join_char,
                            );
                        }))
                        .first,
                    ));
                }
                if ffi::im_gui_begin_menu(c_text(c"Select hot join character")) {
                    {
                        let range4_3: Ptr = character_tab;
                        let begin4_3_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4_3 = begin4_3_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<128>(range4_3).first);
                        });
                        let end4_3_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4_3 = end4_3_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<128>(range4_3).last);
                        });
                        while view::cursor(begin4_3) != view::cursor(end4_3) {
                            {
                                let i_14: Ptr = view::cursor(begin4_3);
                                {
                                    let item: Ptr = i_14;
                                    if ffi::is_character_selceted(item) {
                                        ffi::online_set_default_hot_join_character(
                                            online,
                                            item.add(SPAWNER_ITEM_PATH),
                                        );
                                    }
                                }
                            }
                            view::advance_cursor(begin4_3, 128);
                        }
                    }
                    ffi::im_gui_end_menu();
                }
            }
            ffi::im_gui_end();
        }
        if *ffi::global_show_build_watermark().cast::<bool>()
            && (ffi::get_build_id() != 1i32.wrapping_neg())
        {
            let transparent_storage = std::pin::pin!(Storage::<16>::new(None));
            let transparent = transparent_storage.create(|dst| {
                ffi::init_im_vec4(dst, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
            });
            ffi::im_gui_push_style_color(IM_GUI_COL_WINDOW_BG as i32, transparent);
            ffi::im_gui_push_style_color(IM_GUI_COL_BORDER as i32, transparent);
            {
                let tmp_160 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_pos_3(
                    tmp_160.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            0i32 as f32,
                            (*ffi::graphics_instance()
                                .add(GRAPHICS_RENDER_DIMS)
                                .wrapping_add(4)
                                .cast::<i32>() as f32)
                                - (ffi::im_gui_get_text_line_height() * 2_f32),
                        );
                    }),
                    IM_GUI_COND_ALWAYS as i32,
                );
            }
            {
                let tmp_161 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_size(
                    tmp_161.create(|dst| {
                        ffi::init_im_vec2(dst, 400_f32, ffi::im_gui_get_text_line_height());
                    }),
                    IM_GUI_COND_ALWAYS as i32,
                );
            }
            ffi::im_gui_begin(
                c_text(c"VersionWatermark"),
                1i32 as Ptr,
                ((IM_GUI_WINDOW_FLAGS_NO_NAV as i32) | (IM_GUI_WINDOW_FLAGS_NO_DECORATION as i32))
                    | (IM_GUI_WINDOW_FLAGS_NO_INPUTS as i32),
            );
            {
                let tmp_162 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_163 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_164 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_165 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                crate::gui::dimgui::format::colored(
                    tmp_162.create(|dst| {
                        ffi::init_im_vec4(dst, 1.0f32, 1.0f32, 1.0f32, 1.0f32);
                    }),
                    crate::gui::controls::string(
                        view::characters(tmp_165.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                tmp_164.create(|dst| {
                                    ffi::std_add(
                                        dst,
                                        c_text(c"BUILD ID: "),
                                        tmp_163.create(|dst| {
                                            ffi::std_to_string(dst, ffi::get_build_id());
                                        }),
                                    );
                                }),
                                c_text(c", IN_DEV"),
                            );
                        }))
                        .first,
                    ),
                );
            }
            ffi::im_gui_end();
            ffi::im_gui_pop_style_color_2(2i32);
        }
        if ffi::online_is_active(online) {
            let input: Ptr = ffi::input_instance();
            let keyboard_2: Ptr = ffi::input_get_keyboard(input);
            let _window_x: i32 = *ffi::graphics_instance()
                .add(GRAPHICS_RENDER_DIMS)
                .cast::<i32>();
            let window_y: i32 = *ffi::graphics_instance()
                .add(GRAPHICS_RENDER_DIMS)
                .wrapping_add(4)
                .cast::<i32>();
            let _w_flags: i32 = 0i32;
            let action = super::chat::update(
                *ffi::global_write_to_chat().cast::<bool>(),
                *online.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>(),
                *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>(),
                ffi::keyboard_is_keycode_down(keyboard_2, SDLK_RETURN as i32, KIMF_ANY),
                ffi::im_gui_is_key_down(ffi::im_gui_get_key_index(IM_GUI_KEY_ENTER as i32)),
            );
            *ffi::global_write_to_chat().cast::<bool>() = action.writing;
            if *ffi::global_show_chat().cast::<bool>() {
                let scene_graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
                if !scene_graph.is_null() {
                    // This will prevent the chat from open when i a dialogue.
                    let player_object_id: i32 = {
                        let tmp_166 =
                            std::pin::pin!(Storage::<72>::new(Some(ffi::drop_player_state)));
                        *((tmp_166.create(|dst| {
                            ffi::online_get_own_player_state(dst, online);
                        }))
                        .add(PLAYER_STATE_OBJECT_ID))
                        .cast::<i32>()
                    };
                    if player_object_id != 1i32.wrapping_neg() {
                        let player_object: Ptr =
                            ffi::scene_graph_get_object_from_id(scene_graph, player_object_id);
                        if !player_object.is_null()
                            && ((ffi::object_get_type(player_object) as i32)
                                == (MOVEMENT_OBJECT as i32))
                        {
                            let player_mo: Ptr = player_object;
                            {
                                let place = ffi::global_write_to_chat();
                                *place.cast::<bool>() = ((*place.cast::<bool>() as i32)
                                    & (!(*(ffi::as_module_get_var_ptr_cache(
                                        (ffi::unique_ptr_get(
                                            player_mo.add(MOVEMENT_OBJECT_AS_CONTEXT),
                                        ))
                                        .add(AS_CONTEXT_MODULE),
                                        c_text(c"dialogue_control"),
                                    ))
                                    .cast::<bool>())
                                        as i32))
                                    != 0i32;
                            };
                        }
                    }
                }
                let chat_messages: Ptr = ffi::online_get_chat_messages(online);
                let showing_results: bool = (!scene_graph.is_null()
                    && !(*scene_graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).is_null())
                    && *((*scene_graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>())
                        .add(LEVEL_SHOWING_RESULTS))
                    .cast::<bool>();
                let line_count: u64 = 5i32 as u64;
                let chat_width: f32 = 600_f32;
                let chat_alpha: f32 = 0.1_f32;
                let chat_write_pos_storage = std::pin::pin!(Storage::<8>::new(None));
                let chat_write_pos = chat_write_pos_storage.create(|dst| {
                    ffi::init_im_vec2(
                        dst,
                        10_f32,
                        ((window_y as f32) - (ffi::im_gui_get_text_line_height() * 2_f32)) - 10_f32,
                    );
                });
                let chat_text_pos_storage = std::pin::pin!(Storage::<8>::new(None));
                let chat_text_pos = {
                    let tmp_167 = std::pin::pin!(Storage::<8>::new(None));
                    chat_text_pos_storage.create(|dst| {
                        ffi::sub(
                            dst,
                            chat_write_pos,
                            tmp_167.create(|dst| {
                                ffi::init_im_vec2(
                                    dst,
                                    0i32 as f32,
                                    (ffi::im_gui_get_text_line_height() * (line_count as f32))
                                        * 2_f32,
                                );
                            }),
                        );
                    })
                };
                if !(view::elements::<40>(chat_messages).is_empty())
                    && (!showing_results || *ffi::global_write_to_chat().cast::<bool>())
                {
                    ffi::im_gui_set_next_window_bg_alpha(chat_alpha);
                    ffi::im_gui_set_next_window_pos_3(chat_text_pos, IM_GUI_COND_ALWAYS as i32);
                    {
                        let tmp_168 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_gui_set_next_window_size(
                            tmp_168.create(|dst| {
                                ffi::init_im_vec2(
                                    dst,
                                    chat_width,
                                    (ffi::im_gui_get_text_line_height() * (line_count as f32))
                                        * 2_f32,
                                );
                            }),
                            IM_GUI_COND_ALWAYS as i32,
                        );
                    }
                    ffi::im_gui_begin(
                        c_text(c"Online Chat"),
                        ffi::global_show_chat(),
                        (((IM_GUI_WINDOW_FLAGS_NO_FOCUS_ON_APPEARING as i32)
                            | (IM_GUI_WINDOW_FLAGS_NO_NAV as i32))
                            | (IM_GUI_WINDOW_FLAGS_NO_DECORATION as i32))
                            | (IM_GUI_WINDOW_FLAGS_NO_INPUTS as i32),
                    );
                    // Pad lines so messages are always bottom aligned
                    {
                        let mut i_15: u64 = 0i32 as u64;
                        while i_15 < line_count.wrapping_add(1i32 as u64) {
                            {
                                crate::gui::dimgui::format::text("");
                            }
                            i_15 = i_15.wrapping_add(1u64);
                        }
                    }
                    // Display actual chat messages
                    ffi::im_gui_push_text_wrap_pos_2();
                    {
                        let range4_4: Ptr = chat_messages;
                        let begin4_4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4_4 = begin4_4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<40>(range4_4).first);
                        });
                        let end4_4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4_4 = end4_4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<40>(range4_4).last);
                        });
                        while view::cursor(begin4_4) != view::cursor(end4_4) {
                            {
                                let chat_message: Ptr = view::cursor(begin4_4);
                                {
                                    crate::gui::dimgui::format::text(crate::gui::controls::string(
                                        view::characters(chat_message.add(CHAT_MESSAGE_MESSAGE))
                                            .first,
                                    ));
                                }
                            }
                            view::advance_cursor(begin4_4, 40);
                        }
                    }
                    ffi::im_gui_pop_text_wrap_pos();
                    // Smooth scroll to the bottom of the chat window
                    if ffi::im_gui_get_scroll_y() < ffi::im_gui_get_scroll_max_y() {
                        ffi::im_gui_set_scroll_y(
                            ffi::im_gui_get_scroll_y()
                                + ((((ffi::im_gui_get_scroll_max_y()
                                    - ffi::im_gui_get_scroll_y())
                                    + 10.0f32)
                                    * crate::gui::controls::with(|ui| ui.state.io.delta_time))
                                    * 10_f32),
                        );
                    }
                    ffi::im_gui_end();
                }
                if !(view::elements::<40>(chat_messages).is_empty()) {
                    ffi::online_remove_old_chat_messages(online, 10.0f32);
                }
                if *ffi::global_write_to_chat().cast::<bool>() {
                    ffi::im_gui_set_next_window_bg_alpha(chat_alpha);
                    ffi::im_gui_set_next_window_pos_3(chat_write_pos, IM_GUI_COND_ALWAYS as i32);
                    {
                        let tmp_169 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_gui_set_next_window_size(
                            tmp_169.create(|dst| {
                                ffi::init_im_vec2(
                                    dst,
                                    chat_width,
                                    ffi::im_gui_get_text_line_height(),
                                );
                            }),
                            IM_GUI_COND_ALWAYS as i32,
                        );
                    }
                    ffi::im_gui_begin(
                        c_text(c"Online Chat Write"),
                        ffi::global_show_chat(),
                        ((IM_GUI_WINDOW_FLAGS_NO_NAV as i32)
                            | (IM_GUI_WINDOW_FLAGS_NO_DECORATION as i32))
                            | (IM_GUI_WINDOW_FLAGS_NO_INPUTS as i32),
                    );
                    if *ffi::global_write_to_chat().cast::<bool>()
                        && let Some(message) = super::chat::input(action)
                    {
                        *ffi::global_write_to_chat().cast::<bool>() = false;
                        if !message.as_bytes().is_empty() {
                            let text =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::online_broadcast_chat_message(
                                online,
                                text.create(|dst| {
                                    ffi::init_basic_string(dst, message.as_ptr().cast_mut().cast())
                                }),
                            );
                        }
                    }
                    ffi::im_gui_end();
                }
            }
        } else {
            super::chat::reset();
            *ffi::global_write_to_chat().cast::<bool>() = false;
        }
        if *ffi::global_show_mp_debug().cast::<bool>() && ffi::online_is_active(online) {
            {
                let tmp_171 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_size(
                    tmp_171.create(|dst| {
                        ffi::init_im_vec2(dst, 640.0f32, 480.0f32);
                    }),
                    IM_GUI_COND_FIRST_USE_EVER as i32,
                );
            }
            ffi::im_gui_begin(
                c_text(c"Multiplayer status"),
                ffi::global_show_mp_debug(),
                IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS as i32,
            );
            let my_avatar_id_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
            let _my_avatar_id = my_avatar_id_storage.create(|dst| {
                ffi::online_get_local_avatar_i_ds(dst, online);
            });
            let mut step: f32 = ffi::online_get_no_data_interp_step_over_ride(online);
            ffi::im_gui_slider_float(
                c_text(c"Interp no data override"),
                (&raw mut step).cast::<u8>(),
                0i32 as f32,
                1.0f64 as f32,
            );
            ffi::online_set_no_data_interp_step_over_ride(online, step);
            if ffi::im_gui_button(c_text(c"Send Test Message")) {
                ffi::online_send_3(online, c_text(c"Test message from debug menu"));
            }
            if ffi::online_is_client(online) {
                ffi::im_gui_slider_float_3(
                    c_text(c"Time Shift Coefficient"),
                    ffi::global_offset_shift_coefficient_factor(),
                    0.0f32,
                    20.0f32,
                    c_text(c"%.3f"),
                    0i32,
                );
                ffi::im_gui_slider_int(
                    c_text(c"Target Window Size"),
                    ffi::global_target_window_size(),
                    3i32,
                    16i32,
                );
            }
            if ffi::im_gui_tree_node_2(c_text(c"Data config")) {
                static mut tickperiod: i32 = 30i32;
                ffi::im_gui_slider_int(
                    c_text(c"Compression level"),
                    online.add(ONLINE_COMPRESSION_LEVEL),
                    0i32,
                    100i32,
                );
                ffi::im_gui_slider_int(
                    c_text(c"Tickperiod in ms"),
                    (&raw mut tickperiod).cast::<u8>(),
                    1i32,
                    200i32,
                );
                {
                    let tmp_172 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::online_set_tickperiod(online, tmp_172.put(tickperiod as u32));
                }
                ffi::im_gui_tree_pop();
            }
            static ONCE_CURRENT_FRAME: OnceValue<1> = OnceValue::new(None);
            let _current_frame = ONCE_CURRENT_FRAME.get(|dst| {
                *dst.cast::<u8>() = 0i32 as u8;
            });
            let peers_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_11)));
            let peers = peers_storage.create(|dst| {
                ffi::online_get_peers(dst, online);
            });
            static ONCE_FLAGS: OnceValue<4> = OnceValue::new(None);
            let flags = ONCE_FLAGS.get(|dst| {
                *dst.cast::<i32>() = ((((IM_GUI_TABLE_FLAGS_BORDERS_OUTER as i32)
                    | (IM_GUI_TABLE_FLAGS_BORDERS_V as i32))
                    | (IM_GUI_TABLE_FLAGS_ROW_BG as i32))
                    | (IM_GUI_TABLE_FLAGS_RESIZABLE as i32))
                    | (IM_GUI_TABLE_FLAGS_REORDERABLE as i32);
            });
            let mut count: u32 = 0i32 as u32;
            let mut bytes_out: f32 = 0.0f32;
            let mut bytes_in: f32 = 0.0f32;
            if {
                let tmp_173 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_begin_table(
                    c_text(c"##table"),
                    6i32,
                    *flags.cast::<i32>(),
                    tmp_173.create(|dst| {
                        ffi::init_im_vec2(dst, 1i32.wrapping_neg() as f32, 0i32 as f32);
                    }),
                )
            } {
                ffi::im_gui_table_setup_column(
                    c_text(c"Player"),
                    IM_GUI_TABLE_COLUMN_FLAGS_WIDTH_STRETCH as i32,
                );
                ffi::im_gui_table_setup_column_2(
                    c_text(c"Message Ping"),
                    IM_GUI_TABLE_COLUMN_FLAGS_WIDTH_FIXED as i32,
                    100.0f32,
                );
                ffi::im_gui_table_setup_column_2(
                    c_text(c"Ping"),
                    IM_GUI_TABLE_COLUMN_FLAGS_WIDTH_FIXED as i32,
                    75.0f32,
                );
                ffi::im_gui_table_setup_column_2(
                    c_text(c"Bytes out"),
                    IM_GUI_TABLE_COLUMN_FLAGS_WIDTH_FIXED as i32,
                    75.0f32,
                );
                ffi::im_gui_table_setup_column_2(
                    c_text(c"Bytes in"),
                    IM_GUI_TABLE_COLUMN_FLAGS_WIDTH_FIXED as i32,
                    75.0f32,
                );
                ffi::im_gui_table_setup_column_2(
                    c_text(c"Packet loss"),
                    IM_GUI_TABLE_COLUMN_FLAGS_WIDTH_FIXED as i32,
                    75.0f32,
                );
                ffi::im_gui_table_headers_row();
                ffi::im_plot_push_colormap(IM_PLOT_COLORMAP_COOL as i32);
                {
                    let range3: Ptr = peers;
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<152>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<152>(range3).last);
                    });
                    while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let it_2: Ptr = view::cursor(begin3);
                            {
                                let c_status_storage = std::pin::pin!(Storage::<56>::new(None));
                                let c_status = c_status_storage.create(|dst| {
                                    zero_bytes(dst, 56);
                                });
                                ffi::online_get_connection_status(online, it_2, c_status);
                                ffi::im_gui_table_next_row();
                                static ONCE_FLAGS_2: OnceValue<4> = OnceValue::new(None);
                                let _flags_2 = ONCE_FLAGS_2.get(|dst| {
                                    *dst.cast::<i32>() = ((((IM_GUI_TABLE_FLAGS_BORDERS_OUTER
                                        as i32)
                                        | (IM_GUI_TABLE_FLAGS_BORDERS_V as i32))
                                        | (IM_GUI_TABLE_FLAGS_ROW_BG as i32))
                                        | (IM_GUI_TABLE_FLAGS_RESIZABLE as i32))
                                        | (IM_GUI_TABLE_FLAGS_REORDERABLE as i32);
                                });
                                ffi::im_gui_table_set_column_index(0i32);
                                crate::gui::dimgui::format::text(format!("{}", {
                                    let previous = count;
                                    count = count.wrapping_add(1u32);
                                    previous
                                }));
                                ffi::im_gui_table_set_column_index(1i32);
                                crate::gui::dimgui::format::text(format!(
                                    "{:.6}",
                                    *it_2.add(PEER_CURRENT_PING_DELTA).cast::<f32>() as f64
                                ));
                                ffi::im_gui_table_set_column_index(2i32);
                                crate::gui::dimgui::format::text(format!(
                                    "{}",
                                    *c_status.add(CONNECTION_STATUS_MS_PING).cast::<i32>()
                                ));
                                ffi::im_gui_table_set_column_index(3i32);
                                crate::gui::dimgui::format::text(format!(
                                    "{:.6}",
                                    *c_status
                                        .add(CONNECTION_STATUS_IN_BYTES_PER_SEC)
                                        .cast::<f32>() as f64
                                ));
                                ffi::im_gui_table_set_column_index(4i32);
                                crate::gui::dimgui::format::text(format!(
                                    " {:.6}",
                                    *c_status
                                        .add(CONNECTION_STATUS_OUT_BYTES_PER_SEC)
                                        .cast::<f32>() as f64
                                ));
                                ffi::im_gui_table_set_column_index(5i32);
                                crate::gui::dimgui::format::text(format!(
                                    "{:.6}",
                                    (1.0f32
                                        - *c_status
                                            .add(CONNECTION_STATUS_CONNECTION_QUALITY_REMOTE)
                                            .cast::<f32>())
                                        as f64
                                ));
                                bytes_in = bytes_in
                                    + *c_status
                                        .add(CONNECTION_STATUS_IN_BYTES_PER_SEC)
                                        .cast::<f32>();
                                bytes_out = bytes_out
                                    + *c_status
                                        .add(CONNECTION_STATUS_OUT_BYTES_PER_SEC)
                                        .cast::<f32>();
                            }
                        }
                        view::advance_cursor(begin3, 152);
                    }
                }
                ffi::im_plot_pop_colormap();
                ffi::im_gui_end_table();
            }
            if ffi::im_gui_tree_node_2(c_text(c"Player debug info")) {
                {
                    let tmp_174 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_12)));
                    let range3_2: Ptr = tmp_174.create(|dst| {
                        ffi::online_get_player_states(dst, online);
                    });
                    let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3_2 = begin3_2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<72>(range3_2).first);
                    });
                    let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3_2 = end3_2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<72>(range3_2).last);
                    });
                    while view::cursor(begin3_2) != view::cursor(end3_2) {
                        {
                            let player_state: Ptr = view::cursor(begin3_2);
                            {
                                crate::gui::dimgui::format::text(format!(
                                    "Playername: {}",
                                    crate::gui::controls::string(
                                        view::characters(player_state.add(PLAYER_STATE_PLAYERNAME))
                                            .first
                                    )
                                ));
                                crate::gui::dimgui::format::text(format!(
                                    "Object ID: {} ({})",
                                    *player_state.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                    ffi::online_get_original_id(
                                        online,
                                        *player_state.add(PLAYER_STATE_OBJECT_ID).cast::<i32>(),
                                    )
                                ));
                                crate::gui::dimgui::format::text(format!(
                                    "Ping: {}",
                                    *player_state.add(PLAYER_STATE_PING).cast::<u16>() as i32
                                ));
                                crate::gui::dimgui::format::text(format!(
                                    "Controller ID: {}",
                                    *player_state.add(PLAYER_STATE_CONTROLLER_ID).cast::<i32>()
                                ));
                                crate::gui::dimgui::format::text(format!(
                                    "Camera ID: {}",
                                    *player_state.add(PLAYER_STATE_CAMERA_ID).cast::<i32>()
                                ));
                                ffi::im_gui_separator();
                            }
                        }
                        view::advance_cursor(begin3_2, 72);
                    }
                }
                ffi::im_gui_tree_pop();
            }
            if ffi::im_gui_tree_node_2(c_text(c"Peer debug info")) {
                let peers_2_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_11)));
                let peers_2 = peers_2_storage.create(|dst| {
                    ffi::online_get_peers(dst, online);
                });
                {
                    let range3_3: Ptr = peers_2;
                    let begin3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3_3 = begin3_3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<152>(range3_3).first);
                    });
                    let end3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3_3 = end3_3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<152>(range3_3).last);
                    });
                    while view::cursor(begin3_3) != view::cursor(end3_3) {
                        {
                            let peer: Ptr = view::cursor(begin3_3);
                            {
                                crate::gui::dimgui::format::text(format!(
                                    "Connection ID: {}",
                                    *peer.add(PEER_CONN_ID).cast::<u8>() as i32
                                ));
                                crate::gui::dimgui::format::text(format!(
                                    "Peer ID: {}",
                                    *peer.add(PEER_PEER_ID).cast::<u8>() as i32
                                ));
                                ffi::im_gui_separator();
                            }
                        }
                        view::advance_cursor(begin3_3, 152);
                    }
                }
                ffi::im_gui_tree_pop();
            }
            if ffi::im_gui_tree_node_2(c_text(c"Player Characters")) {
                if scenegraph != NULL {
                    let avatar_ids_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
                    let avatar_ids = avatar_ids_storage.create(|dst| {
                        ffi::init_vector_4(dst);
                    });
                    ffi::scene_graph_get_player_character_i_ds(scenegraph, avatar_ids);
                    {
                        let range4_5: Ptr = avatar_ids;
                        let begin4_5_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4_5 = begin4_5_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(range4_5).first);
                        });
                        let end4_5_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4_5 = end4_5_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(range4_5).last);
                        });
                        while view::cursor(begin4_5) != view::cursor(end4_5) {
                            {
                                let avatar_id: i32 = *view::cursor(begin4_5).cast::<i32>();
                                {
                                    let avatar: Ptr =
                                        ffi::scene_graph_get_object_from_id(scenegraph, avatar_id);
                                    crate::gui::dimgui::format::text(format!(
                                        "ID {}",
                                        ffi::object_get_id(avatar)
                                    ));
                                    {
                                        let tmp_175 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        crate::gui::dimgui::format::text(format!(
                                            "Name {}",
                                            crate::gui::controls::string(
                                                view::characters(tmp_175.create(|dst| {
                                                    ffi::object_get_name(dst, avatar);
                                                }))
                                                .first
                                            )
                                        ));
                                    }
                                    crate::gui::dimgui::format::text(format!(
                                        "Controller {}",
                                        *avatar.add(MOVEMENT_OBJECT_CONTROLLER_ID).cast::<i32>()
                                    ));
                                    crate::gui::dimgui::format::text(format!(
                                        "Controlled {}",
                                        crate::gui::controls::string(
                                            if *avatar
                                                .add(MOVEMENT_OBJECT_CONTROLLED)
                                                .cast::<bool>()
                                            {
                                                c_text(c"true")
                                            } else {
                                                c_text(c"false")
                                            }
                                        )
                                    ));
                                    crate::gui::dimgui::format::text(format!(
                                        "Camera ID {}",
                                        *avatar.add(MOVEMENT_OBJECT_CAMERA_ID).cast::<i32>()
                                    ));
                                    ffi::im_gui_separator();
                                }
                            }
                            view::advance_cursor(begin4_5, 4);
                        }
                    }
                    ffi::im_gui_tree_pop();
                }
            }
            if ffi::im_gui_tree_node_2(c_text(c"NPC Characters")) {
                if scenegraph != NULL {
                    let avatar_ids_2_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
                    let avatar_ids_2 = avatar_ids_2_storage.create(|dst| {
                        ffi::init_vector_4(dst);
                    });
                    ffi::scene_graph_get_npc_character_i_ds(scenegraph, avatar_ids_2);
                    {
                        let range4_6: Ptr = avatar_ids_2;
                        let begin4_6_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4_6 = begin4_6_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(range4_6).first);
                        });
                        let end4_6_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4_6 = end4_6_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<4>(range4_6).last);
                        });
                        while view::cursor(begin4_6) != view::cursor(end4_6) {
                            {
                                let avatar_id_2: i32 = *view::cursor(begin4_6).cast::<i32>();
                                {
                                    let avatar_2: Ptr = ffi::scene_graph_get_object_from_id(
                                        scenegraph,
                                        avatar_id_2,
                                    );
                                    crate::gui::dimgui::format::text(format!(
                                        "ID {}",
                                        ffi::object_get_id(avatar_2)
                                    ));
                                    {
                                        let tmp_176 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        crate::gui::dimgui::format::text(format!(
                                            "Name {}",
                                            crate::gui::controls::string(
                                                view::characters(tmp_176.create(|dst| {
                                                    ffi::object_get_name(dst, avatar_2);
                                                }))
                                                .first
                                            )
                                        ));
                                    }
                                    crate::gui::dimgui::format::text(format!(
                                        "Controller {}",
                                        *avatar_2.add(MOVEMENT_OBJECT_CONTROLLER_ID).cast::<i32>()
                                    ));
                                    crate::gui::dimgui::format::text(format!(
                                        "Controlled {}",
                                        crate::gui::controls::string(
                                            if *avatar_2
                                                .add(MOVEMENT_OBJECT_CONTROLLED)
                                                .cast::<bool>()
                                            {
                                                c_text(c"true")
                                            } else {
                                                c_text(c"false")
                                            }
                                        )
                                    ));
                                    ffi::im_gui_separator();
                                }
                            }
                            view::advance_cursor(begin4_6, 4);
                        }
                    }
                    ffi::im_gui_tree_pop();
                }
            }
            if ffi::im_gui_tree_node_2(c_text(c"Character Graphs")) {
                graphs::show(scenegraph);
                ffi::im_gui_tree_pop();
            }
            if crate::internal::config::lookup::boolean("fps_label") {
                ffi::im_gui_separator();
                draw_performance_stats(gui);
            }
            ffi::im_gui_end();
        }
        if *ffi::global_show_state().cast::<bool>() {
            {
                let tmp_203 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_size(
                    tmp_203.create(|dst| {
                        ffi::init_im_vec2(dst, 500.0f32, 200.0f32);
                    }),
                    IM_GUI_COND_FIRST_USE_EVER as i32,
                );
            }
            ffi::im_gui_begin_2(c_text(c"State"), ffi::global_show_state());
            crate::gui::dimgui::format::text("Engine State Stack");
            crate::gui::dimgui::format::text(format!(
                "0 {}: {} ({})",
                crate::gui::controls::string(ffi::c_str_engine_state_type(
                    engine
                        .add(ENGINE_CURRENT_ENGINE_STATE)
                        .add(ENGINE_STATE_TYPE),
                )),
                crate::gui::controls::string(ffi::path_get_original_path(
                    engine
                        .add(ENGINE_CURRENT_ENGINE_STATE)
                        .add(ENGINE_STATE_PATH),
                )),
                crate::gui::controls::string(
                    view::characters(engine.add(ENGINE_CURRENT_ENGINE_STATE).add(ENGINE_STATE_ID))
                        .first
                )
            ));
            {
                let mut i_17: u32 = 0i32 as u32;
                while (i_17 as u64) < ffi::deque_size(engine.add(ENGINE_STATE_HISTORY)) {
                    {
                        crate::gui::dimgui::format::text(format!(
                            "{} {}: {} ({})",
                            i_17.wrapping_add(1i32 as u32),
                            crate::gui::controls::string(ffi::c_str_engine_state_type(
                                (ffi::deque_at(engine.add(ENGINE_STATE_HISTORY), i_17 as u64))
                                    .add(ENGINE_STATE_TYPE),
                            )),
                            crate::gui::controls::string(ffi::path_get_original_path(
                                (ffi::deque_at(engine.add(ENGINE_STATE_HISTORY), i_17 as u64))
                                    .add(ENGINE_STATE_PATH),
                            )),
                            crate::gui::controls::string(
                                view::characters(
                                    (ffi::deque_at(engine.add(ENGINE_STATE_HISTORY), i_17 as u64))
                                        .add(ENGINE_STATE_ID),
                                )
                                .first
                            )
                        ));
                    }
                    i_17 = i_17.wrapping_add(1u32);
                }
            }
            ffi::im_gui_separator();
            let sc: Ptr = ffi::engine_get_current_campaign(engine);
            if !sc.is_null() {
                {
                    let tmp_204 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    crate::gui::dimgui::format::text(format!(
                        "Current Campaign ID: {}",
                        crate::gui::controls::string(
                            view::characters(tmp_204.create(|dst| {
                                ffi::scriptable_campaign_get_campaign_id(dst, sc);
                            }))
                            .first
                        )
                    ));
                }
            } else {
                crate::gui::dimgui::format::text("No Active Campaign");
            }
            let current_level_id_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let current_level_id = current_level_id_storage.create(|dst| {
                ffi::engine_get_current_level_id(dst, engine);
            });
            if (view::characters(current_level_id).is_empty() as i32) == (false as i32) {
                crate::gui::dimgui::format::text(format!(
                    "Currently Loaded Level: {}",
                    crate::gui::controls::string(view::characters(current_level_id).first)
                ));
            } else {
                crate::gui::dimgui::format::text("No Level Currently Loaded");
            }
            ffi::im_gui_end();
        }
        if *ffi::global_show_save().cast::<bool>() {
            {
                let tmp_205 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_size(
                    tmp_205.create(|dst| {
                        ffi::init_im_vec2(dst, 350.0f32, 150.0f32);
                    }),
                    IM_GUI_COND_FIRST_USE_EVER as i32,
                );
            }
            ffi::im_gui_begin_2(c_text(c"Save"), ffi::global_show_save());
            let campaign_ids_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
            let campaign_ids = campaign_ids_storage.create(|dst| {
                ffi::init_set(dst);
            });
            {
                let mut i_18: u64 = 0i32 as u64;
                while i_18 < ffi::save_file_get_save_count(engine.add(ENGINE_SAVE_FILE)) {
                    {
                        let level: Ptr =
                            ffi::save_file_get_save_index(engine.add(ENGINE_SAVE_FILE), i_18);
                        {
                            let tmp_206 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_206.create(|dst| {
                                ffi::set_insert(
                                    dst,
                                    campaign_ids,
                                    level.add(SAVED_LEVEL_CAMPAIGN_ID),
                                );
                            });
                        }
                    }
                    i_18 = i_18.wrapping_add(1u64);
                }
            }
            let campaign_id_it_storage = std::pin::pin!(Storage::<8>::new(None));
            let campaign_id_it = campaign_id_it_storage.create(|dst| {
                ffi::set_begin(dst, campaign_ids);
            });
            while {
                let tmp_208 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_11(
                    campaign_id_it,
                    tmp_208.create(|dst| {
                        ffi::set_end(dst, campaign_ids);
                    }),
                )
            } {
                {
                    let mut node_title: Ptr = c_text(c"{empty}");
                    if ffi::std_different_7(
                        ffi::rb_tree_const_iterator_star_2(campaign_id_it),
                        c_text(c""),
                    ) {
                        node_title =
                            view::characters(ffi::rb_tree_const_iterator_star_2(campaign_id_it))
                                .first;
                    }
                    let save_t_id_storage = std::pin::pin!(Storage::<256>::new(None));
                    let save_t_id = save_t_id_storage.zeroed();
                    ffi::format_string(save_t_id, 256i32, c_text(c"save_cat_%s"), node_title);
                    if crate::gui::dimgui::format::tree(
                        save_t_id,
                        crate::gui::controls::string(node_title),
                    ) {
                        {
                            let mut i_19: u64 = 0i32 as u64;
                            while i_19 < ffi::save_file_get_save_count(engine.add(ENGINE_SAVE_FILE))
                            {
                                {
                                    let level_2: Ptr = ffi::save_file_get_save_index(
                                        engine.add(ENGINE_SAVE_FILE),
                                        i_19,
                                    );
                                    if ffi::std_equal(
                                        ffi::rb_tree_const_iterator_star_2(campaign_id_it),
                                        level_2.add(SAVED_LEVEL_CAMPAIGN_ID),
                                    ) {
                                        ffi::format_string_7(
                                            save_t_id,
                                            256i32,
                                            c_text(c"save_inst_%s_%s_%s"),
                                            view::characters(level_2.add(SAVED_LEVEL_CAMPAIGN_ID))
                                                .first,
                                            view::characters(
                                                level_2.add(SAVED_LEVEL_SAVE_CATEGORY),
                                            )
                                            .first,
                                            view::characters(level_2.add(SAVED_LEVEL_SAVE_NAME))
                                                .first,
                                        );
                                        if crate::gui::dimgui::format::tree(
                                            save_t_id,
                                            format!(
                                                "{} {}",
                                                crate::gui::controls::string(
                                                    view::characters(
                                                        level_2.add(SAVED_LEVEL_SAVE_CATEGORY),
                                                    )
                                                    .first
                                                ),
                                                crate::gui::controls::string(
                                                    view::characters(
                                                        level_2.add(SAVED_LEVEL_SAVE_NAME)
                                                    )
                                                    .first
                                                )
                                            ),
                                        ) {
                                            let data_map: Ptr =
                                                ffi::saved_level_get_data_map(level_2);
                                            if ffi::map_size(data_map) > (0i32 as u64) {
                                                if ffi::im_gui_tree_node_2(c_text(c"DataMap")) {
                                                    let data_map_it_storage =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let data_map_it =
                                                        data_map_it_storage.create(|dst| {
                                                            ffi::map_begin_6(dst, data_map);
                                                        });
                                                    while {
                                                        let tmp_210 =
                                                            std::pin::pin!(Storage::<8>::new(None));
                                                        ffi::std_different_12(
                                                            data_map_it,
                                                            tmp_210.create(|dst| {
                                                                ffi::map_end_7(dst, data_map);
                                                            }),
                                                        )
                                                    } {
                                                        {
                                                            crate::gui::dimgui::format::text(format!("[{}]:{}",crate::gui::controls::string(view::characters(ffi::rb_tree_const_iterator_get(data_map_it).add(PAIR_FIRST_5)).first), crate::gui::controls::string(view::characters(ffi::rb_tree_const_iterator_get(data_map_it).add(PAIR_SECOND_6)).first)));
                                                        }
                                                        {
                                                            let tmp_209 = std::pin::pin!(
                                                                Storage::<8>::new(None)
                                                            );
                                                            tmp_209.create(|dst| {
                                                                ffi::rb_tree_const_iterator_next_3(
                                                                    dst,
                                                                    data_map_it,
                                                                    0i32,
                                                                );
                                                            });
                                                        }
                                                    }
                                                    ffi::im_gui_tree_pop();
                                                }
                                            } else {
                                                crate::gui::dimgui::format::text("No DataMap Data");
                                            }
                                            let array_data_map: Ptr =
                                                ffi::saved_level_get_array_data_map(level_2);
                                            if ffi::map_size_2(array_data_map) > (0i32 as u64) {
                                                if ffi::im_gui_tree_node_2(c_text(c"ArrayDataMap"))
                                                {
                                                    let array_data_map_it_storage =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let array_data_map_it =
                                                        array_data_map_it_storage.create(|dst| {
                                                            ffi::map_begin_7(dst, array_data_map);
                                                        });
                                                    while {
                                                        let tmp_212 =
                                                            std::pin::pin!(Storage::<8>::new(None));
                                                        ffi::std_different_13(
                                                            array_data_map_it,
                                                            tmp_212.create(|dst| {
                                                                ffi::map_end_8(dst, array_data_map);
                                                            }),
                                                        )
                                                    } {
                                                        {
                                                            if ffi::im_gui_tree_node_2(
                                                                view::characters(ffi::rb_tree_const_iterator_get_2(array_data_map_it).add(PAIR_FIRST_6)).first
                                                            ) {
                                                                let array_data_it_storage=std::pin::pin!(Storage::<8>::new(None));
                                                                let array_data_it=array_data_it_storage.create(|dst|{
                                                                    view::set_pointer(
                                                                        dst,
                                                                        view::elements::<32>(
                                                                            ffi::rb_tree_const_iterator_get_2(array_data_map_it).add(PAIR_SECOND_7)
                                                                        ).first
                                                                    );
                                                                });
                                                                let mut index_3:i32=0i32;
                                                                while {
                                                                    let tmp_214=std::pin::pin!(Storage::<8>::new(None));
                                                                    view::cursor(array_data_it) != view::cursor(
                                                                        tmp_214.create(|dst|{
                                                                            view::set_pointer(
                                                                                dst,
                                                                                view::elements::<32>(
                                                                                    ffi::rb_tree_const_iterator_get_2(array_data_map_it).add(PAIR_SECOND_7)
                                                                                ).last
                                                                            );
                                                                        })
                                                                    )
                                                                } {
                                                                    {
                                                                        crate::gui::dimgui::format::text(format!("{}: {}",index_3, crate::gui::controls::string(view::characters(view::cursor(array_data_it)).first)));
                                                                        index_3 = index_3.wrapping_add(1i32);
                                                                    }
                                                                    {
                                                                        let tmp_213=std::pin::pin!(Storage::<8>::new(None));
                                                                        tmp_213.create(|dst|{ffi::normal_iterator_next(dst, array_data_it, 0i32);});
                                                                    }
                                                                }
                                                                ffi::im_gui_tree_pop();
                                                            }
                                                        }
                                                        {
                                                            let tmp_211 = std::pin::pin!(
                                                                Storage::<8>::new(None)
                                                            );
                                                            tmp_211.create(|dst| {
                                                                ffi::rb_tree_const_iterator_next_4(
                                                                    dst,
                                                                    array_data_map_it,
                                                                    0i32,
                                                                );
                                                            });
                                                        }
                                                    }
                                                    ffi::im_gui_tree_pop();
                                                }
                                            } else {
                                                crate::gui::dimgui::format::text(
                                                    "No ArrayDataMap Data",
                                                );
                                            }
                                            ffi::im_gui_tree_pop();
                                        }
                                    }
                                }
                                i_19 = i_19.wrapping_add(1u64);
                            }
                        }
                        ffi::im_gui_tree_pop();
                    }
                }
                {
                    let tmp_207 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_207.create(|dst| {
                        ffi::rb_tree_const_iterator_next_2(dst, campaign_id_it, 0i32);
                    });
                }
            }
            ffi::im_gui_end();
        }
        if *ffi::global_show_events().cast::<bool>() {
            {
                let tmp_215 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_size(
                    tmp_215.create(|dst| {
                        ffi::init_im_vec2(dst, 300.0f32, 146.0f32);
                    }),
                    IM_GUI_COND_FIRST_USE_EVER as i32,
                );
            }
            ffi::im_gui_begin_2(c_text(c"Events"), ffi::global_show_events());
            static ONCE_EVENT_BUF: OnceValue<256> = OnceValue::new(None);
            let event_buf = ONCE_EVENT_BUF.get(|dst| {
                ffi::init_fixed_string(dst);
            });
            ffi::im_gui_input_text_2(
                c_text(c"Message"),
                ffi::fixed_string_ptr(event_buf),
                ffi::fixed_string_max_size(event_buf),
            );
            if ffi::im_gui_button(c_text(c"Send As Global Event")) {
                let msg_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let msg = msg_storage.create(|dst| {
                    ffi::fixed_string_str_2(dst, event_buf);
                });
                if !scenegraph.is_null() {
                    ffi::scene_graph_send_script_message_to_all_objects(scenegraph, msg);
                    ffi::level_message(*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(), msg);
                }
                let sc_2: Ptr = ffi::engine_get_current_campaign(ffi::engine_instance());
                if !sc_2.is_null() {
                    {
                        let tmp_216 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::scriptable_campaign_receive_message(
                            sc_2,
                            tmp_216.create(|dst| {
                                ffi::init_basic_string_3(dst, msg);
                            }),
                        );
                    }
                }
            }
            if ffi::im_gui_button(c_text(c"Send As Campaign Event")) {
                let msg_2_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let msg_2 = msg_2_storage.create(|dst| {
                    ffi::fixed_string_str_2(dst, event_buf);
                });
                let sc_3: Ptr = ffi::engine_get_current_campaign(ffi::engine_instance());
                if !sc_3.is_null() {
                    {
                        let tmp_217 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::scriptable_campaign_receive_message(
                            sc_3,
                            tmp_217.create(|dst| {
                                ffi::init_basic_string_3(dst, msg_2);
                            }),
                        );
                    }
                }
            }
            if ffi::im_gui_button(c_text(c"Send As Level Event")) {
                let msg_3_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let msg_3 = msg_3_storage.create(|dst| {
                    ffi::fixed_string_str_2(dst, event_buf);
                });
                if !scenegraph.is_null() {
                    ffi::level_message(*scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(), msg_3);
                }
            }
            if ffi::im_gui_button(c_text(c"Send as ScriptableUICallback")) {
                let msg_4_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let msg_4 = msg_4_storage.create(|dst| {
                    ffi::fixed_string_str_2(dst, event_buf);
                });
                ffi::engine_scriptable_ui_callback(ffi::engine_instance(), msg_4);
            }
            ffi::im_gui_end();
        }
        if *ffi::global_show_performance().cast::<bool>() {
            {
                let tmp_218 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_size(
                    tmp_218.create(|dst| {
                        ffi::init_im_vec2(dst, 640.0f32, 500.0f32);
                    }),
                    IM_GUI_COND_FIRST_USE_EVER as i32,
                );
            }
            ffi::im_gui_begin_2(c_text(c"Performance"), ffi::global_show_performance());
            static ONCE_FRAME_TIME_STOPWATCH: OnceValue<8> = OnceValue::new(None);
            let frame_time_stopwatch = ONCE_FRAME_TIME_STOPWATCH.get(|dst| {
                ffi::init_precision_stopwatch(dst);
            });
            let k_num_elements: i32 = 40i32;
            static ONCE_FRAME_TIMES: OnceValue<160> = OnceValue::new(None);
            let frame_times = ONCE_FRAME_TIMES.get(|dst| {
                {
                    zero_bytes(dst, 160);
                    *dst.add(0).cast::<f32>() = 0.0f32;
                };
            });
            static mut paused: bool = true;
            ffi::im_gui_checkbox(c_text(c"Pause"), (&raw mut paused).cast::<u8>());
            static mut max_time: f32 = 0.0f32;
            if !paused {
                max_time = 0.0f32;
                {
                    let mut i_20: i32 = 0i32;
                    let len_5: i32 = k_num_elements.wrapping_sub(1i32);
                    while i_20 < len_5 {
                        {
                            *(array_element::<4>(frame_times, i_20 as isize)).cast::<f32>() =
                                *(array_element::<4>(
                                    frame_times,
                                    i_20.wrapping_add(1i32) as isize,
                                ))
                                .cast::<f32>();
                        }
                        i_20 = i_20.wrapping_add(1i32);
                    }
                }
                *(array_element::<4>(frame_times, k_num_elements.wrapping_sub(1i32) as isize))
                    .cast::<f32>() =
                    ((ffi::precision_stopwatch_stop_and_report_nanoseconds(frame_time_stopwatch)
                        as f64)
                        / 1.0E+6f64) as f32;
                {
                    let mut i_21: i32 = 0i32;
                    let len_6: i32 = k_num_elements;
                    while i_21 < len_6 {
                        {
                            max_time = crate::math::scalar::maximum::<f32>(
                                max_time,
                                (array_element::<4>(frame_times, i_21 as isize))
                                    .cast::<f32>()
                                    .read(),
                            );
                        }
                        i_21 = i_21.wrapping_add(1i32);
                    }
                }
            } else {
                ffi::precision_stopwatch_stop_and_report_nanoseconds(frame_time_stopwatch);
            }
            {
                let tmp_219 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_plot_histogram(
                    c_text(c"Frame Times"),
                    frame_times,
                    k_num_elements,
                    0i32,
                    NULL,
                    0.0f32,
                    100.0f32,
                    tmp_219.create(|dst| {
                        ffi::init_im_vec2(dst, 0i32 as f32, 80_f32);
                    }),
                );
            }
            crate::gui::dimgui::format::text(format!(
                "Max time: {:3.2} ms ({:3.0} fps)",
                max_time as f64,
                (1000.0f32 / max_time) as f64
            ));
            ffi::im_gui_separator();
            crate::gui::dimgui::format::wrapped(
                "Compile project with -DMONITOR_MEMORY to have detailed memory use information on malloc and new",
            );
            ffi::im_gui_separator();
            crate::gui::dimgui::format::text(format!(
                "Stack Frame Allocs: {}",
                ffi::stack_allocator_get_and_reset_allocation_count(
                    ffi::global_alloc().add(ALLOCATION_STACK),
                )
            ));
            crate::gui::dimgui::format::text(format!(
                "Stack Current Allocs: {}",
                ffi::stack_allocator_get_current_allocations(
                    ffi::global_alloc().add(ALLOCATION_STACK),
                )
            ));
            if ffi::stack_allocator_allocated_amount_memory(
                ffi::global_alloc().add(ALLOCATION_STACK),
            ) >= (1024i32 as u64)
            {
                crate::gui::dimgui::format::text(format!(
                    "Stack Alloc Use: {} KiB",
                    (ffi::stack_allocator_allocated_amount_memory(
                        ffi::global_alloc().add(ALLOCATION_STACK),
                    ))
                    .wrapping_div(1024i32 as u64) as u32
                ));
            } else {
                crate::gui::dimgui::format::text(format!(
                    "Stack Alloc Use: {} B",
                    ffi::stack_allocator_allocated_amount_memory(
                        ffi::global_alloc().add(ALLOCATION_STACK),
                    ) as u32
                ));
            }
            ffi::im_gui_separator();
            crate::gui::dimgui::format::text(format!(
                "Total Active Assets: {}",
                ffi::asset_manager_get_loaded_asset_count(assetmanager)
            ));
            if ffi::im_gui_is_item_clicked() {
                ffi::vector_clear_3(ffi::global_asset_detail_list());
                ffi::vector_clear_4(ffi::global_asset_detail_list_load_flags());
                ffi::vector_clear_5(ffi::global_asset_detail_list_ref_count());
                ffi::vector_clear_6(ffi::global_asset_detail_list_load_warning());
                *ffi::global_asset_detail_list_type().cast::<u32>() = 0i32 as u32;
                *ffi::global_asset_detail_title().cast::<Ptr>() = c_text(c"Complete Asset List");
                {
                    let mut k: u64 = 0i32 as u64;
                    while k < ffi::asset_manager_get_loaded_asset_count(assetmanager) {
                        {
                            {
                                let tmp_220 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::vector_push_back_3(
                                    ffi::global_asset_detail_list(),
                                    tmp_220.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            ffi::asset_manager_get_asset_name(
                                                assetmanager,
                                                k as u32,
                                            ),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_221 = std::pin::pin!(Storage::<4>::new(None));
                                ffi::vector_push_back_4(
                                    ffi::global_asset_detail_list_load_flags(),
                                    tmp_221.put(ffi::asset_manager_get_asset_hold_flags(
                                        assetmanager,
                                        k as u32,
                                    )),
                                );
                            }
                            {
                                let tmp_222 = std::pin::pin!(Storage::<2>::new(None));
                                ffi::vector_push_back_5(
                                    ffi::global_asset_detail_list_ref_count(),
                                    tmp_222.put(ffi::asset_manager_get_asset_ref_count(
                                        assetmanager,
                                        k as u32,
                                    )),
                                );
                            }
                            ffi::vector_push_back_6(
                                ffi::global_asset_detail_list_load_warning(),
                                ffi::asset_manager_get_asset_load_warning(assetmanager, k as u32),
                            );
                        }
                        k = k.wrapping_add(1u64);
                    }
                }
            }
            crate::gui::dimgui::format::text(format!(
                "Asset Load Warnings: {}",
                ffi::asset_manager_get_asset_warning_count(assetmanager)
            ));
            if ffi::im_gui_is_item_clicked() {
                ffi::vector_clear_3(ffi::global_asset_detail_list());
                ffi::vector_clear_4(ffi::global_asset_detail_list_load_flags());
                ffi::vector_clear_5(ffi::global_asset_detail_list_ref_count());
                ffi::vector_clear_6(ffi::global_asset_detail_list_load_warning());
                *ffi::global_asset_detail_list_type().cast::<u32>() = 0i32 as u32;
                *ffi::global_asset_detail_title().cast::<Ptr>() =
                    c_text(c"Asset Load Warning List");
                {
                    let mut k_2: u64 = 0i32 as u64;
                    while k_2 < ffi::asset_manager_get_loaded_asset_count(assetmanager) {
                        {
                            if ffi::asset_manager_get_asset_load_warning(assetmanager, k_2 as u32) {
                                {
                                    let tmp_223 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::vector_push_back_3(
                                        ffi::global_asset_detail_list(),
                                        tmp_223.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                ffi::asset_manager_get_asset_name(
                                                    assetmanager,
                                                    k_2 as u32,
                                                ),
                                            );
                                        }),
                                    );
                                }
                                {
                                    let tmp_224 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_4(
                                        ffi::global_asset_detail_list_load_flags(),
                                        tmp_224.put(ffi::asset_manager_get_asset_hold_flags(
                                            assetmanager,
                                            k_2 as u32,
                                        )),
                                    );
                                }
                                {
                                    let tmp_225 = std::pin::pin!(Storage::<2>::new(None));
                                    ffi::vector_push_back_5(
                                        ffi::global_asset_detail_list_ref_count(),
                                        tmp_225.put(ffi::asset_manager_get_asset_ref_count(
                                            assetmanager,
                                            k_2 as u32,
                                        )),
                                    );
                                }
                                ffi::vector_push_back_6(
                                    ffi::global_asset_detail_list_load_warning(),
                                    ffi::asset_manager_get_asset_load_warning(
                                        assetmanager,
                                        k_2 as u32,
                                    ),
                                );
                            }
                        }
                        k_2 = k_2.wrapping_add(1u64);
                    }
                }
            }
            crate::gui::dimgui::format::text(format!(
                "Assets held (Likely Preloaded): {}",
                ffi::asset_manager_get_asset_hold_count(assetmanager)
            ));
            if ffi::im_gui_is_item_clicked() {
                ffi::vector_clear_3(ffi::global_asset_detail_list());
                ffi::vector_clear_4(ffi::global_asset_detail_list_load_flags());
                ffi::vector_clear_5(ffi::global_asset_detail_list_ref_count());
                ffi::vector_clear_6(ffi::global_asset_detail_list_load_warning());
                *ffi::global_asset_detail_list_type().cast::<u32>() = 0i32 as u32;
                *ffi::global_asset_detail_title().cast::<Ptr>() = c_text(c"Assets held");
                {
                    let mut k_3: u64 = 0i32 as u64;
                    while k_3 < ffi::asset_manager_get_loaded_asset_count(assetmanager) {
                        {
                            if ffi::asset_manager_get_asset_hold_flags(assetmanager, k_3 as u32)
                                != 0u32
                            {
                                {
                                    let tmp_226 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::vector_push_back_3(
                                        ffi::global_asset_detail_list(),
                                        tmp_226.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                ffi::asset_manager_get_asset_name(
                                                    assetmanager,
                                                    k_3 as u32,
                                                ),
                                            );
                                        }),
                                    );
                                }
                                {
                                    let tmp_227 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_4(
                                        ffi::global_asset_detail_list_load_flags(),
                                        tmp_227.put(ffi::asset_manager_get_asset_hold_flags(
                                            assetmanager,
                                            k_3 as u32,
                                        )),
                                    );
                                }
                                {
                                    let tmp_228 = std::pin::pin!(Storage::<2>::new(None));
                                    ffi::vector_push_back_5(
                                        ffi::global_asset_detail_list_ref_count(),
                                        tmp_228.put(ffi::asset_manager_get_asset_ref_count(
                                            assetmanager,
                                            k_3 as u32,
                                        )),
                                    );
                                }
                                ffi::vector_push_back_6(
                                    ffi::global_asset_detail_list_load_warning(),
                                    ffi::asset_manager_get_asset_load_warning(
                                        assetmanager,
                                        k_3 as u32,
                                    ),
                                );
                            }
                        }
                        k_3 = k_3.wrapping_add(1u64);
                    }
                }
            }
            let mut tot: i32 = 0i32;
            {
                let mut i_22: i32 = 1i32;
                while i_22 < (ASSET_TYPE_FINAL as i32) {
                    {
                        let c: i32 =
                            ffi::asset_manager_get_asset_type_count(assetmanager, i_22 as u32);
                        crate::gui::dimgui::format::text(format!(
                            "Active {}: {}",
                            crate::gui::controls::string(ffi::get_asset_type_string(i_22 as u32)),
                            c
                        ));
                        tot = tot.wrapping_add(c);
                        if ffi::im_gui_is_item_clicked() {
                            ffi::vector_clear_3(ffi::global_asset_detail_list());
                            ffi::vector_clear_4(ffi::global_asset_detail_list_load_flags());
                            ffi::vector_clear_5(ffi::global_asset_detail_list_ref_count());
                            ffi::vector_clear_6(ffi::global_asset_detail_list_load_warning());
                            *ffi::global_asset_detail_list_type().cast::<u32>() = i_22 as u32;
                            *ffi::global_asset_detail_title().cast::<Ptr>() =
                                c_text(c"Dump insight to loaded AssetType");
                            {
                                let mut k_4: u64 = 0i32 as u64;
                                while k_4 < ffi::asset_manager_get_loaded_asset_count(assetmanager)
                                {
                                    {
                                        if (ffi::asset_manager_get_asset_type(
                                            assetmanager,
                                            k_4 as u32,
                                        ) as i32)
                                            == ((i_22 as u32) as i32)
                                        {
                                            {
                                                let tmp_229 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::vector_push_back_3(
                                                    ffi::global_asset_detail_list(),
                                                    tmp_229.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            ffi::asset_manager_get_asset_name(
                                                                assetmanager,
                                                                k_4 as u32,
                                                            ),
                                                        );
                                                    }),
                                                );
                                            }
                                            {
                                                let tmp_230 =
                                                    std::pin::pin!(Storage::<4>::new(None));
                                                ffi::vector_push_back_4(
                                                    ffi::global_asset_detail_list_load_flags(),
                                                    tmp_230.put(
                                                        ffi::asset_manager_get_asset_hold_flags(
                                                            assetmanager,
                                                            k_4 as u32,
                                                        ),
                                                    ),
                                                );
                                            }
                                            {
                                                let tmp_231 =
                                                    std::pin::pin!(Storage::<2>::new(None));
                                                ffi::vector_push_back_5(
                                                    ffi::global_asset_detail_list_ref_count(),
                                                    tmp_231.put(
                                                        ffi::asset_manager_get_asset_ref_count(
                                                            assetmanager,
                                                            k_4 as u32,
                                                        ),
                                                    ),
                                                );
                                            }
                                            ffi::vector_push_back_6(
                                                ffi::global_asset_detail_list_load_warning(),
                                                ffi::asset_manager_get_asset_load_warning(
                                                    assetmanager,
                                                    k_4 as u32,
                                                ),
                                            );
                                        }
                                    }
                                    k_4 = k_4.wrapping_add(1u64);
                                }
                            }
                        }
                    }
                    i_22 = i_22.wrapping_add(1i32);
                }
            }
            crate::gui::dimgui::format::text(format!("Total Sanity Check: {}", tot));
            if view::elements::<32>(ffi::global_asset_detail_list()).len() > (0i32 as u64) {
                ffi::im_gui_separator();
                crate::gui::dimgui::format::text(format!(
                    "{}: {}",
                    crate::gui::controls::string(*ffi::global_asset_detail_title().cast::<Ptr>()),
                    crate::gui::controls::string(ffi::get_asset_type_string(
                        *ffi::global_asset_detail_list_type().cast::<u32>()
                    ))
                ));
                if ffi::im_gui_is_item_clicked() {
                    ffi::vector_clear_3(ffi::global_asset_detail_list());
                    ffi::vector_clear_4(ffi::global_asset_detail_list_load_flags());
                    ffi::vector_clear_5(ffi::global_asset_detail_list_ref_count());
                    ffi::vector_clear_6(ffi::global_asset_detail_list_load_warning());
                }
                {
                    let mut i_23: u32 = 0i32 as u32;
                    while (i_23 as u64)
                        < view::elements::<32>(ffi::global_asset_detail_list()).len()
                    {
                        {
                            let mut second: Ptr = c_text(c"");
                            if ((*(view::elements::<4>(ffi::global_asset_detail_list_load_flags())
                                .get(i_23 as u64))
                            .cast::<u32>() as u64)
                                & 1u64.wrapping_shr(0i32 as u32))
                                != 0u64
                            {
                                {
                                    let tmp_232 = std::pin::pin!(Storage::<16>::new(None));
                                    ffi::im_gui_push_style_color(
                                        IM_GUI_COL_TEXT as i32,
                                        tmp_232.create(|dst| {
                                            ffi::init_im_vec4(
                                                dst, 0.1_f32, 0.9_f32, 0.1_f32, 1.0f32,
                                            );
                                        }),
                                    );
                                }
                                second = c_text(c" (Held by preloader)");
                            } else {
                                if (*(view::elements::<2>(
                                    ffi::global_asset_detail_list_ref_count(),
                                )
                                .get(i_23 as u64))
                                .cast::<u16>() as i32)
                                    == 0i32
                                {
                                    {
                                        let tmp_233 = std::pin::pin!(Storage::<16>::new(None));
                                        ffi::im_gui_push_style_color(
                                            IM_GUI_COL_TEXT as i32,
                                            tmp_233.create(|dst| {
                                                ffi::init_im_vec4(
                                                    dst,
                                                    0.9_f32,
                                                    0.1_f32,
                                                    0.1_f32,
                                                    1.0f32,
                                                );
                                            }),
                                        );
                                    }
                                } else {
                                    if {
                                        let tmp_234 = std::pin::pin!(Storage::<16>::new(None));
                                        ffi::bit_reference_as_bool(tmp_234.create(|dst| {
                                            ffi::vector_at_2(
                                                dst,
                                                ffi::global_asset_detail_list_load_warning(),
                                                i_23 as u64,
                                            );
                                        }))
                                    } {
                                        {
                                            let tmp_235 = std::pin::pin!(Storage::<16>::new(None));
                                            ffi::im_gui_push_style_color(
                                                IM_GUI_COL_TEXT as i32,
                                                tmp_235.create(|dst| {
                                                    ffi::init_im_vec4(
                                                        dst,
                                                        0.7_f32,
                                                        0.4_f32,
                                                        0.1_f32,
                                                        1.0f32,
                                                    );
                                                }),
                                            );
                                        }
                                        second = c_text(c" (Post Loadscreen Warning)");
                                    } else {
                                        {
                                            let tmp_236 = std::pin::pin!(Storage::<16>::new(None));
                                            ffi::im_gui_push_style_color(
                                                IM_GUI_COL_TEXT as i32,
                                                tmp_236.create(|dst| {
                                                    ffi::init_im_vec4(
                                                        dst, 1.0f32, 1.0f32, 1.0f32, 1.0f32,
                                                    );
                                                }),
                                            );
                                        }
                                    }
                                }
                            }
                            crate::gui::dimgui::format::text(format!(
                                "(refc: {}) {}{}",
                                *(view::elements::<2>(ffi::global_asset_detail_list_ref_count())
                                    .get(i_23 as u64))
                                .cast::<u16>() as i32,
                                crate::gui::controls::string(
                                    view::characters(
                                        view::elements::<32>(ffi::global_asset_detail_list())
                                            .get(i_23 as u64),
                                    )
                                    .first
                                ),
                                crate::gui::controls::string(second)
                            ));
                            ffi::im_gui_pop_style_color();
                        }
                        i_23 = i_23.wrapping_add(1u32);
                    }
                }
            }
            ffi::im_gui_separator();
            ffi::textures_draw_im_gui_debug(ffi::textures_instance());
            ffi::im_gui_separator();
            ffi::draw_audio_debug();
            ffi::im_gui_end();
        }
        if *ffi::global_show_log().cast::<bool>() {
            struct LogWindow {
                selection: [u32; 2],
                text: Vec<u8>,
                show_log_scrollbar: bool,
                show_log_spam: bool,
                show_log_debug: bool,
                show_log_info: bool,
                show_log_warning: bool,
                show_log_error: bool,
                do_lock: bool,
                do_pause: bool,
            }
            thread_local! {
                static LOG_WINDOW:std::cell::RefCell<LogWindow>=const{std::cell::RefCell::new(LogWindow{
                    selection:[0;2],text:Vec::new(),
            show_log_scrollbar:false,
            show_log_spam:false,
            show_log_debug:false,
            show_log_info:false,
            show_log_warning:true,
            show_log_error:true,
            do_lock:false,
            do_pause:false,

                })};
            }
            LOG_WINDOW.with_borrow_mut(|editor| {
                let mut do_pop_style: bool = false;
                let window_x_2: i32 = *ffi::graphics_instance()
                    .add(GRAPHICS_RENDER_DIMS)
                    .cast::<i32>();
                let window_y_2: i32 = *ffi::graphics_instance()
                    .add(GRAPHICS_RENDER_DIMS)
                    .wrapping_add(4)
                    .cast::<i32>();
                let mut w_flags_2: i32 = 0i32;
                if editor.do_lock {
                    {
                        let tmp_237 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::im_gui_push_style_color(
                            IM_GUI_COL_WINDOW_BG as i32,
                            tmp_237.create(|dst| {
                                ffi::init_im_vec4(dst, 1.0f32, 1.0f32, 1.0f32, 0.05_f32);
                            }),
                        );
                    }
                    do_pop_style = true;
                    {
                        let tmp_238 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_gui_set_next_window_pos_3(
                            tmp_238.create(|dst| {
                                ffi::init_im_vec2(
                                    dst,
                                    10_f32,
                                    ((window_y_2 as f32)
                                        - (ffi::im_gui_get_text_line_height() * 20_f32))
                                        - 10_f32,
                                );
                            }),
                            IM_GUI_COND_ALWAYS as i32,
                        );
                    }
                    {
                        let tmp_239 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_gui_set_next_window_size(
                            tmp_239.create(|dst| {
                                ffi::init_im_vec2(
                                    dst,
                                    (window_x_2 as f32) * 0.8_f32,
                                    ffi::im_gui_get_text_line_height() * 20_f32,
                                );
                            }),
                            IM_GUI_COND_ALWAYS as i32,
                        );
                    }
                    w_flags_2 = (((IM_GUI_WINDOW_FLAGS_NO_TITLE_BAR as i32)
                        | (IM_GUI_WINDOW_FLAGS_NO_RESIZE as i32))
                        | (IM_GUI_WINDOW_FLAGS_NO_MOVE as i32))
                        | (IM_GUI_WINDOW_FLAGS_NO_INPUTS as i32);
                } else {
                    {
                        let tmp_240 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_gui_set_next_window_size(
                            tmp_240.create(|dst| {
                                ffi::init_im_vec2(dst, 700_f32, 500_f32);
                            }),
                            IM_GUI_COND_FIRST_USE_EVER as i32,
                        );
                    }
                }
                ffi::im_gui_begin(c_text(c"Log"), ffi::global_show_log(), w_flags_2);
                {
                    let tmp_241 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_gui_begin_child(
                        c_text(c"settings"),
                        tmp_241.create(|dst| {
                            ffi::init_im_vec2(dst, 0i32 as f32, 20_f32);
                        }),
                    );
                }
                if (editor.do_pause as i32) == (false as i32) {
                    ffi::im_gui_checkbox(
                        c_text(c"Show Scrollbar"),
                        (&raw mut editor.show_log_scrollbar).cast::<u8>(),
                    );
                    ffi::im_gui_same_line_2();
                    ffi::im_gui_checkbox(
                        c_text(c"Info"),
                        (&raw mut editor.show_log_info).cast::<u8>(),
                    );
                    ffi::im_gui_same_line_2();
                    ffi::im_gui_checkbox(
                        c_text(c"Warnings"),
                        (&raw mut editor.show_log_warning).cast::<u8>(),
                    );
                    ffi::im_gui_same_line_2();
                    ffi::im_gui_checkbox(
                        c_text(c"Errors"),
                        (&raw mut editor.show_log_error).cast::<u8>(),
                    );
                    ffi::im_gui_same_line_2();
                    ffi::im_gui_checkbox(
                        c_text(c"Debug"),
                        (&raw mut editor.show_log_debug).cast::<u8>(),
                    );
                    ffi::im_gui_same_line_2();
                    ffi::im_gui_checkbox(
                        c_text(c"Spam"),
                        (&raw mut editor.show_log_spam).cast::<u8>(),
                    );
                    ffi::im_gui_same_line_2();
                    ffi::im_gui_checkbox(c_text(c"Lock"), (&raw mut editor.do_lock).cast::<u8>());
                    ffi::im_gui_same_line_2();
                }

                let visible = ((editor.show_log_spam as u32) * SPAM)
                    | ((editor.show_log_debug as u32) * DEBUG)
                    | ((editor.show_log_info as u32) * INFO)
                    | ((editor.show_log_warning as u32) * WARNING)
                    | ((editor.show_log_error as u32) * ERROR);
                if ffi::im_gui_checkbox(c_text(c"Pause"), (&raw mut editor.do_pause).cast::<u8>()) {
                    editor.text.clear();
                    editor.selection = [0; 2];
                    if editor.do_pause {
                        for row in crate::logging::logdata::snapshot(visible) {
                            editor
                                .text
                                .extend_from_slice(&row.text[..row.text.len() - 1]);
                        }
                        editor.text.push(0);
                    }
                }
                if editor.do_pause {
                    ffi::im_gui_same_line_2();
                    if ffi::im_gui_button(c_text(c"Copy Selection")) {
                        let [start, end] = editor
                            .selection
                            .map(|x| (x as usize).min(editor.text.len() - 1));
                        if start == end {
                            ffi::sdl_set_clipboard_text(editor.text.as_mut_ptr());
                        } else {
                            let mut selection =
                                editor.text[start.min(end)..start.max(end)].to_vec();
                            selection.push(0);
                            ffi::sdl_set_clipboard_text(selection.as_mut_ptr());
                        }
                    }
                }
                ffi::im_gui_end_child();
                w_flags_2 = 0i32;
                if (editor.show_log_scrollbar as i32) == (false as i32) {
                    w_flags_2 = w_flags_2 | (IM_GUI_WINDOW_FLAGS_NO_SCROLLBAR as i32);
                }
                {
                    let tmp_242 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_gui_begin_child_2(
                        c_text(c"Log body"),
                        tmp_242.create(|dst| {
                            ffi::init_im_vec2(dst, 0i32 as f32, 0i32 as f32);
                        }),
                        !editor.do_lock,
                        w_flags_2,
                    );
                }
                if editor.do_pause {
                    {
                        let tmp_243 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_gui_input_text_multiline_2(
                            c_text(c"log_edit"),
                            editor.text.as_mut_ptr(),
                            editor.text.len() as u64,
                            tmp_243.create(|dst| {
                                ffi::init_im_vec2(
                                    dst,
                                    1i32.wrapping_neg() as f32,
                                    1i32.wrapping_neg() as f32,
                                );
                            }),
                            (IM_GUI_INPUT_TEXT_FLAGS_READ_ONLY as i32)
                                | (IM_GUI_INPUT_TEXT_FLAGS_CALLBACK_ALWAYS as i32),
                            crate::gui::dimgui::dimgui::log_window_callback as *const () as Ptr,
                            editor.selection.as_mut_ptr().cast(),
                        );
                    }
                } else {
                    for row in crate::logging::logdata::snapshot(visible) {
                        let color = match row.severity {
                            INFO => Some([144u8, 192, 34]),
                            WARNING => Some([229, 220, 89]),
                            ERROR | FATAL => Some([255, 107, 104]),
                            _ => None,
                        };
                        if let Some([r, g, b]) = color {
                            let mut rgba =
                                [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0];
                            ffi::im_gui_push_style_color(
                                IM_GUI_COL_TEXT as i32,
                                rgba.as_mut_ptr().cast(),
                            );
                        }
                        crate::gui::imgui::text_unformatted(row.text.as_ptr().cast_mut());
                        if color.is_some() {
                            ffi::im_gui_pop_style_color();
                        }
                    }
                }
                if (editor.show_log_scrollbar as i32) == (false as i32) {
                    ffi::im_gui_set_scroll_y(ffi::im_gui_get_scroll_max_y());
                }
                ffi::im_gui_end_child();
                ffi::im_gui_end();
                if do_pop_style {
                    ffi::im_gui_pop_style_color();
                }
            });
        }
        if *ffi::global_show_warnings().cast::<bool>() {
            let w_flags_3: i32 = 0i32;
            ffi::im_gui_begin(c_text(c"Warnings"), ffi::global_show_warnings(), w_flags_3);
            if !scenegraph.is_null() {
                let k_buf_size_5: i32 = 1024i32;
                let buf_sanityerror: Ptr = ffi::stack_allocator_alloc(
                    ffi::global_alloc().add(ALLOCATION_STACK),
                    k_buf_size_5 as u64,
                );
                let buf_dispname: Ptr = ffi::stack_allocator_alloc(
                    ffi::global_alloc().add(ALLOCATION_STACK),
                    k_buf_size_5 as u64,
                );
                {
                    let range3_4: Ptr = scenegraph.add(SCENE_GRAPH_SANITY_LIST);
                    let mut begin3_4: Ptr = range3_4;
                    let end3_4: Ptr = range3_4.wrapping_offset((64i64 as isize) * 12);
                    while begin3_4 != end3_4 {
                        {
                            let sanity: Ptr = begin3_4;
                            {
                                if ffi::object_sanity_state_valid(sanity)
                                    && ((ffi::object_sanity_state_ok(sanity) as i32)
                                        == (false as i32))
                                {
                                    let obj_8: Ptr = ffi::scene_graph_get_object_from_id(
                                        scenegraph,
                                        ffi::object_sanity_state_get_id(sanity),
                                    );
                                    if !obj_8.is_null() {
                                        ffi::object_get_display_name(
                                            obj_8,
                                            buf_dispname,
                                            k_buf_size_5,
                                        );
                                        let mut node_flags_2: i32 = 0u64 as i32;
                                        if ffi::object_selected(obj_8) != 0u32 {
                                            node_flags_2 = node_flags_2
                                                | (IM_GUI_TREE_NODE_FLAGS_SELECTED as i32);
                                        }
                                        node_flags_2 =
                                            node_flags_2 | (IM_GUI_TREE_NODE_FLAGS_LEAF as i32);
                                        ffi::im_gui_push_id(ffi::object_get_id(obj_8));
                                        let color_7_storage =
                                            std::pin::pin!(Storage::<16>::new(None));
                                        let color_7 = color_7_storage.create(|dst| {
                                            ffi::get_obj_color(obj_8).store(dst);
                                        });
                                        {
                                            let tmp_248 = std::pin::pin!(Storage::<16>::new(None));
                                            ffi::im_gui_push_style_color(
                                                IM_GUI_COL_TEXT as i32,
                                                tmp_248.create(|dst| {
                                                    ffi::init_im_vec4(
                                                        dst,
                                                        *(color_7.wrapping_offset(
                                                            (0i32 as isize).wrapping_mul(4),
                                                        ))
                                                        .cast::<f32>(),
                                                        *(color_7.wrapping_offset(
                                                            (1i32 as isize).wrapping_mul(4),
                                                        ))
                                                        .cast::<f32>(),
                                                        *(color_7.wrapping_offset(
                                                            (2i32 as isize).wrapping_mul(4),
                                                        ))
                                                        .cast::<f32>(),
                                                        *(color_7.wrapping_offset(
                                                            (3i32 as isize).wrapping_mul(4),
                                                        ))
                                                        .cast::<f32>(),
                                                    );
                                                }),
                                            );
                                        }
                                        {
                                            let mut k_5: u32 = 0i32 as u32;
                                            while k_5
                                                < ffi::object_sanity_state_get_error_count(sanity)
                                            {
                                                {
                                                    ffi::object_sanity_state_get_error(
                                                        sanity,
                                                        k_5,
                                                        buf_sanityerror,
                                                        k_buf_size_5 as u32,
                                                    );
                                                    let node_open_3: bool =
                                                        crate::gui::dimgui::format::tree_flags(
                                                            c_text(c""),
                                                            node_flags_2,
                                                            format!(
                                                                "{} ({}): {}",
                                                                ffi::object_sanity_state_get_id(
                                                                    sanity
                                                                ),
                                                                crate::gui::controls::string(
                                                                    buf_dispname
                                                                ),
                                                                crate::gui::controls::string(
                                                                    buf_sanityerror
                                                                )
                                                            ),
                                                        );
                                                    if node_open_3 {
                                                        ffi::im_gui_tree_pop();
                                                    }
                                                }
                                                k_5 = k_5.wrapping_add(1u32);
                                            }
                                        }
                                        ffi::im_gui_pop_style_color_2(1i32);
                                        ffi::im_gui_pop_id();
                                        if ffi::im_gui_is_item_clicked() {
                                            ffi::scene_graph_unselect_all(scenegraph);
                                            ffi::object_select(obj_8, true);
                                        }
                                    }
                                }
                            }
                        }
                        begin3_4 = begin3_4.wrapping_offset((1i32 as isize) * 12);
                    }
                }
                ffi::stack_allocator_free(ffi::global_alloc().add(ALLOCATION_STACK), buf_dispname);
                ffi::stack_allocator_free(
                    ffi::global_alloc().add(ALLOCATION_STACK),
                    buf_sanityerror,
                );
            }
            ffi::im_gui_end();
        }
        static ONCE_ACTIVE_ASDEBUGGER_CONTEXT: OnceValue<8> = OnceValue::new(None);
        let active_asdebugger_context = ONCE_ACTIVE_ASDEBUGGER_CONTEXT.get(|dst| {
            *dst.cast::<Ptr>() = NULL;
        });
        if *ffi::global_show_asdebugger_contexts().cast::<bool>() {
            {
                let tmp_249 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_size(
                    tmp_249.create(|dst| {
                        ffi::init_im_vec2(dst, 640.0f32, 480.0f32);
                    }),
                    IM_GUI_COND_FIRST_USE_EVER as i32,
                );
            }
            ffi::im_gui_begin_2(
                c_text(c"AS debugger contexts"),
                ffi::global_show_asdebugger_contexts(),
            );
            static ONCE_DEBUG_BUFFER: OnceValue<256> = OnceValue::new(None);
            let debug_buffer = ONCE_DEBUG_BUFFER.get(|dst| {
                copy_bytes(c_text(c"somefile.as:123"), dst, 16);
            });
            ffi::im_gui_input_text_2(c_text(c"##Breakpoint"), debug_buffer, 256i32 as u64);
            ffi::im_gui_same_line_2();
            if ffi::im_gui_button(c_text(c"Set breakpoint")) {
                {
                    let mut i_26: u64 = 0i32 as u64;
                    while i_26 < ffi::strlen(debug_buffer) {
                        {
                            if (*(array_element::<1>(debug_buffer, i_26 as isize)).cast::<i8>()
                                as i32)
                                == (58i8 as i32)
                            {
                                *(array_element::<1>(debug_buffer, i_26 as isize)).cast::<i8>() =
                                    0i8;
                                let line: i32 = ffi::atoi(array_element::<1>(
                                    debug_buffer,
                                    i_26.wrapping_add(1i32 as u64) as isize,
                                ));
                                ffi::as_debugger_add_global_breakpoint(debug_buffer, line);
                            }
                        }
                        i_26 = i_26.wrapping_add(1u64);
                    }
                }
            }
            crate::gui::dimgui::format::text("File breakpoints");
            let global_breakpoints_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_13)));
            let global_breakpoints = global_breakpoints_storage.create(|dst| {
                ffi::init_vector_7(dst, ffi::as_debugger_get_global_breakpoints());
            });
            {
                let range2_2: Ptr = global_breakpoints;
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<40>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let global_breakpoint: Ptr = view::cursor(begin2_2);
                        {
                            let buffer_6_storage = std::pin::pin!(Storage::<256>::new(None));
                            let buffer_6 = buffer_6_storage.zeroed();
                            ffi::sprintf_3(
                                buffer_6,
                                c_text(c"%s:%d"),
                                view::characters(global_breakpoint.add(PAIR_FIRST_7)).first,
                                *global_breakpoint.add(PAIR_SECOND_8).cast::<i32>(),
                            );
                            if ffi::im_gui_button(buffer_6) {
                                ffi::as_debugger_remove_global_breakpoint(
                                    view::characters(global_breakpoint.add(PAIR_FIRST_7)).first,
                                    *global_breakpoint.add(PAIR_SECOND_8).cast::<i32>(),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2_2, 40);
                }
            }
            ffi::im_gui_separator();
            crate::gui::dimgui::format::text("Active contexts");
            let active_contexts: Ptr = ffi::as_debugger_get_active_contexts();
            {
                let mut i_27: u64 = 0i32 as u64;
                while i_27 < view::elements::<8>(active_contexts).len() {
                    {
                        ffi::im_gui_push_id(i_27 as i32);
                        if ffi::im_gui_button(ffi::path_get_original_path(
                            (*(view::elements::<8>(active_contexts).get(i_27)).cast::<Ptr>())
                                .add(AS_CONTEXT_CURRENT_SCRIPT),
                        )) {
                            *active_asdebugger_context.cast::<Ptr>() =
                                *(view::elements::<8>(active_contexts).get(i_27)).cast::<Ptr>();
                        }
                        ffi::im_gui_pop_id();
                    }
                    i_27 = i_27.wrapping_add(1u64);
                }
            }
            ffi::im_gui_end();
        }
        if *active_asdebugger_context.cast::<Ptr>() != NULL {
            let active_contexts_2: Ptr = ffi::as_debugger_get_active_contexts();
            // Contexts may disappear whenever
            if {
                let tmp_250 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_251 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_252 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_253 = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(tmp_252.create(|dst| {
                    ffi::std_find(
                        dst,
                        tmp_250.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(active_contexts_2).first);
                        }),
                        tmp_251.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(active_contexts_2).last);
                        }),
                        active_asdebugger_context,
                    );
                })) == view::cursor(tmp_253.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(active_contexts_2).last);
                }))
            } {
                *active_asdebugger_context.cast::<Ptr>() = NULL;
            } else {
                let mut is_open: bool = true;
                {
                    let tmp_254 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_gui_set_next_window_size(
                        tmp_254.create(|dst| {
                            ffi::init_im_vec2(dst, 1024.0f32, 768.0f32);
                        }),
                        IM_GUI_COND_FIRST_USE_EVER as i32,
                    );
                }
                ffi::im_gui_begin_2(
                    c_text(c"AS debugger preview"),
                    (&raw mut is_open).cast::<u8>(),
                );
                let script: Ptr = ffi::script_file_util_get_script_file(
                    (*active_asdebugger_context.cast::<Ptr>()).add(AS_CONTEXT_CURRENT_SCRIPT),
                );
                let mut file_name: Ptr = ffi::path_get_full_path(script.add(SCRIPT_FILE_FILE_PATH));
                let mut last_slash: u64 = 0i32 as u64;
                {
                    let mut i_28: u64 = 0i32 as u64;
                    while i_28 < ffi::strlen(file_name) {
                        {
                            if ((*(array_element::<1>(file_name, i_28 as isize)).cast::<i8>()
                                as i32)
                                == (92i8 as i32))
                                || ((*(array_element::<1>(file_name, i_28 as isize)).cast::<i8>()
                                    as i32)
                                    == (47i8 as i32))
                            {
                                last_slash = i_28;
                            }
                        }
                        i_28 = i_28.wrapping_add(1u64);
                    }
                }
                file_name =
                    file_name.wrapping_offset(last_slash.wrapping_add(1i32 as u64) as isize);
                crate::gui::dimgui::format::text(crate::gui::controls::string(file_name));
                let script_source: Ptr = script.add(SCRIPT_FILE_UNEXPANDED_CONTENTS);
                let mut start_index: i32 = 0i32;
                let mut end_index: i32 = 0i32;
                {
                    let tmp_255 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_gui_begin_child_2(
                        c_text(c"ASSourceMain"),
                        tmp_255.create(|dst| {
                            ffi::init_im_vec2(dst, 0i32 as f32, 0i32 as f32);
                        }),
                        false,
                        0i32,
                    );
                }
                {
                    let tmp_256 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::im_gui_push_style_color(
                        IM_GUI_COL_BUTTON as i32,
                        tmp_256.create(|dst| {
                            ffi::init_im_vec4(dst, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
                        }),
                    );
                }
                ffi::im_gui_columns(2i32);
                let mut line_nr: i32 = 1i32;
                let max_line_length: i32 = 255i32;
                let line_2_storage = std::pin::pin!(Storage::<256>::new(None));
                let line_2 = line_2_storage.zeroed();
                let breakpoints: Ptr = ffi::as_debugger_get_breakpoints(
                    (*active_asdebugger_context.cast::<Ptr>()).add(AS_CONTEXT_DBG),
                    file_name,
                );
                {
                    let tmp_257 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_gui_push_style_var_2(
                        IM_GUI_STYLE_VAR_BUTTON_TEXT_ALIGN as i32,
                        tmp_257.create(|dst| {
                            ffi::init_im_vec2(dst, 0.0f32, 0.5f32);
                        }),
                    );
                }
                {
                    let tmp_258 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_gui_push_style_var_2(
                        IM_GUI_STYLE_VAR_FRAME_PADDING as i32,
                        tmp_258.create(|dst| {
                            ffi::init_im_vec2(dst, 0.0f32, 0.0f32);
                        }),
                    );
                }
                while end_index != (view::characters(script_source).len() as i32) {
                    {
                        end_index = crate::math::scalar::minimum::<u64>(
                            ffi::basic_string_find(script_source, 10i8, start_index as u64),
                            view::characters(script_source).len(),
                        ) as i32;
                    }
                    let copy_length: i32 = {
                        crate::math::scalar::minimum::<i32>(
                            max_line_length,
                            end_index.wrapping_sub(start_index),
                        )
                    };
                    ffi::memcpy(
                        line_2,
                        (view::characters(script_source).first)
                            .wrapping_offset(start_index as isize),
                        copy_length as u64,
                    );
                    *(array_element::<1>(line_2, copy_length as isize)).cast::<i8>() = 0i8;
                    start_index = end_index.wrapping_add(1i32);
                    let mut is_breakpoint: bool = false;
                    if breakpoints != NULL {
                        {
                            let range5_7: Ptr = breakpoints;
                            let begin5_7_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin5_7 = begin5_7_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range5_7).first);
                            });
                            let end5_7_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end5_7 = end5_7_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range5_7).last);
                            });
                            'cycle_80: while view::cursor(begin5_7) != view::cursor(end5_7) {
                                {
                                    let breakpoint: i32 = *view::cursor(begin5_7).cast::<i32>();
                                    {
                                        if breakpoint == line_nr {
                                            is_breakpoint = true;
                                            break 'cycle_80;
                                        }
                                    }
                                }
                                view::advance_cursor(begin5_7, 4);
                            }
                        }
                    }
                    if is_breakpoint {
                        {
                            let tmp_262 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::im_gui_push_style_color(
                                IM_GUI_COL_BUTTON as i32,
                                tmp_262.create(|dst| {
                                    ffi::init_im_vec4(dst, 0.8_f32, 0.0f32, 0.0f32, 0.5f32);
                                }),
                            );
                        }
                    }
                    crate::gui::dimgui::format::text(format!("{}", line_nr));
                    ffi::im_gui_next_column();
                    ffi::im_gui_push_id(line_nr);
                    ffi::im_gui_set_column_offset(1i32.wrapping_neg(), 36_f32);
                    if {
                        let tmp_263 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_gui_button_ex(
                            line_2,
                            tmp_263.create(|dst| {
                                ffi::init_im_vec2(
                                    dst,
                                    ffi::im_gui_get_window_width() - 36_f32,
                                    0i32 as f32,
                                );
                            }),
                            IM_GUI_BUTTON_FLAGS_ALIGN_TEXT_BASE_LINE as i32,
                        )
                    } {
                        ffi::as_debugger_toggle_breakpoint(
                            (*active_asdebugger_context.cast::<Ptr>()).add(AS_CONTEXT_DBG),
                            file_name,
                            line_nr,
                        );
                    }
                    ffi::im_gui_next_column();
                    ffi::im_gui_pop_id();
                    if is_breakpoint {
                        ffi::im_gui_pop_style_color();
                    }
                    line_nr = line_nr.wrapping_add(1i32);
                }
                ffi::im_gui_pop_style_var_2(2i32);
                ffi::im_gui_pop_style_color();
                ffi::im_gui_end_child();
                ffi::im_gui_end();
                if !is_open {
                    *active_asdebugger_context.cast::<Ptr>() = NULL;
                }
            }
        }
        if *ffi::global_show_asprofiler().cast::<bool>() {
            {
                let tmp_264 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_size(
                    tmp_264.create(|dst| {
                        ffi::init_im_vec2(dst, 640.0f32, 480.0f32);
                    }),
                    IM_GUI_COND_FIRST_USE_EVER as i32,
                );
            }
            ffi::im_gui_begin_2(c_text(c"AS profiler"), ffi::global_show_asprofiler());
            ffi::im_gui_separator();
            crate::gui::dimgui::format::text("Active contexts");
            let active_contexts_3: Ptr = ffi::as_profiler_get_active_contexts();
            {
                let mut i_29: u64 = 0i32 as u64;
                while i_29 < view::elements::<8>(active_contexts_3).len() {
                    {
                        ffi::im_gui_push_id(i_29 as i32);
                        if ffi::im_gui_checkbox(
                            ffi::path_get_original_path(
                                (*(view::elements::<8>(active_contexts_3).get(i_29)).cast::<Ptr>())
                                    .add(AS_CONTEXT_CURRENT_SCRIPT),
                            ),
                            ((*(view::elements::<8>(active_contexts_3).get(i_29)).cast::<Ptr>())
                                .add(AS_CONTEXT_PROFILER))
                            .add(AS_PROFILER_ENABLED),
                        ) {}
                        ffi::im_gui_pop_id();
                    }
                    i_29 = i_29.wrapping_add(1u64);
                }
            }
            ffi::im_gui_separator();
            crate::gui::dimgui::format::text("Times in microseconds");
            crate::gui::dimgui::format::text(format!(
                "Showing history over {:.2} seconds",
                ((ffi::as_profiler_get_max_window_size()
                    .wrapping_mul(ffi::as_profiler_get_max_time_history_size())
                    as f32)
                    / 120.0f32) as f64
            ));
            crate::gui::dimgui::format::text(format!(
                "Each time point is calculated by taking the max time over {} frames",
                ffi::as_profiler_get_max_window_size()
            ));
            crate::gui::dimgui::format::text(
                "Times may appear to be lagging because not all functions are called each frame",
            );
            {
                let range2_3: Ptr = active_contexts_3;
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
                        let active_context: Ptr = *view::cursor(begin2_3).cast::<Ptr>();
                        {
                            if *active_context
                                .add(AS_CONTEXT_PROFILER)
                                .add(AS_PROFILER_ENABLED)
                                .cast::<bool>()
                            {
                                ffi::as_profiler_draw(active_context.add(AS_CONTEXT_PROFILER));
                            }
                        }
                    }
                    view::advance_cursor(begin2_3, 8);
                }
            }
            ffi::im_gui_end();
        }
        if *ffi::global_show_graphics_debug_disable_menu().cast::<bool>() {
            {
                let tmp_265 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_size(
                    tmp_265.create(|dst| {
                        ffi::init_im_vec2(dst, 640.0f32, 480.0f32);
                    }),
                    IM_GUI_COND_FIRST_USE_EVER as i32,
                );
            }
            ffi::im_gui_begin_2(
                c_text(c"Graphics Debug Disable"),
                ffi::global_show_graphics_debug_disable_menu(),
            );
            crate::gui::dimgui::format::text(
                "Warning: Messing with these will likely crash your game.",
            );
            crate::gui::dimgui::format::text("These settings are not saved across runs.");
            if ffi::im_gui_button(c_text(c"Enable All")) {
                *ffi::global_g_debug_runtime_disable_blood_surface_pre_draw().cast::<bool>() =
                    false;
                *ffi::global_g_debug_runtime_disable_debug_draw().cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_debug_ribbon_draw().cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_decal_object_draw().cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_decal_object_pre_draw_frame().cast::<bool>() =
                    false;
                *ffi::global_g_debug_runtime_disable_detail_object_surface_draw().cast::<bool>() =
                    false;
                *ffi::global_g_debug_runtime_disable_detail_object_surface_pre_draw()
                    .cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_dynamic_light_object_draw().cast::<bool>() =
                    false;
                *ffi::global_g_debug_runtime_disable_env_object_draw().cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_env_object_draw_depth_map().cast::<bool>() =
                    false;
                *ffi::global_g_debug_runtime_disable_env_object_draw_detail_object_instances()
                    .cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_env_object_draw_instances().cast::<bool>() =
                    false;
                *ffi::global_g_debug_runtime_disable_env_object_draw_instances_transparent()
                    .cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_env_object_pre_draw_camera().cast::<bool>() =
                    false;
                *ffi::global_g_debug_runtime_disable_flares_draw().cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_gpu_particle_field_draw().cast::<bool>() =
                    false;
                *ffi::global_g_debug_runtime_disable_group_pre_draw_camera().cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_group_pre_draw_frame().cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_hotspot_draw().cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_hotspot_pre_draw_frame().cast::<bool>() =
                    false;
                *ffi::global_g_debug_runtime_disable_item_object_draw().cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_item_object_draw_depth_map().cast::<bool>() =
                    false;
                *ffi::global_g_debug_runtime_disable_item_object_pre_draw_frame().cast::<bool>() =
                    false;
                *ffi::global_g_debug_runtime_disable_morph_target_pre_draw_camera()
                    .cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_movement_object_draw().cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_movement_object_draw_depth_map()
                    .cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_movement_object_pre_draw_camera()
                    .cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_movement_object_pre_draw_frame()
                    .cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_navmesh_connection_object_draw()
                    .cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_navmesh_hint_object_draw().cast::<bool>() =
                    false;
                *ffi::global_g_debug_runtime_disable_particle_draw().cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_particle_system_draw().cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_pathpoint_object_draw().cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_placeholder_object_draw().cast::<bool>() =
                    false;
                *ffi::global_g_debug_runtime_disable_reflection_capture_object_draw()
                    .cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_rigged_object_draw().cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_rigged_object_pre_draw_camera()
                    .cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_rigged_object_pre_draw_frame()
                    .cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_scene_graph_draw().cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_scene_graph_draw_depth_map().cast::<bool>() =
                    false;
                *ffi::global_g_debug_runtime_disable_scene_graph_prepare_lights_and_decals()
                    .cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_sky_draw().cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_terrain_object_draw_depth_map()
                    .cast::<bool>() = false;
                *ffi::global_g_debug_runtime_disable_terrain_object_draw_terrain().cast::<bool>() =
                    false;
                *ffi::global_g_debug_runtime_disable_terrain_object_pre_draw_camera()
                    .cast::<bool>() = false;
            }
            if ffi::im_gui_button(c_text(c"Disable Drawing Objects")) {
                *ffi::global_g_debug_runtime_disable_debug_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_debug_ribbon_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_decal_object_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_detail_object_surface_draw().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_dynamic_light_object_draw().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_env_object_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_env_object_draw_depth_map().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_env_object_draw_detail_object_instances()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_env_object_draw_instances().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_env_object_draw_instances_transparent()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_flares_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_gpu_particle_field_draw().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_hotspot_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_item_object_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_item_object_draw_depth_map().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_movement_object_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_movement_object_draw_depth_map()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_navmesh_connection_object_draw()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_navmesh_hint_object_draw().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_particle_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_particle_system_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_pathpoint_object_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_placeholder_object_draw().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_reflection_capture_object_draw()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_rigged_object_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_sky_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_terrain_object_draw_depth_map()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_terrain_object_draw_terrain().cast::<bool>() =
                    true;
            }
            if ffi::im_gui_button(c_text(c"Disable All")) {
                *ffi::global_g_debug_runtime_disable_blood_surface_pre_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_debug_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_debug_ribbon_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_decal_object_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_decal_object_pre_draw_frame().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_detail_object_surface_draw().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_detail_object_surface_pre_draw()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_dynamic_light_object_draw().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_env_object_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_env_object_draw_depth_map().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_env_object_draw_detail_object_instances()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_env_object_draw_instances().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_env_object_draw_instances_transparent()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_env_object_pre_draw_camera().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_flares_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_gpu_particle_field_draw().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_group_pre_draw_camera().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_group_pre_draw_frame().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_hotspot_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_hotspot_pre_draw_frame().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_item_object_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_item_object_draw_depth_map().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_item_object_pre_draw_frame().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_morph_target_pre_draw_camera()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_movement_object_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_movement_object_draw_depth_map()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_movement_object_pre_draw_camera()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_movement_object_pre_draw_frame()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_navmesh_connection_object_draw()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_navmesh_hint_object_draw().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_particle_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_particle_system_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_pathpoint_object_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_placeholder_object_draw().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_reflection_capture_object_draw()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_rigged_object_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_rigged_object_pre_draw_camera()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_rigged_object_pre_draw_frame()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_scene_graph_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_scene_graph_draw_depth_map().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_scene_graph_prepare_lights_and_decals()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_sky_draw().cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_terrain_object_draw_depth_map()
                    .cast::<bool>() = true;
                *ffi::global_g_debug_runtime_disable_terrain_object_draw_terrain().cast::<bool>() =
                    true;
                *ffi::global_g_debug_runtime_disable_terrain_object_pre_draw_camera()
                    .cast::<bool>() = true;
            }
            {
                let tmp_266 = std::pin::pin!(Storage::<16>::new(None));
                crate::gui::dimgui::format::colored(
                    tmp_266.create(|dst| {
                        ffi::init_im_vec4(dst, 1_f32, 1_f32, 0i32 as f32, 1_f32);
                    }),
                    "Individual options",
                );
            }
            ffi::im_gui_begin_child_3(c_text(c"Scrolling"));
            ffi::im_gui_checkbox(
                c_text(c"Disable Scene Graph Draw"),
                ffi::global_g_debug_runtime_disable_scene_graph_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Scene Graph Draw Depth Map"),
                ffi::global_g_debug_runtime_disable_scene_graph_draw_depth_map(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Scene Graph Prepare Lights And Decals"),
                ffi::global_g_debug_runtime_disable_scene_graph_prepare_lights_and_decals(),
            );
            ffi::im_gui_separator();
            ffi::im_gui_checkbox(
                c_text(c"Disable Debug Draw"),
                ffi::global_g_debug_runtime_disable_debug_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Debug Ribbon Draw"),
                ffi::global_g_debug_runtime_disable_debug_ribbon_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Decal Object Draw"),
                ffi::global_g_debug_runtime_disable_decal_object_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Detail Object Surface Draw"),
                ffi::global_g_debug_runtime_disable_detail_object_surface_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Dynamic Light Object Draw"),
                ffi::global_g_debug_runtime_disable_dynamic_light_object_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Env Object Draw"),
                ffi::global_g_debug_runtime_disable_env_object_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Env Object Draw Depth Map"),
                ffi::global_g_debug_runtime_disable_env_object_draw_depth_map(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Env Object Draw Detail Object Instances"),
                ffi::global_g_debug_runtime_disable_env_object_draw_detail_object_instances(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Env Object Draw Instances"),
                ffi::global_g_debug_runtime_disable_env_object_draw_instances(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Env Object Draw Instances Transparent"),
                ffi::global_g_debug_runtime_disable_env_object_draw_instances_transparent(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Flares Draw"),
                ffi::global_g_debug_runtime_disable_flares_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Gpu Particle Field Draw"),
                ffi::global_g_debug_runtime_disable_gpu_particle_field_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Hotspot Draw"),
                ffi::global_g_debug_runtime_disable_hotspot_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Item Object Draw"),
                ffi::global_g_debug_runtime_disable_item_object_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Item Object Draw Depth Map"),
                ffi::global_g_debug_runtime_disable_item_object_draw_depth_map(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Movement Object Draw"),
                ffi::global_g_debug_runtime_disable_movement_object_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Movement Object Draw Depth Map"),
                ffi::global_g_debug_runtime_disable_movement_object_draw_depth_map(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Navmesh Connection Object Draw"),
                ffi::global_g_debug_runtime_disable_navmesh_connection_object_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Navmesh Hint Object Draw"),
                ffi::global_g_debug_runtime_disable_navmesh_hint_object_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Particle Draw"),
                ffi::global_g_debug_runtime_disable_particle_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Particle System Draw"),
                ffi::global_g_debug_runtime_disable_particle_system_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Pathpoint Object Draw"),
                ffi::global_g_debug_runtime_disable_pathpoint_object_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Placeholder Object Draw"),
                ffi::global_g_debug_runtime_disable_placeholder_object_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Reflection Capture Object Draw"),
                ffi::global_g_debug_runtime_disable_reflection_capture_object_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Rigged Object Draw"),
                ffi::global_g_debug_runtime_disable_rigged_object_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Sky Draw"),
                ffi::global_g_debug_runtime_disable_sky_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Terrain Object Draw Depth Map"),
                ffi::global_g_debug_runtime_disable_terrain_object_draw_depth_map(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Terrain Object Draw Terrain"),
                ffi::global_g_debug_runtime_disable_terrain_object_draw_terrain(),
            );
            ffi::im_gui_separator();
            ffi::im_gui_checkbox(
                c_text(c"Disable Blood Surface Pre-Draw"),
                ffi::global_g_debug_runtime_disable_blood_surface_pre_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Decal Object Pre-Draw Frame"),
                ffi::global_g_debug_runtime_disable_decal_object_pre_draw_frame(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Detail Object Surface Pre-Draw"),
                ffi::global_g_debug_runtime_disable_detail_object_surface_pre_draw(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Env Object Pre-Draw Camera"),
                ffi::global_g_debug_runtime_disable_env_object_pre_draw_camera(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Group Pre-Draw Camera"),
                ffi::global_g_debug_runtime_disable_group_pre_draw_camera(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Group Pre-Draw Frame"),
                ffi::global_g_debug_runtime_disable_group_pre_draw_frame(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Hotspot Pre-Draw Frame"),
                ffi::global_g_debug_runtime_disable_hotspot_pre_draw_frame(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Item Object Pre-Draw Frame"),
                ffi::global_g_debug_runtime_disable_item_object_pre_draw_frame(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Morph Target Pre-Draw Camera"),
                ffi::global_g_debug_runtime_disable_morph_target_pre_draw_camera(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Movement Object Pre-Draw Camera"),
                ffi::global_g_debug_runtime_disable_movement_object_pre_draw_camera(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Movement Object Pre-Draw Frame"),
                ffi::global_g_debug_runtime_disable_movement_object_pre_draw_frame(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Rigged Object Pre-Draw Camera"),
                ffi::global_g_debug_runtime_disable_rigged_object_pre_draw_camera(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Rigged Object Pre-Draw Frame"),
                ffi::global_g_debug_runtime_disable_rigged_object_pre_draw_frame(),
            );
            ffi::im_gui_checkbox(
                c_text(c"Disable Terrain Object Pre-Draw Camera"),
                ffi::global_g_debug_runtime_disable_terrain_object_pre_draw_camera(),
            );
            ffi::im_gui_end_child();
            ffi::im_gui_end();
        }
        if *ffi::global_show_sound().cast::<bool>() {
            {
                let tmp_267 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_size(
                    tmp_267.create(|dst| {
                        ffi::init_im_vec2(dst, 400.0f32, 300.0f32);
                    }),
                    IM_GUI_COND_FIRST_USE_EVER as i32,
                );
            }
            ffi::im_gui_begin_2(c_text(c"Sound"), ffi::global_show_sound());
            ffi::im_gui_end();
        }
        if *ffi::global_show_input_debug().cast::<bool>() {
            {
                let tmp_268 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_size(
                    tmp_268.create(|dst| {
                        ffi::init_im_vec2(dst, 400.0f32, 300.0f32);
                    }),
                    IM_GUI_COND_FIRST_USE_EVER as i32,
                );
            }
            ffi::im_gui_begin_2(c_text(c"Input Debug"), ffi::global_show_input_debug());
            let open_joysticks: Ptr = ffi::input_get_open_joysticks(ffi::input_instance());
            let controlled_movementobjects_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_14)));
            let controlled_movementobjects = controlled_movementobjects_storage.create(|dst| {
                ffi::init_vector_8(dst);
            });
            let controllable_movement_objects_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_14)));
            let controllable_movement_objects =
                controllable_movement_objects_storage.create(|dst| {
                    ffi::init_vector_8(dst);
                });
            if scenegraph != NULL {
                {
                    let tmp_269 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_14)));
                    ffi::vector_assign(
                        controlled_movementobjects,
                        tmp_269.create(|dst| {
                            ffi::scene_graph_get_controlled_movement_objects(dst, scenegraph);
                        }),
                    );
                }
                {
                    let tmp_270 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_14)));
                    ffi::vector_assign(
                        controllable_movement_objects,
                        tmp_270.create(|dst| {
                            ffi::scene_graph_get_controllable_movement_objects(dst, scenegraph);
                        }),
                    );
                }
            }
            let render_movement_object_storage = std::pin::pin!(Storage::<1>::new(None));
            let render_movement_object = render_movement_object_storage.create(|dst| {
                {
                    zero_bytes(dst, 1);
                };
            });
            let render_controlled_movement_object_storage =
                std::pin::pin!(Storage::<16>::new(None));
            let render_controlled_movement_object = render_controlled_movement_object_storage
                .create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(0).cast::<Ptr>() = controlled_movementobjects;
                        *dst.add(8).cast::<Ptr>() = render_movement_object;
                    };
                });
            crate::gui::dimgui::format::text("Input Sources");
            ffi::im_gui_separator();
            ffi::im_gui_indent(20.0f32);
            crate::gui::dimgui::format::text("Keyboard");
            crate::gui::dimgui::format::text("player_input: 0");
            draw_im_gui_render_controlled_movement_object(render_controlled_movement_object, 0i32);
            ffi::im_gui_separator();
            let joystick_subid: i32 = 0i32;
            ffi::im_gui_push_id_2(c_text(c"joystick_inputs"));
            {
                let range2_4: Ptr = open_joysticks;
                let begin2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_4 = begin2_4_storage.create(|dst| {
                    ffi::map_begin_8(dst, range2_4);
                });
                let end2_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_4 = end2_4_storage.create(|dst| {
                    ffi::map_end_9(dst, range2_4);
                });
                while ffi::std_different_14(begin2_4, end2_4) {
                    {
                        let joystick_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_pair_3)));
                        let joystick = joystick_storage.create(|dst| {
                            ffi::init_pair(dst, ffi::rb_tree_iterator_star_3(begin2_4));
                        });
                        {
                            ffi::im_gui_push_id(joystick_subid);
                            let sdl_joystick: Ptr =
                                *((ffi::reference_counter_get(joystick.add(PAIR_SECOND_9)))
                                    .add(JOYSTICK_STRUCT_SDL_JOYSTICK))
                                .cast::<Ptr>();
                            crate::gui::dimgui::format::text(format!(
                                "Gamepad #{}: \x22{}\x22",
                                *joystick.add(PAIR_FIRST_8).cast::<i32>(),
                                crate::gui::controls::string(ffi::sdl_joystick_name(sdl_joystick))
                            ));
                            crate::gui::dimgui::format::text(format!(
                                "player_input: {}",
                                *((ffi::reference_counter_get(joystick.add(PAIR_SECOND_9)))
                                    .add(JOYSTICK_STRUCT_PLAYER_INPUT))
                                .cast::<i32>()
                            ));
                            draw_im_gui_render_controlled_movement_object(
                                render_controlled_movement_object,
                                *((ffi::reference_counter_get(joystick.add(PAIR_SECOND_9)))
                                    .add(JOYSTICK_STRUCT_PLAYER_INPUT))
                                .cast::<i32>(),
                            );
                            ffi::im_gui_separator();
                            ffi::im_gui_pop_id();
                        }
                    }
                    ffi::rb_tree_iterator_next_6(begin2_4);
                }
            }
            ffi::im_gui_pop_id();
            ffi::im_gui_unindent(20.0f32);
            if ffi::online_is_active(online) {
                ffi::im_gui_push_id_2(c_text(c"virtual_sources"));
                crate::gui::dimgui::format::text("Virtual Sources");
                ffi::im_gui_indent(20.0f32);
                let mut mp_subid: i32 = 0i32;
                {
                    let range3_5: Ptr = (*online.add(ONLINE_ONLINE_SESSION).cast::<Ptr>())
                        .add(ONLINE_SESSION_PLAYER_STATES);
                    let begin3_5_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3_5 = begin3_5_storage.create(|dst| {
                        ffi::unordered_map_begin(dst, range3_5);
                    });
                    let end3_5_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3_5 = end3_5_storage.create(|dst| {
                        ffi::unordered_map_end(dst, range3_5);
                    });
                    while ffi::std_detail_different(begin3_5, end3_5) {
                        {
                            let it_3: Ptr = ffi::node_iterator_star(begin3_5);
                            {
                                if *it_3
                                    .add(PAIR_SECOND_10)
                                    .add(PLAYER_STATE_CONTROLLER_ID)
                                    .cast::<i32>()
                                    != 1i32.wrapping_neg()
                                {
                                    ffi::im_gui_push_id({
                                        let previous = mp_subid;
                                        mp_subid = mp_subid.wrapping_add(1i32);
                                        previous
                                    });
                                    crate::gui::dimgui::format::text(format!(
                                        "player_state: {}",
                                        *it_3.add(PAIR_FIRST_9).cast::<u32>()
                                    ));
                                    crate::gui::dimgui::format::text(format!(
                                        "player_input: {}",
                                        *it_3
                                            .add(PAIR_SECOND_10)
                                            .add(PLAYER_STATE_CONTROLLER_ID)
                                            .cast::<i32>()
                                    ));
                                    draw_im_gui_render_controlled_movement_object(
                                        render_controlled_movement_object,
                                        *it_3
                                            .add(PAIR_SECOND_10)
                                            .add(PLAYER_STATE_CONTROLLER_ID)
                                            .cast::<i32>(),
                                    );
                                    ffi::im_gui_separator();
                                    ffi::im_gui_pop_id();
                                }
                            }
                        }
                        ffi::node_iterator_next(begin3_5);
                    }
                }
                ffi::im_gui_pop_id();
                ffi::im_gui_unindent(20.0f32);
            }
            crate::gui::dimgui::format::text("Player Movement Objects");
            ffi::im_gui_indent(20.0f32);
            {
                let range2_5: Ptr = controllable_movement_objects;
                let begin2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_5 = begin2_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_5).first);
                });
                let end2_5_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_5 = end2_5_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_5).last);
                });
                while view::cursor(begin2_5) != view::cursor(end2_5) {
                    {
                        let mo: Ptr = *view::cursor(begin2_5).cast::<Ptr>();
                        {
                            draw_im_gui_render_movement_object(render_movement_object, mo);
                            ffi::im_gui_separator();
                        }
                    }
                    view::advance_cursor(begin2_5, 8);
                }
            }
            ffi::im_gui_unindent(20.0f32);
            ffi::im_gui_end();
        }
        if *ffi::global_show_pose().cast::<bool>() {
            let animation_path_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let animation_path = animation_path_storage.create(|dst| {
                ffi::init_basic_string(dst, c_text(c""));
            });
            let all_mods_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_15)));
            let all_mods = all_mods_storage.create(|dst| {
                ffi::mod_loading_get_all_mods(dst, ffi::mod_loading_instance());
            });
            ffi::im_gui_begin_2(c_text(c"Test pose"), ffi::global_show_pose());
            {
                let range2_6: Ptr = all_mods;
                let begin2_6_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_6 = begin2_6_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_6).first);
                });
                let end2_6_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_6 = end2_6_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_6).last);
                });
                while view::cursor(begin2_6) != view::cursor(end2_6) {
                    {
                        let m: Ptr = view::cursor(begin2_6);
                        {
                            {
                                let range3_6: Ptr = (*m.cast::<Ptr>()).add(MOD_INSTANCE_POSES);
                                let begin3_6_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_6 = begin3_6_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<323>(range3_6).first);
                                });
                                let end3_6_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_6 = end3_6_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<323>(range3_6).last);
                                });
                                while view::cursor(begin3_6) != view::cursor(end3_6) {
                                    {
                                        let p: Ptr = view::cursor(begin3_6);
                                        {
                                            if ffi::im_gui_button(
                                                ffi::fixed_string_as_const_char_3(p.add(POSE_NAME)),
                                            ) {
                                                ffi::basic_string_assign(
                                                    animation_path,
                                                    ffi::fixed_string_as_const_char_2(
                                                        p.add(POSE_PATH),
                                                    ),
                                                );
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_6, 323);
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2_6, 8);
                }
            }
            ffi::im_gui_end();
            let scene_graph_2: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
            if !scene_graph_2.is_null() {
                let movement_objects_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_14)));
                let movement_objects = movement_objects_storage.create(|dst| {
                    ffi::scene_graph_get_controllable_movement_objects(dst, scene_graph_2);
                });
                if !(view::elements::<8>(movement_objects).is_empty())
                    && !view::characters(animation_path).is_empty()
                {
                    let mut player1: Ptr =
                        *(view::elements::<8>(movement_objects).first).cast::<Ptr>();
                    {
                        let mut i_30: i32 = 1i32;
                        while (i_30 as u64) < view::elements::<8>(movement_objects).len() {
                            {
                                if *((*(view::elements::<8>(movement_objects).get(i_30 as u64))
                                    .cast::<Ptr>())
                                .add(MOVEMENT_OBJECT_CONTROLLER_ID))
                                .cast::<i32>()
                                    < *player1.add(MOVEMENT_OBJECT_CONTROLLER_ID).cast::<i32>()
                                {
                                    player1 = *(view::elements::<8>(movement_objects)
                                        .get(i_30 as u64))
                                    .cast::<Ptr>();
                                }
                            }
                            i_30 = i_30.wrapping_add(1i32);
                        }
                    }
                    {
                        let tmp_271 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::movement_object_start_pose_animation(
                            player1,
                            tmp_271.create(|dst| {
                                ffi::init_basic_string_3(dst, animation_path);
                            }),
                        );
                    }
                }
            }
        }
        if *ffi::global_show_select_script().cast::<bool>() {
            ffi::im_gui_begin_2(c_text(c"Select script"), ffi::global_show_select_script());
            let script_paths_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let script_paths = script_paths_storage.create(|dst| {
                ffi::init_vector_9(dst);
            });
            let script_path_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let script_path = script_path_storage.create(|dst| {
                ffi::init_basic_string_4(dst);
            });
            {
                let roots = crate::internal::filesystem::mounts();
                for root in roots.data.iter().chain(&roots.mods) {
                    {
                        {
                            let tmp_272 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign_3(
                                script_path,
                                tmp_272.create(|dst| {
                                    ffi::std_add_6(
                                        dst,
                                        root.path.as_ptr().cast_mut().cast(),
                                        ffi::global_script_dir_path(),
                                    );
                                }),
                            );
                        }
                        if {
                            let tmp_273 = std::pin::pin!(Storage::<4108>::new(None));
                            ffi::path_is_valid(tmp_273.create(|dst| {
                                ffi::find_file_path_3(dst, script_path, K_ANY_PATH as i32, false);
                            }))
                        } {
                            ffi::vector_push_back_3(script_paths, ffi::std_move(script_path));
                        }
                    }
                }
            }
            {
                let range2_7: Ptr = script_paths;
                let begin2_7_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_7 = begin2_7_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2_7).first);
                });
                let end2_7_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_7 = end2_7_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2_7).last);
                });
                while view::cursor(begin2_7) != view::cursor(end2_7) {
                    {
                        let p_2: Ptr = view::cursor(begin2_7);
                        {
                            let script_names_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                            let script_names = script_names_storage.create(|dst| {
                                ffi::init_vector_9(dst);
                            });
                            ffi::generate_manifest(view::characters(p_2).first, script_names);
                            {
                                let range3_7: Ptr = script_names;
                                let begin3_7_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_7 = begin3_7_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<32>(range3_7).first);
                                });
                                let end3_7_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_7 = end3_7_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<32>(range3_7).last);
                                });
                                while view::cursor(begin3_7) != view::cursor(end3_7) {
                                    {
                                        let n: Ptr = view::cursor(begin3_7);
                                        {
                                            if ffi::im_gui_menu_item(view::characters(n).first) {
                                                *ffi::global_show_script().cast::<bool>() = true;
                                                ffi::basic_string_assign_2(
                                                    ffi::global_preview_script_name(),
                                                    n,
                                                );
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_7, 32);
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2_7, 32);
                }
            }
            ffi::im_gui_end();
        }
        if *ffi::global_show_script().cast::<bool>()
            && !(view::characters(ffi::global_preview_script_name()).is_empty())
        {
            static ONCE_PREV_SCRIPT_PATH: OnceValue<32> =
                OnceValue::new(Some(ffi::drop_basic_string));
            let prev_script_path = ONCE_PREV_SCRIPT_PATH.get(|dst| {
                ffi::init_basic_string(dst, c_text(c""));
            });
            static ONCE_CONTENT: OnceValue<24> = OnceValue::new(Some(ffi::drop_vector_16));
            let content = ONCE_CONTENT.get(|dst| {
                ffi::init_vector_10(dst);
            });
            let path_storage = std::pin::pin!(Storage::<4108>::new(None));
            let path = {
                let tmp_276 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                path_storage.create(|dst| {
                    ffi::find_file_path_3(
                        dst,
                        tmp_276.create(|dst| {
                            ffi::std_add_7(
                                dst,
                                ffi::global_script_dir_path(),
                                ffi::global_preview_script_name(),
                            );
                        }),
                        (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
                        false,
                    );
                })
            };
            if ffi::path_is_valid(path) {
                if {
                    let tmp_277 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::std_different_6(
                        prev_script_path,
                        tmp_277.create(|dst| {
                            ffi::path_get_full_path_str(dst, path);
                        }),
                    )
                } {
                    {
                        let tmp_278 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::basic_string_assign_3(
                            prev_script_path,
                            tmp_278.create(|dst| {
                                ffi::path_get_full_path_str(dst, path);
                            }),
                        );
                    }
                    {
                        let tmp_279 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_16)));
                        ffi::vector_assign_2(
                            content,
                            tmp_279.create(|dst| {
                                ffi::read_file(dst, view::characters(prev_script_path).first);
                            }),
                        );
                    }
                    {
                        let tmp_280 = std::pin::pin!(Storage::<1>::new(None));
                        ffi::vector_push_back_7(content, tmp_280.put(0i8 as u8));
                    }
                }
                ffi::im_gui_begin(
                    view::characters(ffi::global_preview_script_name()).first,
                    ffi::global_show_script(),
                    (IM_GUI_WINDOW_FLAGS_ALWAYS_VERTICAL_SCROLLBAR as i32)
                        | (IM_GUI_WINDOW_FLAGS_ALWAYS_HORIZONTAL_SCROLLBAR as i32),
                );
                ffi::im_gui_text_ex(view::elements::<1>(content).first);
                ffi::im_gui_end();
            } else {
                *ffi::global_show_script().cast::<bool>() = false;
            }
        }
    }
}
pub(crate) unsafe extern "C" fn draw_im_gui_render_movement_object(_environment: Ptr, mo: Ptr) {
    unsafe {
        {
            crate::gui::dimgui::format::text(format!("ID {}", ffi::object_get_id(mo)));
            crate::gui::dimgui::format::text(format!(
                "Name: {}",
                crate::gui::controls::string(view::characters(mo.add(OBJECT_NAME)).first)
            ));
            crate::gui::dimgui::format::text(format!(
                "Obj File: {}",
                crate::gui::controls::string(view::characters(mo.add(OBJECT_OBJ_FILE)).first)
            ));
            crate::gui::dimgui::format::text(format!(
                "Actor File: {}",
                crate::gui::controls::string(
                    view::characters(
                        (ffi::asset_ref_get_3(mo.add(MOVEMENT_OBJECT_ACTOR_FILE_REF)))
                            .add(ACTOR_FILE_CHARACTER),
                    )
                    .first
                )
            ));
            crate::gui::dimgui::format::text(format!(
                "Controlled: {}",
                crate::gui::controls::string(
                    if *mo.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>() {
                        c_text(c"true")
                    } else {
                        c_text(c"false")
                    }
                )
            ));
        }
    }
}
pub(crate) unsafe extern "C" fn draw_im_gui_render_controlled_movement_object(
    environment: Ptr,
    controller_id: i32,
) {
    unsafe {
        let controlled_movementobjects = *environment.add(0).cast::<Ptr>();
        let render_movement_object = *environment.add(8).cast::<Ptr>();
        {
            let mut found: bool = false;
            ffi::im_gui_push_id(controller_id);
            ffi::im_gui_begin_group();
            crate::gui::dimgui::format::text("Avatar");
            ffi::im_gui_indent(20.0f32);
            {
                let range3: Ptr = controlled_movementobjects;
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
                        let mo: Ptr = *view::cursor(begin3).cast::<Ptr>();
                        {
                            if *mo.add(MOVEMENT_OBJECT_CONTROLLER_ID).cast::<i32>() == controller_id
                            {
                                draw_im_gui_render_movement_object(render_movement_object, mo);
                                found = true;
                            }
                        }
                    }
                    view::advance_cursor(begin3, 8);
                }
            }
            if (found as i32) == (false as i32) {
                crate::gui::dimgui::format::text("No Avatar Assigned");
            }
            ffi::im_gui_unindent(20.0f32);
            ffi::im_gui_end_group();
            ffi::im_gui_pop_id();
        }
    }
}

// RenderImGui
pub(crate) unsafe extern "C" fn render_im_gui() {
    {
        ffi::im_gui_render();
    }
}

// WantMouseImGui
pub(crate) extern "C" fn want_mouse_im_gui() -> bool {
    crate::gui::controls::with(|ui| ui.state.io.want_capture_mouse)
}

// WantKeyboardImGui
pub(crate) extern "C" fn want_keyboard_im_gui() -> bool {
    crate::gui::controls::with(|ui| ui.state.io.want_capture_keyboard)
}
