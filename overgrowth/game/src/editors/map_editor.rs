//! Editors/map_editor from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: map_editor.cpp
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
#[path = "bindings/map_editor.rs"]
mod ffi;
pub(crate) mod lifetime;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const LINE_SEGMENT_START: usize = 0;
const LINE_SEGMENT_END: usize = 12;
const COLLISION_COMPARE_POINT: usize = 0;
const COLLISION_HIT_WHERE: usize = 32;
const COLLISION_HIT_WHAT: usize = 8;
const OBJECT_PERMISSION_FLAGS: usize = 40;
const OBJECT_PARENT: usize = 240;
const ENGINE_GUI: usize = 320;
const OBJECT_OBJ_FILE: usize = 144;
const ONLINE_EDIT_SYNC: usize = 5008;
const EDIT_SYNC_APPLYING: usize = 0;
const ENV_OBJECT_OFR: usize = 664;
const OBJECT_FILE_DYNAMIC: usize = 739;
const GROUP_CHILDREN: usize = 648;
const CHILD_DIRECT_PTR: usize = 0;
const RIGGED_OBJECT_CHILDREN: usize = 6120;
const ATTACHED_ENV_OBJECT_DIRECT_PTR: usize = 8;
const SCENE_GRAPH_LEVEL: usize = 40;
const SCENE_GRAPH_OBJECTS: usize = 13120;
const SCENE_GRAPH_OBJECT_IDS_TO_DELETE: usize = 13552;
const MAP_EDITOR_GAMEPLAY_OBJECTS_ENABLED: usize = 328;
const MAP_EDITOR_SCENEGRAPH: usize = 22952;
const INPUT_IGNORE_MOUSE_FRAME: usize = 16;
const PAIR_SECOND: usize = 32;
const SCENE_GRAPH_LIGHT_PROBE_COLLECTION: usize = 272;
const LIGHT_PROBE_COLLECTION_LIGHT_PROBES: usize = 8;
const LIGHT_PROBE_AMBIENT_CUBE_COLOR: usize = 20;
const LIGHT_PROBE_ID: usize = 0;
const LIGHT_PROBE_POS: usize = 4;
const LIGHT_PROBE_COLLECTION_TET_MESH_VIZ_ENABLED: usize = 288;
const LIGHT_PROBE_COLLECTION_SHOW_PROBES: usize = 289;
const LIGHT_PROBE_COLLECTION_SHOW_PROBES_THROUGH_WALLS: usize = 290;
const LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED: usize = 291;
const MAP_EDITOR_STATE: usize = 0;
const MAP_EDITOR_CONTROL_OBJ: usize = 16;
const MAP_EDITOR_CONTROL_EDITOR_INFO: usize = 24;
const MAP_EDITOR_ACTIVE_TOOL: usize = 172;
const MAP_EDITOR_SKY_EDITOR: usize = 176;
const MAP_EDITOR_TYPE_ENABLE: usize = 184;
const MAP_EDITOR_TYPE_VISIBLE: usize = 248;
const MAP_EDITOR_COLOR_HISTORY_CANDIDATE: usize = 312;
const MAP_EDITOR_STATE_HISTORY: usize = 336;
const MAP_EDITOR_ADD_DESC_LIST: usize = 376;
const MAP_EDITOR_ADD_DESC_LIST_SOURCE: usize = 400;
const MAP_EDITOR_CREATE_AS_PREFAB: usize = 4508;
const MAP_EDITOR_CURR_TOOL_TRANSFORM: usize = 4512;
const MAP_EDITOR_COLOR_HISTORY_COUNTDOWN: usize = 4552;
const MAP_EDITOR_COLOR_HISTORY: usize = 4556;
const MAP_EDITOR_IMUI_CONTEXT: usize = 4880;
const MAP_EDITOR_SAVE_COUNTDOWN: usize = 22944;
const MAP_EDITOR_COPY_DESC_LIST: usize = 22960;
const MAP_EDITOR_BOX_SELECTOR: usize = 22984;
const MAP_EDITOR_SELECTED: usize = 23112;
const MAP_EDITOR_BOX_OBJECTS: usize = 23136;
const MAP_EDITOR_LAST_SAVED_CHUNK_GLOBAL_ID: usize = 23160;
const MAP_EDITOR_TERRAIN_PREVIEW_MODE: usize = 23164;
const MAP_EDITOR_REAL_TERRAIN_INFO: usize = 23168;
const MAP_EDITOR_TERRAIN_PREVIEW: usize = 23384;
const SCENE_GRAPH_FLARES: usize = 56;
const SKY_EDITOR_FLARE: usize = 8;
const CONTROL_EDITOR_INFO_FACE_SELECTED: usize = 84;
const CONTROL_EDITOR_INFO_FACE_DISPLAY: usize = 88;
const FACE_DISPLAY_FACING: usize = 0;
const FACE_DISPLAY_PLANE: usize = 1;
const OBJECT_EDITOR_VISIBLE: usize = 88;
const WEAP_CONNECTION_RESULT_MO: usize = 40;
const SCENE_GRAPH_MOVEMENT_OBJECTS: usize = 13336;
const ATTACHMENT_SLOT_POS: usize = 0;
const WEAP_CONNECTION_RESULT_SLOT: usize = 0;
const MAT4_ENTRIES: usize = 0;
const BOX_CENTER: usize = 0;
const BOX_DIMS: usize = 12;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_WRITE: usize = 3;
const OBJECT_BOX: usize = 64;
const OBJECT_BOX_COLOR: usize = 48;
const OBJECT_CONNECTED_TO: usize = 320;
const SKY_EDITOR_M_LIGHTING_CHANGED: usize = 168;
const BOX_SELECTOR_ACTING: usize = 0;
const ATTACHMENT_SLOT_TYPE: usize = 12;
const ATTACHMENT_SLOT_MIRRORED: usize = 32;
const ATTACHMENT_SLOT_ATTACHMENT_REF: usize = 16;
const OBJECT_CONNECTED_FROM: usize = 296;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const TERRAIN_INFO_MINIMAL: usize = 0;
const SCENE_GRAPH_TERRAIN_OBJECT: usize = 264;
const SCENE_GRAPH_SKY: usize = 48;
const TERRAIN_INFO_COLORMAP: usize = 40;
const TERRAIN_INFO_WEIGHTMAP: usize = 72;
const TERRAIN_INFO_DETAIL_MAP_INFO: usize = 168;
const COLLISION_HIT: usize = 0;
const COLLISION_HIT_NORMAL: usize = 20;
const COLLISION_HIT_HOW: usize = 16;
const ENGINE_MENU_PAUSED: usize = 81;
const MAP_EDITOR_OMNI_TOOL_TOOL: usize = 23108;
const SKY_EDITOR_SUN_DIR: usize = 16;
const SKY_EDITOR_M_SUN_TRANSLATING: usize = 72;
const SKY_EDITOR_M_SUN_SCALING: usize = 73;
const SKY_EDITOR_M_SUN_ROTATING: usize = 74;
const SKY_EDITOR_M_TOOL: usize = 4;
const STATE_HISTORY_CURRENT_STATE: usize = 24;
const STATE_HISTORY_NUM_STATES: usize = 32;
const STATE_HISTORY_CHUNKS: usize = 0;
const SAVED_CHUNK_STATE_ID: usize = 4;
const GRAPHICS_NAV_MESH_OUT_OF_DATE: usize = 1720;
const GRAPHICS_NAV_MESH_OUT_OF_DATE_CHUNK: usize = 1724;
const OBJECT_EXCLUDE_FROM_UNDO: usize = 227;
const MAP_EDITOR_GUI: usize = 8;
const COLLISION_SORTABLE_DIST: usize = 4;
const MOVEMENT_OBJECT_IS_PLAYER: usize = 1488;
const MOUSE_MOUSE_DOWN: usize = 180;
const COLLISION_SORTABLE_ID: usize = 0;
const PREFAB_ORIGINAL_SCALE: usize = 4784;
const MOUSE_WHEEL_DELTA_Y: usize = 164;
const PREFAB_PREFAB_PATH: usize = 676;
const PREFAB_PREFAB_LOCKED: usize = 674;
const CAMERA_M_CAMERA_OBJECT: usize = 1240;
const MOUSE_POS: usize = 144;
const BOX_SELECTOR_POINTS: usize = 4;
const MOUSE_MOUSE_DOUBLE_CLICK: usize = 168;
const OBJECT_EXCLUDE_FROM_SAVE: usize = 228;
const SCENE_GRAPH_LEVEL_PATH: usize = 712;
const PATH_SOURCE: usize = 4100;
const PATH_MOD_SOURCE: usize = 0;
const REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF: usize = 652;
const PAIR_SECOND_2: usize = 32;
const STATE_HISTORY_START_STATE: usize = 28;
const SAVED_CHUNK_TYPE: usize = 8;
const SAVED_CHUNK_OBJ_ID: usize = 12;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND_3: usize = 8;
const PAIR_SECOND_4: usize = 8;
const PAIR_FIRST_2: usize = 0;
const PAIR_SECOND_5: usize = 8;
const SAVED_CHUNK_DESC: usize = 16;
const SCENE_GRAPH_VISIBLE_OBJECTS: usize = 13168;
const LIGHT_PROBE_UPDATE_ENTRY_ID: usize = 0;
const LIGHT_PROBE_UPDATE_ENTRY_PASS: usize = 4;
const LIGHT_PROBE_COLLECTION_TO_PROCESS: usize = 144;
const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const SCENE_GRAPH_LEVEL_HAS_BEEN_PREVIOUSLY_SAVED: usize = 4820;
const SCENE_GRAPH_VISIBLE_STATIC_MESHES: usize = 13192;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const ENV_OBJECT_MODEL_ID: usize = 1072;
const MODEL_TEXEL_DENSITY: usize = 652;
const CSG_RESULT_COMBINED_RESULT: usize = 0;
const CSG_MODEL_INFO_VERTS: usize = 24;
const CSG_MODEL_INFO_FACES: usize = 0;
const BASIS_UP: usize = 0;
const BASIS_FACING: usize = 12;
const BASIS_RIGHT: usize = 24;
const TOOL_MODE: usize = 0;
const CONTROL_EDITOR_INFO_CLICKED_POINT: usize = 36;
const CONTROL_EDITOR_INFO_BASIS: usize = 48;
const CONTROL_EDITOR_INFO_START_MOUSERAY: usize = 12;
const TOOL_CENTER: usize = 24;
const CONTROL_EDITOR_INFO_START_CAM_POS: usize = 0;
const OBJECT_START_TRANSFORM: usize = 92;
const SEPARATED_TRANSFORM_SCALE: usize = 12;
const TOOL_CONTROL_VERTEX: usize = 4;
const SEPARATED_TRANSFORM_TRANSLATION: usize = 0;
const TOOL_AROUND: usize = 36;
const TOOL_OLD_MOUSEX: usize = 48;
const TOOL_OLD_MOUSEY: usize = 52;
const TOOL_TRACKBALL_ACCUMULATE: usize = 8;
const CONTROL_EDITOR_INFO_TOOL: usize = 92;
const SEPARATED_TRANSFORM_ROTATION: usize = 24;
const TERRAIN_OBJECT_PREVIEW_MODE: usize = 648;
const ENTITY_DESCRIPTION_CHILDREN: usize = 0;
const GROUP: u32 = 29u32;
const PREFAB: u32 = 43u32;
const CAN_SELECT: u32 = 8u32;
const K_CT_NONE: u32 = 0u32;
const MOVEMENT_OBJECT: u32 = 21u32;
const ITEM_OBJECT: u32 = 32u32;
const ENV_OBJECT: u32 = 20u32;
const PATH_POINT_OBJECT: u32 = 33u32;
const PLACEHOLDER_OBJECT: u32 = 35u32;
const NAVMESH_CONNECTION_OBJECT: u32 = 40u32;
const HOTSPOT_OBJECT: u32 = 26u32;
const K_CT_MOVEMENT_OBJECTS: u32 = 1u32;
const K_CT_ITEM_OBJECTS: u32 = 2u32;
const K_CT_ENV_OBJECTS_AND_GROUPS: u32 = 3u32;
const K_CT_PATH_POINTS: u32 = 4u32;
const K_CT_PLACEHOLDER_OBJECTS: u32 = 5u32;
const K_CT_NAVMESH_CONNECTIONS: u32 = 6u32;
const K_CT_HOTSPOTS: u32 = 7u32;
const NO_ERR: u32 = 0u32;
const ERROR: u32 = 16u32;
const K_ANY_PATH: u32 = 31u32;
const K_ENGINE_EDITOR_LEVEL_STATE: u32 = 2u32;
const DECAL_OBJECT: u32 = 24u32;
const NAVMESH_REGION_OBJECT: u32 = 39u32;
const NAVMESH_HINT_OBJECT: u32 = 38u32;
const DYNAMIC_LIGHT_OBJECT: u32 = 37u32;
const REFLECTION_CAPTURE_OBJECT: u32 = 41u32;
const LIGHT_VOLUME_OBJECT: u32 = 42u32;
const LIGHT_PROBE_OBJECT: u32 = 36u32;
const KIMF_LEVEL_EDITOR_GENERAL: u32 = 4u32;
const K_IDLE: u32 = 1u32;
const OMNI: u32 = 4u32;
const K_IN_GAME: u32 = 0u32;
const FATAL: u32 = 32u32;
const INFO: u32 = 4u32;
const K_ACTIVE: u32 = 2u32;
const K_HOT: u32 = 1u32;
const DELETE_ON_DRAW: u32 = 0u32;
const K_VBO_STATIC: u32 = 4u32;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_ELEMENT: u32 = 1u32;
const CONNECT: u32 = 6u32;
const DISCONNECT: u32 = 7u32;
const K_TRANSFORM_DRAG: u32 = 2u32;
const LIGHTING_CHANGED: u32 = 0u32;
const DD_XRAY: u32 = 1u32;
const IM_GUI_WINDOW_FLAGS_NO_TITLE_BAR: u32 = 1u32;
const IM_GUI_WINDOW_FLAGS_NO_RESIZE: u32 = 2u32;
const IM_GUI_WINDOW_FLAGS_NO_MOVE: u32 = 4u32;
const K_FORCE_TRANSLATE: u32 = 4u32;
const CAN_TRANSLATE: u32 = 2u32;
const TRANSLATE: u32 = 1u32;
const K_FORCE_SCALE: u32 = 5u32;
const CAN_SCALE: u32 = 4u32;
const SCALE: u32 = 2u32;
const K_FORCE_ROTATE: u32 = 6u32;
const CAN_ROTATE: u32 = 1u32;
const ROTATE: u32 = 3u32;
const NO_TOOL: u32 = 5u32;
const K_SKY_DRAG: u32 = 4u32;
const OK: u32 = 2u32;
const ADD_ONCE: u32 = 0u32;
const LINK_CURSOR: u32 = 7u32;
const UNLINK_CURSOR: u32 = 8u32;
const TRANSLATE_CURSOR: u32 = 1u32;
const SCALE_CURSOR: u32 = 2u32;
const ROTATE_CURSOR: u32 = 3u32;
const ADD_CURSOR: u32 = 5u32;
const DEFAULT_CURSOR: u32 = 0u32;
const CAN_DELETE: u32 = 16u32;
const LEVEL_PARAM_ID: i32 = -1i32;
const K_EDIT_SCRIPT_PARAMS: u32 = 8u32;
const K_SEARCH_SCENEGRAPH: u32 = 11u32;
const K_SCENEGRAPH: u32 = 12u32;
const K_EDIT_COLOR: u32 = 10u32;
const K_TOGGLE_PLAYER: u32 = 13u32;
const K_TOGGLE_OBJECT_EDITING: u32 = 15u32;
const K_TOGGLE_DECAL_EDITING: u32 = 14u32;
const K_TOGGLE_HOTSPOT_EDITING: u32 = 16u32;
const K_SAVE_LEVEL_AS: u32 = 20u32;
const K_SAVE_AS: u32 = 1u32;
const K_SAVE_LEVEL: u32 = 19u32;
const K_SAVE_IN_PLACE: u32 = 0u32;
const K_SAVE_SELECTED_ITEMS: u32 = 18u32;
const K_REDO: u32 = 22u32;
const K_UNDO: u32 = 21u32;
const K_COPY: u32 = 25u32;
const K_CUT: u32 = 23u32;
const K_PASTE: u32 = 24u32;
const SDL_SCANCODE_DELETE: u32 = 76u32;
const SDL_SCANCODE_BACKSPACE: u32 = 42u32;
const K_ENABLE_IMPOSTER: u32 = 26u32;
const K_DISABLE_IMPOSTER: u32 = 27u32;
const LEFT: u32 = 0u32;
const K_CONNECT: u32 = 28u32;
const K_DISCONNECT: u32 = 29u32;
const TERRAIN_TYPE: u32 = 11u32;
const K_UNGROUP: u32 = 31u32;
const K_GROUP: u32 = 30u32;
const K_KILL_SELECTED: u32 = 39u32;
const K_FRAME_SELECTED_FORCE: u32 = 47u32;
const K_FRAME_SELECTED: u32 = 46u32;
const CLICKED: u32 = 1u32;
const RIGHT: u32 = 2u32;
const K_BOX_SELECT: u32 = 32u32;
const K_BOX_SELECT_DRAG: u32 = 3u32;
const K_ADD_TO_SELECTION: u32 = 36u32;
const K_DESELECT_ALL: u32 = 33u32;
const K_SELECT_SIMILAR: u32 = 35u32;
const K_SELECT_ALL: u32 = 34u32;
const WARNING: u32 = 8u32;
const K_ABS_PATH: u32 = 8u32;
const SKY_EDITOR: u32 = 1u32;
const LEVEL: u32 = 0u32;
const FINALIZE_LOADED_CONNECTIONS: u32 = 6u32;
const EDF_ENTITY_TYPE: u32 = 0u32;
const EDF_SCRIPT_PARAMS: u32 = 21u32;
const CAMERA_TYPE: u32 = 2u32;
const K_CAM_PREVIEW: u32 = 1u32;
const ROTATE_SPHERE: u32 = 6u32;
const ROTATE_CIRCLE: u32 = 7u32;
const TRANSLATE_CAMERA_PLANE: u32 = 3u32;
const K_NORMAL_TRANSFORM: u32 = 7u32;
const TRANSLATE_FACE_NORMAL: u32 = 5u32;
const TRANSLATE_FACE_PLANE: u32 = 4u32;
const SCALE_WHOLE: u32 = 0u32;
const SCALE_NORMAL: u32 = 2u32;
const SCALE_PLANE: u32 = 1u32;
const DELETE_ON_UPDATE: u32 = 1u32;
const ROTATE_CIRCLE_CURSOR: u32 = 4u32;
const K_SNAP_TRANSFORM: u32 = 3u32;
const K_CLONE_TRANSFORM: u32 = 2u32;
const EDF_IS_PLAYER: u32 = 20u32;
const EDF_CONNECTIONS: u32 = 12u32;
const EDF_CONNECTIONS_FROM: u32 = 40u32;
const EDF_ITEM_CONNECTIONS: u32 = 13u32;
const EDF_ENV_OBJECT_ATTACH: u32 = 27u32;

// GetMouseRay
pub(crate) unsafe extern "C" fn get_mouse_ray(mouseray: Ptr) {
    unsafe {
        let camera: Ptr = ffi::active_cameras_get();
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::camera_get_pos(camera).store(dst);
            }))
            .store(mouseray.add(LINE_SEGMENT_START));
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_5.create(|dst| {
                view::Components::<3>::load(tmp_2.create(|dst| {
                    ffi::camera_get_pos(camera).store(dst);
                }))
                .add(view::Components::<3>::load(tmp_4.create(|dst| {
                    ffi::star(
                        dst,
                        tmp_3.create(|dst| {
                            ffi::normalize(dst, ffi::camera_get_mouse_ray(camera));
                        }),
                        *ffi::global_k_map_editor_mouse_ray_length().cast::<f32>(),
                    );
                })))
                .store(dst);
            }))
            .store(mouseray.add(LINE_SEGMENT_END));
        }
    }
}

// CollisionCompare::CollisionCompare
pub(crate) unsafe extern "C" fn initialize_collision_compare_collision_compare(
    this: Ptr,
    point: Ptr,
) {
    unsafe {
        view::Components::<3>::load(point).store(this.add(COLLISION_COMPARE_POINT));
    }
}

// CollisionCompare::operator()
pub(crate) unsafe extern "C" fn collision_compare_invoke(this: Ptr, a: Ptr, b: Ptr) -> bool {
    unsafe {
        view::Components::<3>::load(a.add(COLLISION_HIT_WHERE))
            .sub(view::Components::<3>::load(
                this.add(COLLISION_COMPARE_POINT),
            ))
            .length_squared()
            < view::Components::<3>::load(b.add(COLLISION_HIT_WHERE))
                .sub(view::Components::<3>::load(
                    this.add(COLLISION_COMPARE_POINT),
                ))
                .length_squared()
    }
}

// GetEditorLineCollisions
pub(crate) unsafe extern "C" fn get_editor_line_collisions(
    scenegraph: Ptr,
    start: Ptr,
    end: Ptr,
    collisions: Ptr,
    type_enable: Ptr,
) {
    unsafe {
        let _p140 = crate::graphics::frame_timers::zone(c"GetEditorLineCollisions");
        ffi::scene_graph_line_check_all(scenegraph, start, end, collisions);
        if view::elements::<48>(collisions).is_empty() {
            return;
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            ffi::std_sort(
                tmp.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(collisions).first);
                }),
                tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(collisions).last);
                }),
                tmp_3.create(|dst| {
                    ffi::init_collision_compare(dst, start);
                }),
            );
        }
        {
            let mut i: i32 = 0i32;
            while i < (view::elements::<48>(collisions).len() as i32) {
                if ((((ffi::object_get_type(
                    *((view::elements::<48>(collisions).get(i as u64)).add(COLLISION_HIT_WHAT))
                        .cast::<Ptr>(),
                ) as i32)
                    == (GROUP as i32))
                    || ((ffi::object_get_type(
                        *((view::elements::<48>(collisions).get(i as u64)).add(COLLISION_HIT_WHAT))
                            .cast::<Ptr>(),
                    ) as i32)
                        == (PREFAB as i32)))
                    || !((*((*((view::elements::<48>(collisions).get(i as u64))
                        .add(COLLISION_HIT_WHAT))
                    .cast::<Ptr>())
                    .add(OBJECT_PERMISSION_FLAGS))
                    .cast::<i32>()
                        & (CAN_SELECT as i32))
                        != 0i32))
                    || !(ffi::type_enable_is_type_enabled(
                        type_enable,
                        ffi::object_get_type(
                            *((view::elements::<48>(collisions).get(i as u64))
                                .add(COLLISION_HIT_WHAT))
                            .cast::<Ptr>(),
                        ),
                    ))
                {
                    {
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                        tmp_7.create(|dst| {
                            ffi::vector_erase(
                                dst,
                                collisions,
                                tmp_6.create(|dst| {
                                    ffi::init_normal_iterator(
                                        dst,
                                        tmp_5.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::cursor(tmp_4.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<48>(collisions).first,
                                                    );
                                                }))
                                                .wrapping_offset(
                                                    ((i as i64) as isize).wrapping_mul(48),
                                                ),
                                            );
                                        }),
                                    );
                                }),
                            );
                        });
                    }
                } else {
                    if !(*((*((view::elements::<48>(collisions).get(i as u64))
                        .add(COLLISION_HIT_WHAT))
                    .cast::<Ptr>())
                    .add(OBJECT_PARENT))
                    .cast::<Ptr>())
                    .is_null()
                        && (((ffi::object_get_type(
                            *((*((view::elements::<48>(collisions).get(i as u64))
                                .add(COLLISION_HIT_WHAT))
                            .cast::<Ptr>())
                            .add(OBJECT_PARENT))
                            .cast::<Ptr>(),
                        ) as i32)
                            == (GROUP as i32))
                            || ((ffi::object_get_type(
                                *((*((view::elements::<48>(collisions).get(i as u64))
                                    .add(COLLISION_HIT_WHAT))
                                .cast::<Ptr>())
                                .add(OBJECT_PARENT))
                                .cast::<Ptr>(),
                            ) as i32)
                                == (PREFAB as i32)))
                    {
                        let mut depth: i32 = 1i32;
                        'cycle_2: while !(*((*((view::elements::<48>(collisions).get(i as u64))
                            .add(COLLISION_HIT_WHAT))
                        .cast::<Ptr>())
                        .add(OBJECT_PARENT))
                        .cast::<Ptr>())
                        .is_null()
                            && (((ffi::object_get_type(
                                *((*((view::elements::<48>(collisions).get(i as u64))
                                    .add(COLLISION_HIT_WHAT))
                                .cast::<Ptr>())
                                .add(OBJECT_PARENT))
                                .cast::<Ptr>(),
                            ) as i32)
                                == (GROUP as i32))
                                || ((ffi::object_get_type(
                                    *((*((view::elements::<48>(collisions).get(i as u64))
                                        .add(COLLISION_HIT_WHAT))
                                    .cast::<Ptr>())
                                    .add(OBJECT_PARENT))
                                    .cast::<Ptr>(),
                                ) as i32)
                                    == (PREFAB as i32)))
                        {
                            let mut is_duplicate: bool = false;
                            {
                                let mut j: i32 = 0i32;
                                'cycle_3: while j < i {
                                    {
                                        if *((*((view::elements::<48>(collisions).get(i as u64))
                                            .add(COLLISION_HIT_WHAT))
                                        .cast::<Ptr>())
                                        .add(OBJECT_PARENT))
                                        .cast::<Ptr>()
                                            == *((view::elements::<48>(collisions).get(j as u64))
                                                .add(COLLISION_HIT_WHAT))
                                            .cast::<Ptr>()
                                        {
                                            is_duplicate = true;
                                            break 'cycle_3;
                                        }
                                    }
                                    j = j.wrapping_add(1i32);
                                }
                            }
                            if !is_duplicate {
                                depth = depth.wrapping_add(1i32);
                                {
                                    let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                                    tmp_11.create(|dst| {
                                        ffi::vector_insert(
                                            dst,
                                            collisions,
                                            tmp_10.create(|dst| {
                                                ffi::init_normal_iterator(
                                                    dst,
                                                    tmp_9.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::cursor(tmp_8.create(|dst| {
                                                                view::set_pointer(
                                                                    dst,
                                                                    view::elements::<48>(
                                                                        collisions,
                                                                    )
                                                                    .first,
                                                                );
                                                            }))
                                                            .wrapping_offset(
                                                                ((i as i64) as isize)
                                                                    .wrapping_mul(48),
                                                            ),
                                                        );
                                                    }),
                                                );
                                            }),
                                            view::elements::<48>(collisions).get(i as u64),
                                        );
                                    });
                                }
                                *((view::elements::<48>(collisions).get(i as u64))
                                    .add(COLLISION_HIT_WHAT))
                                .cast::<Ptr>() = *((*((view::elements::<48>(collisions)
                                    .get(i as u64))
                                .add(COLLISION_HIT_WHAT))
                                .cast::<Ptr>())
                                .add(OBJECT_PARENT))
                                .cast::<Ptr>();
                            } else {
                                break 'cycle_2;
                            }
                        }
                        i = i.wrapping_add(depth);
                    } else {
                        i = i.wrapping_add(1i32);
                    }
                }
            }
        }
    }
}

// GetConnectionType

// Given a set of selected objects, what kind of connections are possible
pub(crate) unsafe extern "C" fn get_connection_type(selected: Ptr) -> u32 {
    unsafe {
        if view::elements::<8>(selected).is_empty() {
            return K_CT_NONE;
        }
        let mut movement_objects_only: bool = true;
        let mut single_item_object: bool = view::elements::<8>(selected).len() == (1i32 as u64);
        let mut env_objects_only: bool = true;
        let mut path_points_only: bool = true;
        let mut navmesh_connection_objects_only: bool = true;
        let mut single_placeholder_object: bool =
            view::elements::<8>(selected).len() == (1i32 as u64);
        let mut hotspots_only: bool = true;
        {
            let range1: Ptr = selected;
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
                        let type_value: u32 = ffi::object_get_type(obj);
                        if (type_value as i32) != (MOVEMENT_OBJECT as i32) {
                            movement_objects_only = false;
                        }
                        if (type_value as i32) != (ITEM_OBJECT as i32) {
                            single_item_object = false;
                        }
                        if (((type_value as i32) != (ENV_OBJECT as i32))
                            && ((type_value as i32) != (GROUP as i32)))
                            && ((type_value as i32) != (PREFAB as i32))
                        {
                            env_objects_only = false;
                        }
                        if (type_value as i32) != (PATH_POINT_OBJECT as i32) {
                            path_points_only = false;
                        }
                        if ((type_value as i32) != (PLACEHOLDER_OBJECT as i32))
                            || !ffi::placeholder_object_connectable(obj)
                        {
                            single_placeholder_object = false;
                        }
                        if (type_value as i32) != (NAVMESH_CONNECTION_OBJECT as i32) {
                            navmesh_connection_objects_only = false;
                        }
                        if (type_value as i32) != (HOTSPOT_OBJECT as i32) {
                            hotspots_only = false;
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        if movement_objects_only {
            K_CT_MOVEMENT_OBJECTS
        } else {
            if single_item_object {
                K_CT_ITEM_OBJECTS
            } else {
                if env_objects_only {
                    K_CT_ENV_OBJECTS_AND_GROUPS
                } else {
                    if path_points_only {
                        K_CT_PATH_POINTS
                    } else {
                        if single_placeholder_object {
                            K_CT_PLACEHOLDER_OBJECTS
                        } else {
                            if navmesh_connection_objects_only {
                                K_CT_NAVMESH_CONNECTIONS
                            } else {
                                if hotspots_only {
                                    K_CT_HOTSPOTS
                                } else {
                                    K_CT_NONE
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// DrawObjInfo
pub(crate) unsafe extern "C" fn draw_obj_info(obj: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::gui_add_debug_text(
                ffi::engine_instance().add(ENGINE_GUI),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"selecteda"));
                }),
                obj.add(OBJECT_OBJ_FILE),
                10.0f32,
            );
        }
        let k_buf_size: i32 = 512i32;
        let str_value_storage = std::pin::pin!(Storage::<512>::new(None));
        let str_value = str_value_storage.zeroed();
        ffi::format_string(
            str_value,
            k_buf_size,
            c_text(c"Object ID: %d"),
            ffi::object_get_id(obj),
        );
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::gui_add_debug_text(
                ffi::engine_instance().add(ENGINE_GUI),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"selectedb"));
                }),
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, str_value);
                }),
                10.0f32,
            );
        }
        ffi::format_string_2(
            str_value,
            k_buf_size,
            c_text(c"Object Type: %s"),
            ffi::c_string_from_entity_type(ffi::object_get_type(obj)),
        );
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::gui_add_debug_text(
                ffi::engine_instance().add(ENGINE_GUI),
                tmp_4.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"selectedc"));
                }),
                tmp_5.create(|dst| {
                    ffi::init_basic_string(dst, str_value);
                }),
                10.0f32,
            );
        }
    }
}

// MapEditor::RemoveObject
pub(crate) unsafe extern "C" fn map_editor_remove_object(
    this: Ptr,
    o: Ptr,
    scenegraph: Ptr,
    removed_by_socket: bool,
) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        // guest who isn't building still only asks the host, which refuses)
        if ffi::online_is_active(online)
            && !(*online
                .add(ONLINE_EDIT_SYNC)
                .add(EDIT_SYNC_APPLYING)
                .cast::<bool>())
        {
            if ffi::online_is_hosting(online) {
                ffi::online_remove_object(online, o, ffi::object_get_id(o));
            } else {
                if ((removed_by_socket as i32) == (false as i32))
                    && !ffi::online_may_use_editor(online)
                {
                    // This case is for the editor
                    // If we removed something, and it was not by the socket
                    // we want to inform the host.
                    // we will not remove this object until the host tells us to
                    ffi::online_remove_object(online, o, ffi::object_get_id(o));
                    return;
                }
            }
        }
        if ((ffi::object_get_type(o) as i32) == (ENV_OBJECT as i32))
            && !(*((ffi::asset_ref_get(o.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_DYNAMIC))
                .cast::<bool>())
        {
            *ffi::global_shadow_cache_dirty().cast::<bool>() = true;
        }
        if ffi::object_is_group_derived(o) {
            let group: Ptr = o;
            while !(view::elements::<48>(group.add(GROUP_CHILDREN)).is_empty()) {
                ffi::map_editor_remove_object(
                    this,
                    *((view::elements::<48>(group.add(GROUP_CHILDREN)).back())
                        .add(CHILD_DIRECT_PTR))
                    .cast::<Ptr>(),
                    scenegraph,
                    true,
                );
            }
        }
        if (ffi::object_get_type(o) as i32) == (MOVEMENT_OBJECT as i32) {
            let ro: Ptr = ffi::movement_object_rigged_object(o);
            while !(view::elements::<312>(ro.add(RIGGED_OBJECT_CHILDREN)).is_empty()) {
                ffi::map_editor_remove_object(
                    this,
                    *((view::elements::<312>(ro.add(RIGGED_OBJECT_CHILDREN)).back())
                        .add(ATTACHED_ENV_OBJECT_DIRECT_PTR))
                    .cast::<Ptr>(),
                    scenegraph,
                    true,
                );
            }
        }
        ffi::object_set_parent(o, NULL);
        // Notify everyone that object is deleted
        let buf_size: i32 = 255i32;
        let buf_storage = std::pin::pin!(Storage::<255>::new(None));
        let buf = buf_storage.zeroed();
        ffi::snprintf(
            buf,
            buf_size as u64,
            c_text(c"notify_deleted %d"),
            ffi::object_get_id(o),
        );
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::level_message(
                *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, buf);
                }),
            );
        }
        {
            let range1: Ptr = scenegraph.add(SCENE_GRAPH_OBJECTS);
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
                        ffi::object_notify_deleted(obj, o);
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        // Script cleanup can queue this same object before a network removal.
        // Invalidate those requests before the scene can recycle its number.
        {
            let range1_2: Ptr = scenegraph.add(SCENE_GRAPH_OBJECT_IDS_TO_DELETE);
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
                    let queued: Ptr = view::cursor(begin1_2);
                    {
                        if *queued.cast::<i32>() == ffi::object_get_id(o) {
                            *queued.cast::<i32>() = 1i32.wrapping_neg();
                        }
                    }
                }
                view::advance_cursor(begin1_2, 4);
            }
        }
        if ffi::online_is_client(online) {
            ffi::online_de_register_host_client_id_translation(online, ffi::object_get_id(o));
        }
        ffi::scene_graph_unlink_object(scenegraph, o);
        ffi::object_dispose(o);
        ffi::delete_object(o);
    }
}

// LoadLevel
pub(crate) unsafe extern "C" fn load_level(local: bool) {
    unsafe {
        let buf_size: i32 = 2048i32;
        let buffer_storage = std::pin::pin!(Storage::<2048>::new(None));
        let buffer = buffer_storage.zeroed();
        let input_buffer_storage = std::pin::pin!(Storage::<2048>::new(None));
        let input_buffer = input_buffer_storage.zeroed();
        let mut start_dir: Ptr = c_text(c"Data/Levels");
        if local {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string_2(
                    input_buffer,
                    buf_size,
                    c_text(c"%s/Data/Levels"),
                    view::characters(tmp.create(|dst| {
                        ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                    }))
                    .first,
                );
            }
            start_dir = input_buffer;
        }
        let err: u32 = ffi::dialog_read_file(c_text(c"xml"), 1i32, start_dir, buffer, buf_size);
        if (err as i32) != (NO_ERR as i32) {
            {
                crate::logging::Line::new(ERROR, b"__", b"map_editor.cpp", 320)
                    .c_string(ffi::dialog_dialog_err_string(err))
                    .newline();
            }
        } else {
            ffi::application_path_separators(buffer);
            let level_storage = std::pin::pin!(Storage::<4108>::new(None));
            let level = level_storage.create(|dst| {
                ffi::find_file_path(dst, buffer, K_ANY_PATH as i32);
            });
            if ffi::path_is_valid(level) {
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_4 = std::pin::pin!(Storage::<4108>::new(None));
                    ffi::path_assign(
                        level,
                        tmp_4.create(|dst| {
                            ffi::find_shortest_path2(
                                dst,
                                tmp_3.create(|dst| {
                                    ffi::init_basic_string(dst, ffi::path_get_full_path(level));
                                }),
                            );
                        }),
                    );
                }
                let levelinfo_storage =
                    std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                let levelinfo = {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    levelinfo_storage.create(|dst| {
                        ffi::asset_manager_load_sync(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            tmp_5.create(|dst| {
                                ffi::init_basic_string(dst, buffer);
                            }),
                        );
                    })
                };
                if ffi::asset_ref_valid(levelinfo) {
                    {
                        let tmp_6 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_7 = std::pin::pin!(Storage::<4108>::new(None));
                        let tmp_8 =
                            std::pin::pin!(Storage::<4168>::new(Some(ffi::drop_engine_state)));
                        ffi::engine_queue_state(
                            ffi::engine_instance(),
                            tmp_8.create(|dst| {
                                ffi::init_engine_state(
                                    dst,
                                    tmp_6.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            ffi::asset_get_name(ffi::asset_ref_get_2(levelinfo)),
                                        );
                                    }),
                                    K_ENGINE_EDITOR_LEVEL_STATE,
                                    tmp_7.create(|dst| {
                                        copy_bytes(level, dst, 4108);
                                    }),
                                );
                            }),
                        );
                    }
                } else {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"map_editor.cpp", 330)
                            .bytes(b"Unable to load level info, will not queue level for load.")
                            .newline();
                    }
                }
            }
        }
    }
}

// MapEditor::RibbonItemClicked
pub(crate) unsafe extern "C" fn map_editor_ribbon_item_clicked(this: Ptr, item: Ptr, param: bool) {
    unsafe {
        if ffi::std_equal(item, c_text(c"prefab")) {
            let err: i32 = ffi::map_editor_prefab_selected(this);
            if err == 0i32 {
            } else {
                if err == 1i32 {
                    {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::map_editor_show_editor_message(
                            this,
                            3i32,
                            tmp.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    c_text(c"Selected object is already a prefab."),
                                );
                            }),
                        );
                    }
                } else {
                    if err == 2i32 {
                        {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::map_editor_show_editor_message(
                                this,
                                 3i32,
                                 tmp_2.create(|dst|{
                                    ffi::init_basic_string(
                                        dst,
                                         c_text(c"Selected objects contain a prefab, prefabs can't contain prefabs.")
                                    );
                                })
                            );
                        }
                    } else {
                        if err == 3i32 {
                            {
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::map_editor_show_editor_message(
                                    this,
                                     3i32,
                                     tmp_3.create(|dst|{
                                        ffi::init_basic_string(
                                            dst,
                                             c_text(c"Selected group object has a parent, orphan it first.")
                                        );
                                    })
                                );
                            }
                        } else {
                            if err == 4i32 {
                                {
                                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::map_editor_show_editor_message(
                                        this,
                                        3i32,
                                        tmp_4.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(
                                                    c"All selected objects already have a parent.",
                                                ),
                                            );
                                        }),
                                    );
                                }
                            } else {
                                if err == 5i32 {
                                    {
                                        let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::map_editor_show_editor_message(
                                            this,
                                            3i32,
                                            tmp_5.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"Unknown error"),
                                                );
                                            }),
                                        );
                                    }
                                } else {
                                    if err == 6i32 {
                                        {
                                            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::map_editor_show_editor_message(
                                                this,
                                                3i32,
                                                tmp_6.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        c_text(
                                                            c"Error adding prefab to scenegraph",
                                                        ),
                                                    );
                                                }),
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } else {
            if ffi::std_equal(item, c_text(c"ungroup")) {
                ffi::map_editor_ungroup_selected(this);
            } else {
                if ffi::std_equal(item, c_text(c"sendinrabbot")) {
                    ffi::map_editor_send_in_rabbot(this);
                } else {
                    if ffi::std_equal(item, c_text(c"objecteditoractive")) {
                        ffi::map_editor_set_type_enabled(this, ENV_OBJECT, param);
                        ffi::map_editor_set_type_enabled(this, GROUP, param);
                        ffi::map_editor_set_type_enabled(this, PREFAB, param);
                    } else {
                        if ffi::std_equal(item, c_text(c"decaleditoractive")) {
                            ffi::map_editor_set_type_enabled(this, DECAL_OBJECT, param);
                        } else {
                            if ffi::std_equal(item, c_text(c"hotspoteditoractive")) {
                                *this.add(MAP_EDITOR_GAMEPLAY_OBJECTS_ENABLED).cast::<bool>() =
                                    param;
                                ffi::map_editor_set_type_enabled(this, HOTSPOT_OBJECT, param);
                                ffi::map_editor_set_type_enabled(this, MOVEMENT_OBJECT, param);
                                ffi::map_editor_set_type_enabled(this, PATH_POINT_OBJECT, param);
                                ffi::map_editor_set_type_enabled(this, ITEM_OBJECT, param);
                                ffi::map_editor_set_type_enabled(
                                    this,
                                    NAVMESH_REGION_OBJECT,
                                    param,
                                );
                                ffi::map_editor_set_type_enabled(this, NAVMESH_HINT_OBJECT, param);
                                ffi::map_editor_set_type_enabled(
                                    this,
                                    NAVMESH_CONNECTION_OBJECT,
                                    param,
                                );
                                ffi::map_editor_set_type_enabled(this, PLACEHOLDER_OBJECT, param);
                                ffi::map_editor_set_type_visible(
                                    this,
                                    NAVMESH_REGION_OBJECT,
                                    param,
                                );
                                ffi::map_editor_set_type_visible(this, NAVMESH_HINT_OBJECT, param);
                                ffi::map_editor_set_type_visible(
                                    this,
                                    NAVMESH_CONNECTION_OBJECT,
                                    param,
                                );
                            } else {
                                if ffi::std_equal(item, c_text(c"lighteditoractive")) {
                                    ffi::map_editor_set_type_enabled(
                                        this,
                                        DYNAMIC_LIGHT_OBJECT,
                                        param,
                                    );
                                    ffi::map_editor_set_type_enabled(
                                        this,
                                        REFLECTION_CAPTURE_OBJECT,
                                        param,
                                    );
                                    ffi::map_editor_set_type_enabled(
                                        this,
                                        LIGHT_VOLUME_OBJECT,
                                        param,
                                    );
                                } else {
                                    if ffi::std_equal(item, c_text(c"isolate")) {
                                    } else {
                                        if ffi::std_equal(item, c_text(c"exit")) {
                                            ffi::input_request_quit(ffi::input_instance());
                                        } else {
                                            if ffi::std_equal(item, c_text(c"addprobes")) {
                                                ffi::map_editor_add_light_probes(this);
                                            } else {
                                                if ffi::std_equal(item, c_text(c"calculateao")) {
                                                    ffi::map_editor_bake_light_probes(this, 0i32);
                                                } else {
                                                    if ffi::std_equal(
                                                        item,
                                                        c_text(c"calculate2pass"),
                                                    ) {
                                                        ffi::map_editor_bake_light_probes(
                                                            this, 1i32,
                                                        );
                                                    } else {
                                                        if ffi::std_equal(
                                                            item,
                                                            c_text(c"toggleviewnavmesh"),
                                                        ) {
                                                            ffi::map_editor_set_view_nav_mesh(
                                                                this, param,
                                                            );
                                                        } else {
                                                            if ffi::std_equal(
                                                                item,
                                                                c_text(c"edit_selected_dialogue"),
                                                            ) {
                                                                {
                                                                    let tmp_7 = std::pin::pin!(
                                                                        Storage::<32>::new(Some(
                                                                            ffi::drop_basic_string,
                                                                        ))
                                                                    );
                                                                    ffi::level_message(
                                                                        *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL)).cast::<Ptr>(),
                                                                         tmp_7.create(|dst|{
                                                                            ffi::init_basic_string(dst, c_text(c"edit_selected_dialogue"));
                                                                        })
                                                                    );
                                                                }
                                                            } else {
                                                                if ffi::std_equal(
                                                                    item,
                                                                    c_text(c"load_dialogue"),
                                                                ) {
                                                                    *ffi::input_instance().add(INPUT_IGNORE_MOUSE_FRAME).cast::<bool>() = true;
                                                                    let buf_size: i32 = 512i32;
                                                                    let buffer_storage =
                                                                        std::pin::pin!(Storage::<
                                                                            512,
                                                                        >::new(
                                                                            None
                                                                        ));
                                                                    let buffer =
                                                                        buffer_storage.zeroed();
                                                                    let err_2: u32 =
                                                                        ffi::dialog_read_file(
                                                                            c_text(c"txt"),
                                                                            1i32,
                                                                            c_text(
                                                                                c"Data/Dialogues",
                                                                            ),
                                                                            buffer,
                                                                            buf_size,
                                                                        );
                                                                    if (err_2 as i32)
                                                                        != (NO_ERR as i32)
                                                                    {
                                                                        {
                                                                            crate::logging::Line::new(ERROR, b"__", b"map_editor.cpp", 403)
                                                                                .c_string(ffi::dialog_dialog_err_string(err_2))
                                                                                .newline();
                                                                        }
                                                                    } else {
                                                                        let shortened_storage=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                        let shortened = {
                                                                            let tmp_9=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                            shortened_storage.create(|dst|{
                                                                                ffi::find_shortest_path(dst, tmp_9.create(|dst|{ffi::init_basic_string(dst, buffer);}));
                                                                            })
                                                                        };
                                                                        {
                                                                            let tmp_10=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                            ffi::map_editor_load_dialogue_file(
                                                                                this,
                                                                                 tmp_10.create(|dst|{
                                                                                    ffi::init_basic_string(dst, view::characters(shortened).first);
                                                                                })
                                                                            );
                                                                        }
                                                                    }
                                                                } else {
                                                                    if ffi::std_equal(item, c_text(c"create_empty_dialogue")) {
                                                                        {
                                                                            let tmp_11=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                            ffi::map_editor_load_dialogue_file(
                                                                                this,
                                                                                 tmp_11.create(|dst|{ffi::init_basic_string(dst, c_text(c"empty"));})
                                                                            );
                                                                        }
                                                                    } else {
                                                                        if ffi::std_equal(item, c_text(c"level_script")) {
                                                                            *ffi::input_instance().add(INPUT_IGNORE_MOUSE_FRAME).cast::<bool>() = true;
                                                                            let buf_size_2:i32=512i32;
                                                                            let buffer_2_storage=std::pin::pin!(Storage::<512>::new(None));
                                                                            let buffer_2=buffer_2_storage.zeroed();
// Display a file dialog to the user
let err_3:u32=ffi::dialog_read_file(c_text(c"as"), 1i32, c_text(c"Data/Scripts"), buffer_2, buf_size_2);
                                                                            if (err_3 as i32) != (NO_ERR as i32) {
                                                                                {
                                                                                    crate::logging::Line::new(ERROR, b"__", b"map_editor.cpp", 418)
                                                                                        .c_string(ffi::dialog_dialog_err_string(err_3))
                                                                                        .newline();
                                                                                }
                                                                            }
                                                                            let script_name_storage=std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                                                                            let script_name={
                                                                                let tmp_13=std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                                                                                script_name_storage.create(|dst|{
                                                                                    ffi::init_basic_string_2(
                                                                                        dst,
                                                                                         (tmp_13.create(|dst|{ffi::split_path_file_name(dst, buffer_2);})).add(PAIR_SECOND)
                                                                                    );
                                                                                })
                                                                            };
                                                                            ffi::level_set_level_specific_script(
                                                                                *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL)).cast::<Ptr>(),
                                                                                 script_name
                                                                            );
                                                                        } else {
                                                                            if ffi::std_equal(item, c_text(c"carve_against_terrain")) {ffi::map_editor_carve_against_terrain(this);} else {
                                                                                if ffi::std_equal(item, c_text(c"rebake_light_probes")) {
                                                                                    let lpc:Ptr=(*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION);
                                                                                    {
                                                                                        let mut light_probe_index:u64=0i32 as u64;
                                                                                        let len:u64=view::elements::<164>(lpc.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES)).len();
                                                                                        while light_probe_index < len {
                                                                                            {
                                                                                                let light_probe:Ptr=view::elements::<164>(lpc.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES)).get(light_probe_index);
                                                                                                {
                                                                                                    let range21:Ptr=light_probe.add(LIGHT_PROBE_AMBIENT_CUBE_COLOR);
                                                                                                    let mut begin21:Ptr=range21;
                                                                                                    let end21:Ptr=range21.wrapping_offset((6i64 as isize) * 12);
                                                                                                    while begin21 != end21 {
                                                                                                        {
                                                                                                            let cube_face:Ptr=begin21;
                                                                                                            {
                                                                                                                let tmp_14=std::pin::pin!(Storage::<12>::new(None));
                                                                                                                view::Components::<3>::load(
                                                                                                                    tmp_14.create(|dst|{(view::Components::<3>::splat(0.0f32)).store(dst);})
                                                                                                                ).store(cube_face);
                                                                                                            }
                                                                                                        }
                                                                                                        begin21 = begin21.wrapping_offset((1i32 as isize) * 12);
                                                                                                    }
                                                                                                }
                                                                                                ffi::light_probe_collection_move_probe(
                                                                                                    lpc,
                                                                                                     *light_probe.add(LIGHT_PROBE_ID).cast::<i32>(),
                                                                                                     light_probe.add(LIGHT_PROBE_POS)
                                                                                                );
                                                                                            }
                                                                                            light_probe_index = light_probe_index.wrapping_add(1u64);
                                                                                        }
                                                                                    }
                                                                                } else {
                                                                                    if ffi::std_equal(item, c_text(c"show_tet_mesh")) {
                                                                                        let lpc_2:Ptr=(*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION);
                                                                                        *lpc_2.add(LIGHT_PROBE_COLLECTION_TET_MESH_VIZ_ENABLED).cast::<bool>() = param;
                                                                                        if !(view::elements::<164>(lpc_2.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES)).is_empty()) {
                                                                                            ffi::light_probe_collection_move_probe(
                                                                                                lpc_2,
                                                                                                 *((view::elements::<164>(lpc_2.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES)).get(0i32 as u64)).add(LIGHT_PROBE_ID)).cast::<i32>(),
                                                                                                 (view::elements::<164>(lpc_2.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES)).get(0i32 as u64)).add(LIGHT_PROBE_POS)
                                                                                            );
                                                                                        }
                                                                                    } else {
                                                                                        if ffi::std_equal(item, c_text(c"show_probes")) {
                                                                                            let lpc_3:Ptr=(*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION);
                                                                                            *lpc_3.add(LIGHT_PROBE_COLLECTION_SHOW_PROBES).cast::<bool>() = param;
                                                                                            ffi::map_editor_set_type_enabled(this, LIGHT_PROBE_OBJECT, param);
                                                                                        } else {
                                                                                            if ffi::std_equal(item, c_text(c"show_probes_through_walls")) {
                                                                                                let lpc_4:Ptr=(*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION);
                                                                                                *lpc_4.add(LIGHT_PROBE_COLLECTION_SHOW_PROBES_THROUGH_WALLS).cast::<bool>() = param;
                                                                                            } else {
                                                                                                if ffi::std_equal(item, c_text(c"probe_lighting_enabled")) {
                                                                                                    let lpc_5:Ptr=(*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION);
                                                                                                    *lpc_5.add(LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED).cast::<bool>() = param;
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

// A fresh cursor per receiver matters for multiselection. Consuming
// the first object's color argument must not affect any later object.

// BoxSelectEntities
pub(crate) unsafe extern "C" fn box_select_entities(
    scenegraph: Ptr,
    type_enable: Ptr,
    mouseray: Ptr,
    p1: Ptr,
    p3: Ptr,
    _r1: Ptr,
    _r2: Ptr,
    n1: Ptr,
    n2: Ptr,
    n3: Ptr,
    n4: Ptr,
    _holding_shift: bool,
) {
    unsafe {
        let keyboard: Ptr = ffi::input_get_keyboard(ffi::input_instance());
        let test_p_storage = std::pin::pin!(Storage::<16>::new(None));
        let test_p = test_p_storage.create(|dst| {
            (view::Components::<4>([0.0, 0.0, 0.0, 1.0])).store(dst);
        });
        let test_d_storage = std::pin::pin!(Storage::<16>::new(None));
        let test_d = test_d_storage.create(|dst| {
            (view::Components::<4>([0.0, 0.0, 0.0, 1.0])).store(dst);
        });
        let c_storage = std::pin::pin!(Storage::<48>::new(None));
        let c = c_storage.create(|dst| {
            ffi::init_collision(dst);
        });
        {
            let mut i: u64 = 0i32 as u64;
            let len: u64 = view::elements::<8>(scenegraph.add(SCENE_GRAPH_OBJECTS)).len();
            while i < len {
                'body_1: {
                    let obj: Ptr = *(view::elements::<8>(scenegraph.add(SCENE_GRAPH_OBJECTS))
                        .get(i))
                    .cast::<Ptr>();
                    if ((*obj.add(OBJECT_PARENT).cast::<Ptr>()).is_null()
                        && ((*obj.add(OBJECT_PERMISSION_FLAGS).cast::<i32>()
                            & (CAN_SELECT as i32))
                            != 0i32))
                        && ffi::type_enable_is_type_enabled(type_enable, ffi::object_get_type(obj))
                    {
                        ffi::vec4_assign(test_p, ffi::object_get_translation(obj));
                        {
                            let tmp = std::pin::pin!(Storage::<16>::new(None));
                            view::Components::<4>::load(tmp.create(|dst| {
                                view::Components::<4>::load(test_p)
                                    .sub(view::Components::<4>::load(p1))
                                    .store(dst);
                            }))
                            .store(test_d);
                        }
                        if view::Components::<4>::load(test_d).dot(view::Components::<4>::load(n1))
                            < (0i32 as f32)
                        {
                            break 'body_1;
                        }
                        if view::Components::<4>::load(test_d).dot(view::Components::<4>::load(n4))
                            < (0i32 as f32)
                        {
                            break 'body_1;
                        }
                        {
                            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                            view::Components::<4>::load(tmp_2.create(|dst| {
                                view::Components::<4>::load(test_p)
                                    .sub(view::Components::<4>::load(p3))
                                    .store(dst);
                            }))
                            .store(test_d);
                        }
                        if view::Components::<4>::load(test_d).dot(view::Components::<4>::load(n2))
                            < (0i32 as f32)
                        {
                            break 'body_1;
                        }
                        if view::Components::<4>::load(test_d).dot(view::Components::<4>::load(n3))
                            < (0i32 as f32)
                        {
                            break 'body_1;
                        }
                        if ffi::keyboard_is_keycode_down(
                            keyboard,
                            1000i32,
                            KIMF_LEVEL_EDITOR_GENERAL,
                        ) {
                            // lineCheck against center and all eight corners of entity's bounding box; only miss if none of these points are hit
                            let mut hit: bool = false;
                            {
                                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_4 = std::pin::pin!(Storage::<48>::new(None));
                                ffi::collision_assign(
                                    c,
                                    tmp_4.create(|dst| {
                                        ffi::scene_graph_line_check_collidable(
                                            dst,
                                            scenegraph,
                                            mouseray.add(LINE_SEGMENT_START),
                                            tmp_3.create(|dst| {
                                                (view::Components::<3>([
                                                    *(test_p.wrapping_offset(
                                                        (0i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>(),
                                                    *(test_p.wrapping_offset(
                                                        (1i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>(),
                                                    *(test_p.wrapping_offset(
                                                        (2i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>(),
                                                ]))
                                                .store(dst);
                                            }),
                                            NULL,
                                        );
                                    }),
                                );
                            }
                            if *c.add(COLLISION_HIT_WHAT).cast::<Ptr>() == obj {
                                hit = true;
                            }
                            if !hit {
                                break 'body_1;
                            }
                        }
                        ffi::object_select(obj, true);
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
    }
}

// MapEditor::MapEditor
pub(crate) unsafe fn initialize_map_editor_map_editor(this: Ptr) {
    unsafe {
        *this.add(MAP_EDITOR_STATE).cast::<u32>() = K_IDLE;
        *this.add(MAP_EDITOR_CONTROL_OBJ).cast::<Ptr>() = NULL;
        ffi::init_control_editor_info(this.add(MAP_EDITOR_CONTROL_EDITOR_INFO));
        *this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() = OMNI;
        *this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>() = NULL;
        ffi::init_type_enable(this.add(MAP_EDITOR_TYPE_ENABLE), c_text(c"edit"));
        ffi::init_type_enable(this.add(MAP_EDITOR_TYPE_VISIBLE), c_text(c"visible"));
        (view::Components::<4>([0.0, 0.0, 0.0, 1.0]))
            .store(this.add(MAP_EDITOR_COLOR_HISTORY_CANDIDATE));
        *this.add(MAP_EDITOR_GAMEPLAY_OBJECTS_ENABLED).cast::<bool>() =
            ffi::map_editor_is_type_enabled(this, HOTSPOT_OBJECT);
        ffi::init_state_history(this.add(MAP_EDITOR_STATE_HISTORY));
        ffi::init_vector(this.add(MAP_EDITOR_ADD_DESC_LIST));
        ffi::init_path(this.add(MAP_EDITOR_ADD_DESC_LIST_SOURCE));
        *this.add(MAP_EDITOR_CREATE_AS_PREFAB).cast::<bool>() = false;
        ffi::init_separated_transform(this.add(MAP_EDITOR_CURR_TOOL_TRANSFORM));
        *this.add(MAP_EDITOR_COLOR_HISTORY_COUNTDOWN).cast::<i32>() = 1i32.wrapping_neg();
        ffi::init_array_vec4(this.add(MAP_EDITOR_COLOR_HISTORY));
        ffi::init_imui_context(this.add(MAP_EDITOR_IMUI_CONTEXT));
        *this.add(MAP_EDITOR_SAVE_COUNTDOWN).cast::<i32>() = 0i32;
        *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>() = NULL;
        ffi::init_vector(this.add(MAP_EDITOR_COPY_DESC_LIST));
        ffi::init_box_selector(this.add(MAP_EDITOR_BOX_SELECTOR));
        ffi::init_vector_2(this.add(MAP_EDITOR_SELECTED));
        ffi::init_vector_2(this.add(MAP_EDITOR_BOX_OBJECTS));
        *this
            .add(MAP_EDITOR_LAST_SAVED_CHUNK_GLOBAL_ID)
            .cast::<u32>() = 0i32 as u32;
        *this.add(MAP_EDITOR_TERRAIN_PREVIEW_MODE).cast::<bool>() = false;
        ffi::init_terrain_info(this.add(MAP_EDITOR_REAL_TERRAIN_INFO));
        *this.add(MAP_EDITOR_TERRAIN_PREVIEW).cast::<Ptr>() = NULL;
    }
}

// MapEditor::~MapEditor
#[unsafe(export_name = "_ZN9MapEditorD1Ev")]
pub(crate) unsafe extern "C" fn destroy_map_editor_map_editor(this: Ptr) {
    unsafe {
        ffi::map_editor_delete_editors(this);
        lifetime::release(this);
    }
}

// RibbonFlash
pub(crate) unsafe extern "C" fn ribbon_flash(_gui: Ptr, _which: Ptr) {
    {}
}

// MapEditor::SendInRabbot
pub(crate) unsafe extern "C" fn map_editor_send_in_rabbot(this: Ptr) {
    unsafe {
        if !((*this.add(MAP_EDITOR_STATE).cast::<u32>() as i32) != (K_IN_GAME as i32)) {
            {
                crate::logging::Line::new(FATAL, b"__", b"map_editor.cpp", 527)
                    .bytes(b"Failed assert \x22state_ != MapEditor::kInGame\x22")
                    .newline();
            }
        }
        {
            crate::logging::Line::new(INFO, b"__", b"map_editor.cpp", 528)
                .bytes(b"Requesting player-controlled mode...")
                .newline();
        }
        ffi::scene_graph_update_physics_transforms(*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>());
        *this.add(MAP_EDITOR_STATE).cast::<u32>() = K_IN_GAME;
        {
            crate::logging::Line::new(INFO, b"__", b"map_editor.cpp", 531)
                .bytes(b"Request successful...")
                .newline();
        }
        crate::logging::logdata::flush_transition();
    }
}

// MapEditor::StopRabbot
pub(crate) unsafe extern "C" fn map_editor_stop_rabbot(this: Ptr, _handle_gui: bool) {
    unsafe {
        if !((*this.add(MAP_EDITOR_STATE).cast::<u32>() as i32) == (K_IN_GAME as i32)) {
            {
                crate::logging::Line::new(FATAL, b"__", b"map_editor.cpp", 535)
                    .bytes(b"Failed assert \x22state_ == MapEditor::kInGame\x22")
                    .newline();
            }
        }
        {
            crate::logging::Line::new(INFO, b"__", b"map_editor.cpp", 536)
                .bytes(b"Requesting editor-controlled mode...")
                .newline();
        }
        *this.add(MAP_EDITOR_STATE).cast::<u32>() = K_IDLE;
        {
            crate::logging::Line::new(INFO, b"__", b"map_editor.cpp", 538)
                .bytes(b"Request successful...")
                .newline();
        }
        crate::logging::logdata::flush_transition();
    }
}

// MapEditor::DeleteEditors
pub(crate) unsafe extern "C" fn map_editor_delete_editors(this: Ptr) {
    unsafe {
        ffi::delete_sky_editor(*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>());
        *this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>() = NULL;
        *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>() = NULL;
    }
}

// MapEditor::SetTool
pub(crate) unsafe extern "C" fn map_editor_set_tool(this: Ptr, tool: u32) {
    unsafe {
        *this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() = tool;
    }
}

// MapEditor::Initialize
pub(crate) unsafe extern "C" fn map_editor_initialize(this: Ptr, s: Ptr) {
    unsafe {
        ffi::map_editor_clear_undo_history(this);
        ffi::map_editor_delete_editors(this);
        ffi::map_editor_initialize_color_history(this);
        *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>() = s;
        *this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>() = ffi::new_sky_editor(s);
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            *((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>()).add(SKY_EDITOR_FLARE))
                .cast::<Ptr>() = ffi::flares_make_flare(
                (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_FLARES),
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    (view::Components::<3>::splat(0.0f32)).store(dst);
                })),
                1.0f32,
                true,
            );
        }
        ffi::imui_context_init(this.add(MAP_EDITOR_IMUI_CONTEXT));
        *this
            .add(MAP_EDITOR_CONTROL_EDITOR_INFO)
            .add(CONTROL_EDITOR_INFO_FACE_SELECTED)
            .cast::<i32>() = 1i32.wrapping_neg();
        *this
            .add(MAP_EDITOR_CONTROL_EDITOR_INFO)
            .add(CONTROL_EDITOR_INFO_FACE_DISPLAY)
            .add(FACE_DISPLAY_FACING)
            .cast::<bool>() = false;
        *this
            .add(MAP_EDITOR_CONTROL_EDITOR_INFO)
            .add(CONTROL_EDITOR_INFO_FACE_DISPLAY)
            .add(FACE_DISPLAY_PLANE)
            .cast::<bool>() = false;
    }
}

// MapEditor::UpdateEnabledObjects
pub(crate) unsafe extern "C" fn map_editor_update_enabled_objects(this: Ptr) {
    unsafe {
        {
            let range1: Ptr =
                (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                        *obj.add(OBJECT_EDITOR_VISIBLE).cast::<bool>() =
                            ffi::type_enable_is_type_enabled(
                                this.add(MAP_EDITOR_TYPE_VISIBLE),
                                ffi::object_get_type(obj),
                            );
                        if !(ffi::type_enable_is_type_enabled(
                            this.add(MAP_EDITOR_TYPE_ENABLE),
                            ffi::object_get_type(obj),
                        )) {
                            ffi::object_select(obj, false);
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// MapEditor::InitializeColorHistory
pub(crate) unsafe extern "C" fn map_editor_initialize_color_history(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(MAP_EDITOR_COLOR_HISTORY);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((20i64 as isize) * 16);
            while begin1 != end1 {
                {
                    let i: Ptr = begin1;
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<16>::new(None));
                            view::Components::<4>::load(tmp.create(|dst| {
                                (view::Components::<4>::splat(1.0f32)).store(dst);
                            }))
                            .store(i);
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 16);
            }
        }
    }
}

// DrawWeaponConnectionUI
pub(crate) unsafe extern "C" fn draw_weapon_connection_ui(
    scenegraph: Ptr,
    imui_context: Ptr,
    item_ref: Ptr,
    result_2: Ptr,
) {
    unsafe {
        *result_2.add(WEAP_CONNECTION_RESULT_MO).cast::<Ptr>() = NULL;
        let cam_facing_storage = std::pin::pin!(Storage::<12>::new(None));
        let cam_facing = cam_facing_storage.create(|dst| {
            copy_bytes(ffi::camera_get_facing(ffi::active_cameras_get()), dst, 12);
        });
        let cam_up_storage = std::pin::pin!(Storage::<12>::new(None));
        let cam_up = cam_up_storage.create(|dst| {
            copy_bytes(
                ffi::camera_get_up_vector(ffi::active_cameras_get()),
                dst,
                12,
            );
        });
        let cam_right_storage = std::pin::pin!(Storage::<12>::new(None));
        let cam_right = cam_right_storage.create(|dst| {
            view::Components::<3>::load(cam_facing)
                .cross(view::Components::<3>::load(cam_up))
                .store(dst);
        });
        let mut ui_index: i32 = 0i32;
        {
            let range1: Ptr = scenegraph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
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
                    let movement_object: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        let mo: Ptr = movement_object;
                        let list_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_list)));
                        let list = list_storage.create(|dst| {
                            ffi::init_list(dst);
                        });
                        ffi::rigged_object_available_item_slots(
                            ffi::movement_object_rigged_object(mo),
                            item_ref,
                            list,
                        );
                        {
                            let range2: Ptr = list;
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
                                    let slot_2: Ptr = ffi::list_iterator_star(begin2);
                                    {
                                        let circle_transform_storage =
                                            std::pin::pin!(Storage::<64>::new(None));
                                        let circle_transform =
                                            circle_transform_storage.create(|dst| {
                                                ffi::init_mat4(dst);
                                            });
                                        {
                                            let tmp = std::pin::pin!(Storage::<12>::new(None));
                                            ffi::mat4_set_column(
                                                circle_transform,
                                                0i32,
                                                tmp.create(|dst| {
                                                    ffi::star(dst, cam_right, 0.1_f32);
                                                }),
                                            );
                                        }
                                        {
                                            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                                            ffi::mat4_set_column(
                                                circle_transform,
                                                1i32,
                                                tmp_2.create(|dst| {
                                                    ffi::star(dst, cam_up, 0.1_f32);
                                                }),
                                            );
                                        }
                                        {
                                            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                                            ffi::mat4_set_column(
                                                circle_transform,
                                                2i32,
                                                tmp_3.create(|dst| {
                                                    ffi::star(dst, cam_facing, 0.1_f32);
                                                }),
                                            );
                                        }
                                        ffi::mat4_set_translation_part(
                                            circle_transform,
                                            slot_2.add(ATTACHMENT_SLOT_POS),
                                        );
                                        let color_storage =
                                            std::pin::pin!(Storage::<16>::new(None));
                                        let color = color_storage.create(|dst| {
                                            (view::Components::<4>([
                                                0.5f32, 0.5f32, 0.5f32, 0.5f32,
                                            ]))
                                            .store(dst);
                                        });
                                        let screen_pos_tl_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let screen_pos_tl = {
                                            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                                            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                                            screen_pos_tl_storage.create(|dst| {
                                                ffi::camera_world_to_screen(
                                                    ffi::active_cameras_get(),
                                                    crate::view::Components::<3>::load(
                                                        tmp_5.create(|dst| {
                                                            ffi::mat4_star(
                                                                circle_transform,
                                                                tmp_4.create(|dst| {
                                                                    (view::Components::<3>([
                                                                        (1i32.wrapping_neg()
                                                                            as f32),
                                                                        (1i32.wrapping_neg()
                                                                            as f32),
                                                                        (0i32 as f32),
                                                                    ]))
                                                                    .store(dst);
                                                                }),
                                                            )
                                                            .store(dst);
                                                        }),
                                                    ),
                                                )
                                                .store(dst);
                                            })
                                        };
                                        let screen_pos_br_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let screen_pos_br = {
                                            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                                            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                                            screen_pos_br_storage.create(|dst| {
                                                ffi::camera_world_to_screen(
                                                    ffi::active_cameras_get(),
                                                    crate::view::Components::<3>::load(
                                                        tmp_7.create(|dst| {
                                                            ffi::mat4_star(
                                                                circle_transform,
                                                                tmp_6.create(|dst| {
                                                                    (view::Components::<3>([
                                                                        1_f32,
                                                                        1_f32,
                                                                        (0i32 as f32),
                                                                    ]))
                                                                    .store(dst);
                                                                }),
                                                            )
                                                            .store(dst);
                                                        }),
                                                    ),
                                                )
                                                .store(dst);
                                            })
                                        };
                                        if ((*(screen_pos_tl
                                            .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            as f64)
                                            < 1.0f64)
                                            && ((*(screen_pos_br
                                                .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                                as f64)
                                                < 1.0f64)
                                        {
                                            let top_left_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let top_left = top_left_storage.create(|dst| {
                                                (view::Components::<2>([
                                                    *(screen_pos_tl.wrapping_offset(
                                                        (0i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>(),
                                                    *(screen_pos_tl.wrapping_offset(
                                                        (1i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>(),
                                                ]))
                                                .store(dst);
                                            });
                                            let bottom_right_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let bottom_right = bottom_right_storage.create(|dst| {
                                                (view::Components::<2>([
                                                    *(screen_pos_br.wrapping_offset(
                                                        (0i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>(),
                                                    *(screen_pos_br.wrapping_offset(
                                                        (1i32 as isize).wrapping_mul(4),
                                                    ))
                                                    .cast::<f32>(),
                                                ]))
                                                .store(dst);
                                            });
                                            let mut ui_state: u32 = 0u32;
                                            if {
                                                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                                                ffi::imui_context_do_button(
                                                    imui_context,
                                                    {
                                                        let previous = ui_index;
                                                        ui_index = ui_index.wrapping_add(1i32);
                                                        previous
                                                    },
                                                    crate::view::Components::<2>::load(
                                                        tmp_8.create(|dst| {
                                                            copy_bytes(top_left, dst, 8);
                                                        }),
                                                    ),
                                                    crate::view::Components::<2>::load(
                                                        tmp_9.create(|dst| {
                                                            copy_bytes(bottom_right, dst, 8);
                                                        }),
                                                    ),
                                                    (&raw mut ui_state).cast::<u8>(),
                                                )
                                            } {
                                                *result_2
                                                    .add(WEAP_CONNECTION_RESULT_MO)
                                                    .cast::<Ptr>() = mo;
                                                ffi::attachment_slot_assign(
                                                    result_2.add(WEAP_CONNECTION_RESULT_SLOT),
                                                    slot_2,
                                                );
                                            }
                                            if (ui_state as i32) == (K_ACTIVE as i32) {
                                                {
                                                    let tmp_10 =
                                                        std::pin::pin!(Storage::<16>::new(None));
                                                    view::Components::<4>::load(tmp_10.create(
                                                        |dst| {
                                                            (view::Components::<4>([
                                                                0.0f32, 0.0f32, 0.0f32, 0.5f32,
                                                            ]))
                                                            .store(dst);
                                                        },
                                                    ))
                                                    .store(color);
                                                }
                                            }
                                            if (ui_state as i32) == (K_HOT as i32) {
                                                {
                                                    let tmp_11 =
                                                        std::pin::pin!(Storage::<16>::new(None));
                                                    view::Components::<4>::load(tmp_11.create(
                                                        |dst| {
                                                            (view::Components::<4>([
                                                                1.0f32, 1.0f32, 1.0f32, 0.5f32,
                                                            ]))
                                                            .store(dst);
                                                        },
                                                    ))
                                                    .store(color);
                                                }
                                            }
                                        }
                                        ffi::debug_draw_add_circle(
                                            ffi::debug_draw_instance(),
                                            circle_transform,
                                            color,
                                            DELETE_ON_DRAW,
                                        );
                                    }
                                }
                                ffi::list_iterator_next(begin2);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// TransformVec3
pub(crate) unsafe fn transform_vec3(transform: Ptr, vector: Ptr) -> crate::view::Components<3> {
    unsafe {
        view::Components::<3>([
            ((((*(array_element::<4>(
                transform.add(MAT4_ENTRIES),
                0i32.wrapping_add(0i32.wrapping_mul(4i32)) as isize,
            ))
            .cast::<f32>()
                * *(vector.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
                + (*(array_element::<4>(
                    transform.add(MAT4_ENTRIES),
                    0i32.wrapping_add(1i32.wrapping_mul(4i32)) as isize,
                ))
                .cast::<f32>()
                    * *(vector.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()))
                + (*(array_element::<4>(
                    transform.add(MAT4_ENTRIES),
                    0i32.wrapping_add(2i32.wrapping_mul(4i32)) as isize,
                ))
                .cast::<f32>()
                    * *(vector.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()))
                + *(array_element::<4>(
                    transform.add(MAT4_ENTRIES),
                    0i32.wrapping_add(3i32.wrapping_mul(4i32)) as isize,
                ))
                .cast::<f32>()),
            ((((*(array_element::<4>(
                transform.add(MAT4_ENTRIES),
                1i32.wrapping_add(0i32.wrapping_mul(4i32)) as isize,
            ))
            .cast::<f32>()
                * *(vector.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
                + (*(array_element::<4>(
                    transform.add(MAT4_ENTRIES),
                    1i32.wrapping_add(1i32.wrapping_mul(4i32)) as isize,
                ))
                .cast::<f32>()
                    * *(vector.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()))
                + (*(array_element::<4>(
                    transform.add(MAT4_ENTRIES),
                    1i32.wrapping_add(2i32.wrapping_mul(4i32)) as isize,
                ))
                .cast::<f32>()
                    * *(vector.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()))
                + *(array_element::<4>(
                    transform.add(MAT4_ENTRIES),
                    1i32.wrapping_add(3i32.wrapping_mul(4i32)) as isize,
                ))
                .cast::<f32>()),
            ((((*(array_element::<4>(
                transform.add(MAT4_ENTRIES),
                2i32.wrapping_add(0i32.wrapping_mul(4i32)) as isize,
            ))
            .cast::<f32>()
                * *(vector.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
                + (*(array_element::<4>(
                    transform.add(MAT4_ENTRIES),
                    2i32.wrapping_add(1i32.wrapping_mul(4i32)) as isize,
                ))
                .cast::<f32>()
                    * *(vector.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()))
                + (*(array_element::<4>(
                    transform.add(MAT4_ENTRIES),
                    2i32.wrapping_add(2i32.wrapping_mul(4i32)) as isize,
                ))
                .cast::<f32>()
                    * *(vector.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()))
                + *(array_element::<4>(
                    transform.add(MAT4_ENTRIES),
                    2i32.wrapping_add(3i32.wrapping_mul(4i32)) as isize,
                ))
                .cast::<f32>()),
        ])
    }
}

// DrawBox
pub(crate) unsafe extern "C" fn draw_box(
    box_value: Ptr,
    object: Ptr,
    highlight: bool,
    box_color: Ptr,
) {
    unsafe {
        let transform_storage = std::pin::pin!(Storage::<64>::new(None));
        let transform = transform_storage.create(|dst| {
            ffi::init_mat4_2(dst, ffi::object_get_transform(object));
        });
        // Translate
        {
            let place = ffi::mat4_at(transform, 0i32.wrapping_add(3i32.wrapping_mul(4i32)));
            *place.cast::<f32>() = *place.cast::<f32>()
                + *(box_value
                    .add(BOX_CENTER)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
        };
        {
            let place = ffi::mat4_at(transform, 1i32.wrapping_add(3i32.wrapping_mul(4i32)));
            *place.cast::<f32>() = *place.cast::<f32>()
                + *(box_value
                    .add(BOX_CENTER)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
        };
        {
            let place = ffi::mat4_at(transform, 2i32.wrapping_add(3i32.wrapping_mul(4i32)));
            *place.cast::<f32>() = *place.cast::<f32>()
                + *(box_value
                    .add(BOX_CENTER)
                    .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
        };
        {
            let place = ffi::mat4_at(transform, 0i32.wrapping_add(0i32.wrapping_mul(4i32)));
            *place.cast::<f32>() = *place.cast::<f32>()
                * *(box_value
                    .add(BOX_DIMS)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
        };
        {
            let place = ffi::mat4_at(transform, 1i32.wrapping_add(0i32.wrapping_mul(4i32)));
            *place.cast::<f32>() = *place.cast::<f32>()
                * *(box_value
                    .add(BOX_DIMS)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
        };
        {
            let place = ffi::mat4_at(transform, 2i32.wrapping_add(0i32.wrapping_mul(4i32)));
            *place.cast::<f32>() = *place.cast::<f32>()
                * *(box_value
                    .add(BOX_DIMS)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
        };
        {
            let place = ffi::mat4_at(transform, 0i32.wrapping_add(1i32.wrapping_mul(4i32)));
            *place.cast::<f32>() = *place.cast::<f32>()
                * *(box_value
                    .add(BOX_DIMS)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
        };
        {
            let place = ffi::mat4_at(transform, 1i32.wrapping_add(1i32.wrapping_mul(4i32)));
            *place.cast::<f32>() = *place.cast::<f32>()
                * *(box_value
                    .add(BOX_DIMS)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
        };
        {
            let place = ffi::mat4_at(transform, 2i32.wrapping_add(1i32.wrapping_mul(4i32)));
            *place.cast::<f32>() = *place.cast::<f32>()
                * *(box_value
                    .add(BOX_DIMS)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
        };
        {
            let place = ffi::mat4_at(transform, 0i32.wrapping_add(2i32.wrapping_mul(4i32)));
            *place.cast::<f32>() = *place.cast::<f32>()
                * *(box_value
                    .add(BOX_DIMS)
                    .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
        };
        {
            let place = ffi::mat4_at(transform, 1i32.wrapping_add(2i32.wrapping_mul(4i32)));
            *place.cast::<f32>() = *place.cast::<f32>()
                * *(box_value
                    .add(BOX_DIMS)
                    .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
        };
        {
            let place = ffi::mat4_at(transform, 2i32.wrapping_add(2i32.wrapping_mul(4i32)));
            *place.cast::<f32>() = *place.cast::<f32>()
                * *(box_value
                    .add(BOX_DIMS)
                    .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
        };
        let draw_color_storage = std::pin::pin!(Storage::<16>::new(None));
        let draw_color = draw_color_storage.create(|dst| {
            copy_bytes(box_color, dst, 16);
        });
        {
            let place = draw_color.wrapping_offset((3i32 as isize).wrapping_mul(4));
            *place.cast::<f32>() =
                *place.cast::<f32>() * (if highlight { 1.0f32 } else { 0.2_f32 });
        };
        static ONCE_VERTICES: OnceValue<96> = OnceValue::new(None);
        let vertices = ONCE_VERTICES.get(|dst| {
            {
                zero_bytes(dst, 96);
                *dst.add(0).cast::<f32>() = -0.5f32;
                *dst.add(4).cast::<f32>() = -0.5f32;
                *dst.add(8).cast::<f32>() = 0.5f32;
                *dst.add(12).cast::<f32>() = 0.5f32;
                *dst.add(16).cast::<f32>() = -0.5f32;
                *dst.add(20).cast::<f32>() = 0.5f32;
                *dst.add(24).cast::<f32>() = 0.5f32;
                *dst.add(28).cast::<f32>() = 0.5f32;
                *dst.add(32).cast::<f32>() = 0.5f32;
                *dst.add(36).cast::<f32>() = -0.5f32;
                *dst.add(40).cast::<f32>() = 0.5f32;
                *dst.add(44).cast::<f32>() = 0.5f32;
                *dst.add(48).cast::<f32>() = -0.5f32;
                *dst.add(52).cast::<f32>() = -0.5f32;
                *dst.add(56).cast::<f32>() = -0.5f32;
                *dst.add(60).cast::<f32>() = 0.5f32;
                *dst.add(64).cast::<f32>() = -0.5f32;
                *dst.add(68).cast::<f32>() = -0.5f32;
                *dst.add(72).cast::<f32>() = 0.5f32;
                *dst.add(76).cast::<f32>() = 0.5f32;
                *dst.add(80).cast::<f32>() = -0.5f32;
                *dst.add(84).cast::<f32>() = -0.5f32;
                *dst.add(88).cast::<f32>() = 0.5f32;
                *dst.add(92).cast::<f32>() = -0.5f32;
            };
        });
        static ONCE_EDGES: OnceValue<24> = OnceValue::new(None);
        let edges = ONCE_EDGES.get(|dst| {
            {
                zero_bytes(dst, 24);
                *dst.add(0).cast::<u8>() = 0i32 as u8;
                *dst.add(1).cast::<u8>() = 1i32 as u8;
                *dst.add(2).cast::<u8>() = 1i32 as u8;
                *dst.add(3).cast::<u8>() = 2i32 as u8;
                *dst.add(4).cast::<u8>() = 2i32 as u8;
                *dst.add(5).cast::<u8>() = 3i32 as u8;
                *dst.add(6).cast::<u8>() = 3i32 as u8;
                *dst.add(7).cast::<u8>() = 0i32 as u8;
                *dst.add(8).cast::<u8>() = 4i32 as u8;
                *dst.add(9).cast::<u8>() = 5i32 as u8;
                *dst.add(10).cast::<u8>() = 5i32 as u8;
                *dst.add(11).cast::<u8>() = 6i32 as u8;
                *dst.add(12).cast::<u8>() = 6i32 as u8;
                *dst.add(13).cast::<u8>() = 7i32 as u8;
                *dst.add(14).cast::<u8>() = 7i32 as u8;
                *dst.add(15).cast::<u8>() = 4i32 as u8;
                *dst.add(16).cast::<u8>() = 4i32 as u8;
                *dst.add(17).cast::<u8>() = 0i32 as u8;
                *dst.add(18).cast::<u8>() = 7i32 as u8;
                *dst.add(19).cast::<u8>() = 3i32 as u8;
                *dst.add(20).cast::<u8>() = 5i32 as u8;
                *dst.add(21).cast::<u8>() = 1i32 as u8;
                *dst.add(22).cast::<u8>() = 6i32 as u8;
                *dst.add(23).cast::<u8>() = 2i32 as u8;
            };
        });
        let transformed_vertices_storage = std::pin::pin!(Storage::<96>::new(None));
        let transformed_vertices = transformed_vertices_storage.zeroed();
        {
            let mut i: i32 = 0i32;
            while i < 8i32 {
                {
                    let temp_2_storage = std::pin::pin!(Storage::<12>::new(None));
                    let temp_2 = temp_2_storage.create(|dst| {
                        ffi::transform_vec3(
                            transform,
                            array_element::<4>(vertices, i.wrapping_mul(3i32) as isize),
                        )
                        .store(dst);
                    });
                    ffi::memcpy(
                        array_element::<4>(transformed_vertices, i.wrapping_mul(3i32) as isize),
                        temp_2,
                        12u64,
                    );
                }
                i = i.wrapping_add(1i32);
            }
        }
        // Draw edges of box
        {
            let mut i_2: i32 = 0i32;
            while i_2 < 12i32 {
                {
                    let start_index: i32 = (*(array_element::<1>(
                        edges,
                        i_2.wrapping_mul(2i32).wrapping_add(0i32) as isize,
                    ))
                    .cast::<u8>() as i32)
                        .wrapping_mul(3i32);
                    let end_index: i32 = (*(array_element::<1>(
                        edges,
                        i_2.wrapping_mul(2i32).wrapping_add(1i32) as isize,
                    ))
                    .cast::<u8>() as i32)
                        .wrapping_mul(3i32);
                    let start_storage = std::pin::pin!(Storage::<12>::new(None));
                    let start = start_storage.create(|dst| {
                        copy_bytes(
                            array_element::<4>(transformed_vertices, start_index as isize),
                            dst,
                            12,
                        );
                    });
                    let end_storage = std::pin::pin!(Storage::<12>::new(None));
                    let end = end_storage.create(|dst| {
                        copy_bytes(
                            array_element::<4>(transformed_vertices, end_index as isize),
                            dst,
                            12,
                        );
                    });
                    ffi::debug_draw_add_line(
                        ffi::debug_draw_instance(),
                        start,
                        end,
                        draw_color,
                        DELETE_ON_DRAW,
                    );
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
    }
}

// DrawControlledFace
pub(crate) unsafe extern "C" fn draw_controlled_face(
    box_value: Ptr,
    object: Ptr,
    face_selected: i32,
    face_display: Ptr,
) {
    unsafe {
        let _p676 = crate::graphics::frame_timers::gpu_zone(c"DrawControlledFace");
        let translate_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let translate_mat = translate_mat_storage.create(|dst| {
            ffi::init_mat4(dst);
        });
        ffi::mat4_set_translation(translate_mat, box_value.add(BOX_CENTER));
        let model_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let model_mat = model_mat_storage.create(|dst| {
            ffi::mat4_star_2(dst, ffi::object_get_transform(object), translate_mat);
        });
        static ONCE_VERTICES: OnceValue<288> = OnceValue::new(None);
        let vertices = ONCE_VERTICES.get(|dst| {
            {
                zero_bytes(dst, 288);
                *dst.add(0).cast::<f32>() = -0.5f32;
                *dst.add(4).cast::<f32>() = -0.5f32;
                *dst.add(8).cast::<f32>() = 0.5f32;
                *dst.add(12).cast::<f32>() = 0.5f32;
                *dst.add(16).cast::<f32>() = -0.5f32;
                *dst.add(20).cast::<f32>() = 0.5f32;
                *dst.add(24).cast::<f32>() = 0.5f32;
                *dst.add(28).cast::<f32>() = 0.5f32;
                *dst.add(32).cast::<f32>() = 0.5f32;
                *dst.add(36).cast::<f32>() = -0.5f32;
                *dst.add(40).cast::<f32>() = 0.5f32;
                *dst.add(44).cast::<f32>() = 0.5f32;
                *dst.add(48).cast::<f32>() = -0.5f32;
                *dst.add(52).cast::<f32>() = -0.5f32;
                *dst.add(56).cast::<f32>() = -0.5f32;
                *dst.add(60).cast::<f32>() = 0.5f32;
                *dst.add(64).cast::<f32>() = -0.5f32;
                *dst.add(68).cast::<f32>() = -0.5f32;
                *dst.add(72).cast::<f32>() = 0.5f32;
                *dst.add(76).cast::<f32>() = 0.5f32;
                *dst.add(80).cast::<f32>() = -0.5f32;
                *dst.add(84).cast::<f32>() = -0.5f32;
                *dst.add(88).cast::<f32>() = 0.5f32;
                *dst.add(92).cast::<f32>() = -0.5f32;
                *dst.add(96).cast::<f32>() = -0.5f32;
                *dst.add(100).cast::<f32>() = -0.5f32;
                *dst.add(104).cast::<f32>() = -0.5f32;
                *dst.add(108).cast::<f32>() = -0.5f32;
                *dst.add(112).cast::<f32>() = -0.5f32;
                *dst.add(116).cast::<f32>() = 0.5f32;
                *dst.add(120).cast::<f32>() = -0.5f32;
                *dst.add(124).cast::<f32>() = 0.5f32;
                *dst.add(128).cast::<f32>() = 0.5f32;
                *dst.add(132).cast::<f32>() = -0.5f32;
                *dst.add(136).cast::<f32>() = 0.5f32;
                *dst.add(140).cast::<f32>() = -0.5f32;
                *dst.add(144).cast::<f32>() = 0.5f32;
                *dst.add(148).cast::<f32>() = -0.5f32;
                *dst.add(152).cast::<f32>() = 0.5f32;
                *dst.add(156).cast::<f32>() = 0.5f32;
                *dst.add(160).cast::<f32>() = -0.5f32;
                *dst.add(164).cast::<f32>() = -0.5f32;
                *dst.add(168).cast::<f32>() = 0.5f32;
                *dst.add(172).cast::<f32>() = 0.5f32;
                *dst.add(176).cast::<f32>() = -0.5f32;
                *dst.add(180).cast::<f32>() = 0.5f32;
                *dst.add(184).cast::<f32>() = 0.5f32;
                *dst.add(188).cast::<f32>() = 0.5f32;
                *dst.add(192).cast::<f32>() = -0.5f32;
                *dst.add(196).cast::<f32>() = -0.5f32;
                *dst.add(200).cast::<f32>() = -0.5f32;
                *dst.add(204).cast::<f32>() = 0.5f32;
                *dst.add(208).cast::<f32>() = -0.5f32;
                *dst.add(212).cast::<f32>() = -0.5f32;
                *dst.add(216).cast::<f32>() = 0.5f32;
                *dst.add(220).cast::<f32>() = -0.5f32;
                *dst.add(224).cast::<f32>() = 0.5f32;
                *dst.add(228).cast::<f32>() = -0.5f32;
                *dst.add(232).cast::<f32>() = -0.5f32;
                *dst.add(236).cast::<f32>() = 0.5f32;
                *dst.add(240).cast::<f32>() = -0.5f32;
                *dst.add(244).cast::<f32>() = 0.5f32;
                *dst.add(248).cast::<f32>() = 0.5f32;
                *dst.add(252).cast::<f32>() = 0.5f32;
                *dst.add(256).cast::<f32>() = 0.5f32;
                *dst.add(260).cast::<f32>() = 0.5f32;
                *dst.add(264).cast::<f32>() = 0.5f32;
                *dst.add(268).cast::<f32>() = 0.5f32;
                *dst.add(272).cast::<f32>() = -0.5f32;
                *dst.add(276).cast::<f32>() = -0.5f32;
                *dst.add(280).cast::<f32>() = 0.5f32;
                *dst.add(284).cast::<f32>() = -0.5f32;
            };
        });
        static ONCE_FACES: OnceValue<144> = OnceValue::new(None);
        let faces = ONCE_FACES.get(|dst| {
            {
                zero_bytes(dst, 144);
                *dst.add(0).cast::<u32>() = 0i32 as u32;
                *dst.add(4).cast::<u32>() = 1i32 as u32;
                *dst.add(8).cast::<u32>() = 2i32 as u32;
                *dst.add(12).cast::<u32>() = 0i32 as u32;
                *dst.add(16).cast::<u32>() = 2i32 as u32;
                *dst.add(20).cast::<u32>() = 3i32 as u32;
                *dst.add(24).cast::<u32>() = 5i32 as u32;
                *dst.add(28).cast::<u32>() = 4i32 as u32;
                *dst.add(32).cast::<u32>() = 7i32 as u32;
                *dst.add(36).cast::<u32>() = 5i32 as u32;
                *dst.add(40).cast::<u32>() = 7i32 as u32;
                *dst.add(44).cast::<u32>() = 6i32 as u32;
                *dst.add(48).cast::<u32>() = 8i32 as u32;
                *dst.add(52).cast::<u32>() = 9i32 as u32;
                *dst.add(56).cast::<u32>() = 10i32 as u32;
                *dst.add(60).cast::<u32>() = 8i32 as u32;
                *dst.add(64).cast::<u32>() = 10i32 as u32;
                *dst.add(68).cast::<u32>() = 11i32 as u32;
                *dst.add(72).cast::<u32>() = 12i32 as u32;
                *dst.add(76).cast::<u32>() = 13i32 as u32;
                *dst.add(80).cast::<u32>() = 14i32 as u32;
                *dst.add(84).cast::<u32>() = 12i32 as u32;
                *dst.add(88).cast::<u32>() = 14i32 as u32;
                *dst.add(92).cast::<u32>() = 15i32 as u32;
                *dst.add(96).cast::<u32>() = 16i32 as u32;
                *dst.add(100).cast::<u32>() = 17i32 as u32;
                *dst.add(104).cast::<u32>() = 18i32 as u32;
                *dst.add(108).cast::<u32>() = 16i32 as u32;
                *dst.add(112).cast::<u32>() = 18i32 as u32;
                *dst.add(116).cast::<u32>() = 19i32 as u32;
                *dst.add(120).cast::<u32>() = 20i32 as u32;
                *dst.add(124).cast::<u32>() = 21i32 as u32;
                *dst.add(128).cast::<u32>() = 22i32 as u32;
                *dst.add(132).cast::<u32>() = 20i32 as u32;
                *dst.add(136).cast::<u32>() = 22i32 as u32;
                *dst.add(140).cast::<u32>() = 23i32 as u32;
            };
        });
        static ONCE_VERTICES_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
        let vertices_vbo = ONCE_VERTICES_VBO.get(|dst| {
            ffi::init_vbo_container(dst);
        });
        static ONCE_FACES_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
        let faces_vbo = ONCE_FACES_VBO.get(|dst| {
            ffi::init_vbo_container(dst);
        });
        if !ffi::vbo_container_valid(vertices_vbo) {
            ffi::vbo_container_fill(
                vertices_vbo,
                ((K_VBO_STATIC as i32) | (K_VBO_FLOAT as i32)) as i8,
                288u64 as u32,
                vertices,
            );
            ffi::vbo_container_fill(
                faces_vbo,
                ((K_VBO_STATIC as i32) | (K_VBO_ELEMENT as i32)) as i8,
                144u64 as u32,
                faces,
            );
        }
        let graphics: Ptr = ffi::graphics_instance();
        let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
        let gl_state = gl_state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = true;
        *gl_state.add(GL_STATE_BLEND).cast::<bool>() = true;
        *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
        *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
        ffi::graphics_set_gl_state(graphics, gl_state);
        ffi::graphics_set_depth_func(graphics, 515i32);
        let scale_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let scale_mat = scale_mat_storage.create(|dst| {
            ffi::init_mat4(dst);
        });
        ffi::mat4_set_scale(scale_mat, box_value.add(BOX_DIMS));
        let new_model_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let new_model_mat = new_model_mat_storage.create(|dst| {
            ffi::mat4_star_2(dst, model_mat, scale_mat);
        });
        // Draw selected face
        if face_selected != 1i32.wrapping_neg() {
            let shaders: Ptr = ffi::shaders_instance();
            let cam: Ptr = ffi::active_cameras_get();
            let shader_id: i32 = {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_return_program(
                    shaders,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"face_stipple"));
                    }),
                )
            };
            ffi::shaders_set_program(shaders, shader_id);
            let mvp_mat_storage = std::pin::pin!(Storage::<64>::new(None));
            let mvp_mat = {
                let tmp_2 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
                mvp_mat_storage.create(|dst| {
                    ffi::mat4_star_2(
                        dst,
                        tmp_4.create(|dst| {
                            ffi::mat4_star_2(
                                dst,
                                tmp_2.create(|dst| {
                                    ffi::camera_get_proj_matrix(dst, cam);
                                }),
                                tmp_3.create(|dst| {
                                    ffi::camera_get_view_matrix(dst, cam);
                                }),
                            );
                        }),
                        new_model_mat,
                    );
                })
            };
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4(
                    shaders,
                    tmp_5.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"mvp_mat"));
                    }),
                    ffi::mat4_as_const_float(mvp_mat),
                );
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                ffi::shaders_set_uniform_vec4(
                    shaders,
                    tmp_6.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"color"));
                    }),
                    tmp_7.create(|dst| {
                        (view::Components::<4>([0.1_f32, 1.0f32, 0.4_f32, 1.0f32])).store(dst);
                    }),
                );
            }
            // Overgrowth Online (GL 4.6 stage 2.4): the box's corners
            static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
            let layout = ONCE_LAYOUT.get(|dst| {
                ffi::init_vertex_layout(dst);
            });
            if ffi::vertex_layout_count(layout) == 0i32 {
                ffi::vertex_layout_add(layout, c_text(c"vert_coord"), 0i32 as u32, 3i32);
            }
            let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
            let vbos = vbos_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<Ptr>() = vertices_vbo;
                };
            });
            ffi::graphics_begin_vertex_layout(
                graphics,
                layout,
                shader_id,
                vbos,
                ffi::vbo_container_id(faces_vbo),
            );
            ffi::graphics_draw_elements(
                graphics,
                4i32 as u32,
                6i32 as u32,
                5125i32 as u32,
                4u64.wrapping_mul(face_selected.wrapping_mul(6i32) as u64) as Ptr,
            );
            ffi::graphics_end_vertex_layout(graphics);
            ffi::graphics_reset_vertex_attrib_arrays(graphics);
            // Draw direction line for selected face
            if *face_display.add(FACE_DISPLAY_FACING).cast::<bool>()
                || *face_display.add(FACE_DISPLAY_PLANE).cast::<bool>()
            {
                let transform_storage = std::pin::pin!(Storage::<64>::new(None));
                let transform = transform_storage.create(|dst| {
                    ffi::init_mat4(dst);
                });
                {
                    match face_selected {
                        0i32 => {
                            let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_10 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::mat4_assign(
                                transform,
                                tmp_10.create(|dst| {
                                    ffi::mat4_from_quaternion(
                                        dst,
                                        tmp_9.create(|dst| {
                                            ffi::init_quaternion(
                                                dst,
                                                tmp_8.create(|dst| {
                                                    (view::Components::<4>([
                                                        0.0f32,
                                                        1.0f32,
                                                        0.0f32,
                                                        (std::f32::consts::PI * -0.5f32),
                                                    ]))
                                                    .store(dst);
                                                }),
                                            );
                                        }),
                                    );
                                }),
                            );
                        }
                        1i32 => {
                            let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_12 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_13 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::mat4_assign(
                                transform,
                                tmp_13.create(|dst| {
                                    ffi::mat4_from_quaternion(
                                        dst,
                                        tmp_12.create(|dst| {
                                            ffi::init_quaternion(
                                                dst,
                                                tmp_11.create(|dst| {
                                                    (view::Components::<4>([
                                                        0.0f32,
                                                        1.0f32,
                                                        0.0f32,
                                                        (std::f32::consts::PI * 0.5f32),
                                                    ]))
                                                    .store(dst);
                                                }),
                                            );
                                        }),
                                    );
                                }),
                            );
                        }
                        2i32 => {
                            let tmp_14 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_15 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_16 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::mat4_assign(
                                transform,
                                tmp_16.create(|dst| {
                                    ffi::mat4_from_quaternion(
                                        dst,
                                        tmp_15.create(|dst| {
                                            ffi::init_quaternion(
                                                dst,
                                                tmp_14.create(|dst| {
                                                    (view::Components::<4>([
                                                        0.0f32,
                                                        1.0f32,
                                                        0.0f32,
                                                        std::f32::consts::PI,
                                                    ]))
                                                    .store(dst);
                                                }),
                                            );
                                        }),
                                    );
                                }),
                            );
                        }
                        3i32 => {}
                        4i32 => {
                            let tmp_17 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_18 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_19 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::mat4_assign(
                                transform,
                                tmp_19.create(|dst| {
                                    ffi::mat4_from_quaternion(
                                        dst,
                                        tmp_18.create(|dst| {
                                            ffi::init_quaternion(
                                                dst,
                                                tmp_17.create(|dst| {
                                                    (view::Components::<4>([
                                                        0.0f32,
                                                        0.0f32,
                                                        1.0f32,
                                                        (std::f32::consts::PI * -0.5f32),
                                                    ]))
                                                    .store(dst);
                                                }),
                                            );
                                        }),
                                    );
                                }),
                            );
                        }
                        5i32 => {
                            let tmp_20 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_21 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_22 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::mat4_assign(
                                transform,
                                tmp_22.create(|dst| {
                                    ffi::mat4_from_quaternion(
                                        dst,
                                        tmp_21.create(|dst| {
                                            ffi::init_quaternion(
                                                dst,
                                                tmp_20.create(|dst| {
                                                    (view::Components::<4>([
                                                        0.0f32,
                                                        0.0f32,
                                                        1.0f32,
                                                        (std::f32::consts::PI * 0.5f32),
                                                    ]))
                                                    .store(dst);
                                                }),
                                            );
                                        }),
                                    );
                                }),
                            );
                        }
                        _ => {}
                    }
                }
                // Draw line if translating, scaling, or rotating on the plane normal
                let color_storage = std::pin::pin!(Storage::<12>::new(None));
                let color = color_storage.create(|dst| {
                    (view::Components::<3>([0.5f32, 0.0f32, 0.0f32])).store(dst);
                });
                if *face_display.add(FACE_DISPLAY_FACING).cast::<bool>() {
                    let points_storage = std::pin::pin!(Storage::<24>::new(None));
                    let points = points_storage.create(|dst| crate::math::values::clear::<6>(dst));
                    {
                        let tmp_23 = std::pin::pin!(Storage::<64>::new(None));
                        let tmp_24 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_25 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_25.create(|dst| {
                            ffi::mat4_star(
                                tmp_23.create(|dst| {
                                    ffi::mat4_star_2(dst, new_model_mat, transform);
                                }),
                                tmp_24.create(|dst| {
                                    (view::Components::<3>([0.5f32, 0.0f32, 0.0f32])).store(dst);
                                }),
                            )
                            .store(dst);
                        }))
                        .store(points);
                    }
                    {
                        let tmp_26 = std::pin::pin!(Storage::<64>::new(None));
                        let tmp_27 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_28 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_28.create(|dst| {
                            ffi::mat4_star(
                                tmp_26.create(|dst| {
                                    ffi::mat4_star_2(dst, new_model_mat, transform);
                                }),
                                tmp_27.create(|dst| {
                                    (view::Components::<3>([1.0f32, 0.0f32, 0.0f32])).store(dst);
                                }),
                            )
                            .store(dst);
                        }))
                        .store(points.wrapping_add(12));
                    }
                    {
                        let tmp_29 = std::pin::pin!(Storage::<16>::new(None));
                        let tmp_30 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::debug_draw_add_line_2(
                            ffi::debug_draw_instance(),
                            points,
                            points.wrapping_add(12),
                            tmp_29.create(|dst| {
                                ({
                                    let v = view::Components::<3>::load(color).0;
                                    view::Components::<4>([v[0], v[1], v[2], 1.0f32])
                                })
                                .store(dst);
                            }),
                            tmp_30.create(|dst| {
                                ({
                                    let v = view::Components::<3>::load(color).0;
                                    view::Components::<4>([v[0], v[1], v[2], 0.0f32])
                                })
                                .store(dst);
                            }),
                            DELETE_ON_DRAW,
                        );
                    }
                }
                // Draw grid if translating/scaling on a plane
                if *face_display.add(FACE_DISPLAY_PLANE).cast::<bool>() {
                    static ONCE_TRANSFORM_TEST: OnceValue<64> = OnceValue::new(None);
                    let transform_test = ONCE_TRANSFORM_TEST.get(|dst| {
                        {
                            let tmp_31 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_32 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::mat4_from_quaternion(
                                dst,
                                tmp_32.create(|dst| {
                                    ffi::init_quaternion(
                                        dst,
                                        tmp_31.create(|dst| {
                                            (view::Components::<4>([
                                                1.0f32,
                                                0.0f32,
                                                0.0f32,
                                                (std::f32::consts::PI * -0.5f32),
                                            ]))
                                            .store(dst);
                                        }),
                                    );
                                }),
                            )
                        };
                    });
                    let points_2_storage = std::pin::pin!(Storage::<24>::new(None));
                    let points_2 =
                        points_2_storage.create(|dst| crate::math::values::clear::<6>(dst));
                    let mat_storage = std::pin::pin!(Storage::<128>::new(None));
                    let mat = mat_storage.create(|dst| ffi::init_array_mat4(dst));
                    {
                        let tmp_33 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::mat4_assign(
                            mat,
                            tmp_33.create(|dst| {
                                ffi::mat4_star_2(dst, new_model_mat, transform);
                            }),
                        );
                    }
                    {
                        let tmp_34 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::mat4_assign(
                            mat.wrapping_add(64),
                            tmp_34.create(|dst| {
                                ffi::mat4_star_2(dst, mat, transform_test);
                            }),
                        );
                    }
                    {
                        let mut i: i32 = 0i32;
                        while i < 3i32 {
                            {
                                {
                                    let mut j: i32 = 0i32;
                                    while j < 2i32 {
                                        {
                                            {
                                                let range6: Ptr = mat;
                                                let mut begin6: Ptr = range6;
                                                let end6: Ptr =
                                                    range6.wrapping_offset((2i64 as isize) * 64);
                                                while begin6 != end6 {
                                                    {
                                                        let k: Ptr = begin6;
                                                        {
                                                            {
                                                                let tmp_35 = std::pin::pin!(
                                                                    Storage::<12>::new(None)
                                                                );
                                                                let tmp_36 = std::pin::pin!(
                                                                    Storage::<12>::new(None)
                                                                );
                                                                view::Components::<3>::load(
                                                                    tmp_36.create(|dst|{
                                                                        ffi::mat4_star(k, tmp_35.create(|dst|{
                                                                                (view::Components::<3>([0.5f32, 0.0f32, (-0.5f32 + (0.5f32 * (i as f32)))])).store(dst);
                                                                            })).store(dst);
                                                                    })
                                                                ).store(points_2);
                                                            }
                                                            {
                                                                let tmp_37 = std::pin::pin!(
                                                                    Storage::<12>::new(None)
                                                                );
                                                                let tmp_38 = std::pin::pin!(
                                                                    Storage::<12>::new(None)
                                                                );
                                                                view::Components::<3>::load(
                                                                    tmp_38.create(|dst|{
                                                                        ffi::mat4_star(k, tmp_37.create(|dst|{
                                                                                (view::Components::<3>(
                                                                                    [0.5f32, (1.0f32 - ((j as f32) * 2.0f32)), (-0.5f32 + (0.5f32 * (i as f32)))]
                                                                                )).store(dst);
                                                                            })).store(dst);
                                                                    })
                                                                ).store(points_2.wrapping_add(12));
                                                            }
                                                            {
                                                                let tmp_39 = std::pin::pin!(
                                                                    Storage::<16>::new(None)
                                                                );
                                                                let tmp_40 = std::pin::pin!(
                                                                    Storage::<16>::new(None)
                                                                );
                                                                ffi::debug_draw_add_line_2(
                                                                    ffi::debug_draw_instance(),
                                                                     points_2,
                                                                     points_2.wrapping_add(12),
                                                                     tmp_39.create(|dst|{
                                                                        ({
                                                                            let v=view::Components::<3>::load(color).0;
                                                                             view::Components::<4>([v[0],v[1],v[2],1.0f32])
                                                                        }).store(dst);
                                                                    }),
                                                                     tmp_40.create(|dst|{
                                                                        ({
                                                                            let v=view::Components::<3>::load(color).0;
                                                                             view::Components::<4>([v[0],v[1],v[2],0.0f32])
                                                                        }).store(dst);
                                                                    }),
                                                                     DELETE_ON_DRAW
                                                                );
                                                            }
                                                        }
                                                    }
                                                    begin6 = begin6
                                                        .wrapping_offset((1i32 as isize) * 64);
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
        }
    }
}

// GetClosest
pub(crate) unsafe extern "C" fn get_closest(
    mouseray: Ptr,
    obj: Ptr,
    highlit_obj: Ptr,
    highlit_obj_dist: Ptr,
) {
    unsafe {
        let point_storage = std::pin::pin!(Storage::<12>::new(None));
        let point = point_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let normal_storage = std::pin::pin!(Storage::<12>::new(None));
        let normal = normal_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        if ffi::object_line_check(
            obj,
            mouseray.add(LINE_SEGMENT_START),
            mouseray.add(LINE_SEGMENT_END),
            point,
            normal,
        ) != 1i32.wrapping_neg()
        {
            let dist_sq: f32 = {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp.create(|dst| {
                    view::Components::<3>::load(point)
                        .sub(view::Components::<3>::load(
                            mouseray.add(LINE_SEGMENT_START),
                        ))
                        .store(dst);
                }))
                .dot(view::Components::<3>::load(tmp_2.create(|dst| {
                    view::Components::<3>::load(point)
                        .sub(view::Components::<3>::load(
                            mouseray.add(LINE_SEGMENT_START),
                        ))
                        .store(dst);
                })))
            };
            if dist_sq < *highlit_obj_dist.cast::<f32>() {
                *highlit_obj.cast::<Ptr>() = obj;
                *highlit_obj_dist.cast::<f32>() = dist_sq;
            }
        }
    }
}

// MapEditor::Draw
pub(crate) unsafe extern "C" fn map_editor_draw(this: Ptr) {
    unsafe {
        let mouseray_storage = std::pin::pin!(Storage::<24>::new(None));
        let mouseray = mouseray_storage.create(|dst| {
            ffi::init_line_segment(dst);
        });
        ffi::get_mouse_ray(mouseray);
        ffi::imui_context_update_controls(this.add(MAP_EDITOR_IMUI_CONTEXT));
        if !(ffi::graphics_media_mode(ffi::graphics_instance())) {
            if ((*this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() as i32) != (CONNECT as i32))
                && ((*this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() as i32) != (DISCONNECT as i32))
            {
                {
                    let range3: Ptr =
                        (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                                if *obj.add(OBJECT_EDITOR_VISIBLE).cast::<bool>() {
                                    let tmp = std::pin::pin!(Storage::<4>::new(None));
                                    let type_value: Ptr = tmp.put(ffi::object_get_type(obj));
                                    if ffi::map_editor_is_type_enabled(
                                        this,
                                        *type_value.cast::<u32>(),
                                    ) && ((((((((((*type_value.cast::<u32>() as i32)
                                        != (GROUP as i32))
                                        && ((*type_value.cast::<u32>() as i32)
                                            != (PREFAB as i32)))
                                        || *ffi::global_draw_group_and_prefab_boxes()
                                            .cast::<bool>())
                                        && ((*type_value.cast::<u32>() as i32)
                                            != (ENV_OBJECT as i32)))
                                        && ((*type_value.cast::<u32>() as i32)
                                            != (DECAL_OBJECT as i32)))
                                        && ((*type_value.cast::<u32>() as i32)
                                            != (LIGHT_PROBE_OBJECT as i32)))
                                        && ((*type_value.cast::<u32>() as i32)
                                            != (DYNAMIC_LIGHT_OBJECT as i32)))
                                        && ((*type_value.cast::<u32>() as i32)
                                            != (NAVMESH_HINT_OBJECT as i32)))
                                        || (ffi::object_selected(obj) != 0u32))
                                    {
                                        // Draw box for selected objects or objects that always have a visible box.
                                        ffi::draw_box(
                                            obj.add(OBJECT_BOX),
                                            obj,
                                            ffi::object_selected(obj) != 0u32,
                                            obj.add(OBJECT_BOX_COLOR),
                                        );
                                    }
                                }
                                if *ffi::global_always_draw_hotspot_connections().cast::<bool>() {
                                    let start_storage = std::pin::pin!(Storage::<12>::new(None));
                                    let start = start_storage.create(|dst| {
                                        copy_bytes(ffi::object_get_translation(obj), dst, 12);
                                    });
                                    {
                                        let range5: Ptr = obj.add(OBJECT_CONNECTED_TO);
                                        let begin5_storage =
                                            std::pin::pin!(Storage::<8>::new(None));
                                        let begin5 = begin5_storage.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(range5).first,
                                            );
                                        });
                                        let end5_storage = std::pin::pin!(Storage::<8>::new(None));
                                        let end5 = end5_storage.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(range5).last,
                                            );
                                        });
                                        while view::cursor(begin5) != view::cursor(end5) {
                                            {
                                                let id: i32 = *view::cursor(begin5).cast::<i32>();
                                                {
                                                    let end_storage =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    let end = end_storage.create(|dst| {
                                                        copy_bytes(
                                                            ffi::object_get_translation(
                                                                ffi::scene_graph_get_object_from_id(
                                                                    *this
                                                                        .add(MAP_EDITOR_SCENEGRAPH)
                                                                        .cast::<Ptr>(),
                                                                    id,
                                                                ),
                                                            ),
                                                            dst,
                                                            12,
                                                        );
                                                    });
                                                    {
                                                        let tmp_2 = std::pin::pin!(
                                                            Storage::<16>::new(None)
                                                        );
                                                        ffi::debug_draw_add_line(
                                                            ffi::debug_draw_instance(),
                                                            start,
                                                            end,
                                                            tmp_2.create(|dst| {
                                                                (view::Components::<4>([
                                                                    0.0f32, 1.0f32, 0.0f32, 0.8_f32,
                                                                ]))
                                                                .store(dst);
                                                            }),
                                                            DELETE_ON_DRAW,
                                                        );
                                                    }
                                                }
                                            }
                                            view::advance_cursor(begin5, 4);
                                        }
                                    }
                                }
                            }
                        }
                        view::advance_cursor(begin3, 8);
                    }
                }
            }
            if ((*this.add(MAP_EDITOR_STATE).cast::<u32>() as i32) == (K_TRANSFORM_DRAG as i32))
                && !(*this.add(MAP_EDITOR_CONTROL_OBJ).cast::<Ptr>()).is_null()
            {
                {
                    let tmp_3 = std::pin::pin!(Storage::<2>::new(None));
                    ffi::draw_controlled_face(
                        (*this.add(MAP_EDITOR_CONTROL_OBJ).cast::<Ptr>()).add(OBJECT_BOX),
                        *this.add(MAP_EDITOR_CONTROL_OBJ).cast::<Ptr>(),
                        *this
                            .add(MAP_EDITOR_CONTROL_EDITOR_INFO)
                            .add(CONTROL_EDITOR_INFO_FACE_SELECTED)
                            .cast::<i32>(),
                        tmp_3.create(|dst| {
                            copy_bytes(
                                this.add(MAP_EDITOR_CONTROL_EDITOR_INFO)
                                    .add(CONTROL_EDITOR_INFO_FACE_DISPLAY),
                                dst,
                                2,
                            );
                        }),
                    );
                }
            }
        }
        ffi::sky_editor_draw(*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>());
        if *((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>()).add(SKY_EDITOR_M_LIGHTING_CHANGED))
            .cast::<bool>()
        {
            ffi::scene_graph_send_message_to_all_objects(
                *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                LIGHTING_CHANGED,
            );
            *((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>())
                .add(SKY_EDITOR_M_LIGHTING_CHANGED))
            .cast::<bool>() = false;
        }
        if *this
            .add(MAP_EDITOR_BOX_SELECTOR)
            .add(BOX_SELECTOR_ACTING)
            .cast::<bool>()
        {
            ffi::box_selector_draw(this.add(MAP_EDITOR_BOX_SELECTOR));
        }
        // Handle attachments
        ffi::map_editor_return_selected(this, this.add(MAP_EDITOR_SELECTED));
        if ((view::elements::<8>(this.add(MAP_EDITOR_SELECTED)).len() == (1i32 as u64))
            && ((ffi::object_get_type(
                *(view::elements::<8>(this.add(MAP_EDITOR_SELECTED)).get(0i32 as u64))
                    .cast::<Ptr>(),
            ) as i32)
                == (ITEM_OBJECT as i32)))
            && (((*this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() as i32) == (CONNECT as i32))
                || ((*this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() as i32)
                    == (DISCONNECT as i32)))
        {
            // Attach weapons to character attachment points
            {
                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
                ffi::debug_draw_add_line_3(
                    ffi::debug_draw_instance(),
                    ffi::object_get_translation(
                        *(view::elements::<8>(this.add(MAP_EDITOR_SELECTED)).get(0i32 as u64))
                            .cast::<Ptr>(),
                    ),
                    mouseray.add(LINE_SEGMENT_END),
                    tmp_5.create(|dst| {
                        ({
                            let v = view::Components::<3>::load(tmp_4.create(|dst| {
                                (view::Components::<3>::splat(0.5f32)).store(dst);
                            }))
                            .0;
                            view::Components::<4>([v[0], v[1], v[2], 0.5f32])
                        })
                        .store(dst);
                    }),
                    DELETE_ON_DRAW,
                    tmp_6.put(DD_XRAY),
                );
            }
            let wcr_storage =
                std::pin::pin!(Storage::<48>::new(Some(ffi::drop_weap_connection_result)));
            let wcr = wcr_storage.create(|dst| {
                ffi::init_weap_connection_result(dst);
            });
            let weap_obj: Ptr = *(view::elements::<8>(this.add(MAP_EDITOR_SELECTED))
                .get(0i32 as u64))
            .cast::<Ptr>();
            ffi::draw_weapon_connection_ui(
                *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                this.add(MAP_EDITOR_IMUI_CONTEXT),
                ffi::item_object_item_ref(weap_obj),
                wcr,
            );
            if !(*wcr.add(WEAP_CONNECTION_RESULT_MO).cast::<Ptr>()).is_null() {
                if (*this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() as i32) == (CONNECT as i32) {
                    ffi::movement_object_attach_item_to_slot_editor(
                        *wcr.add(WEAP_CONNECTION_RESULT_MO).cast::<Ptr>(),
                        ffi::object_get_id(weap_obj),
                        *wcr.add(WEAP_CONNECTION_RESULT_SLOT)
                            .add(ATTACHMENT_SLOT_TYPE)
                            .cast::<u32>(),
                        *wcr.add(WEAP_CONNECTION_RESULT_SLOT)
                            .add(ATTACHMENT_SLOT_MIRRORED)
                            .cast::<bool>(),
                        wcr.add(WEAP_CONNECTION_RESULT_SLOT)
                            .add(ATTACHMENT_SLOT_ATTACHMENT_REF),
                    );
                } else {
                    ffi::object_disconnect(
                        weap_obj,
                        *wcr.add(WEAP_CONNECTION_RESULT_MO).cast::<Ptr>(),
                    );
                }
                ffi::map_editor_queue_save_history_state(this);
            }
        }
        ffi::vector_clear(this.add(MAP_EDITOR_BOX_OBJECTS));
        ffi::vector_reserve(this.add(MAP_EDITOR_BOX_OBJECTS), 64i32 as u64);
        if ((*this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() as i32) == (CONNECT as i32))
            || ((*this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() as i32) == (DISCONNECT as i32))
        {
            let mut highlit_obj: Ptr = NULL;
            let connection_type: u32 = ffi::get_connection_type(this.add(MAP_EDITOR_SELECTED));
            if (*this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() as i32) == (CONNECT as i32) {
                let mut highlit_obj_dist: f32 = 3.402_823_5E38_f32;
                if (connection_type as i32) != (K_CT_NONE as i32) {
                    {
                        let range4: Ptr = (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_OBJECTS);
                        let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4 = begin4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range4).first);
                        });
                        let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4 = end4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range4).last);
                        });
                        while view::cursor(begin4) != view::cursor(end4) {
                            {
                                let mut obj_2: Ptr = *view::cursor(begin4).cast::<Ptr>();
                                {
                                    if ffi::map_editor_is_type_enabled(
                                        this,
                                        ffi::object_get_type(obj_2),
                                    ) {
                                        let mut add_object: bool =
                                            ffi::object_selected(obj_2) != 0u32;
                                        if !(ffi::object_selected(obj_2) != 0u32) {
                                            {
                                                let range7: Ptr = this.add(MAP_EDITOR_SELECTED);
                                                let begin7_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin7 = begin7_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<8>(range7).first,
                                                    );
                                                });
                                                let end7_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end7 = end7_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<8>(range7).last,
                                                    );
                                                });
                                                'cycle_4: while view::cursor(begin7)
                                                    != view::cursor(end7)
                                                {
                                                    {
                                                        let j: Ptr = view::cursor(begin7);
                                                        {
                                                            if (ffi::object_get_type(
                                                                *j.cast::<Ptr>(),
                                                            )
                                                                as i32)
                                                                == (HOTSPOT_OBJECT as i32)
                                                            {
                                                                let selected_obj: Ptr =
                                                                    *j.cast::<Ptr>();
                                                                if ffi::hotspot_accept_connections_to(selected_obj, obj_2) {
                                                                    if (ffi::object_get_type(obj_2) as i32) == (HOTSPOT_OBJECT as i32) {
                                                                        if ffi::hotspot_accept_connections_from_implemented(obj_2) {
                                                                            add_object = ffi::object_accept_connections_from(obj_2, connection_type, selected_obj);
                                                                            if !add_object {add_object = false;break 'cycle_4;}
                                                                        } else {add_object = true;}
                                                                    } else {add_object = true;}
                                                                } else {add_object = false;break 'cycle_4;}
                                                            } else {
                                                                add_object = ffi::object_accept_connections_from(obj_2, connection_type, *j.cast::<Ptr>());
                                                                if !add_object {
                                                                    add_object = false;
                                                                    break 'cycle_4;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    view::advance_cursor(begin7, 8);
                                                }
                                            }
                                        }
                                        if add_object {
                                            let point_storage =
                                                std::pin::pin!(Storage::<12>::new(None));
                                            let point = point_storage.create(|dst| {
                                                (view::Components::<3>::splat(0.0)).store(dst);
                                            });
                                            let normal_storage =
                                                std::pin::pin!(Storage::<12>::new(None));
                                            let normal = normal_storage.create(|dst| {
                                                (view::Components::<3>::splat(0.0)).store(dst);
                                            });
                                            if ffi::object_line_check(
                                                obj_2,
                                                mouseray.add(LINE_SEGMENT_START),
                                                mouseray.add(LINE_SEGMENT_END),
                                                point,
                                                normal,
                                            ) != 1i32.wrapping_neg()
                                            {
                                                let dist_sq: f32 = {
                                                    let tmp_7 =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    let tmp_8 =
                                                        std::pin::pin!(Storage::<12>::new(None));
                                                    view::Components::<3>::load(tmp_7.create(
                                                        |dst| {
                                                            view::Components::<3>::load(point)
                                                                .sub(view::Components::<3>::load(
                                                                    mouseray
                                                                        .add(LINE_SEGMENT_START),
                                                                ))
                                                                .store(dst);
                                                        },
                                                    ))
                                                    .dot(view::Components::<3>::load(tmp_8.create(
                                                        |dst| {
                                                            view::Components::<3>::load(point)
                                                                .sub(view::Components::<3>::load(
                                                                    mouseray
                                                                        .add(LINE_SEGMENT_START),
                                                                ))
                                                                .store(dst);
                                                        },
                                                    )))
                                                };
                                                if dist_sq < highlit_obj_dist {
                                                    highlit_obj = obj_2;
                                                    highlit_obj_dist = dist_sq;
                                                }
                                            }
                                            ffi::vector_push_back(
                                                this.add(MAP_EDITOR_BOX_OBJECTS),
                                                (&raw mut obj_2).cast::<u8>(),
                                            );
                                        }
                                    }
                                }
                            }
                            view::advance_cursor(begin4, 8);
                        }
                    }
                }
            } else {
                let mut highlit_obj_dist_2: f32 = 3.402_823_5E38_f32;
                let connected_ids_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let connected_ids = connected_ids_storage.create(|dst| {
                    ffi::init_vector_3(dst);
                });
                ffi::vector_reserve_2(connected_ids, 64i32 as u64);
                {
                    let range3_2: Ptr = this.add(MAP_EDITOR_SELECTED);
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
                            let mut selected_obj_2: Ptr = *view::cursor(begin3_2).cast::<Ptr>();
                            {
                                ffi::vector_push_back(
                                    this.add(MAP_EDITOR_BOX_OBJECTS),
                                    (&raw mut selected_obj_2).cast::<u8>(),
                                );
                                ffi::vector_clear_2(connected_ids);
                                ffi::object_get_connection_i_ds(selected_obj_2, connected_ids);
                                {
                                    let range4_2: Ptr = connected_ids;
                                    let begin4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin4_2 = begin4_2_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<4>(range4_2).first);
                                    });
                                    let end4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end4_2 = end4_2_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<4>(range4_2).last);
                                    });
                                    while view::cursor(begin4_2) != view::cursor(end4_2) {
                                        {
                                            let connected_id: i32 =
                                                *view::cursor(begin4_2).cast::<i32>();
                                            {
                                                let mut obj_3: Ptr =
                                                    ffi::scene_graph_get_object_from_id(
                                                        *this
                                                            .add(MAP_EDITOR_SCENEGRAPH)
                                                            .cast::<Ptr>(),
                                                        connected_id,
                                                    );
                                                {
                                                    let tmp_9 =
                                                        std::pin::pin!(Storage::<24>::new(None));
                                                    ffi::get_closest(
                                                        tmp_9.create(|dst| {
                                                            copy_bytes(mouseray, dst, 24);
                                                        }),
                                                        obj_3,
                                                        (&raw mut highlit_obj).cast::<u8>(),
                                                        (&raw mut highlit_obj_dist_2).cast::<u8>(),
                                                    );
                                                }
                                                ffi::vector_push_back(
                                                    this.add(MAP_EDITOR_BOX_OBJECTS),
                                                    (&raw mut obj_3).cast::<u8>(),
                                                );
                                            }
                                        }
                                        view::advance_cursor(begin4_2, 4);
                                    }
                                }
                                {
                                    let range4_3: Ptr = selected_obj_2.add(OBJECT_CONNECTED_TO);
                                    let begin4_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin4_3 = begin4_3_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<4>(range4_3).first);
                                    });
                                    let end4_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end4_3 = end4_3_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<4>(range4_3).last);
                                    });
                                    while view::cursor(begin4_3) != view::cursor(end4_3) {
                                        {
                                            let id_2: i32 = *view::cursor(begin4_3).cast::<i32>();
                                            {
                                                let mut obj_4: Ptr =
                                                    ffi::scene_graph_get_object_from_id(
                                                        *this
                                                            .add(MAP_EDITOR_SCENEGRAPH)
                                                            .cast::<Ptr>(),
                                                        id_2,
                                                    );
                                                {
                                                    let tmp_10 =
                                                        std::pin::pin!(Storage::<24>::new(None));
                                                    ffi::get_closest(
                                                        tmp_10.create(|dst| {
                                                            copy_bytes(mouseray, dst, 24);
                                                        }),
                                                        obj_4,
                                                        (&raw mut highlit_obj).cast::<u8>(),
                                                        (&raw mut highlit_obj_dist_2).cast::<u8>(),
                                                    );
                                                }
                                                ffi::vector_push_back(
                                                    this.add(MAP_EDITOR_BOX_OBJECTS),
                                                    (&raw mut obj_4).cast::<u8>(),
                                                );
                                            }
                                        }
                                        view::advance_cursor(begin4_3, 4);
                                    }
                                }
                                {
                                    let range4_4: Ptr = selected_obj_2.add(OBJECT_CONNECTED_FROM);
                                    let begin4_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin4_4 = begin4_4_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<4>(range4_4).first);
                                    });
                                    let end4_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end4_4 = end4_4_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<4>(range4_4).last);
                                    });
                                    while view::cursor(begin4_4) != view::cursor(end4_4) {
                                        {
                                            let id_3: i32 = *view::cursor(begin4_4).cast::<i32>();
                                            {
                                                let mut obj_5: Ptr =
                                                    ffi::scene_graph_get_object_from_id(
                                                        *this
                                                            .add(MAP_EDITOR_SCENEGRAPH)
                                                            .cast::<Ptr>(),
                                                        id_3,
                                                    );
                                                {
                                                    let tmp_11 =
                                                        std::pin::pin!(Storage::<24>::new(None));
                                                    ffi::get_closest(
                                                        tmp_11.create(|dst| {
                                                            copy_bytes(mouseray, dst, 24);
                                                        }),
                                                        obj_5,
                                                        (&raw mut highlit_obj).cast::<u8>(),
                                                        (&raw mut highlit_obj_dist_2).cast::<u8>(),
                                                    );
                                                }
                                                ffi::vector_push_back(
                                                    this.add(MAP_EDITOR_BOX_OBJECTS),
                                                    (&raw mut obj_5).cast::<u8>(),
                                                );
                                            }
                                        }
                                        view::advance_cursor(begin4_4, 4);
                                    }
                                }
                            }
                        }
                        view::advance_cursor(begin3_2, 8);
                    }
                }
            }
            if (connection_type as i32) == (K_CT_ENV_OBJECTS_AND_GROUPS as i32) {
                // Attach static objects to character bones
                static mut max_selected_objects: u32 = 32u32;
                if view::elements::<8>(this.add(MAP_EDITOR_SELECTED)).len()
                    <= (max_selected_objects as u64)
                {
                    let selected_objects_storage = std::pin::pin!(Storage::<256>::new(None));
                    let selected_objects = selected_objects_storage.zeroed();
                    {
                        let mut i: u64 = 0i32 as u64;
                        let len: u64 = view::elements::<8>(this.add(MAP_EDITOR_SELECTED)).len();
                        while i < len {
                            {
                                {
                                    let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_13 = std::pin::pin!(Storage::<16>::new(None));
                                    let tmp_14 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::debug_draw_add_line_3(
                                        ffi::debug_draw_instance(),
                                        ffi::object_get_translation(
                                            *(view::elements::<8>(this.add(MAP_EDITOR_SELECTED))
                                                .get(i))
                                            .cast::<Ptr>(),
                                        ),
                                        mouseray.add(LINE_SEGMENT_END),
                                        tmp_13.create(|dst| {
                                            ({
                                                let v = view::Components::<3>::load(tmp_12.create(
                                                    |dst| {
                                                        (view::Components::<3>::splat(0.5f32))
                                                            .store(dst);
                                                    },
                                                ))
                                                .0;
                                                view::Components::<4>([v[0], v[1], v[2], 0.5f32])
                                            })
                                            .store(dst);
                                        }),
                                        DELETE_ON_DRAW,
                                        tmp_14.put(DD_XRAY),
                                    );
                                }
                                *(array_element::<8>(selected_objects, i as isize)).cast::<Ptr>() =
                                    *(view::elements::<8>(this.add(MAP_EDITOR_SELECTED)).get(i))
                                        .cast::<Ptr>();
                            }
                            i = i.wrapping_add(1u64);
                        }
                    }
                    let movement_objects: Ptr = (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_MOVEMENT_OBJECTS);
                    {
                        let range4_5: Ptr = movement_objects;
                        let begin4_5_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4_5 = begin4_5_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range4_5).first);
                        });
                        let end4_5_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4_5 = end4_5_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range4_5).last);
                        });
                        while view::cursor(begin4_5) != view::cursor(end4_5) {
                            {
                                let movement_object: Ptr = view::cursor(begin4_5);
                                {
                                    let mo: Ptr = *movement_object.cast::<Ptr>();
                                    if ffi::rigged_object_draw_bone_connect_ui(
                                        ffi::movement_object_rigged_object(mo),
                                        selected_objects,
                                        view::elements::<8>(this.add(MAP_EDITOR_SELECTED)).len()
                                            as i32,
                                        this.add(MAP_EDITOR_IMUI_CONTEXT),
                                        *this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>(),
                                        ffi::object_get_id(mo),
                                    ) {
                                        ffi::map_editor_queue_save_history_state(this);
                                    }
                                }
                            }
                            view::advance_cursor(begin4_5, 8);
                        }
                    }
                }
            }
            {
                let range2: Ptr = this.add(MAP_EDITOR_SELECTED);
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
                        let i_2: Ptr = view::cursor(begin2);
                        {
                            let start_2_storage = std::pin::pin!(Storage::<12>::new(None));
                            let start_2 = start_2_storage.create(|dst| {
                                copy_bytes(
                                    ffi::object_get_translation(*i_2.cast::<Ptr>()),
                                    dst,
                                    12,
                                );
                            });
                            {
                                let mut j_2: u64 = 0i32 as u64;
                                while j_2
                                    < view::elements::<4>(
                                        (*i_2.cast::<Ptr>()).add(OBJECT_CONNECTED_TO),
                                    )
                                    .len()
                                {
                                    {
                                        let end_2_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let end_2 = end_2_storage.create(|dst| {
                                            copy_bytes(
                                                ffi::object_get_translation(
                                                    ffi::scene_graph_get_object_from_id(
                                                        *this
                                                            .add(MAP_EDITOR_SCENEGRAPH)
                                                            .cast::<Ptr>(),
                                                        *(view::elements::<4>(
                                                            (*i_2.cast::<Ptr>())
                                                                .add(OBJECT_CONNECTED_TO),
                                                        )
                                                        .get(j_2))
                                                        .cast::<i32>(),
                                                    ),
                                                ),
                                                dst,
                                                12,
                                            );
                                        });
                                        {
                                            let tmp_15 = std::pin::pin!(Storage::<16>::new(None));
                                            ffi::debug_draw_add_line(
                                                ffi::debug_draw_instance(),
                                                start_2,
                                                end_2,
                                                tmp_15.create(|dst| {
                                                    (view::Components::<4>([
                                                        0.0f32, 1.0f32, 0.0f32, 0.8_f32,
                                                    ]))
                                                    .store(dst);
                                                }),
                                                DELETE_ON_DRAW,
                                            );
                                        }
                                        {
                                            let tmp_16 = std::pin::pin!(Storage::<16>::new(None));
                                            let tmp_17 = std::pin::pin!(Storage::<4>::new(None));
                                            ffi::debug_draw_add_line_3(
                                                ffi::debug_draw_instance(),
                                                start_2,
                                                end_2,
                                                tmp_16.create(|dst| {
                                                    (view::Components::<4>([
                                                        0.0f32, 1.0f32, 0.0f32, 0.3_f32,
                                                    ]))
                                                    .store(dst);
                                                }),
                                                DELETE_ON_DRAW,
                                                tmp_17.put(DD_XRAY),
                                            );
                                        }
                                    }
                                    j_2 = j_2.wrapping_add(1u64);
                                }
                            }
                            {
                                let mut j_3: u64 = 0i32 as u64;
                                while j_3
                                    < view::elements::<4>(
                                        (*i_2.cast::<Ptr>()).add(OBJECT_CONNECTED_FROM),
                                    )
                                    .len()
                                {
                                    {
                                        let end_3_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let end_3 = end_3_storage.create(|dst| {
                                            copy_bytes(
                                                ffi::object_get_translation(
                                                    ffi::scene_graph_get_object_from_id(
                                                        *this
                                                            .add(MAP_EDITOR_SCENEGRAPH)
                                                            .cast::<Ptr>(),
                                                        *(view::elements::<4>(
                                                            (*i_2.cast::<Ptr>())
                                                                .add(OBJECT_CONNECTED_FROM),
                                                        )
                                                        .get(j_3))
                                                        .cast::<i32>(),
                                                    ),
                                                ),
                                                dst,
                                                12,
                                            );
                                        });
                                        {
                                            let tmp_18 = std::pin::pin!(Storage::<16>::new(None));
                                            ffi::debug_draw_add_line(
                                                ffi::debug_draw_instance(),
                                                start_2,
                                                end_3,
                                                tmp_18.create(|dst| {
                                                    (view::Components::<4>([
                                                        1.0f32, 0.0f32, 0.0f32, 0.8_f32,
                                                    ]))
                                                    .store(dst);
                                                }),
                                                DELETE_ON_DRAW,
                                            );
                                        }
                                        {
                                            let tmp_19 = std::pin::pin!(Storage::<16>::new(None));
                                            let tmp_20 = std::pin::pin!(Storage::<4>::new(None));
                                            ffi::debug_draw_add_line_3(
                                                ffi::debug_draw_instance(),
                                                start_2,
                                                end_3,
                                                tmp_19.create(|dst| {
                                                    (view::Components::<4>([
                                                        1.0f32, 0.0f32, 0.0f32, 0.3_f32,
                                                    ]))
                                                    .store(dst);
                                                }),
                                                DELETE_ON_DRAW,
                                                tmp_20.put(DD_XRAY),
                                            );
                                        }
                                    }
                                    j_3 = j_3.wrapping_add(1u64);
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            {
                let range2_2: Ptr = this.add(MAP_EDITOR_BOX_OBJECTS);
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
                        let box_object: Ptr = view::cursor(begin2_2);
                        {
                            ffi::draw_box(
                                (*box_object.cast::<Ptr>()).add(OBJECT_BOX),
                                *box_object.cast::<Ptr>(),
                                (*box_object.cast::<Ptr>() == highlit_obj)
                                    || (ffi::object_selected(*box_object.cast::<Ptr>()) != 0u32),
                                (*box_object.cast::<Ptr>()).add(OBJECT_BOX_COLOR),
                            );
                        }
                    }
                    view::advance_cursor(begin2_2, 8);
                }
            }
        } else {
            ffi::imui_context_clear_hot(this.add(MAP_EDITOR_IMUI_CONTEXT));
        }
        if *this.add(MAP_EDITOR_TERRAIN_PREVIEW_MODE).cast::<bool>() {
            let width: i32 = *ffi::graphics_instance()
                .add(GRAPHICS_WINDOW_DIMS)
                .cast::<i32>();
            let height: i32 = *ffi::graphics_instance()
                .add(GRAPHICS_WINDOW_DIMS)
                .wrapping_add(4)
                .cast::<i32>();
            {
                let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_size(tmp_21.create(|dst| {
                    ffi::init_im_vec2(dst, 256.0f32, 54.0f32);
                }));
            }
            {
                let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_set_next_window_pos(tmp_22.create(|dst| {
                    ffi::init_im_vec2(
                        dst,
                        ((width as f32) * 0.5f32) - 128.0f32,
                        (height as f32) - 64.0f32,
                    );
                }));
            }
            ffi::im_gui_begin(
                c_text(c"##terrainpreview"),
                NULL,
                ((IM_GUI_WINDOW_FLAGS_NO_TITLE_BAR as i32)
                    | (IM_GUI_WINDOW_FLAGS_NO_RESIZE as i32))
                    | (IM_GUI_WINDOW_FLAGS_NO_MOVE as i32),
            );
            crate::gui::dimgui::format::text("Terrain preview mode");
            if ffi::im_gui_button(c_text(c"Use new terrain")) {
                if !(*this.add(MAP_EDITOR_TERRAIN_PREVIEW).cast::<Ptr>()).is_null() {
                    let terrain_info_storage =
                        std::pin::pin!(Storage::<216>::new(Some(ffi::drop_terrain_info)));
                    let terrain_info = terrain_info_storage.create(|dst| {
                        ffi::init_terrain_info_2(
                            dst,
                            ffi::terrain_object_terrain_info(
                                *this.add(MAP_EDITOR_TERRAIN_PREVIEW).cast::<Ptr>(),
                            ),
                        );
                    });
                    *terrain_info.add(TERRAIN_INFO_MINIMAL).cast::<bool>() = false;
                    let terrain_object_ptr: Ptr =
                        *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_TERRAIN_OBJECT))
                        .cast::<Ptr>();
                    if !terrain_object_ptr.is_null() {
                        ffi::scene_graph_unlink_object(
                            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                            terrain_object_ptr,
                        );
                        ffi::delete_object(terrain_object_ptr);
                    }
                    ffi::scene_graph_unlink_object(
                        *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                        *this.add(MAP_EDITOR_TERRAIN_PREVIEW).cast::<Ptr>(),
                    );
                    ffi::delete_terrain_object(*this.add(MAP_EDITOR_TERRAIN_PREVIEW).cast::<Ptr>());
                    *this.add(MAP_EDITOR_TERRAIN_PREVIEW).cast::<Ptr>() = NULL;
                    let new_terrain: Ptr = ffi::new_terrain_object(terrain_info);
                    ffi::object_set_id(new_terrain, 0i32);
                    ffi::scene_graph_add_object(
                        *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                        new_terrain,
                    );
                    *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_TERRAIN_OBJECT))
                    .cast::<Ptr>() = new_terrain;
                    ffi::terrain_object_prepare_physics_mesh(new_terrain);
                    ffi::sky_queue_load_resources(
                        *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY))
                            .cast::<Ptr>(),
                    );
                    ffi::sky_bake_first_pass(
                        *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY))
                            .cast::<Ptr>(),
                    );
                }
                ffi::map_editor_exit_terrain_preview_mode(this);
            }
            ffi::im_gui_same_line();
            if ffi::im_gui_button(c_text(c"Keep old terrain")) {
                if !(*this.add(MAP_EDITOR_TERRAIN_PREVIEW).cast::<Ptr>()).is_null() {
                    ffi::scene_graph_unlink_object(
                        *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                        *this.add(MAP_EDITOR_TERRAIN_PREVIEW).cast::<Ptr>(),
                    );
                    ffi::delete_terrain_object(*this.add(MAP_EDITOR_TERRAIN_PREVIEW).cast::<Ptr>());
                    *this.add(MAP_EDITOR_TERRAIN_PREVIEW).cast::<Ptr>() = NULL;
                } else {
                    let terrain: Ptr = *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_TERRAIN_OBJECT))
                    .cast::<Ptr>();
                    ffi::terrain_object_set_terrain_color_texture(
                        terrain,
                        view::characters(
                            this.add(MAP_EDITOR_REAL_TERRAIN_INFO)
                                .add(TERRAIN_INFO_COLORMAP),
                        )
                        .first,
                    );
                    ffi::terrain_object_set_terrain_weight_texture(
                        terrain,
                        view::characters(
                            this.add(MAP_EDITOR_REAL_TERRAIN_INFO)
                                .add(TERRAIN_INFO_WEIGHTMAP),
                        )
                        .first,
                    );
                    ffi::terrain_object_set_terrain_detail_textures(
                        terrain,
                        this.add(MAP_EDITOR_REAL_TERRAIN_INFO)
                            .add(TERRAIN_INFO_DETAIL_MAP_INFO),
                    );
                }
                ffi::map_editor_exit_terrain_preview_mode(this);
            }
            ffi::im_gui_end();
        }
    }
}

// lineCheckSelected
pub(crate) unsafe extern "C" fn line_check_selected(
    output: Ptr,
    objects: Ptr,
    start: Ptr,
    end: Ptr,
    point: Ptr,
) -> Ptr {
    unsafe {
        let new_collision_storage = std::pin::pin!(Storage::<48>::new(None));
        let new_collision = new_collision_storage.create(|dst| {
            ffi::init_collision(dst);
        });
        *new_collision.add(COLLISION_HIT).cast::<bool>() = false;
        *new_collision.add(COLLISION_HIT_WHAT).cast::<Ptr>() = NULL;
        let new_end_storage = std::pin::pin!(Storage::<12>::new(None));
        let new_end = new_end_storage.create(|dst| {
            copy_bytes(end, dst, 12);
        });
        let normal_storage = std::pin::pin!(Storage::<12>::new(None));
        let normal = normal_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let mut collided: i32 = 1i32.wrapping_neg();
        let mut collide: i32 = 1i32.wrapping_neg();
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
                            collide = ffi::object_line_check(obj, start, new_end, point, normal);
                            if collide != 1i32.wrapping_neg() {
                                view::Components::<3>::load(point).store(new_end);
                                collided = collide;
                                *new_collision.add(COLLISION_HIT).cast::<bool>() = true;
                                view::Components::<3>::load(normal)
                                    .store(new_collision.add(COLLISION_HIT_NORMAL));
                                *new_collision.add(COLLISION_HIT_WHAT).cast::<Ptr>() = obj;
                                *new_collision.add(COLLISION_HIT_HOW).cast::<i32>() = collided;
                                view::Components::<3>::load(new_end)
                                    .store(new_collision.add(COLLISION_HIT_WHERE));
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        copy_bytes(new_collision, output, 48);
        output
    }
}

// lineCheckActiveSelected
pub(crate) unsafe extern "C" fn line_check_active_selected(
    output: Ptr,
    scenegraph: Ptr,
    start: Ptr,
    end: Ptr,
    point: Ptr,
    _normal: Ptr,
) -> Ptr {
    unsafe {
        let new_end_storage = std::pin::pin!(Storage::<12>::new(None));
        let new_end = new_end_storage.create(|dst| {
            copy_bytes(end, dst, 12);
        });
        let tmp_storage = std::pin::pin!(Storage::<48>::new(None));
        let tmp = tmp_storage.create(|dst| {
            ffi::init_collision(dst);
        });
        let ret_storage_2 = std::pin::pin!(Storage::<48>::new(None));
        let ret = ret_storage_2.create(|dst| {
            ffi::init_collision(dst);
        });
        let tmp_point_storage = std::pin::pin!(Storage::<12>::new(None));
        let tmp_point = tmp_point_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let mut point_ptr: Ptr = NULL;
        if !point.is_null() {
            point_ptr = point;
        } else {
            point_ptr = tmp_point;
        }
        // lineCheck aginst the terrain
        if (scenegraph != NULL)
            && (*scenegraph.add(SCENE_GRAPH_TERRAIN_OBJECT).cast::<Ptr>() != NULL)
        {
            let normal_2_storage = std::pin::pin!(Storage::<12>::new(None));
            let normal_2 = normal_2_storage.create(|dst| {
                (view::Components::<3>::splat(0.0)).store(dst);
            });
            if ffi::terrain_object_line_check(
                *scenegraph.add(SCENE_GRAPH_TERRAIN_OBJECT).cast::<Ptr>(),
                start,
                end,
                point_ptr,
                normal_2,
            ) != 1i32.wrapping_neg()
            {
                view::Components::<3>::load(point_ptr).store(new_end);
                {
                    let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                    {
                        let target = new_end;
                        view::Components::<3>::load(target)
                            .add(view::Components::<3>::load(tmp_4.create(|dst| {
                                view::Components::<3>::load(tmp_3.create(|dst| {
                                    ffi::normalize(
                                        dst,
                                        tmp_2.create(|dst| {
                                            view::Components::<3>::load(end)
                                                .sub(view::Components::<3>::load(start))
                                                .store(dst);
                                        }),
                                    );
                                }))
                                .mul(view::Components::<3>::splat(0.01_f32))
                                .store(dst);
                            })))
                            .store(target)
                    };
                }
            }
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<48>::new(None));
            ffi::collision_assign(
                tmp,
                tmp_5.create(|dst| {
                    ffi::line_check_selected(
                        dst,
                        scenegraph.add(SCENE_GRAPH_OBJECTS),
                        start,
                        new_end,
                        point_ptr,
                    );
                }),
            );
        }
        if *tmp.add(COLLISION_HIT).cast::<bool>() {
            view::Components::<3>::load(tmp.add(COLLISION_HIT_WHERE)).store(new_end);
            ffi::collision_assign_2(ret, tmp);
        }
        copy_bytes(ret, output, 48);
        output
    }
}

// OmniGetTool
pub(crate) unsafe extern "C" fn omni_get_tool(
    c: Ptr,
    permission_flags: i32,
    object: Ptr,
    box_value: Ptr,
) -> u32 {
    unsafe {
        let keyboard: Ptr = ffi::input_get_keyboard(ffi::input_instance());
        if ffi::key_command_check_down(
            keyboard,
            K_FORCE_TRANSLATE as i32,
            KIMF_LEVEL_EDITOR_GENERAL,
        ) && ((permission_flags & (CAN_TRANSLATE as i32)) != 0i32)
        {
            return TRANSLATE;
        } else {
            if ffi::key_command_check_down(
                keyboard,
                K_FORCE_SCALE as i32,
                KIMF_LEVEL_EDITOR_GENERAL,
            ) && ((permission_flags & (CAN_SCALE as i32)) != 0i32)
            {
                return SCALE;
            } else {
                if ffi::key_command_check_down(
                    keyboard,
                    K_FORCE_ROTATE as i32,
                    KIMF_LEVEL_EDITOR_GENERAL,
                ) && ((permission_flags & (CAN_ROTATE as i32)) != 0i32)
                {
                    return ROTATE;
                }
            }
        }
        let point_storage = std::pin::pin!(Storage::<12>::new(None));
        let point = point_storage.create(|dst| {
            copy_bytes(c.add(COLLISION_HIT_WHERE), dst, 12);
        });
        let normal_storage = std::pin::pin!(Storage::<12>::new(None));
        let normal = normal_storage.create(|dst| {
            copy_bytes(c.add(COLLISION_HIT_NORMAL), dst, 12);
        });
        // to object space
        let inv_storage = std::pin::pin!(Storage::<64>::new(None));
        let inv = inv_storage.create(|dst| {
            ffi::invert(dst, ffi::object_get_transform(object));
        });
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::mat4_star(inv, point).store(dst);
            }))
            .store(point);
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_3.create(|dst| {
                ffi::normalize(
                    dst,
                    tmp_2.create(|dst| {
                        ffi::mat4_get_rotatedvec3(inv, normal).store(dst);
                    }),
                );
            }))
            .store(normal);
        }
        let which_face: i32 = ffi::box_get_hit_face_index(box_value, normal, point);
        if which_face == 1i32.wrapping_neg() {
            return NO_TOOL;
        }
        let mut point_dist: f32 = 0i32 as f32;
        let closest_point: i32 =
            ffi::box_get_nearest_point_index(box_value, point, (&raw mut point_dist).cast::<u8>());
        {
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
            point_dist = ffi::length(tmp_6.create(|dst| {
                view::Components::<3>::load(tmp_5.create(|dst| {
                    view::Components::<3>::load(point)
                        .sub(view::Components::<3>::load(tmp_4.create(|dst| {
                            ffi::box_get_point(box_value, closest_point).store(dst);
                        })))
                        .store(dst);
                }))
                .div(view::Components::<3>::load(box_value.add(BOX_DIMS)))
                .store(dst);
            }));
        }
        static mut dimensions_shrink: f32 = 0.75f32;
        if ((permission_flags & (CAN_TRANSLATE as i32)) != 0i32)
            && ((!((permission_flags & (CAN_ROTATE as i32)) != 0i32)
                && !((permission_flags & (CAN_SCALE as i32)) != 0i32))
                || ffi::box_is_in_face(box_value, point, which_face, dimensions_shrink))
        {
            return TRANSLATE;
        } else {
            if ((permission_flags & (CAN_SCALE as i32)) != 0i32)
                && (!((permission_flags & (CAN_ROTATE as i32)) != 0i32) || (point_dist < 0.25f32))
            {
                return SCALE;
            } else {
                if (permission_flags & (CAN_ROTATE as i32)) != 0i32 {
                    return ROTATE;
                }
            }
        }
        NO_TOOL
    }
}

// MapEditor::Update
pub(crate) unsafe extern "C" fn map_editor_update(this: Ptr, cursor: Ptr) {
    unsafe {
        if !(*ffi::engine_instance()
            .add(ENGINE_MENU_PAUSED)
            .cast::<bool>())
        {
            // Update editor mouseray
            let mouseray_storage = std::pin::pin!(Storage::<24>::new(None));
            let mouseray = mouseray_storage.create(|dst| {
                ffi::init_line_segment(dst);
            });
            ffi::get_mouse_ray(mouseray);
            if (*this.add(MAP_EDITOR_STATE).cast::<u32>() as i32) == (K_IDLE as i32) {
                let mouseray_collision_selected_storage = std::pin::pin!(Storage::<48>::new(None));
                let mouseray_collision_selected =
                    mouseray_collision_selected_storage.create(|dst| {
                        ffi::line_check_active_selected(
                            dst,
                            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                            mouseray.add(LINE_SEGMENT_START),
                            mouseray.add(LINE_SEGMENT_END),
                            NULL,
                            NULL,
                        );
                    });
                *this.add(MAP_EDITOR_OMNI_TOOL_TOOL).cast::<u32>() = NO_TOOL;
                let hit_something: bool = *mouseray_collision_selected
                    .add(COLLISION_HIT)
                    .cast::<bool>();
                if hit_something {
                    let hit_what: Ptr = *mouseray_collision_selected
                        .add(COLLISION_HIT_WHAT)
                        .cast::<Ptr>();
                    if !hit_what.is_null() {
                        *this.add(MAP_EDITOR_OMNI_TOOL_TOOL).cast::<u32>() = ffi::omni_get_tool(
                            mouseray_collision_selected,
                            *hit_what.add(OBJECT_PERMISSION_FLAGS).cast::<i32>(),
                            hit_what,
                            hit_what.add(OBJECT_BOX),
                        );
                    }
                }
            }
            // Handle sky editor
            if {
                let tmp = std::pin::pin!(Storage::<48>::new(None));
                ((*this.add(MAP_EDITOR_STATE).cast::<u32>() as i32) == (K_SKY_DRAG as i32))
                    || !(*((tmp.create(|dst| {
                        ffi::line_check_active_selected(
                            dst,
                            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                            mouseray.add(LINE_SEGMENT_START),
                            mouseray.add(LINE_SEGMENT_END),
                            NULL,
                            NULL,
                        );
                    }))
                    .add(COLLISION_HIT))
                    .cast::<bool>())
            } {
                let mouseray_dir_storage = std::pin::pin!(Storage::<12>::new(None));
                let mouseray_dir = {
                    let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                    mouseray_dir_storage.create(|dst| {
                        ffi::normalize(
                            dst,
                            tmp_2.create(|dst| {
                                view::Components::<3>::load(mouseray.add(LINE_SEGMENT_END))
                                    .sub(view::Components::<3>::load(
                                        mouseray.add(LINE_SEGMENT_START),
                                    ))
                                    .store(dst);
                            }),
                        );
                    })
                };
                let dst_from_sun: f32 =
                    view::Components::<3>::load(mouseray_dir).dot(view::Components::<3>::load(
                        (*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>()).add(SKY_EDITOR_SUN_DIR),
                    ));
                if (dst_from_sun <= 1.0f32) && (dst_from_sun >= 0.0f32) {
                    let angle_from_sun: f32 = ffi::acosf(dst_from_sun);
                    // Check if we've double-clicked on the sun
                    if !(ffi::sky_editor_handle_select(
                        *this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>(),
                        angle_from_sun,
                    )) {
                        // Get relevant tool based on mouse position
                        if (!(*((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>())
                            .add(SKY_EDITOR_M_SUN_TRANSLATING))
                        .cast::<bool>())
                            && !(*((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>())
                                .add(SKY_EDITOR_M_SUN_SCALING))
                            .cast::<bool>()))
                            && !(*((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>())
                                .add(SKY_EDITOR_M_SUN_ROTATING))
                            .cast::<bool>())
                        {
                            *((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>())
                                .add(SKY_EDITOR_M_TOOL))
                            .cast::<u32>() = ffi::sky_editor_omni_get_tool(
                                *this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>(),
                                angle_from_sun,
                                mouseray,
                            );
                        }
                        // Handle the activated tool
                        if (!(*((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>())
                            .add(SKY_EDITOR_M_SUN_SCALING))
                        .cast::<bool>())
                            && !(*((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>())
                                .add(SKY_EDITOR_M_SUN_ROTATING))
                            .cast::<bool>()))
                            && ((*((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>())
                                .add(SKY_EDITOR_M_TOOL))
                            .cast::<u32>() as i32)
                                == (TRANSLATE as i32))
                        {
                            ffi::sky_editor_handle_sun_translate(
                                *this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>(),
                                angle_from_sun,
                            );
                        }
                        if (!(*((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>())
                            .add(SKY_EDITOR_M_SUN_TRANSLATING))
                        .cast::<bool>())
                            && !(*((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>())
                                .add(SKY_EDITOR_M_SUN_ROTATING))
                            .cast::<bool>()))
                            && ((*((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>())
                                .add(SKY_EDITOR_M_TOOL))
                            .cast::<u32>() as i32)
                                == (SCALE as i32))
                        {
                            ffi::sky_editor_handle_sun_scale(
                                *this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>(),
                                angle_from_sun,
                            );
                        }
                        if (!(*((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>())
                            .add(SKY_EDITOR_M_SUN_TRANSLATING))
                        .cast::<bool>())
                            && !(*((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>())
                                .add(SKY_EDITOR_M_SUN_SCALING))
                            .cast::<bool>()))
                            && ((*((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>())
                                .add(SKY_EDITOR_M_TOOL))
                            .cast::<u32>() as i32)
                                == (ROTATE as i32))
                        {
                            ffi::sky_editor_handle_sun_rotate(
                                *this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>(),
                                angle_from_sun,
                                mouseray_dir,
                                cursor,
                            );
                        }
                    }
                }
            }
            if !ffi::map_editor_check_for_selections(this, mouseray) {
                if (*this.add(MAP_EDITOR_STATE).cast::<u32>() as i32) == (K_IDLE as i32) {
                    ffi::map_editor_handle_shortcuts(this, mouseray);
                }
                ffi::map_editor_update_tools(this, mouseray, cursor);
            }
            // Update cursor
            if (*this.add(MAP_EDITOR_STATE).cast::<u32>() as i32) == (K_IDLE as i32) {
                ffi::map_editor_update_cursor(this, mouseray, cursor);
            }
        }
        if *this.add(MAP_EDITOR_COLOR_HISTORY_COUNTDOWN).cast::<i32>() != 0i32 {
            {
                let place = this.add(MAP_EDITOR_COLOR_HISTORY_COUNTDOWN);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
            };
            if *this.add(MAP_EDITOR_COLOR_HISTORY_COUNTDOWN).cast::<i32>() == 0i32 {
                let mut found_index: i32 = 1i32.wrapping_neg();
                {
                    let mut i: i32 = 0i32;
                    'cycle_1: while i < 20i32 {
                        {
                            let mut close_enough: bool = true;
                            {
                                let mut j: i32 = 0i32;
                                'cycle_2: while j < 4i32 {
                                    {
                                        if ffi::std_fabs(
                                            *(this
                                                .add(MAP_EDITOR_COLOR_HISTORY_CANDIDATE)
                                                .wrapping_offset((j as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                                - *((array_element::<16>(
                                                    this.add(MAP_EDITOR_COLOR_HISTORY),
                                                    i as isize,
                                                ))
                                                .wrapping_offset((j as isize).wrapping_mul(4)))
                                                .cast::<f32>(),
                                        ) > 0.001_f32
                                        {
                                            close_enough = false;
                                            break 'cycle_2;
                                        }
                                    }
                                    j = j.wrapping_add(1i32);
                                }
                            }
                            if close_enough {
                                found_index = i;
                                break 'cycle_1;
                            }
                        }
                        i = i.wrapping_add(1i32);
                    }
                }
                if found_index == 1i32.wrapping_neg() {
                    {
                        let mut i_2: i32 = 20i32.wrapping_sub(1i32);
                        while i_2 > 0i32 {
                            {
                                view::Components::<4>::load(array_element::<16>(
                                    this.add(MAP_EDITOR_COLOR_HISTORY),
                                    i_2.wrapping_sub(1i32) as isize,
                                ))
                                .store(array_element::<16>(
                                    this.add(MAP_EDITOR_COLOR_HISTORY),
                                    i_2 as isize,
                                ));
                            }
                            i_2 = i_2.wrapping_sub(1i32);
                        }
                    }
                } else {
                    {
                        let mut i_3: i32 = found_index;
                        while i_3 > 0i32 {
                            {
                                view::Components::<4>::load(array_element::<16>(
                                    this.add(MAP_EDITOR_COLOR_HISTORY),
                                    i_3.wrapping_sub(1i32) as isize,
                                ))
                                .store(array_element::<16>(
                                    this.add(MAP_EDITOR_COLOR_HISTORY),
                                    i_3 as isize,
                                ));
                            }
                            i_3 = i_3.wrapping_sub(1i32);
                        }
                    }
                }
                view::Components::<4>::load(this.add(MAP_EDITOR_COLOR_HISTORY_CANDIDATE))
                    .store(this.add(MAP_EDITOR_COLOR_HISTORY));
            }
        }
        if *this.add(MAP_EDITOR_SAVE_COUNTDOWN).cast::<i32>() != 0i32 {
            {
                let place = this.add(MAP_EDITOR_SAVE_COUNTDOWN);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
            };
            if *this.add(MAP_EDITOR_SAVE_COUNTDOWN).cast::<i32>() == 0i32 {
                // Add a new state to the state history
                {
                    let place = this
                        .add(MAP_EDITOR_STATE_HISTORY)
                        .add(STATE_HISTORY_CURRENT_STATE);
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                };
                *this
                    .add(MAP_EDITOR_STATE_HISTORY)
                    .add(STATE_HISTORY_NUM_STATES)
                    .cast::<i32>() = (*this
                    .add(MAP_EDITOR_STATE_HISTORY)
                    .add(STATE_HISTORY_CURRENT_STATE)
                    .cast::<i32>())
                .wrapping_add(1i32);
                let state_id: i32 = *this
                    .add(MAP_EDITOR_STATE_HISTORY)
                    .add(STATE_HISTORY_CURRENT_STATE)
                    .cast::<i32>();
                {
                    let chunks: Ptr = this.add(MAP_EDITOR_STATE_HISTORY).add(STATE_HISTORY_CHUNKS);
                    {
                        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
                        let iter = iter_storage.create(|dst| {
                            ffi::list_begin_2(dst, chunks);
                        });
                        while {
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different_2(
                                iter,
                                tmp_3.create(|dst| {
                                    ffi::list_end_2(dst, chunks);
                                }),
                            )
                        } {
                            let chunk: Ptr = ffi::list_iterator_star_2(iter);
                            if *chunk.add(SAVED_CHUNK_STATE_ID).cast::<i32>()
                                >= *this
                                    .add(MAP_EDITOR_STATE_HISTORY)
                                    .add(STATE_HISTORY_CURRENT_STATE)
                                    .cast::<i32>()
                            {
                                {
                                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::list_iterator_assign(
                                        iter,
                                        tmp_5.create(|dst| {
                                            ffi::list_erase(
                                                dst,
                                                chunks,
                                                tmp_4.create(|dst| {
                                                    ffi::init_list_const_iterator(dst, iter);
                                                }),
                                            );
                                        }),
                                    );
                                }
                            } else {
                                ffi::list_iterator_next_2(iter);
                            }
                        }
                    }
                }
                let graphics: Ptr = ffi::graphics_instance();
                if !(*graphics.add(GRAPHICS_NAV_MESH_OUT_OF_DATE).cast::<bool>()) {
                    *graphics
                        .add(GRAPHICS_NAV_MESH_OUT_OF_DATE_CHUNK)
                        .cast::<i32>() = state_id;
                }
                {
                    crate::logging::Line::new(INFO, b"__", b"map_editor.cpp", 1249)
                        .bytes(b"Saving history state ")
                        .number((state_id) as i32)
                        .bytes(b"...")
                        .newline();
                }
                {
                    crate::logging::Line::new(INFO, b"__", b"map_editor.cpp", 1250)
                        .bytes(b"-----------------------")
                        .newline();
                }
                // Get iterator to last saved chunk before current state save
                let chunks_2: Ptr = this.add(MAP_EDITOR_STATE_HISTORY).add(STATE_HISTORY_CHUNKS);
                let last_chunk_storage = std::pin::pin!(Storage::<8>::new(None));
                let last_chunk = last_chunk_storage.create(|dst| {
                    ffi::list_end_2(dst, chunks_2);
                });
                if {
                    let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_different_2(
                        last_chunk,
                        tmp_8.create(|dst| {
                            ffi::list_begin_2(dst, chunks_2);
                        }),
                    )
                } {
                    {
                        let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                        tmp_9.create(|dst| {
                            ffi::list_iterator_prev(dst, last_chunk, 0i32);
                        });
                    }
                }
                ffi::level_save_history_state(
                    *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                        .cast::<Ptr>(),
                    chunks_2,
                    state_id,
                );
                let entities_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                let entities = entities_storage.create(|dst| {
                    ffi::init_vector_2(dst);
                });
                {
                    let range3: Ptr =
                        (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                            let mut obj: Ptr = *view::cursor(begin3).cast::<Ptr>();
                            {
                                if (*obj.add(OBJECT_PARENT).cast::<Ptr>()).is_null()
                                    && !(*obj.add(OBJECT_EXCLUDE_FROM_UNDO).cast::<bool>())
                                {
                                    ffi::vector_push_back(entities, (&raw mut obj).cast::<u8>());
                                }
                            }
                        }
                        view::advance_cursor(begin3, 8);
                    }
                }
                {
                    let range3_2: Ptr = entities;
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
                            let entity: Ptr = view::cursor(begin3_2);
                            {
                                ffi::object_save_history_state(
                                    *entity.cast::<Ptr>(),
                                    chunks_2,
                                    state_id,
                                );
                            }
                        }
                        view::advance_cursor(begin3_2, 8);
                    }
                }
                ffi::sky_editor_save_history_state(
                    *this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>(),
                    chunks_2,
                    state_id,
                );
                // Find out how many chunks have been changed
                let mut num_chunks_changed: i32 = 0i32;
                let num_chunks_checked: i32 = 0i32;
                let chunk_iter_storage = std::pin::pin!(Storage::<8>::new(None));
                let chunk_iter = chunk_iter_storage.create(|dst| {
                    copy_bytes(last_chunk, dst, 8);
                });
                if {
                    let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_different_2(
                        chunk_iter,
                        tmp_10.create(|dst| {
                            ffi::list_end_2(dst, chunks_2);
                        }),
                    )
                } {
                    {
                        let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                        tmp_11.create(|dst| {
                            ffi::list_iterator_next_3(dst, chunk_iter, 0i32);
                        });
                    }
                }
                while {
                    let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_different_2(
                        chunk_iter,
                        tmp_12.create(|dst| {
                            ffi::list_end_2(dst, chunks_2);
                        }),
                    )
                } {
                    {
                        num_chunks_changed = num_chunks_changed.wrapping_add(1i32);
                    }
                    ffi::list_iterator_next_2(chunk_iter);
                }
                // No chunks changed? Don't bother saving this revision
                if (num_chunks_changed == 0i32)
                    && (*this
                        .add(MAP_EDITOR_STATE_HISTORY)
                        .add(STATE_HISTORY_NUM_STATES)
                        .cast::<i32>()
                        > 2i32)
                {
                    ffi::map_editor_undo(this);
                    {
                        let place = this
                            .add(MAP_EDITOR_STATE_HISTORY)
                            .add(STATE_HISTORY_NUM_STATES);
                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
                    };
                    {
                        crate::logging::Line::new(INFO, b"__", b"map_editor.cpp", 1282)
                            .bytes(b"None of ")
                            .number((num_chunks_checked) as i32)
                            .bytes(b" chunks changed... undoing.")
                            .newline();
                    }
                } else {
                    {
                        crate::logging::Line::new(INFO, b"__", b"map_editor.cpp", 1284)
                            .bytes(b"Some of ")
                            .number((num_chunks_checked) as i32)
                            .bytes(b" chunks changed.")
                            .newline();
                    }
                }
                *this.add(MAP_EDITOR_SAVE_COUNTDOWN).cast::<i32>() = 0i32;
                // Overgrowth Online: building together: what this operation changed goes to the others
                if ffi::online_is_active(ffi::online_instance()) {
                    ffi::edit_sync_scan(
                        ffi::online_instance().add(ONLINE_EDIT_SYNC),
                        *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                    );
                }
                // If the last saved chunk global is invalid we try and fix it,
                // This is mainly due to startup, where we don't have a state to point to until the first
                // state is saved.
                if *this
                    .add(MAP_EDITOR_LAST_SAVED_CHUNK_GLOBAL_ID)
                    .cast::<u32>()
                    == (0i32 as u32)
                {
                    ffi::map_editor_set_last_save_on_current_undo_chunk(this);
                }
            }
        }
    }
}

// MapEditor::ShowEditorMessage
pub(crate) unsafe extern "C" fn map_editor_show_editor_message(
    _this: Ptr,
    _type_value: i32,
    message: Ptr,
) {
    unsafe {
        ffi::display_error(c_text(c"Editor Error"), view::characters(message).first, OK);
    }
}

// MapEditor::UpdateCursor
pub(crate) unsafe extern "C" fn map_editor_update_cursor(this: Ptr, mouseray: Ptr, cursor: Ptr) {
    unsafe {
        let mouseray_collision_selected_storage = std::pin::pin!(Storage::<48>::new(None));
        let mouseray_collision_selected = mouseray_collision_selected_storage.create(|dst| {
            ffi::line_check_active_selected(
                dst,
                *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                mouseray.add(LINE_SEGMENT_START),
                mouseray.add(LINE_SEGMENT_END),
                NULL,
                NULL,
            );
        });
        let mut tool_cursor: u32 = 0u32;
        {
            match *this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() as i32 {
                key if key == (OMNI as i32) => {
                    tool_cursor = *this.add(MAP_EDITOR_OMNI_TOOL_TOOL).cast::<u32>();
                }
                key if key == (CONNECT as i32) => {
                    tool_cursor = CONNECT;
                }
                key if key == (DISCONNECT as i32) => {
                    tool_cursor = DISCONNECT;
                }
                key if key == (ADD_ONCE as i32) => {
                    tool_cursor = ADD_ONCE;
                }
                _ => {
                    if *mouseray_collision_selected
                        .add(COLLISION_HIT)
                        .cast::<bool>()
                    {
                        tool_cursor = *this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>();
                    } else {
                        if (!(*((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>())
                            .add(SKY_EDITOR_M_SUN_TRANSLATING))
                        .cast::<bool>())
                            && !(*((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>())
                                .add(SKY_EDITOR_M_SUN_SCALING))
                            .cast::<bool>()))
                            && !(*((*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>())
                                .add(SKY_EDITOR_M_SUN_ROTATING))
                            .cast::<bool>())
                        {
                            ffi::sky_editor_update_cursor(
                                *this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>(),
                                cursor,
                            );
                        }
                        return;
                    }
                }
            }
        }
        {
            match tool_cursor as i32 {
                key if key == (CONNECT as i32) => {
                    ffi::game_cursor_set_cursor(cursor, LINK_CURSOR);
                }
                key if key == (DISCONNECT as i32) => {
                    ffi::game_cursor_set_cursor(cursor, UNLINK_CURSOR);
                }
                key if key == (TRANSLATE as i32) => {
                    ffi::game_cursor_set_cursor(cursor, TRANSLATE_CURSOR);
                }
                key if key == (SCALE as i32) => {
                    ffi::game_cursor_set_cursor(cursor, SCALE_CURSOR);
                }
                key if key == (ROTATE as i32) => {
                    ffi::game_cursor_set_cursor(cursor, ROTATE_CURSOR);
                }
                key if key == (ADD_ONCE as i32) => {
                    ffi::game_cursor_set_cursor(cursor, ADD_CURSOR);
                }
                _ => {
                    ffi::game_cursor_set_cursor(cursor, DEFAULT_CURSOR);
                }
            }
        }
    }
}

// MapEditor::CopySelected
pub(crate) unsafe extern "C" fn map_editor_copy_selected(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::ribbon_flash(
                *this.add(MAP_EDITOR_GUI).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"copy"));
                }),
            );
        }
        ffi::actors_editor_copy_selected_entities(
            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
            this.add(MAP_EDITOR_COPY_DESC_LIST),
        );
    }
}

// MapEditor::Paste
pub(crate) unsafe extern "C" fn map_editor_paste(this: Ptr, mouseray: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::ribbon_flash(
                *this.add(MAP_EDITOR_GUI).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"paste"));
                }),
            );
        }
        let fixed_copy_list_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let fixed_copy_list = fixed_copy_list_storage.create(|dst| {
            ffi::init_vector_4(dst, this.add(MAP_EDITOR_COPY_DESC_LIST));
        });
        ffi::actors_editor_unlocalize_i_ds(
            fixed_copy_list,
            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
        );
        {
            let tmp_2 = std::pin::pin!(Storage::<4108>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<24>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            tmp_4.create(|dst| {
                ffi::actors_editor_add_entities_at_mouse(
                    dst,
                    tmp_2.create(|dst| {
                        ffi::init_path(dst);
                    }),
                    *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                    fixed_copy_list,
                    tmp_3.create(|dst| {
                        copy_bytes(mouseray, dst, 24);
                    }),
                    false,
                );
            });
        }
        ffi::map_editor_queue_save_history_state(this);
    }
}

// HasSelectedDeletableParent
pub(crate) unsafe extern "C" fn has_selected_deletable_parent(obj: Ptr) -> bool {
    unsafe {
        if !(*obj.add(OBJECT_PARENT).cast::<Ptr>()).is_null() {
            if ffi::object_selected(*obj.add(OBJECT_PARENT).cast::<Ptr>()) != 0u32 {
                (*((*obj.add(OBJECT_PARENT).cast::<Ptr>()).add(OBJECT_PERMISSION_FLAGS))
                    .cast::<i32>()
                    & (CAN_DELETE as i32))
                    != 0i32
            } else {
                ffi::has_selected_deletable_parent(*obj.add(OBJECT_PARENT).cast::<Ptr>())
            }
        } else {
            false
        }
    }
}

// MapEditor::DeleteSelected
pub(crate) unsafe extern "C" fn map_editor_delete_selected(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::ribbon_flash(
                *this.add(MAP_EDITOR_GUI).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"delete"));
                }),
            );
        }
        let objects_to_delete_storage =
            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let objects_to_delete = objects_to_delete_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        {
            let mut i: i32 = (view::elements::<8>(
                (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS),
            )
            .len() as i32)
                .wrapping_sub(1i32);
            while i >= 0i32 {
                {
                    let mut obj: Ptr = *(view::elements::<8>(
                        (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS),
                    )
                    .get(i as u64))
                    .cast::<Ptr>();
                    if !ffi::has_selected_deletable_parent(obj) {
                        if (ffi::object_selected(obj) != 0u32)
                            && ((*obj.add(OBJECT_PERMISSION_FLAGS).cast::<i32>()
                                & (CAN_DELETE as i32))
                                != 0i32)
                        {
                            ffi::vector_push_back(objects_to_delete, (&raw mut obj).cast::<u8>());
                        }
                    }
                }
                i = i.wrapping_sub(1i32);
            }
        }
        {
            let range1: Ptr = objects_to_delete;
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
                    let i_2: Ptr = view::cursor(begin1);
                    {
                        ffi::map_editor_remove_object_2(
                            this,
                            *i_2.cast::<Ptr>(),
                            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                        );
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::map_editor_queue_save_history_state(this);
    }
}

// MapEditor::CutSelected
pub(crate) unsafe extern "C" fn map_editor_cut_selected(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::ribbon_flash(
                *this.add(MAP_EDITOR_GUI).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"cut"));
                }),
            );
        }
        ffi::map_editor_copy_selected(this);
        ffi::map_editor_delete_selected(this);
    }
}

// MapEditor::GroupSelected
pub(crate) unsafe extern "C" fn map_editor_group_selected(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::ribbon_flash(
                *this.add(MAP_EDITOR_GUI).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"group"));
                }),
            );
        }
        ffi::map_editor_return_selected(this, this.add(MAP_EDITOR_SELECTED));
        if view::elements::<8>(this.add(MAP_EDITOR_SELECTED)).len() > (1i32 as u64) {
            let child_ids_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let child_ids = child_ids_storage.create(|dst| {
                ffi::init_vector_3(dst);
            });
            {
                let range2: Ptr = this.add(MAP_EDITOR_SELECTED);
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
                            if (*((*i.cast::<Ptr>()).add(OBJECT_PARENT)).cast::<Ptr>()).is_null() {
                                {
                                    let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_2(
                                        child_ids,
                                        tmp_2.put(ffi::object_get_id(*i.cast::<Ptr>())),
                                    );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            if view::elements::<4>(child_ids).len() > (1i32 as u64) {
                let group: Ptr = ffi::new_group();
                if ffi::actors_editor_add_entity(
                    *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                    group,
                ) {
                    ffi::vector_resize(
                        group.add(GROUP_CHILDREN),
                        view::elements::<4>(child_ids).len(),
                    );
                    {
                        let mut i_2: u64 = 0i32 as u64;
                        let len: u64 = view::elements::<4>(child_ids).len();
                        while i_2 < len {
                            {
                                *((view::elements::<48>(group.add(GROUP_CHILDREN)).get(i_2))
                                    .add(CHILD_DIRECT_PTR))
                                .cast::<Ptr>() = ffi::scene_graph_get_object_from_id(
                                    *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                                    *(view::elements::<4>(child_ids).get(i_2)).cast::<i32>(),
                                );
                            }
                            i_2 = i_2.wrapping_add(1u64);
                        }
                    }
                    {
                        let mut i_3: u64 = 0i32 as u64;
                        let len_2: u64 = view::elements::<4>(child_ids).len();
                        while i_3 < len_2 {
                            {
                                ffi::object_set_parent(
                                    *((view::elements::<48>(group.add(GROUP_CHILDREN)).get(i_3))
                                        .add(CHILD_DIRECT_PTR))
                                    .cast::<Ptr>(),
                                    group,
                                );
                            }
                            i_3 = i_3.wrapping_add(1u64);
                        }
                    }
                    ffi::group_init_shape(group);
                    ffi::group_init_rel_mats(group);
                    ffi::map_editor_deselect_all(*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>());
                    ffi::object_select(group, true);
                    ffi::map_editor_queue_save_history_state(this);
                } else {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"map_editor.cpp", 1437)
                            .bytes(b"Failed at adding new Group to scenegraph")
                            .newline();
                    }
                    ffi::delete_group(group);
                }
            }
        }
    }
}

// MapEditor::ContainsPrefabsRecursively
pub(crate) unsafe extern "C" fn map_editor_contains_prefabs_recursively(
    this: Ptr,
    objects: Ptr,
) -> bool {
    unsafe {
        let mut res: bool = false;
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
                    let object: Ptr = view::cursor(begin1);
                    {
                        if ffi::object_is_group_derived(*object.cast::<Ptr>()) {
                            let g: Ptr = *object.cast::<Ptr>();
                            let kids_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                            let kids = kids_storage.create(|dst| {
                                ffi::init_vector_2(dst);
                            });
                            {
                                let range3: Ptr = g.add(GROUP_CHILDREN);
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
                                        let k: Ptr = view::cursor(begin3);
                                        {
                                            ffi::vector_push_back(kids, k.add(CHILD_DIRECT_PTR));
                                        }
                                    }
                                    view::advance_cursor(begin3, 48);
                                }
                            }
                            {
                                let tmp =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                                res = res
                                    || ffi::map_editor_contains_prefabs_recursively(
                                        this,
                                        tmp.create(|dst| {
                                            ffi::init_vector_5(dst, kids);
                                        }),
                                    );
                            }
                            if (ffi::object_get_type(*object.cast::<Ptr>()) as i32)
                                == (PREFAB as i32)
                            {
                                res = true;
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        res
    }
}

// MapEditor::PrefabSelected
pub(crate) unsafe extern "C" fn map_editor_prefab_selected(this: Ptr) -> i32 {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::ribbon_flash(
                *this.add(MAP_EDITOR_GUI).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"prefab"));
                }),
            );
        }
        ffi::map_editor_return_selected(this, this.add(MAP_EDITOR_SELECTED));
        if (view::elements::<8>(this.add(MAP_EDITOR_SELECTED)).len() == (1i32 as u64))
            && ((ffi::object_get_type(
                *(view::elements::<8>(this.add(MAP_EDITOR_SELECTED)).get(0i32 as u64))
                    .cast::<Ptr>(),
            ) as i32)
                == (PREFAB as i32))
        {
            1i32
        } else {
            if {
                let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                ffi::map_editor_contains_prefabs_recursively(
                    this,
                    tmp_2.create(|dst| {
                        ffi::init_vector_5(dst, this.add(MAP_EDITOR_SELECTED));
                    }),
                )
            } {
                2i32
            } else {
                if (view::elements::<8>(this.add(MAP_EDITOR_SELECTED)).len() == (1i32 as u64))
                    && ((ffi::object_get_type(
                        *(view::elements::<8>(this.add(MAP_EDITOR_SELECTED)).get(0i32 as u64))
                            .cast::<Ptr>(),
                    ) as i32)
                        == (GROUP as i32))
                {
                    let f_group: Ptr = *(view::elements::<8>(this.add(MAP_EDITOR_SELECTED))
                        .get(0i32 as u64))
                    .cast::<Ptr>();
                    if ffi::object_has_parent(f_group) {
                        3i32
                    } else {
                        let prefab: Ptr = ffi::new_prefab();
                        if ffi::actors_editor_add_entity(
                            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                            prefab,
                        ) {
                            ffi::map_editor_deselect_all(
                                *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                            );
                            let c_count: u64 =
                                view::elements::<48>(f_group.add(GROUP_CHILDREN)).len();
                            ffi::vector_resize(prefab.add(GROUP_CHILDREN), c_count);
                            {
                                let mut i: u32 = 0i32 as u32;
                                while (i as u64) < c_count {
                                    {
                                        *((view::elements::<48>(prefab.add(GROUP_CHILDREN))
                                            .get(i as u64))
                                        .add(CHILD_DIRECT_PTR))
                                        .cast::<Ptr>() =
                                            *((view::elements::<48>(f_group.add(GROUP_CHILDREN))
                                                .get(i as u64))
                                            .add(CHILD_DIRECT_PTR))
                                            .cast::<Ptr>();
                                    }
                                    i = i.wrapping_add(1u32);
                                }
                            }
                            {
                                let mut i_2: u32 = 0i32 as u32;
                                while (i_2 as u64) < c_count {
                                    {
                                        ffi::object_set_parent(
                                            *((view::elements::<48>(prefab.add(GROUP_CHILDREN))
                                                .get(i_2 as u64))
                                            .add(CHILD_DIRECT_PTR))
                                            .cast::<Ptr>(),
                                            prefab,
                                        );
                                    }
                                    i_2 = i_2.wrapping_add(1u32);
                                }
                            }
                            ffi::vector_clear_3(f_group.add(GROUP_CHILDREN));
                            ffi::scene_graph_unlink_object(
                                *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                                f_group,
                            );
                            ffi::delete_group(f_group);
                            ffi::prefab_init_shape(prefab);
                            ffi::group_init_rel_mats(prefab);
                            ffi::object_select(prefab, true);
                            ffi::map_editor_queue_save_history_state(this);
                            0i32
                        } else {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"map_editor.cpp", 1499)
                                    .bytes(b"Failed at adding prefab to scenegraph")
                                    .newline();
                            }
                            ffi::delete_prefab(prefab);
                            6i32
                        }
                    }
                } else {
                    if view::elements::<8>(this.add(MAP_EDITOR_SELECTED)).len() > (0i32 as u64) {
                        let child_ids_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                        let child_ids = child_ids_storage.create(|dst| {
                            ffi::init_vector_3(dst);
                        });
                        {
                            let range5: Ptr = this.add(MAP_EDITOR_SELECTED);
                            let begin5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin5 = begin5_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range5).first);
                            });
                            let end5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end5 = end5_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range5).last);
                            });
                            while view::cursor(begin5) != view::cursor(end5) {
                                {
                                    let i_3: Ptr = view::cursor(begin5);
                                    {
                                        if (*((*i_3.cast::<Ptr>()).add(OBJECT_PARENT))
                                            .cast::<Ptr>())
                                        .is_null()
                                        {
                                            {
                                                let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                                                ffi::vector_push_back_2(
                                                    child_ids,
                                                    tmp_4.put(ffi::object_get_id(
                                                        *i_3.cast::<Ptr>(),
                                                    )),
                                                );
                                            }
                                        }
                                    }
                                }
                                view::advance_cursor(begin5, 8);
                            }
                        }
                        if view::elements::<4>(child_ids).len() > (0i32 as u64) {
                            let prefab_2: Ptr = ffi::new_prefab();
                            if ffi::actors_editor_add_entity(
                                *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                                prefab_2,
                            ) {
                                ffi::vector_resize(
                                    prefab_2.add(GROUP_CHILDREN),
                                    view::elements::<4>(child_ids).len(),
                                );
                                {
                                    let mut i_4: u64 = 0i32 as u64;
                                    let len: u64 = view::elements::<4>(child_ids).len();
                                    while i_4 < len {
                                        {
                                            *((view::elements::<48>(
                                                prefab_2.add(GROUP_CHILDREN),
                                            )
                                            .get(i_4))
                                            .add(CHILD_DIRECT_PTR))
                                            .cast::<Ptr>() = ffi::scene_graph_get_object_from_id(
                                                *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                                                *(view::elements::<4>(child_ids).get(i_4))
                                                    .cast::<i32>(),
                                            );
                                        }
                                        i_4 = i_4.wrapping_add(1u64);
                                    }
                                }
                                {
                                    let mut i_5: u64 = 0i32 as u64;
                                    let len_2: u64 = view::elements::<4>(child_ids).len();
                                    while i_5 < len_2 {
                                        {
                                            ffi::object_set_parent(
                                                *((view::elements::<48>(
                                                    prefab_2.add(GROUP_CHILDREN),
                                                )
                                                .get(i_5))
                                                .add(CHILD_DIRECT_PTR))
                                                .cast::<Ptr>(),
                                                prefab_2,
                                            );
                                        }
                                        i_5 = i_5.wrapping_add(1u64);
                                    }
                                }
                                ffi::prefab_init_shape(prefab_2);
                                ffi::group_init_rel_mats(prefab_2);
                                ffi::map_editor_deselect_all(
                                    *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                                );
                                ffi::object_select(prefab_2, true);
                                ffi::map_editor_queue_save_history_state(this);
                                0i32
                            } else {
                                {
                                    crate::logging::Line::new(
                                        ERROR,
                                        b"__",
                                        b"map_editor.cpp",
                                        1528,
                                    )
                                    .bytes(b"Failed at adding prefab to scenegraph")
                                    .newline();
                                }
                                ffi::delete_prefab(prefab_2);
                                6i32
                            }
                        } else {
                            4i32
                        }
                    } else {
                        5i32
                    }
                }
            }
        }
    }
}

// MapEditor::UngroupSelected
pub(crate) unsafe extern "C" fn map_editor_ungroup_selected(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::ribbon_flash(
                *this.add(MAP_EDITOR_GUI).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"ungroup"));
                }),
            );
        }
        ffi::map_editor_return_selected(this, this.add(MAP_EDITOR_SELECTED));
        {
            let range1: Ptr = this.add(MAP_EDITOR_SELECTED);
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
                    let i: Ptr = view::cursor(begin1);
                    {
                        if ((ffi::object_get_type(*i.cast::<Ptr>()) as i32) == (GROUP as i32))
                            || ((ffi::object_get_type(*i.cast::<Ptr>()) as i32) == (PREFAB as i32))
                        {
                            ffi::object_set_parent(*i.cast::<Ptr>(), NULL);
                            // Notify everyone that object is deleted
                            let buf_size: i32 = 255i32;
                            let buf_storage = std::pin::pin!(Storage::<255>::new(None));
                            let buf = buf_storage.zeroed();
                            ffi::snprintf(
                                buf,
                                buf_size as u64,
                                c_text(c"notify_deleted %d"),
                                ffi::object_get_id(*i.cast::<Ptr>()),
                            );
                            {
                                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::level_message(
                                    *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                                        .add(SCENE_GRAPH_LEVEL))
                                    .cast::<Ptr>(),
                                    tmp_2.create(|dst| {
                                        ffi::init_basic_string(dst, buf);
                                    }),
                                );
                            }
                            {
                                let range3: Ptr = (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_OBJECTS);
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
                                            ffi::object_notify_deleted(obj, *i.cast::<Ptr>());
                                        }
                                    }
                                    view::advance_cursor(begin3, 8);
                                }
                            }
                            ffi::scene_graph_unlink_object(
                                *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                                *i.cast::<Ptr>(),
                            );
                            ffi::object_dispose(*i.cast::<Ptr>());
                            ffi::delete_object(*i.cast::<Ptr>());
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::map_editor_queue_save_history_state(this);
    }
}

// MapEditor::QueueSaveHistoryState
pub(crate) unsafe extern "C" fn map_editor_queue_save_history_state(this: Ptr) {
    unsafe {
        *this.add(MAP_EDITOR_SAVE_COUNTDOWN).cast::<i32>() = 5i32;
    }
}

// MapEditor::ApplyScriptParams
pub(crate) unsafe extern "C" fn map_editor_apply_script_params(this: Ptr, spm: Ptr, id: i32) {
    unsafe {
        if id == LEVEL_PARAM_ID {
            if !(ffi::test_script_params_equal(
                spm,
                ffi::script_params_get_parameter_map(ffi::level_script_params(
                    *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                        .cast::<Ptr>(),
                )),
            )) {
                ffi::scene_graph_apply_script_params(
                    *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                    spm,
                );
                ffi::map_editor_queue_save_history_state(this);
            }
        } else {
            let obj: Ptr = ffi::scene_graph_get_object_from_id(
                *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                id,
            );
            if !obj.is_null() {
                let new_spm: Ptr = spm;
                let iter_storage = std::pin::pin!(Storage::<8>::new(None));
                let _iter = iter_storage.create(|dst| {
                    ffi::init_rb_tree_iterator(dst);
                });
                if !(ffi::test_script_params_equal(new_spm, ffi::object_get_script_param_map(obj)))
                {
                    ffi::object_set_script_params(obj, new_spm);
                    ffi::map_editor_queue_save_history_state(this);
                }
            }
        }
    }
}

// CollisionSortableCompare
pub(crate) unsafe extern "C" fn collision_sortable_compare(a: Ptr, b: Ptr) -> bool {
    unsafe {
        *a.add(COLLISION_SORTABLE_DIST).cast::<f32>()
            < *b.add(COLLISION_SORTABLE_DIST).cast::<f32>()
    }
}

// MapEditor::HandleShortcuts
pub(crate) unsafe extern "C" fn map_editor_handle_shortcuts(this: Ptr, mouseray: Ptr) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        let keyboard: Ptr = ffi::input_get_keyboard(ffi::input_instance());
        if ffi::key_command_check_pressed(
            keyboard,
            K_EDIT_SCRIPT_PARAMS as i32,
            KIMF_LEVEL_EDITOR_GENERAL,
        ) {
            *ffi::global_show_selected().cast::<bool>() =
                !(*ffi::global_show_selected().cast::<bool>());
        }
        if ffi::key_command_check_pressed(
            keyboard,
            K_SEARCH_SCENEGRAPH as i32,
            KIMF_LEVEL_EDITOR_GENERAL,
        ) {
            *ffi::global_select_scenegraph_search().cast::<bool>() = true;
            *ffi::global_show_scenegraph().cast::<bool>() = true;
        }
        if ffi::key_command_check_pressed(keyboard, K_SCENEGRAPH as i32, KIMF_LEVEL_EDITOR_GENERAL)
        {
            *ffi::global_show_scenegraph().cast::<bool>() =
                !(*ffi::global_show_scenegraph().cast::<bool>());
        }
        if ffi::key_command_check_pressed(keyboard, K_EDIT_COLOR as i32, KIMF_LEVEL_EDITOR_GENERAL)
        {
            // Color picking.
            *ffi::global_show_color_picker().cast::<bool>() =
                !(*ffi::global_show_color_picker().cast::<bool>());
        }
        if ffi::key_command_check_pressed(
            keyboard,
            K_TOGGLE_PLAYER as i32,
            KIMF_LEVEL_EDITOR_GENERAL,
        ) {
            ffi::map_editor_return_selected(this, this.add(MAP_EDITOR_SELECTED));
            let mut one_character_selected: bool = false;
            if (view::elements::<8>(this.add(MAP_EDITOR_SELECTED)).len() == (1i32 as u64))
                && ((ffi::object_get_type(
                    *(view::elements::<8>(this.add(MAP_EDITOR_SELECTED)).get(0i32 as u64))
                        .cast::<Ptr>(),
                ) as i32)
                    == (MOVEMENT_OBJECT as i32))
            {
                one_character_selected = true;
            }
            if one_character_selected {
                let mo: Ptr = *(view::elements::<8>(this.add(MAP_EDITOR_SELECTED))
                    .get(0i32 as u64))
                .cast::<Ptr>();
                *mo.add(MOVEMENT_OBJECT_IS_PLAYER).cast::<bool>() =
                    !(*mo.add(MOVEMENT_OBJECT_IS_PLAYER).cast::<bool>());
                ffi::map_editor_queue_save_history_state(this);
                if ffi::online_is_hosting(online) {
                    if !(*mo.add(MOVEMENT_OBJECT_IS_PLAYER).cast::<bool>()) {
                        ffi::online_remove_free_avatar_id(online, ffi::object_get_id(mo) as u32);
                    } else {
                        ffi::online_add_free_avatar_id(online, ffi::object_get_id(mo) as u32);
                    }
                }
            }
        }
        // Handle switching editor type
        if ffi::key_command_check_pressed(
            keyboard,
            K_TOGGLE_OBJECT_EDITING as i32,
            KIMF_LEVEL_EDITOR_GENERAL,
        ) {
            ffi::map_editor_set_type_enabled(
                this,
                ENV_OBJECT,
                !ffi::map_editor_is_type_enabled(this, ENV_OBJECT),
            );
        }
        if ffi::key_command_check_pressed(
            keyboard,
            K_TOGGLE_DECAL_EDITING as i32,
            KIMF_LEVEL_EDITOR_GENERAL,
        ) {
            ffi::map_editor_set_type_enabled(
                this,
                DECAL_OBJECT,
                !ffi::map_editor_is_type_enabled(this, DECAL_OBJECT),
            );
        }
        if ffi::key_command_check_pressed(
            keyboard,
            K_TOGGLE_HOTSPOT_EDITING as i32,
            KIMF_LEVEL_EDITOR_GENERAL,
        ) {
            ffi::map_editor_set_type_enabled(
                this,
                HOTSPOT_OBJECT,
                !ffi::map_editor_is_type_enabled(this, HOTSPOT_OBJECT),
            );
        }
        // Handle saves
        // This bool is needed because the new default keybind for "save level as"
        // is the old "save selected items", so to keep backward/forward compatibility
        // it needs to be able to have the same keybind, but override the old behaviour
        let mut save_triggered: bool = false;
        if ffi::key_command_check_pressed(
            keyboard,
            K_SAVE_LEVEL_AS as i32,
            KIMF_LEVEL_EDITOR_GENERAL,
        ) {
            ffi::map_editor_save_level(this, K_SAVE_AS);
            save_triggered = true;
        }
        if ffi::key_command_check_pressed(keyboard, K_SAVE_LEVEL as i32, KIMF_LEVEL_EDITOR_GENERAL)
        {
            ffi::map_editor_save_level(this, K_SAVE_IN_PLACE);
        }
        if !save_triggered
            && ffi::key_command_check_pressed(
                keyboard,
                K_SAVE_SELECTED_ITEMS as i32,
                KIMF_LEVEL_EDITOR_GENERAL,
            )
        {
            ffi::key_command_check_pressed(
                keyboard,
                K_SAVE_LEVEL_AS as i32,
                KIMF_LEVEL_EDITOR_GENERAL,
            );
            ffi::map_editor_save_selected(this);
        }
        // handle undo/redo
        if ffi::key_command_check_pressed(keyboard, K_REDO as i32, KIMF_LEVEL_EDITOR_GENERAL) {
            ffi::map_editor_redo_here(this);
        }
        if ffi::key_command_check_pressed(keyboard, K_UNDO as i32, KIMF_LEVEL_EDITOR_GENERAL) {
            ffi::map_editor_undo_here(this);
        }
        // handle copy/paste
        if ffi::key_command_check_pressed(keyboard, K_COPY as i32, KIMF_LEVEL_EDITOR_GENERAL) {
            ffi::map_editor_copy_selected(this);
        }
        if ffi::key_command_check_pressed(keyboard, K_CUT as i32, KIMF_LEVEL_EDITOR_GENERAL) {
            ffi::map_editor_cut_selected(this);
        }
        if ffi::key_command_check_pressed(keyboard, K_PASTE as i32, KIMF_LEVEL_EDITOR_GENERAL) {
            ffi::map_editor_paste(this, mouseray);
        }
        // handle delete
        if ffi::keyboard_was_scancode_pressed(
            keyboard,
            SDL_SCANCODE_DELETE,
            KIMF_LEVEL_EDITOR_GENERAL,
        ) || ffi::keyboard_was_scancode_pressed(
            keyboard,
            SDL_SCANCODE_BACKSPACE,
            KIMF_LEVEL_EDITOR_GENERAL,
        ) {
            ffi::map_editor_delete_selected(this);
        }
        if ffi::key_command_check_pressed(
            keyboard,
            K_ENABLE_IMPOSTER as i32,
            KIMF_LEVEL_EDITOR_GENERAL,
        ) {
            ffi::map_editor_set_imposter(this, true);
        }
        if ffi::key_command_check_pressed(
            keyboard,
            K_DISABLE_IMPOSTER as i32,
            KIMF_LEVEL_EDITOR_GENERAL,
        ) {
            ffi::map_editor_set_imposter(this, false);
        }
        let mouse: Ptr = ffi::input_get_mouse(ffi::input_instance());
        let k_enable_control_click_add: bool = false;
        if k_enable_control_click_add {
            if ((*(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize)).cast::<i32>()
                == 1i32)
                && ffi::keyboard_is_keycode_down(keyboard, 1000i32, KIMF_LEVEL_EDITOR_GENERAL))
                && !ffi::map_editor_is_viewing_nav_mesh(this)
            {
                let ci: Ptr = ffi::active_cameras_get();
                let start_storage = std::pin::pin!(Storage::<12>::new(None));
                let start = start_storage.create(|dst| {
                    ffi::camera_get_pos(ci).store(dst);
                });
                let end_storage = std::pin::pin!(Storage::<12>::new(None));
                let end = {
                    let tmp = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                    end_storage.create(|dst| {
                        view::Components::<3>::load(tmp.create(|dst| {
                            ffi::camera_get_pos(ci).store(dst);
                        }))
                        .add(view::Components::<3>::load(tmp_2.create(|dst| {
                            ffi::star(
                                dst,
                                ffi::camera_get_mouse_ray(ci),
                                *ffi::global_k_map_editor_mouse_ray_length().cast::<f32>(),
                            );
                        })))
                        .store(dst);
                    })
                };
                let c_storage = std::pin::pin!(Storage::<48>::new(None));
                let c = c_storage.create(|dst| {
                    ffi::scene_graph_line_check_collidable_2(
                        dst,
                        *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                        start,
                        end,
                    );
                });
                if *c.add(COLLISION_HIT).cast::<bool>() {
                    let ppo: Ptr = ffi::new_light_volume_object();
                    if ffi::actors_editor_add_entity(
                        *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                        ppo,
                    ) {
                        {
                            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::object_set_translation(
                                ppo,
                                tmp_4.create(|dst| {
                                    view::Components::<3>::load(c.add(COLLISION_HIT_WHERE))
                                        .add(view::Components::<3>::load(tmp_3.create(|dst| {
                                            ffi::star(dst, c.add(COLLISION_HIT_NORMAL), 0.7_f32);
                                        })))
                                        .store(dst);
                                }),
                            );
                        }
                        ffi::map_editor_queue_save_history_state(this);
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"map_editor.cpp", 1734)
                                .bytes(b"Failed at adding LightVolumeObject to scenegraph")
                                .newline();
                        }
                        ffi::delete_object(ppo);
                    }
                }
            }
        }
        // When holding ALT, see if should activate Connect/Disconnect tool
        let connect: bool =
            ffi::key_command_check_down(keyboard, K_CONNECT as i32, KIMF_LEVEL_EDITOR_GENERAL);
        let disconnect: bool =
            ffi::key_command_check_down(keyboard, K_DISCONNECT as i32, KIMF_LEVEL_EDITOR_GENERAL);
        if (((*this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() as i32) != (CONNECT as i32))
            && (connect || disconnect))
            && !(view::elements::<8>(this.add(MAP_EDITOR_SELECTED)).is_empty())
        {
            ffi::map_editor_return_selected(this, this.add(MAP_EDITOR_SELECTED));
            let mut connection_type: u32 = ffi::get_connection_type(this.add(MAP_EDITOR_SELECTED));
            if (connection_type as i32) != (K_CT_NONE as i32) {
                let mouseray_collision_selected_storage = std::pin::pin!(Storage::<48>::new(None));
                let mouseray_collision_selected =
                    mouseray_collision_selected_storage.create(|dst| {
                        ffi::line_check_active_selected(
                            dst,
                            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                            mouseray.add(LINE_SEGMENT_START),
                            mouseray.add(LINE_SEGMENT_END),
                            NULL,
                            NULL,
                        );
                    });
                {
                    let range3: Ptr = this.add(MAP_EDITOR_SELECTED);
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
                            let i: Ptr = view::cursor(begin3);
                            {
                                if *mouseray_collision_selected
                                    .add(COLLISION_HIT_WHAT)
                                    .cast::<Ptr>()
                                    == *i.cast::<Ptr>()
                                {
                                    connection_type = K_CT_NONE;
                                }
                            }
                        }
                        view::advance_cursor(begin3, 8);
                    }
                }
            }
            if (connection_type as i32) != (K_CT_NONE as i32) {
                if connect {
                    ffi::map_editor_set_tool(this, CONNECT);
                } else {
                    if disconnect {
                        ffi::map_editor_set_tool(this, DISCONNECT);
                    }
                }
            }
        }
        // End connect/disconnect if alt is released
        if ((((*this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() as i32) == (CONNECT as i32))
            || ((*this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() as i32) == (DISCONNECT as i32)))
            && !connect)
            && !disconnect
        {
            ffi::map_editor_set_tool(this, OMNI);
        }
        if ((*this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() as i32) == (CONNECT as i32))
            && disconnect
        {
            ffi::map_editor_set_tool(this, DISCONNECT);
        }
        if ((*this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() as i32) == (DISCONNECT as i32))
            && !disconnect
        {
            ffi::map_editor_set_tool(this, CONNECT);
        }
        if (((*this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() as i32) == (CONNECT as i32))
            || ((*this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() as i32) == (DISCONNECT as i32)))
            && (*(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize)).cast::<i32>()
                == 1i32)
        {
            let ci_2: Ptr = ffi::active_cameras_get();
            let start_2_storage = std::pin::pin!(Storage::<12>::new(None));
            let start_2 = start_2_storage.create(|dst| {
                ffi::camera_get_pos(ci_2).store(dst);
            });
            let end_2_storage = std::pin::pin!(Storage::<12>::new(None));
            let end_2 = {
                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                end_2_storage.create(|dst| {
                    view::Components::<3>::load(tmp_6.create(|dst| {
                        ffi::camera_get_pos(ci_2).store(dst);
                    }))
                    .add(view::Components::<3>::load(tmp_7.create(|dst| {
                        ffi::star(
                            dst,
                            ffi::camera_get_mouse_ray(ci_2),
                            *ffi::global_k_map_editor_mouse_ray_length().cast::<f32>(),
                        );
                    })))
                    .store(dst);
                })
            };
            let collisions_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
            let collisions = collisions_storage.create(|dst| {
                ffi::init_vector_6(dst);
            });
            ffi::scene_graph_line_check_all(
                *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                start_2,
                end_2,
                collisions,
            );
            let collision_sortable_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
            let collision_sortable = collision_sortable_storage.create(|dst| {
                ffi::init_vector_7(dst);
            });
            ffi::vector_resize_2(collision_sortable, view::elements::<48>(collisions).len());
            {
                let mut i_2: i32 = 0i32;
                let len: i32 = view::elements::<48>(collisions).len() as i32;
                while i_2 < len {
                    {
                        *((view::elements::<8>(collision_sortable).get(i_2 as u64))
                            .add(COLLISION_SORTABLE_DIST))
                        .cast::<f32>() = view::Components::<3>::load(start_2)
                            .sub(view::Components::<3>::load(
                                (view::elements::<48>(collisions).get(i_2 as u64))
                                    .add(COLLISION_HIT_WHERE),
                            ))
                            .length_squared();
                        *((view::elements::<8>(collision_sortable).get(i_2 as u64))
                            .add(COLLISION_SORTABLE_ID))
                        .cast::<i32>() = i_2;
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
            {
                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_sort_2(
                    tmp_8.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(collision_sortable).first);
                    }),
                    tmp_9.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(collision_sortable).last);
                    }),
                    crate::editors::map_editor::collision_sortable_compare as *const () as Ptr,
                );
            }
            let mut something_happened: bool = false;
            {
                let mut i_3: u64 = 0i32 as u64;
                let len_2: u64 = view::elements::<48>(collisions).len();
                while (i_3 < len_2) && !something_happened {
                    {
                        let c_2_storage = std::pin::pin!(Storage::<48>::new(None));
                        let c_2 = c_2_storage.create(|dst| {
                            copy_bytes(
                                view::elements::<48>(collisions).get(
                                    *((view::elements::<8>(collision_sortable).get(i_3))
                                        .add(COLLISION_SORTABLE_ID))
                                    .cast::<i32>() as u64,
                                ),
                                dst,
                                48,
                            );
                        });
                        if *c_2.add(COLLISION_HIT).cast::<bool>() {
                            let mut hit_obj: Ptr = *c_2.add(COLLISION_HIT_WHAT).cast::<Ptr>();
                            if {
                                let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                                view::cursor(tmp_12.create(|dst| {
                                    ffi::std_find(
                                        dst,
                                        tmp_10.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<8>(
                                                    this.add(MAP_EDITOR_BOX_OBJECTS),
                                                )
                                                .first,
                                            );
                                        }),
                                        tmp_11.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<8>(
                                                    this.add(MAP_EDITOR_BOX_OBJECTS),
                                                )
                                                .last,
                                            );
                                        }),
                                        (&raw mut hit_obj).cast::<u8>(),
                                    );
                                })) != view::cursor(tmp_13.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<8>(this.add(MAP_EDITOR_BOX_OBJECTS)).last,
                                    );
                                }))
                            } {
                                ffi::map_editor_return_selected(
                                    this,
                                    this.add(MAP_EDITOR_SELECTED),
                                );
                                {
                                    let range5: Ptr = this.add(MAP_EDITOR_SELECTED);
                                    let begin5_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin5 = begin5_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<8>(range5).first);
                                    });
                                    let end5_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end5 = end5_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<8>(range5).last);
                                    });
                                    while view::cursor(begin5) != view::cursor(end5) {
                                        {
                                            let i_4: Ptr = view::cursor(begin5);
                                            {
                                                if (*this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>()
                                                    as i32)
                                                    == (CONNECT as i32)
                                                {
                                                    let obj: Ptr = *i_4.cast::<Ptr>();
                                                    if ffi::object_connect_to(obj, hit_obj) {
                                                        something_happened = true;
                                                    }
                                                } else {
                                                    if (*this
                                                        .add(MAP_EDITOR_ACTIVE_TOOL)
                                                        .cast::<u32>()
                                                        as i32)
                                                        == (DISCONNECT as i32)
                                                    {
                                                        let obj_2: Ptr = *i_4.cast::<Ptr>();
                                                        let hit_obj_2: Ptr = *c_2
                                                            .add(COLLISION_HIT_WHAT)
                                                            .cast::<Ptr>();
                                                        if ffi::object_disconnect(obj_2, hit_obj_2)
                                                        {
                                                            something_happened = true;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        view::advance_cursor(begin5, 8);
                                    }
                                }
                                if something_happened {
                                    ffi::map_editor_deselect_all(
                                        *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                                    );
                                    if (*((*c_2.add(COLLISION_HIT_WHAT).cast::<Ptr>())
                                        .add(OBJECT_PERMISSION_FLAGS))
                                    .cast::<i32>()
                                        & (CAN_SELECT as i32))
                                        != 0i32
                                    {
                                        ffi::object_select(
                                            *c_2.add(COLLISION_HIT_WHAT).cast::<Ptr>(),
                                            true,
                                        );
                                    }
                                    ffi::map_editor_queue_save_history_state(this);
                                } else {
                                    if ((ffi::object_get_type(
                                        *c_2.add(COLLISION_HIT_WHAT).cast::<Ptr>(),
                                    ) as i32)
                                        == (ENV_OBJECT as i32))
                                        || ((ffi::object_get_type(
                                            *c_2.add(COLLISION_HIT_WHAT).cast::<Ptr>(),
                                        ) as i32)
                                            == (TERRAIN_TYPE as i32))
                                    {
                                        something_happened = true;
                                    }
                                }
                            }
                        }
                    }
                    i_3 = i_3.wrapping_add(1u64);
                }
            }
        }
        // Handle grouping
        if ffi::key_command_check_pressed(keyboard, K_UNGROUP as i32, KIMF_LEVEL_EDITOR_GENERAL) {
            ffi::map_editor_ungroup_selected(this);
        } else {
            if ffi::key_command_check_pressed(keyboard, K_GROUP as i32, KIMF_LEVEL_EDITOR_GENERAL) {
                ffi::map_editor_group_selected(this);
            }
        }
        if ffi::key_command_check_pressed(
            keyboard,
            K_KILL_SELECTED as i32,
            KIMF_LEVEL_EDITOR_GENERAL,
        ) {}
        if ffi::key_command_check_pressed(
            keyboard,
            K_FRAME_SELECTED_FORCE as i32,
            KIMF_LEVEL_EDITOR_GENERAL,
        ) {
            let co: Ptr = ffi::camera_get_camera_object(ffi::active_cameras_get());
            if !co.is_null() {
                ffi::camera_object_frame_selection(co, false);
            }
        } else {
            if ffi::key_command_check_pressed(
                keyboard,
                K_FRAME_SELECTED as i32,
                KIMF_LEVEL_EDITOR_GENERAL,
            ) {
                let co_2: Ptr = ffi::camera_get_camera_object(ffi::active_cameras_get());
                if !co_2.is_null() {
                    ffi::camera_object_frame_selection(co_2, true);
                }
            }
        }
    }
}

// MouseWasClickedThisTimestep
pub(crate) unsafe extern "C" fn mouse_was_clicked_this_timestep(mouse: Ptr) -> bool {
    unsafe {
        {
            let range1: Ptr = mouse.add(MOUSE_MOUSE_DOWN);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((11i64 as isize) * 4);
            while begin1 != end1 {
                {
                    let i: i32 = *begin1.cast::<i32>();
                    {
                        if i == (CLICKED as i32) {
                            return true;
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 4);
            }
        }
        false
    }
}

// MapEditor::ReplaceObjects
pub(crate) unsafe extern "C" fn map_editor_replace_objects(
    this: Ptr,
    objects: Ptr,
    replacement_path: Ptr,
) -> i32 {
    unsafe {
        if ffi::map_editor_load_entities_from_file(this, replacement_path) != 0i32 {
            return 1i32.wrapping_neg();
        }
        ffi::actors_editor_unlocalize_i_ds(
            this.add(MAP_EDITOR_ADD_DESC_LIST),
            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
        );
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
                        let new_objects_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                        let new_objects = {
                            let tmp = std::pin::pin!(Storage::<12>::new(None));
                            new_objects_storage.create(|dst| {
                                ffi::actors_editor_add_entities_at_position(
                                    dst,
                                    this.add(MAP_EDITOR_ADD_DESC_LIST_SOURCE),
                                    *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                                    this.add(MAP_EDITOR_ADD_DESC_LIST),
                                    tmp.create(|dst| {
                                        copy_bytes(ffi::object_get_translation(object), dst, 12);
                                    }),
                                    *this.add(MAP_EDITOR_CREATE_AS_PREFAB).cast::<bool>(),
                                );
                            })
                        };
                        if !(view::elements::<8>(new_objects).is_empty()) {
                            let scale_storage = std::pin::pin!(Storage::<12>::new(None));
                            let scale = scale_storage.create(|dst| {
                                copy_bytes(ffi::object_get_scale(object), dst, 12);
                            });
                            let dims_storage = std::pin::pin!(Storage::<12>::new(None));
                            let dims = dims_storage.create(|dst| {
                                copy_bytes(object.add(OBJECT_BOX).add(BOX_DIMS), dst, 12);
                            });
                            let target_dims_storage = std::pin::pin!(Storage::<12>::new(None));
                            let target_dims = target_dims_storage.create(|dst| {
                                view::Components::<3>::load(dims)
                                    .mul(view::Components::<3>::load(scale))
                                    .store(dst);
                            });
                            if *this.add(MAP_EDITOR_CREATE_AS_PREFAB).cast::<bool>() {
                                let prefab: Ptr = *(view::elements::<8>(new_objects)
                                    .get(0i32 as u64))
                                .cast::<Ptr>();
                                let prefab_scale_storage = std::pin::pin!(Storage::<12>::new(None));
                                let prefab_scale = prefab_scale_storage.create(|dst| {
                                    view::Components::<3>::load(target_dims)
                                        .div(view::Components::<3>::load(
                                            prefab.add(PREFAB_ORIGINAL_SCALE),
                                        ))
                                        .store(dst);
                                });
                                {
                                    let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                                    ffi::object_set_scale(
                                        prefab,
                                        tmp_2.create(|dst| {
                                            view::Components::<3>::load(
                                                prefab.add(PREFAB_ORIGINAL_SCALE),
                                            )
                                            .mul(view::Components::<3>::load(prefab_scale))
                                            .store(dst);
                                        }),
                                    );
                                }
                                ffi::object_set_rotation(prefab, ffi::object_get_rotation(object));
                                ffi::object_set_translation(
                                    prefab,
                                    ffi::object_get_translation(object),
                                );
                                ffi::group_propagate_transforms_down(prefab, true);
                            } else {
                                {
                                    let range4: Ptr = new_objects;
                                    let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin4 = begin4_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<8>(range4).first);
                                    });
                                    let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end4 = end4_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<8>(range4).last);
                                    });
                                    while view::cursor(begin4) != view::cursor(end4) {
                                        {
                                            let new_object: Ptr = view::cursor(begin4);
                                            {
                                                let new_dims_storage =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let new_dims = new_dims_storage.create(|dst| {
                                                    copy_bytes(
                                                        ((*new_object.cast::<Ptr>())
                                                            .add(OBJECT_BOX))
                                                        .add(BOX_DIMS),
                                                        dst,
                                                        12,
                                                    );
                                                });
                                                let target_scale_storage =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                let target_scale =
                                                    target_scale_storage.create(|dst| {
                                                        view::Components::<3>::load(target_dims)
                                                            .div(view::Components::<3>::load(
                                                                new_dims,
                                                            ))
                                                            .store(dst);
                                                    });
                                                ffi::object_set_scale(
                                                    *new_object.cast::<Ptr>(),
                                                    target_scale,
                                                );
                                                ffi::object_set_rotation(
                                                    *new_object.cast::<Ptr>(),
                                                    ffi::object_get_rotation(object),
                                                );
                                                ffi::object_set_translation(
                                                    *new_object.cast::<Ptr>(),
                                                    ffi::object_get_translation(object),
                                                );
                                            }
                                        }
                                        view::advance_cursor(begin4, 8);
                                    }
                                }
                            }
                        }
                        ffi::map_editor_remove_object(
                            this,
                            object,
                            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                            true,
                        );
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::map_editor_queue_save_history_state(this);
        0i32
    }
}

// MapEditor::UpdateTools
pub(crate) unsafe extern "C" fn map_editor_update_tools(this: Ptr, mouseray: Ptr, cursor: Ptr) {
    unsafe {
        let mut t: u32 = 0u32;
        if (*this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>() as i32) == (OMNI as i32) {
            t = *this.add(MAP_EDITOR_OMNI_TOOL_TOOL).cast::<u32>();
        } else {
            t = *this.add(MAP_EDITOR_ACTIVE_TOOL).cast::<u32>();
        }
        let mouseray_collision_selected_storage = std::pin::pin!(Storage::<48>::new(None));
        let mouseray_collision_selected = mouseray_collision_selected_storage.create(|dst| {
            ffi::line_check_active_selected(
                dst,
                *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                mouseray.add(LINE_SEGMENT_START),
                mouseray.add(LINE_SEGMENT_END),
                NULL,
                NULL,
            );
        });
        'choice_1: {
            match t as i32 {
                key if key == (ADD_ONCE as i32) => {
                    {
                        let mouse: Ptr = ffi::input_get_mouse(ffi::input_instance());
                        if *(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize))
                            .cast::<i32>()
                            == (CLICKED as i32)
                        {
                            ffi::actors_editor_unlocalize_i_ds(
                                this.add(MAP_EDITOR_ADD_DESC_LIST),
                                *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                            );
                            {
                                let tmp = std::pin::pin!(Storage::<24>::new(None));
                                let tmp_2 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                                tmp_2.create(|dst| {
                                    ffi::actors_editor_add_entities_at_mouse(
                                        dst,
                                        this.add(MAP_EDITOR_ADD_DESC_LIST_SOURCE),
                                        *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                                        this.add(MAP_EDITOR_ADD_DESC_LIST),
                                        tmp.create(|dst| {
                                            copy_bytes(mouseray, dst, 24);
                                        }),
                                        *this.add(MAP_EDITOR_CREATE_AS_PREFAB).cast::<bool>(),
                                    );
                                });
                            }
                            ffi::map_editor_queue_save_history_state(this);
                            ffi::map_editor_set_tool(this, OMNI);
                        }
                        break 'choice_1;
                    }
                    ffi::map_editor_update_transform_tool(
                        this,
                        *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                        t,
                        mouseray,
                        mouseray_collision_selected,
                        cursor,
                    );
                }
                key if key == (TRANSLATE as i32)
                    || key == (SCALE as i32)
                    || key == (ROTATE as i32) =>
                {
                    ffi::map_editor_update_transform_tool(
                        this,
                        *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                        t,
                        mouseray,
                        mouseray_collision_selected,
                        cursor,
                    );
                }
                _ => {}
            }
        }
    }
}

// MapEditor::HandleScrollSelect
pub(crate) unsafe extern "C" fn map_editor_handle_scroll_select(
    this: Ptr,
    start: Ptr,
    end: Ptr,
) -> bool {
    unsafe {
        let something_happened: bool = false;
        // Check scroll direction
        let mut scrolled: i32 = 0i32;
        if *((ffi::input_get_mouse(ffi::input_instance())).add(MOUSE_WHEEL_DELTA_Y)).cast::<i32>()
            < 0i32
        {
            scrolled = 1i32.wrapping_neg();
        } else {
            if *((ffi::input_get_mouse(ffi::input_instance())).add(MOUSE_WHEEL_DELTA_Y))
                .cast::<i32>()
                > 0i32
            {
                scrolled = 1i32;
            }
        }
        if scrolled == 0i32 {
            return false;
        }
        // Get sorted list of collisions with mouse ray
        let collisions_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let collisions = collisions_storage.create(|dst| {
            ffi::init_vector_6(dst);
        });
        ffi::get_editor_line_collisions(
            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
            start,
            end,
            collisions,
            this.add(MAP_EDITOR_TYPE_ENABLE),
        );
        if view::elements::<48>(collisions).is_empty() {
            return false;
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            ffi::std_sort(
                tmp.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(collisions).first);
                }),
                tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(collisions).last);
                }),
                tmp_3.create(|dst| {
                    ffi::init_collision_compare(dst, start);
                }),
            );
        }
        {
            let mut i: i32 = 0i32;
            while i < (view::elements::<48>(collisions).len() as i32) {
                if ((ffi::object_get_type(
                    *((view::elements::<48>(collisions).get(i as u64)).add(COLLISION_HIT_WHAT))
                        .cast::<Ptr>(),
                ) as i32)
                    == (GROUP as i32))
                    || ((ffi::object_get_type(
                        *((view::elements::<48>(collisions).get(i as u64)).add(COLLISION_HIT_WHAT))
                            .cast::<Ptr>(),
                    ) as i32)
                        == (PREFAB as i32))
                {
                    {
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                        tmp_7.create(|dst| {
                            ffi::vector_erase(
                                dst,
                                collisions,
                                tmp_6.create(|dst| {
                                    ffi::init_normal_iterator(
                                        dst,
                                        tmp_5.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::cursor(tmp_4.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<48>(collisions).first,
                                                    );
                                                }))
                                                .wrapping_offset(
                                                    ((i as i64) as isize).wrapping_mul(48),
                                                ),
                                            );
                                        }),
                                    );
                                }),
                            );
                        });
                    }
                } else {
                    if !(*((*((view::elements::<48>(collisions).get(i as u64))
                        .add(COLLISION_HIT_WHAT))
                    .cast::<Ptr>())
                    .add(OBJECT_PARENT))
                    .cast::<Ptr>())
                    .is_null()
                        && (((ffi::object_get_type(
                            *((*((view::elements::<48>(collisions).get(i as u64))
                                .add(COLLISION_HIT_WHAT))
                            .cast::<Ptr>())
                            .add(OBJECT_PARENT))
                            .cast::<Ptr>(),
                        ) as i32)
                            == (GROUP as i32))
                            || ((ffi::object_get_type(
                                *((*((view::elements::<48>(collisions).get(i as u64))
                                    .add(COLLISION_HIT_WHAT))
                                .cast::<Ptr>())
                                .add(OBJECT_PARENT))
                                .cast::<Ptr>(),
                            ) as i32)
                                == (PREFAB as i32)))
                    {
                        let mut depth: i32 = 1i32;
                        'cycle_2: while !(*((*((view::elements::<48>(collisions).get(i as u64))
                            .add(COLLISION_HIT_WHAT))
                        .cast::<Ptr>())
                        .add(OBJECT_PARENT))
                        .cast::<Ptr>())
                        .is_null()
                            && (((ffi::object_get_type(
                                *((*((view::elements::<48>(collisions).get(i as u64))
                                    .add(COLLISION_HIT_WHAT))
                                .cast::<Ptr>())
                                .add(OBJECT_PARENT))
                                .cast::<Ptr>(),
                            ) as i32)
                                == (GROUP as i32))
                                || ((ffi::object_get_type(
                                    *((*((view::elements::<48>(collisions).get(i as u64))
                                        .add(COLLISION_HIT_WHAT))
                                    .cast::<Ptr>())
                                    .add(OBJECT_PARENT))
                                    .cast::<Ptr>(),
                                ) as i32)
                                    == (PREFAB as i32)))
                        {
                            let mut is_duplicate: bool = false;
                            {
                                let mut j: i32 = 0i32;
                                'cycle_3: while j < i {
                                    {
                                        if *((*((view::elements::<48>(collisions).get(i as u64))
                                            .add(COLLISION_HIT_WHAT))
                                        .cast::<Ptr>())
                                        .add(OBJECT_PARENT))
                                        .cast::<Ptr>()
                                            == *((view::elements::<48>(collisions).get(j as u64))
                                                .add(COLLISION_HIT_WHAT))
                                            .cast::<Ptr>()
                                        {
                                            is_duplicate = true;
                                            break 'cycle_3;
                                        }
                                    }
                                    j = j.wrapping_add(1i32);
                                }
                            }
                            if !is_duplicate {
                                depth = depth.wrapping_add(1i32);
                                {
                                    let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                                    tmp_11.create(|dst| {
                                        ffi::vector_insert(
                                            dst,
                                            collisions,
                                            tmp_10.create(|dst| {
                                                ffi::init_normal_iterator(
                                                    dst,
                                                    tmp_9.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::cursor(tmp_8.create(|dst| {
                                                                view::set_pointer(
                                                                    dst,
                                                                    view::elements::<48>(
                                                                        collisions,
                                                                    )
                                                                    .first,
                                                                );
                                                            }))
                                                            .wrapping_offset(
                                                                ((i as i64) as isize)
                                                                    .wrapping_mul(48),
                                                            ),
                                                        );
                                                    }),
                                                );
                                            }),
                                            view::elements::<48>(collisions).get(i as u64),
                                        );
                                    });
                                }
                                *((view::elements::<48>(collisions).get(i as u64))
                                    .add(COLLISION_HIT_WHAT))
                                .cast::<Ptr>() = *((*((view::elements::<48>(collisions)
                                    .get(i as u64))
                                .add(COLLISION_HIT_WHAT))
                                .cast::<Ptr>())
                                .add(OBJECT_PARENT))
                                .cast::<Ptr>();
                            } else {
                                break 'cycle_2;
                            }
                        }
                        i = i.wrapping_add(depth);
                    } else {
                        i = i.wrapping_add(1i32);
                    }
                }
            }
        }
        // Get selected item in collision list
        let mut selected_item: i32 = 1i32.wrapping_neg();
        {
            let mut i_2: i32 = 0i32;
            let len: i32 = view::elements::<48>(collisions).len() as i32;
            'cycle_4: while i_2 < len {
                {
                    let obj: Ptr = *((view::elements::<48>(collisions).get(i_2 as u64))
                        .add(COLLISION_HIT_WHAT))
                    .cast::<Ptr>();
                    if ffi::object_selected(obj) != 0u32 {
                        selected_item = i_2;
                        break 'cycle_4;
                    }
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        // Move selection to next selectable item in list according to scroll direction
        if selected_item != 1i32.wrapping_neg() {
            let mut next_selectable: i32 = 1i32.wrapping_neg();
            {
                let mut i_3: i32 = selected_item.wrapping_add(scrolled);
                let len_2: i32 = view::elements::<48>(collisions).len() as i32;
                'cycle_5: while (i_3 >= 0i32) && (i_3 < len_2) {
                    {
                        let obj_2: Ptr = *((view::elements::<48>(collisions).get(i_3 as u64))
                            .add(COLLISION_HIT_WHAT))
                        .cast::<Ptr>();
                        if (*obj_2.add(OBJECT_PERMISSION_FLAGS).cast::<i32>() & (CAN_SELECT as i32))
                            != 0i32
                        {
                            next_selectable = i_3;
                            break 'cycle_5;
                        }
                    }
                    i_3 = i_3.wrapping_add(scrolled);
                }
            }
            if next_selectable != 1i32.wrapping_neg() {
                ffi::map_editor_deselect_all(*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>());
                ffi::object_select(
                    *((view::elements::<48>(collisions).get(next_selectable as u64))
                        .add(COLLISION_HIT_WHAT))
                    .cast::<Ptr>(),
                    true,
                );
                ffi::draw_obj_info(
                    *((view::elements::<48>(collisions).get(next_selectable as u64))
                        .add(COLLISION_HIT_WHAT))
                    .cast::<Ptr>(),
                );
            }
        }
        something_happened
    }
}

// GetSelectableInLineSegment
pub(crate) unsafe extern "C" fn get_selectable_in_line_segment(
    output: Ptr,
    scenegraph: Ptr,
    l: Ptr,
    type_enable: Ptr,
) -> Ptr {
    unsafe {
        let collisions_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let collisions = collisions_storage.create(|dst| {
            ffi::init_vector_6(dst);
        });
        ffi::get_editor_line_collisions(
            scenegraph,
            l.add(LINE_SEGMENT_START),
            l.add(LINE_SEGMENT_END),
            collisions,
            type_enable,
        );
        if !(view::elements::<48>(collisions).is_empty()) {
            copy_bytes(
                view::elements::<48>(collisions).get(0i32 as u64),
                output,
                48,
            );
            output
        } else {
            ffi::init_collision(output);
            output
        }
    }
}

// CalculateGroupString
pub(crate) unsafe extern "C" fn calculate_group_string(obj: Ptr, str_value: Ptr) {
    unsafe {
        if ((ffi::object_get_type(obj) as i32) == (GROUP as i32))
            || ((ffi::object_get_type(obj) as i32) == (PREFAB as i32))
        {
            let group: Ptr = obj;
            {
                let range2: Ptr = group.add(GROUP_CHILDREN);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let i: Ptr = view::cursor(begin2);
                        {
                            ffi::calculate_group_string(
                                *i.add(CHILD_DIRECT_PTR).cast::<Ptr>(),
                                str_value,
                            );
                        }
                    }
                    view::advance_cursor(begin2, 48);
                }
            }
        } else {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign(
                    str_value,
                    tmp.create(|dst| {
                        ffi::std_add(dst, str_value, obj.add(OBJECT_OBJ_FILE));
                    }),
                );
            }
        }
    }
}

// MapEditor::SelectAll
pub(crate) unsafe extern "C" fn map_editor_select_all(this: Ptr) {
    unsafe {
        {
            let range1: Ptr =
                (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                        let type_value: u32 = ffi::object_get_type(obj);
                        if (ffi::type_enable_is_type_enabled(
                            this.add(MAP_EDITOR_TYPE_ENABLE),
                            type_value,
                        ) && ((*obj.add(OBJECT_PERMISSION_FLAGS).cast::<i32>()
                            & (CAN_SELECT as i32))
                            != 0i32))
                            && (*obj.add(OBJECT_PARENT).cast::<Ptr>()).is_null()
                        {
                            ffi::object_select(obj, true);
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// MapEditor::ReloadAllPrefabs
pub(crate) unsafe extern "C" fn map_editor_reload_all_prefabs(this: Ptr) {
    unsafe {
        let prefabs_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let prefabs = prefabs_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        let mut current_depth: i32 = 1i32;
        let mut active_depth: bool = true;
        while active_depth {
            active_depth = false;
            ffi::vector_clear(prefabs);
            {
                let range2: Ptr =
                    (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                        let mut obj: Ptr = *view::cursor(begin2).cast::<Ptr>();
                        {
                            if ffi::object_get_group_depth(obj) == current_depth {
                                active_depth = true;
                                if (ffi::object_get_type(obj) as i32) == (PREFAB as i32) {
                                    ffi::vector_push_back(prefabs, (&raw mut obj).cast::<u8>());
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            {
                let range2_2: Ptr = prefabs;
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
                        let prefab: Ptr = view::cursor(begin2_2);
                        {
                            ffi::map_editor_reload_prefab(
                                this,
                                *prefab.cast::<Ptr>(),
                                ffi::map_editor_get_scene_graph(this),
                            );
                        }
                    }
                    view::advance_cursor(begin2_2, 8);
                }
            }
            current_depth = current_depth.wrapping_add(1i32);
        }
    }
}

// MapEditor::ReloadPrefabs
pub(crate) unsafe extern "C" fn map_editor_reload_prefabs(this: Ptr, path: Ptr) {
    unsafe {
        let prefabs_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let prefabs = prefabs_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        {
            let range1: Ptr =
                (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                    let mut obj: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        if (ffi::object_get_type(obj) as i32) == (PREFAB as i32) {
                            let prefab: Ptr = obj;
                            if ffi::strmtch(
                                ffi::path_get_full_path(prefab.add(PREFAB_PREFAB_PATH)),
                                ffi::path_get_full_path(path),
                            ) {
                                ffi::vector_push_back(prefabs, (&raw mut obj).cast::<u8>());
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        {
            let range1_2: Ptr = prefabs;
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
                    let prefab_2: Ptr = view::cursor(begin1_2);
                    {
                        ffi::map_editor_reload_prefab(
                            this,
                            *prefab_2.cast::<Ptr>(),
                            ffi::map_editor_get_scene_graph(this),
                        );
                    }
                }
                view::advance_cursor(begin1_2, 8);
            }
        }
    }
}

// MapEditor::ReloadPrefab
pub(crate) unsafe extern "C" fn map_editor_reload_prefab(
    this: Ptr,
    obj: Ptr,
    scenegraph: Ptr,
) -> bool {
    unsafe {
        if (ffi::object_get_type(obj) as i32) != (PREFAB as i32) {
            return false;
        }
        let prefab: Ptr = obj;
        if (*prefab.add(PREFAB_PREFAB_LOCKED).cast::<bool>() as i32) == (false as i32) {
            return false;
        }
        if (ffi::path_is_valid(prefab.add(PREFAB_PREFAB_PATH)) as i32) == (false as i32) {
            return false;
        }
        if (ffi::file_exists(prefab.add(PREFAB_PREFAB_PATH)) as i32) == (false as i32) {
            return false;
        }
        let ret_children_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let ret_children = ret_children_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        ffi::group_get_bottom_up_complete_children(prefab, ret_children);
        {
            let range1: Ptr = ret_children;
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
                    let i: Ptr = view::cursor(begin1);
                    {
                        ffi::map_editor_remove_object(this, *i.cast::<Ptr>(), scenegraph, true);
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        let desc_list_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let desc_list = desc_list_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        let file_type_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let file_type = file_type_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        ffi::actors_editor_load_entities_from_file(
            prefab.add(PREFAB_PREFAB_PATH),
            desc_list,
            file_type,
        );
        if ffi::std_different_3(file_type, c_text(c"prefab")) {
            return false;
        }
        ffi::actors_editor_add_entities_into_prefab(prefab, scenegraph, desc_list);
        true
    }
}

// MapEditor::CheckForSelections
pub(crate) unsafe extern "C" fn map_editor_check_for_selections(this: Ptr, mouseray: Ptr) -> bool {
    unsafe {
        let mut something_happened: bool = false;
        let keyboard: Ptr = ffi::input_get_keyboard(ffi::input_instance());
        let mouse: Ptr = ffi::input_get_mouse(ffi::input_instance());
        if !(*this
            .add(MAP_EDITOR_BOX_SELECTOR)
            .add(BOX_SELECTOR_ACTING)
            .cast::<bool>())
            && ((*this.add(MAP_EDITOR_STATE).cast::<u32>() as i32) == (K_IDLE as i32))
        {
            if (*(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize)).cast::<i32>()
                != 0i32)
                && ((*(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), RIGHT as isize))
                    .cast::<i32>()
                    != 0i32)
                    || ffi::key_command_check_down(
                        keyboard,
                        K_BOX_SELECT as i32,
                        KIMF_LEVEL_EDITOR_GENERAL,
                    ))
            {
                // Start box select
                *this
                    .add(MAP_EDITOR_BOX_SELECTOR)
                    .add(BOX_SELECTOR_ACTING)
                    .cast::<bool>() = true;
                *this.add(MAP_EDITOR_STATE).cast::<u32>() = K_BOX_SELECT_DRAG;
                if *ffi::active_cameras_get()
                    .add(CAMERA_M_CAMERA_OBJECT)
                    .cast::<Ptr>()
                    != NULL
                {
                    ffi::camera_object_ignore_mouse_input(
                        *ffi::active_cameras_get()
                            .add(CAMERA_M_CAMERA_OBJECT)
                            .cast::<Ptr>(),
                        true,
                    );
                }
                let mouse_2: Ptr = ffi::input_get_mouse(ffi::input_instance());
                *(this
                    .add(MAP_EDITOR_BOX_SELECTOR)
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>() = *mouse_2.add(MOUSE_POS).cast::<i32>() as f32;
                *(this
                    .add(MAP_EDITOR_BOX_SELECTOR)
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>() = (*ffi::graphics_instance()
                    .add(GRAPHICS_WINDOW_DIMS)
                    .wrapping_add(4)
                    .cast::<i32>())
                .wrapping_sub(*mouse_2.add(MOUSE_POS).wrapping_add(4).cast::<i32>())
                    as f32;
                *(this
                    .add(MAP_EDITOR_BOX_SELECTOR)
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>() = *(this
                    .add(MAP_EDITOR_BOX_SELECTOR)
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
                *(this
                    .add(MAP_EDITOR_BOX_SELECTOR)
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_add(8)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>() = *(this
                    .add(MAP_EDITOR_BOX_SELECTOR)
                    .add(BOX_SELECTOR_POINTS)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>();
                something_happened = true;
            }
        } else {
            if *this
                .add(MAP_EDITOR_BOX_SELECTOR)
                .add(BOX_SELECTOR_ACTING)
                .cast::<bool>()
            {
                if (*(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize)).cast::<i32>()
                    != 0i32)
                    && ((*(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), RIGHT as isize))
                        .cast::<i32>()
                        != 0i32)
                        || ffi::key_command_check_down(
                            keyboard,
                            K_BOX_SELECT as i32,
                            KIMF_LEVEL_EDITOR_GENERAL,
                        ))
                {
                    // Update box select
                    let mouse_3: Ptr = ffi::input_get_mouse(ffi::input_instance());
                    *(this
                        .add(MAP_EDITOR_BOX_SELECTOR)
                        .add(BOX_SELECTOR_POINTS)
                        .wrapping_add(8)
                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                    .cast::<f32>() = *mouse_3.add(MOUSE_POS).cast::<i32>() as f32;
                    *(this
                        .add(MAP_EDITOR_BOX_SELECTOR)
                        .add(BOX_SELECTOR_POINTS)
                        .wrapping_add(8)
                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                    .cast::<f32>() = (*ffi::graphics_instance()
                        .add(GRAPHICS_WINDOW_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>())
                    .wrapping_sub(*mouse_3.add(MOUSE_POS).wrapping_add(4).cast::<i32>())
                        as f32;
                    something_happened = true;
                } else {
                    // End box select
                    let keyboard_2: Ptr = ffi::input_get_keyboard(ffi::input_instance());
                    let holding_shift: bool = ffi::key_command_check_down(
                        keyboard_2,
                        K_ADD_TO_SELECTION as i32,
                        KIMF_LEVEL_EDITOR_GENERAL,
                    );
                    if !holding_shift {
                        ffi::map_editor_deselect_all(
                            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                        );
                    }
                    // Make the selections
                    let cam: Ptr = ffi::active_cameras_get();
                    if *(this
                        .add(MAP_EDITOR_BOX_SELECTOR)
                        .add(BOX_SELECTOR_POINTS)
                        .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                    .cast::<f32>()
                        > *(this
                            .add(MAP_EDITOR_BOX_SELECTOR)
                            .add(BOX_SELECTOR_POINTS)
                            .wrapping_add(8)
                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                    {
                        ffi::std_swap(
                            this.add(MAP_EDITOR_BOX_SELECTOR)
                                .add(BOX_SELECTOR_POINTS)
                                .wrapping_offset((0i32 as isize).wrapping_mul(4)),
                            this.add(MAP_EDITOR_BOX_SELECTOR)
                                .add(BOX_SELECTOR_POINTS)
                                .wrapping_add(8)
                                .wrapping_offset((0i32 as isize).wrapping_mul(4)),
                        );
                    }
                    if *(this
                        .add(MAP_EDITOR_BOX_SELECTOR)
                        .add(BOX_SELECTOR_POINTS)
                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                    .cast::<f32>()
                        < *(this
                            .add(MAP_EDITOR_BOX_SELECTOR)
                            .add(BOX_SELECTOR_POINTS)
                            .wrapping_add(8)
                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                    {
                        ffi::std_swap(
                            this.add(MAP_EDITOR_BOX_SELECTOR)
                                .add(BOX_SELECTOR_POINTS)
                                .wrapping_offset((1i32 as isize).wrapping_mul(4)),
                            this.add(MAP_EDITOR_BOX_SELECTOR)
                                .add(BOX_SELECTOR_POINTS)
                                .wrapping_add(8)
                                .wrapping_offset((1i32 as isize).wrapping_mul(4)),
                        );
                    }
                    let p1_storage = std::pin::pin!(Storage::<16>::new(None));
                    let p1 = {
                        let tmp = std::pin::pin!(Storage::<12>::new(None));
                        p1_storage.create(|dst| {
                            ({
                                let v = view::Components::<3>::load(tmp.create(|dst| {
                                    ffi::camera_un_project_pixel(
                                        cam,
                                        *(this
                                            .add(MAP_EDITOR_BOX_SELECTOR)
                                            .add(BOX_SELECTOR_POINTS)
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            as i32,
                                        *(this
                                            .add(MAP_EDITOR_BOX_SELECTOR)
                                            .add(BOX_SELECTOR_POINTS)
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            as i32,
                                    )
                                    .store(dst);
                                }))
                                .0;
                                view::Components::<4>([v[0], v[1], v[2], 1.0])
                            })
                            .store(dst);
                        })
                    };
                    let p2_storage = std::pin::pin!(Storage::<16>::new(None));
                    let p2 = {
                        let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                        p2_storage.create(|dst| {
                            ({
                                let v = view::Components::<3>::load(tmp_2.create(|dst| {
                                    ffi::camera_un_project_pixel(
                                        cam,
                                        *(this
                                            .add(MAP_EDITOR_BOX_SELECTOR)
                                            .add(BOX_SELECTOR_POINTS)
                                            .wrapping_add(8)
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            as i32,
                                        *(this
                                            .add(MAP_EDITOR_BOX_SELECTOR)
                                            .add(BOX_SELECTOR_POINTS)
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            as i32,
                                    )
                                    .store(dst);
                                }))
                                .0;
                                view::Components::<4>([v[0], v[1], v[2], 1.0])
                            })
                            .store(dst);
                        })
                    };
                    let p3_storage = std::pin::pin!(Storage::<16>::new(None));
                    let p3 = {
                        let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                        p3_storage.create(|dst| {
                            ({
                                let v = view::Components::<3>::load(tmp_3.create(|dst| {
                                    ffi::camera_un_project_pixel(
                                        cam,
                                        *(this
                                            .add(MAP_EDITOR_BOX_SELECTOR)
                                            .add(BOX_SELECTOR_POINTS)
                                            .wrapping_add(8)
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            as i32,
                                        *(this
                                            .add(MAP_EDITOR_BOX_SELECTOR)
                                            .add(BOX_SELECTOR_POINTS)
                                            .wrapping_add(8)
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            as i32,
                                    )
                                    .store(dst);
                                }))
                                .0;
                                view::Components::<4>([v[0], v[1], v[2], 1.0])
                            })
                            .store(dst);
                        })
                    };
                    let p4_storage = std::pin::pin!(Storage::<16>::new(None));
                    let p4 = {
                        let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                        p4_storage.create(|dst| {
                            ({
                                let v = view::Components::<3>::load(tmp_4.create(|dst| {
                                    ffi::camera_un_project_pixel(
                                        cam,
                                        *(this
                                            .add(MAP_EDITOR_BOX_SELECTOR)
                                            .add(BOX_SELECTOR_POINTS)
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            as i32,
                                        *(this
                                            .add(MAP_EDITOR_BOX_SELECTOR)
                                            .add(BOX_SELECTOR_POINTS)
                                            .wrapping_add(8)
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            as i32,
                                    )
                                    .store(dst);
                                }))
                                .0;
                                view::Components::<4>([v[0], v[1], v[2], 1.0])
                            })
                            .store(dst);
                        })
                    };
                    let d1_storage = std::pin::pin!(Storage::<16>::new(None));
                    let d1 = d1_storage.create(|dst| {
                        view::Components::<4>::load(p2)
                            .sub(view::Components::<4>::load(p1))
                            .store(dst);
                    });
                    let d2_storage = std::pin::pin!(Storage::<16>::new(None));
                    let d2 = d2_storage.create(|dst| {
                        view::Components::<4>::load(p3)
                            .sub(view::Components::<4>::load(p2))
                            .store(dst);
                    });
                    let d3_storage = std::pin::pin!(Storage::<16>::new(None));
                    let d3 = d3_storage.create(|dst| {
                        view::Components::<4>::load(p4)
                            .sub(view::Components::<4>::load(p3))
                            .store(dst);
                    });
                    let d4_storage = std::pin::pin!(Storage::<16>::new(None));
                    let d4 = d4_storage.create(|dst| {
                        view::Components::<4>::load(p1)
                            .sub(view::Components::<4>::load(p4))
                            .store(dst);
                    });
                    if (((ffi::length_2(d1) != (0i32 as f32))
                        && (ffi::length_2(d2) != (0i32 as f32)))
                        && (ffi::length_2(d3) != (0i32 as f32)))
                        && (ffi::length_2(d4) != (0i32 as f32))
                    {
                        let r1_storage = std::pin::pin!(Storage::<16>::new(None));
                        let r1 = {
                            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                            r1_storage.create(|dst| {
                                ({
                                    let v = view::Components::<3>::load(tmp_5.create(|dst| {
                                        ffi::camera_get_ray_through_pixel(
                                            cam,
                                            *(this
                                                .add(MAP_EDITOR_BOX_SELECTOR)
                                                .add(BOX_SELECTOR_POINTS)
                                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                                as i32,
                                            *(this
                                                .add(MAP_EDITOR_BOX_SELECTOR)
                                                .add(BOX_SELECTOR_POINTS)
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                                as i32,
                                        )
                                        .store(dst);
                                    }))
                                    .0;
                                    view::Components::<4>([v[0], v[1], v[2], 1.0])
                                })
                                .store(dst);
                            })
                        };
                        let r2_storage = std::pin::pin!(Storage::<16>::new(None));
                        let r2 = {
                            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                            r2_storage.create(|dst| {
                                ({
                                    let v = view::Components::<3>::load(tmp_6.create(|dst| {
                                        ffi::camera_get_ray_through_pixel(
                                            cam,
                                            *(this
                                                .add(MAP_EDITOR_BOX_SELECTOR)
                                                .add(BOX_SELECTOR_POINTS)
                                                .wrapping_add(8)
                                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                                as i32,
                                            *(this
                                                .add(MAP_EDITOR_BOX_SELECTOR)
                                                .add(BOX_SELECTOR_POINTS)
                                                .wrapping_add(8)
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                                as i32,
                                        )
                                        .store(dst);
                                    }))
                                    .0;
                                    view::Components::<4>([v[0], v[1], v[2], 1.0])
                                })
                                .store(dst);
                            })
                        };
                        let n1_storage = std::pin::pin!(Storage::<16>::new(None));
                        let n1 = n1_storage.create(|dst| {
                            ffi::cross(dst, r1, d1);
                        });
                        let n2_storage = std::pin::pin!(Storage::<16>::new(None));
                        let n2 = n2_storage.create(|dst| {
                            ffi::cross(dst, r2, d2);
                        });
                        let n3_storage = std::pin::pin!(Storage::<16>::new(None));
                        let n3 = n3_storage.create(|dst| {
                            ffi::cross(dst, r2, d3);
                        });
                        let n4_storage = std::pin::pin!(Storage::<16>::new(None));
                        let n4 = n4_storage.create(|dst| {
                            ffi::cross(dst, r1, d4);
                        });
                        ffi::box_select_entities(
                            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                            this.add(MAP_EDITOR_TYPE_ENABLE),
                            mouseray,
                            p1,
                            p3,
                            r1,
                            r2,
                            n1,
                            n2,
                            n3,
                            n4,
                            holding_shift,
                        );
                    }
                    if *ffi::active_cameras_get()
                        .add(CAMERA_M_CAMERA_OBJECT)
                        .cast::<Ptr>()
                        != NULL
                    {
                        ffi::camera_object_ignore_mouse_input(
                            *ffi::active_cameras_get()
                                .add(CAMERA_M_CAMERA_OBJECT)
                                .cast::<Ptr>(),
                            false,
                        );
                    }
                    *this
                        .add(MAP_EDITOR_BOX_SELECTOR)
                        .add(BOX_SELECTOR_ACTING)
                        .cast::<bool>() = false;
                    *this.add(MAP_EDITOR_STATE).cast::<u32>() = K_IDLE;
                    something_happened = true;
                }
            }
        }
        if ffi::key_command_check_pressed(
            keyboard,
            K_DESELECT_ALL as i32,
            KIMF_LEVEL_EDITOR_GENERAL,
        ) {
            ffi::map_editor_deselect_all(*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>());
            something_happened = true;
        }
        if ffi::key_command_check_pressed(
            keyboard,
            K_SELECT_SIMILAR as i32,
            KIMF_LEVEL_EDITOR_GENERAL,
        ) {
            let selected_string_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_6)));
            let selected_string = selected_string_storage.create(|dst| {
                ffi::init_vector_8(dst);
            });
            {
                let range2: Ptr =
                    (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                            if ((ffi::object_get_type(obj) as i32) == (GROUP as i32))
                                || ((ffi::object_get_type(obj) as i32) == (PREFAB as i32))
                            {
                                ffi::calculate_group_string(obj, obj.add(OBJECT_OBJ_FILE));
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            {
                let range2_2: Ptr =
                    (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                        let obj_2: Ptr = *view::cursor(begin2_2).cast::<Ptr>();
                        {
                            if ffi::object_selected(obj_2) != 0u32 {
                                ffi::vector_push_back_3(
                                    selected_string,
                                    obj_2.add(OBJECT_OBJ_FILE),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2_2, 8);
                }
            }
            {
                let range2_3: Ptr =
                    (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                        let obj_3: Ptr = *view::cursor(begin2_3).cast::<Ptr>();
                        {
                            if !(ffi::object_selected(obj_3) != 0u32)
                                && ((*obj_3.add(OBJECT_PERMISSION_FLAGS).cast::<i32>()
                                    & (CAN_SELECT as i32))
                                    != 0i32)
                            {
                                let to_string: Ptr = obj_3.add(OBJECT_OBJ_FILE);
                                {
                                    let range4: Ptr = selected_string;
                                    let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin4 = begin4_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<32>(range4).first);
                                    });
                                    let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end4 = end4_storage.create(|dst| {
                                        view::set_pointer(dst, view::elements::<32>(range4).last);
                                    });
                                    'cycle_4: while view::cursor(begin4) != view::cursor(end4) {
                                        {
                                            let j: Ptr = view::cursor(begin4);
                                            {
                                                if ffi::std_equal_2(to_string, j) {
                                                    ffi::object_select(obj_3, true);
                                                    break 'cycle_4;
                                                }
                                            }
                                        }
                                        view::advance_cursor(begin4, 32);
                                    }
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2_3, 8);
                }
            }
            something_happened = true;
        }
        if ffi::key_command_check_pressed(keyboard, K_SELECT_ALL as i32, KIMF_LEVEL_EDITOR_GENERAL)
        {
            ffi::map_editor_select_all(this);
            something_happened = true;
        }
        // handle double-click select
        if *(array_element::<1>(mouse.add(MOUSE_MOUSE_DOUBLE_CLICK), LEFT as isize)).cast::<bool>()
            && ffi::key_command_check_down(
                keyboard,
                K_ADD_TO_SELECTION as i32,
                KIMF_LEVEL_EDITOR_GENERAL,
            )
        {
            let c_storage = std::pin::pin!(Storage::<48>::new(None));
            let c = c_storage.create(|dst| {
                ffi::get_selectable_in_line_segment(
                    dst,
                    *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                    mouseray,
                    this.add(MAP_EDITOR_TYPE_ENABLE),
                );
            });
            if *c.add(COLLISION_HIT).cast::<bool>() {
                ffi::object_select(
                    *c.add(COLLISION_HIT_WHAT).cast::<Ptr>(),
                    !(ffi::object_selected(*c.add(COLLISION_HIT_WHAT).cast::<Ptr>()) != 0u32),
                );
                if ffi::object_selected(*c.add(COLLISION_HIT_WHAT).cast::<Ptr>()) != 0u32 {
                    ffi::draw_obj_info(*c.add(COLLISION_HIT_WHAT).cast::<Ptr>());
                }
            }
            something_happened = true;
        } else {
            if *(array_element::<1>(mouse.add(MOUSE_MOUSE_DOUBLE_CLICK), LEFT as isize))
                .cast::<bool>()
            {
                ffi::map_editor_deselect_all(*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>());
                let c_2_storage = std::pin::pin!(Storage::<48>::new(None));
                let c_2 = c_2_storage.create(|dst| {
                    ffi::get_selectable_in_line_segment(
                        dst,
                        *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                        mouseray,
                        this.add(MAP_EDITOR_TYPE_ENABLE),
                    );
                });
                if *c_2.add(COLLISION_HIT).cast::<bool>() {
                    ffi::object_select(*c_2.add(COLLISION_HIT_WHAT).cast::<Ptr>(), true);
                    ffi::draw_obj_info(*c_2.add(COLLISION_HIT_WHAT).cast::<Ptr>());
                }
                something_happened = true;
            }
        }
        // handle group scroll select
        something_happened = something_happened
            || ffi::map_editor_handle_scroll_select(
                this,
                mouseray.add(LINE_SEGMENT_START),
                mouseray.add(LINE_SEGMENT_END),
            );
        something_happened
    }
}

// MapEditor::DeselectAll
pub(crate) unsafe extern "C" fn map_editor_deselect_all(scenegraph: Ptr) {
    unsafe {
        {
            let range1: Ptr = scenegraph.add(SCENE_GRAPH_OBJECTS);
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
                        ffi::object_select(*object.cast::<Ptr>(), false);
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// matrix_distance_squared
pub(crate) unsafe extern "C" fn matrix_distance_squared(a: Ptr, b: Ptr) -> f32 {
    unsafe {
        let mut total: f32 = 0.0f32;
        {
            let mut i: u32 = 0i32 as u32;
            while i < (16i32 as u32) {
                {
                    total = total
                        + crate::math::scalar::square(
                            *(array_element::<4>(a.add(MAT4_ENTRIES), i as isize)).cast::<f32>()
                                - *(array_element::<4>(b.add(MAT4_ENTRIES), i as isize))
                                    .cast::<f32>(),
                        );
                }
                i = i.wrapping_add(1u32);
            }
        }
        total
    }
}

// ClosestMatch
pub(crate) unsafe extern "C" fn closest_match(matrix: Ptr, matrices: Ptr) -> f32 {
    unsafe {
        let mut closest_distance: f32 = 99999.0f32;
        let mut closest: i32 = 1i32.wrapping_neg();
        let mut test_distance: f32 = 0.0f32;
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<64>(matrices).len() {
                {
                    test_distance = ffi::matrix_distance_squared(
                        matrix,
                        view::elements::<64>(matrices).get(i as u64),
                    );
                    if (closest == 1i32.wrapping_neg()) || (test_distance < closest_distance) {
                        closest_distance = test_distance;
                        closest = i as i32;
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        closest_distance
    }
}

// IDCompare
pub(crate) unsafe extern "C" fn id_compare(a: Ptr, b: Ptr) -> bool {
    unsafe { ffi::object_get_id(a) < ffi::object_get_id(b) }
}

// MapEditor::SaveEntities
pub(crate) unsafe extern "C" fn map_editor_save_entities(this: Ptr, root: Ptr) {
    unsafe {
        ffi::sky_editor_save_sky(*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>(), root);
        let objects: Ptr = ffi::new_ti_xml_element(c_text(c"ActorObjects"));
        ffi::ti_xml_node_link_end_child(root, objects);
        let matrices_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
        let matrices = matrices_storage.create(|dst| {
            ffi::init_vector_9(dst);
        });
        let difference_threshold: f32 = 1E-6_f32;
        let ordered_objects_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let ordered_objects = ordered_objects_storage.create(|dst| {
            ffi::init_vector_5(
                dst,
                (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS),
            );
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_sort_3(
                tmp.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(ordered_objects).first);
                }),
                tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(ordered_objects).last);
                }),
                crate::editors::map_editor::id_compare as *const () as Ptr,
            );
        }
        {
            let range1: Ptr = ordered_objects;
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
                        // Only save object if it has no parent and is not an exact duplicate of another object at same transform
                        if (*obj.add(OBJECT_PARENT).cast::<Ptr>()).is_null()
                            && !(*obj.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>())
                        {
                            if ffi::closest_match(ffi::object_get_transform(obj), matrices)
                                <= difference_threshold
                            {
                                {
                                    crate::logging::Line::new(WARNING, b"__", b"map_editor.cpp", 2292)
                                        .bytes(b"The saved ")
                                        .pointer((obj) as *mut u8)
                                        .bytes(b" is placed exactly on top of another object, is this intentional? I'm still saving the object.")
                                        .newline();
                                }
                            }
                            ffi::object_save_to_xml(obj, objects);
                            ffi::vector_push_back_4(matrices, ffi::object_get_transform(obj));
                        } else {
                            if *obj.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>() {
                                {
                                    crate::logging::Line::new(
                                        WARNING,
                                        b"__",
                                        b"map_editor.cpp",
                                        2300,
                                    )
                                    .bytes(b"Skipping save of object ")
                                    .pointer((obj) as *mut u8)
                                    .bytes(b" because it's explicitly excluded from saving.")
                                    .newline();
                                }
                            } else {
                                {
                                    crate::logging::Line::new(
                                        WARNING,
                                        b"__",
                                        b"map_editor.cpp",
                                        2302,
                                    )
                                    .bytes(b"Skipping save of objects ")
                                    .pointer((obj) as *mut u8)
                                    .bytes(b" into level because it has a parent object.")
                                    .newline();
                                }
                            }
                        }
                        if (ffi::object_get_type(obj) as i32) == (REFLECTION_CAPTURE_OBJECT as i32)
                        {
                            let save_path_storage = std::pin::pin!(Storage::<2048>::new(None));
                            let save_path = save_path_storage.zeroed();
                            if (*(((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_LEVEL_PATH))
                            .add(PATH_SOURCE))
                            .cast::<u32>() as i32)
                                != (K_ABS_PATH as i32)
                            {
                                if {
                                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::string_variant_to_bool(ffi::config_at(
                                        ffi::global_config(),
                                        tmp_7.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"allow_game_dir_save"),
                                            );
                                        }),
                                    ))
                                } {
                                    ffi::format_string_3(
                                        save_path,
                                        2048i32,
                                        c_text(c"%s_refl_cap_%d"),
                                        ffi::path_get_original_path(
                                            (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                                                .add(SCENE_GRAPH_LEVEL_PATH),
                                        ),
                                        ffi::object_get_id(obj),
                                    );
                                } else {
                                    {
                                        let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::format_string_4(
                                            save_path,
                                            2048i32,
                                            c_text(c"%s%s_refl_cap_%d"),
                                            view::characters(tmp_8.create(|dst| {
                                                ffi::get_write_path(
                                                    dst,
                                                    ((*this
                                                        .add(MAP_EDITOR_SCENEGRAPH)
                                                        .cast::<Ptr>())
                                                    .add(SCENE_GRAPH_LEVEL_PATH))
                                                    .add(PATH_MOD_SOURCE),
                                                );
                                            }))
                                            .first,
                                            ffi::path_get_original_path(
                                                (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                                                    .add(SCENE_GRAPH_LEVEL_PATH),
                                            ),
                                            ffi::object_get_id(obj),
                                        );
                                    }
                                }
                            } else {
                                ffi::format_string_3(
                                    save_path,
                                    2048i32,
                                    c_text(c"%s_refl_cap_%d"),
                                    ffi::path_get_original_path(
                                        (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                                            .add(SCENE_GRAPH_LEVEL_PATH),
                                    ),
                                    ffi::object_get_id(obj),
                                );
                            }
                            ffi::create_parent_dirs(save_path);
                            let rco: Ptr = obj;
                            if ffi::texture_ref_valid(
                                rco.add(REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF),
                            ) {
                                {
                                    let tmp_9 = std::pin::pin!(Storage::<4>::new(Some(
                                        ffi::drop_texture_ref
                                    )));
                                    ffi::textures_save_cube_map_mipmaps_hdr(
                                        tmp_9.create(|dst| {
                                            ffi::init_texture_ref(
                                                dst,
                                                rco.add(REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF),
                                            );
                                        }),
                                        save_path,
                                        ffi::textures_get_width(
                                            ffi::textures_instance(),
                                            rco.add(REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF),
                                        ),
                                    );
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

// MapEditor::SetUpSky
pub(crate) unsafe extern "C" fn map_editor_set_up_sky(this: Ptr, si: Ptr) {
    unsafe {
        ffi::sky_editor_apply_sky_info(*this.add(MAP_EDITOR_SKY_EDITOR).cast::<Ptr>(), si);
    }
}

// MapEditor::LoadEntitiesFromFile
pub(crate) unsafe extern "C" fn map_editor_load_entities_from_file(
    this: Ptr,
    filename: Ptr,
) -> i32 {
    unsafe {
        ffi::vector_clear_4(this.add(MAP_EDITOR_ADD_DESC_LIST));
        {
            let tmp = std::pin::pin!(Storage::<4108>::new(None));
            ffi::path_assign(
                this.add(MAP_EDITOR_ADD_DESC_LIST_SOURCE),
                tmp.create(|dst| {
                    ffi::init_path(dst);
                }),
            );
        }
        let file_type_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let file_type = file_type_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        let source_storage = std::pin::pin!(Storage::<4108>::new(None));
        let source = source_storage.create(|dst| {
            ffi::init_path(dst);
        });
        if ffi::actors_editor_load_entities_from_file_2(
            filename,
            this.add(MAP_EDITOR_ADD_DESC_LIST),
            file_type,
            source,
        ) == 1i32.wrapping_neg()
        {
            return 1i32.wrapping_neg();
        }
        ffi::path_assign_2(this.add(MAP_EDITOR_ADD_DESC_LIST_SOURCE), source);
        if ffi::std_equal(file_type, c_text(c"prefab")) {
            *this.add(MAP_EDITOR_CREATE_AS_PREFAB).cast::<bool>() = true;
        } else {
            *this.add(MAP_EDITOR_CREATE_AS_PREFAB).cast::<bool>() = false;
        }
        // Files saved with new LocalizeIDs function will have IDs in the range [0, <itemcount>)
        // But old files are [X, Y], so this is needed
        ffi::localize_i_ds(this.add(MAP_EDITOR_ADD_DESC_LIST), false);
        0i32
    }
}

// MapEditor::SavePrefab
pub(crate) unsafe extern "C" fn map_editor_save_prefab(this: Ptr, do_overwrite: bool) {
    unsafe {
        let buf_storage = std::pin::pin!(Storage::<2048>::new(None));
        let buf = buf_storage.zeroed();
        let selected_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let selected = selected_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        ffi::scene_graph_return_selected(*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(), selected);
        if view::elements::<8>(selected).len() > (1i32 as u64) {
            let err: i32 = ffi::map_editor_prefab_selected(this);
            if err == 0i32 {
                ffi::map_editor_save_prefab(this, false);
            } else {
                if err == 1i32 {
                    {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::map_editor_show_editor_message(
                            this,
                            3i32,
                            tmp.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    c_text(c"Selected object is already a prefab."),
                                );
                            }),
                        );
                    }
                } else {
                    if err == 2i32 {
                        {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::map_editor_show_editor_message(
                                this,
                                 3i32,
                                 tmp_2.create(|dst|{
                                    ffi::init_basic_string(
                                        dst,
                                         c_text(c"Selected objects contain a prefab, prefabs can't contain prefabs.")
                                    );
                                })
                            );
                        }
                    } else {
                        if err == 3i32 {
                            {
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::map_editor_show_editor_message(
                                    this,
                                     3i32,
                                     tmp_3.create(|dst|{
                                        ffi::init_basic_string(
                                            dst,
                                             c_text(c"Selected group object has a parent, orphan it first.")
                                        );
                                    })
                                );
                            }
                        } else {
                            if err == 4i32 {
                                {
                                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::map_editor_show_editor_message(
                                        this,
                                        3i32,
                                        tmp_4.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(
                                                    c"All selected objects already have a parent.",
                                                ),
                                            );
                                        }),
                                    );
                                }
                            } else {
                                if err == 5i32 {
                                    {
                                        let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::map_editor_show_editor_message(
                                            this,
                                            3i32,
                                            tmp_5.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"Unknown error"),
                                                );
                                            }),
                                        );
                                    }
                                } else {
                                    if err == 6i32 {
                                        {
                                            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::map_editor_show_editor_message(
                                                this,
                                                3i32,
                                                tmp_6.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        c_text(
                                                            c"Error adding prefab to scenegraph",
                                                        ),
                                                    );
                                                }),
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            // Always return, because we re-call if we do ok_
            return;
        }
        if view::elements::<8>(selected).len() == (0i32 as u64) {
            {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::map_editor_show_editor_message(
                    this,
                    3i32,
                    tmp_7.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Nothing selected"));
                    }),
                );
            }
            return;
        }
        let object: Ptr = *(view::elements::<8>(selected).get(0i32 as u64)).cast::<Ptr>();
        if (ffi::object_get_type(object) as i32) != (PREFAB as i32) {
            let err_2: i32 = ffi::map_editor_prefab_selected(this);
            if err_2 == 0i32 {
                ffi::map_editor_save_prefab(this, false);
            } else {
                if err_2 == 1i32 {
                    {
                        let tmp_8 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::map_editor_show_editor_message(
                            this,
                            3i32,
                            tmp_8.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    c_text(c"Selected object is already a prefab."),
                                );
                            }),
                        );
                    }
                } else {
                    if err_2 == 2i32 {
                        {
                            let tmp_9 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::map_editor_show_editor_message(
                                this,
                                 3i32,
                                 tmp_9.create(|dst|{
                                    ffi::init_basic_string(
                                        dst,
                                         c_text(c"Selected objects contain a prefab, prefabs can't contain prefabs.")
                                    );
                                })
                            );
                        }
                    } else {
                        if err_2 == 3i32 {
                            {
                                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::map_editor_show_editor_message(
                                    this,
                                     3i32,
                                     tmp_10.create(|dst|{
                                        ffi::init_basic_string(
                                            dst,
                                             c_text(c"Selected group object has a parent, orphan it first.")
                                        );
                                    })
                                );
                            }
                        } else {
                            if err_2 == 4i32 {
                                {
                                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::map_editor_show_editor_message(
                                        this,
                                         3i32,
                                         tmp_11.create(|dst|{
                                            ffi::init_basic_string(dst, c_text(c"All selected objects already have a valid parent."));
                                        })
                                    );
                                }
                            } else {
                                if err_2 == 5i32 {
                                    {
                                        let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::map_editor_show_editor_message(
                                            this,
                                            3i32,
                                            tmp_12.create(|dst| {
                                                ffi::init_basic_string(
                                                    dst,
                                                    c_text(c"Unknown error"),
                                                );
                                            }),
                                        );
                                    }
                                } else {
                                    if err_2 == 6i32 {
                                        {
                                            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::map_editor_show_editor_message(
                                                this,
                                                3i32,
                                                tmp_13.create(|dst| {
                                                    ffi::init_basic_string(
                                                        dst,
                                                        c_text(
                                                            c"Error adding prefab to scenegraph",
                                                        ),
                                                    );
                                                }),
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            return;
        }
        let group: Ptr = object;
        if {
            let tmp_14 = std::pin::pin!(Storage::<16>::new(None));
            ffi::different(
                ffi::object_get_rotation(group),
                tmp_14.create(|dst| {
                    ffi::init_quaternion_2(dst);
                }),
            )
        } {
            {
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::map_editor_show_editor_message(
                    this,
                     3i32,
                     tmp_15.create(|dst|{
                        ffi::init_basic_string(
                            dst,
                             c_text(
                                c"Can't save prefab that's rotated, this is a current limitation to prevent confusion. Go into Selected window and reset rotation to enable saving."
                            )
                        );
                    })
                );
            }
            return;
        }
        let mut err_3: u32 = NO_ERR;
        if ffi::file_exists(group.add(PREFAB_PREFAB_PATH)) && do_overwrite {
            ffi::strscpy(
                buf,
                ffi::path_get_full_path(group.add(PREFAB_PREFAB_PATH)),
                2048i32 as u64,
            );
        } else {
            err_3 =
                ffi::dialog_write_file(c_text(c"xml"), 1i32, c_text(c"Data/Objects"), buf, 2048i32);
        }
        if !(err_3 != 0u32) {
            let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
            let doc = doc_storage.create(|dst| {
                ffi::init_ti_xml_document(dst, buf);
            });
            // write xml declaration header
            let decl: Ptr = ffi::new_ti_xml_declaration(c_text(c"2.0"), c_text(c""), c_text(c""));
            ffi::ti_xml_node_link_end_child(doc, decl);
            // write file type
            let version: Ptr = ffi::new_ti_xml_element(c_text(c"Type"));
            ffi::ti_xml_node_link_end_child(doc, version);
            ffi::ti_xml_node_link_end_child(version, ffi::new_ti_xml_text(c_text(c"prefab")));
            // write out entities
            let parent: Ptr = ffi::new_ti_xml_element(c_text(c"Prefab"));
            ffi::ti_xml_node_link_end_child(doc, parent);
            let descriptions_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let descriptions = descriptions_storage.create(|dst| {
                ffi::init_vector(dst);
            });
            {
                let range2: Ptr = group.add(GROUP_CHILDREN);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    'body_1: {
                        let i: Ptr = view::cursor(begin2);
                        {
                            let script_param_map: Ptr = ffi::script_params_get_parameter_map(
                                ffi::object_get_script_params(
                                    *i.add(CHILD_DIRECT_PTR).cast::<Ptr>(),
                                ),
                            );
                            let it_storage = std::pin::pin!(Storage::<8>::new(None));
                            let it = {
                                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                it_storage.create(|dst| {
                                    ffi::map_find(
                                        dst,
                                        script_param_map,
                                        tmp_16.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"No Save"));
                                        }),
                                    );
                                })
                            };
                            if {
                                let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::std_different_4(
                                    it,
                                    tmp_17.create(|dst| {
                                        ffi::map_end(dst, script_param_map);
                                    }),
                                )
                            } {
                                let param: Ptr =
                                    ffi::rb_tree_const_iterator_get(it).add(PAIR_SECOND_2);
                                if ffi::script_param_get_int(param) == 1i32 {
                                    break 'body_1;
                                }
                            }
                            let desc_storage = std::pin::pin!(Storage::<48>::new(Some(
                                ffi::drop_entity_description
                            )));
                            let desc = desc_storage.create(|dst| {
                                ffi::init_entity_description(dst);
                            });
                            ffi::object_get_desc(*i.add(CHILD_DIRECT_PTR).cast::<Ptr>(), desc);
                            ffi::vector_push_back_5(descriptions, desc);
                        }
                    }
                    view::advance_cursor(begin2, 48);
                }
            }
            ffi::localize_i_ds(descriptions, false);
            {
                let range2_2: Ptr = descriptions;
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let description: Ptr = view::cursor(begin2_2);
                        {
                            ffi::entity_description_save_to_xml(description, parent);
                        }
                    }
                    view::advance_cursor(begin2_2, 48);
                }
            }
            ffi::ti_xml_document_save_file(doc, buf);
            {
                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_19 = std::pin::pin!(Storage::<4108>::new(None));
                ffi::path_assign(
                    group.add(PREFAB_PREFAB_PATH),
                    tmp_19.create(|dst| {
                        ffi::find_shortest_path2(
                            dst,
                            tmp_18.create(|dst| {
                                ffi::init_basic_string(dst, buf);
                            }),
                        );
                    }),
                );
            }
            view::Components::<3>::load(ffi::object_get_scale(group))
                .store(group.add(PREFAB_ORIGINAL_SCALE));
            *group.add(PREFAB_PREFAB_LOCKED).cast::<bool>() = true;
            ffi::map_editor_reload_prefabs(this, group.add(PREFAB_PREFAB_PATH));
        }
    }
}

// MapEditor::SaveSelected
pub(crate) unsafe extern "C" fn map_editor_save_selected(this: Ptr) {
    unsafe {
        let buf_size: i32 = 512i32;
        let buf_storage = std::pin::pin!(Storage::<512>::new(None));
        let buf = buf_storage.zeroed();
        let err: u32 =
            ffi::dialog_write_file(c_text(c"xml"), 1i32, c_text(c"Data/Objects"), buf, buf_size);
        if !(err != 0u32) {
            let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
            let doc = doc_storage.create(|dst| {
                ffi::init_ti_xml_document(dst, buf);
            });
            // write xml declaration header
            let decl: Ptr = ffi::new_ti_xml_declaration(c_text(c"2.0"), c_text(c""), c_text(c""));
            ffi::ti_xml_node_link_end_child(doc, decl);
            // write file type
            let version: Ptr = ffi::new_ti_xml_element(c_text(c"Type"));
            ffi::ti_xml_node_link_end_child(doc, version);
            ffi::ti_xml_node_link_end_child(version, ffi::new_ti_xml_text(c_text(c"saved")));
            // write out entities
            let parent: Ptr = ffi::new_ti_xml_element(c_text(c"ActorObjects"));
            ffi::ti_xml_node_link_end_child(doc, parent);
            {
                let range2: Ptr =
                    (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                            if ffi::object_selected(obj) != 0u32 {
                                ffi::object_save_to_xml(obj, parent);
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            ffi::ti_xml_document_save_file(doc, buf);
        }
    }
}

// MapEditor::UndoHere

// Overgrowth Online: in a session, undo and redo are this machine's own edits, through the edit
// sync (the history's undo would put back everyone's)
pub(crate) unsafe extern "C" fn map_editor_undo_here(this: Ptr) {
    unsafe {
        if ffi::online_is_active(ffi::online_instance()) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::ribbon_flash(
                    *this.add(MAP_EDITOR_GUI).cast::<Ptr>(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"undo"));
                    }),
                );
            }
            ffi::edit_sync_undo(
                ffi::online_instance().add(ONLINE_EDIT_SYNC),
                *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
            );
        } else {
            ffi::map_editor_undo(this);
        }
    }
}

// MapEditor::RedoHere
pub(crate) unsafe extern "C" fn map_editor_redo_here(this: Ptr) {
    unsafe {
        if ffi::online_is_active(ffi::online_instance()) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::ribbon_flash(
                    *this.add(MAP_EDITOR_GUI).cast::<Ptr>(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"redo"));
                    }),
                );
            }
            ffi::edit_sync_redo(
                ffi::online_instance().add(ONLINE_EDIT_SYNC),
                *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
            );
        } else {
            ffi::map_editor_redo(this);
        }
    }
}

// MapEditor::CanUndo
pub(crate) unsafe extern "C" fn map_editor_can_undo(this: Ptr) -> bool {
    unsafe {
        if (((*this.add(MAP_EDITOR_STATE).cast::<u32>() as i32) != (K_IDLE as i32))
            || (*this
                .add(MAP_EDITOR_STATE_HISTORY)
                .add(STATE_HISTORY_CURRENT_STATE)
                .cast::<i32>()
                <= *this
                    .add(MAP_EDITOR_STATE_HISTORY)
                    .add(STATE_HISTORY_START_STATE)
                    .cast::<i32>()))
            || ffi::online_is_active(ffi::online_instance())
        {
            return false;
        }
        true
    }
}

// MapEditor::BringAllToCurrentState
pub(crate) unsafe extern "C" fn map_editor_bring_all_to_current_state(this: Ptr, _old_state: i32) {
    unsafe {
        // Create map for easy saved-chunk lookup
        let save_states_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let save_states = save_states_storage.create(|dst| {
            ffi::init_map(dst);
        });
        // Loop through saved chunks to populate lookup map
        {
            let range1: Ptr = this.add(MAP_EDITOR_STATE_HISTORY).add(STATE_HISTORY_CHUNKS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::list_begin_2(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::list_end_2(dst, range1);
            });
            while ffi::std_different_2(begin1, end1) {
                {
                    let chunk: Ptr = ffi::list_iterator_star_2(begin1);
                    {
                        *(ffi::map_at_3(
                            ffi::map_at_2(
                                ffi::map_at(save_states, chunk.add(SAVED_CHUNK_TYPE)),
                                chunk.add(SAVED_CHUNK_OBJ_ID),
                            ),
                            chunk.add(SAVED_CHUNK_STATE_ID),
                        ))
                        .cast::<Ptr>() = chunk;
                    }
                }
                ffi::list_iterator_next_2(begin1);
            }
        }
        // Remove all objects with editors
        let selected_ids_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let selected_ids = selected_ids_storage.create(|dst| {
            ffi::init_vector_3(dst);
        });
        let mut index: i32 = 0i32;
        while index
            < (view::elements::<8>(
                (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS),
            )
            .len() as i32)
        {
            let obj: Ptr = *(view::elements::<8>(
                (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS),
            )
            .get(index as u64))
            .cast::<Ptr>();
            if ffi::object_selected(obj) != 0u32 {
                {
                    let tmp = std::pin::pin!(Storage::<4>::new(None));
                    ffi::vector_push_back_2(selected_ids, tmp.put(ffi::object_get_id(obj)));
                }
            }
            if !(*obj.add(OBJECT_EXCLUDE_FROM_UNDO).cast::<bool>()) {
                ffi::map_editor_remove_object(
                    this,
                    *(view::elements::<8>(
                        (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS),
                    )
                    .get(index as u64))
                    .cast::<Ptr>(),
                    *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                    true,
                );
            } else {
                index = index.wrapping_add(1i32);
            }
        }
        // Loop through each chunk and set each object to the most appropriate saved chunk
        {
            let range1_2: Ptr = save_states;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::map_begin(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::map_end_2(dst, range1_2);
            });
            while ffi::std_different_5(begin1_2, end1_2) {
                {
                    let save_state: Ptr = ffi::rb_tree_iterator_star(begin1_2);
                    {
                        let type_value: Ptr = save_state.add(PAIR_FIRST);
                        let submap: Ptr = save_state.add(PAIR_SECOND_3);
                        {
                            let range2: Ptr = submap;
                            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2 = begin2_storage.create(|dst| {
                                ffi::map_begin_2(dst, range2);
                            });
                            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2 = end2_storage.create(|dst| {
                                ffi::map_end_3(dst, range2);
                            });
                            while ffi::std_different_6(begin2, end2) {
                                {
                                    let iter: Ptr = ffi::rb_tree_iterator_star_2(begin2);
                                    {
                                        let mut the_chunk: Ptr = NULL;
                                        let timeline: Ptr = iter.add(PAIR_SECOND_4);
                                        // Find the last entry that is before the current time
                                        {
                                            let range3: Ptr = timeline;
                                            let begin3_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let begin3 = begin3_storage.create(|dst| {
                                                ffi::map_begin_3(dst, range3);
                                            });
                                            let end3_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let end3 = end3_storage.create(|dst| {
                                                ffi::map_end_4(dst, range3);
                                            });
                                            while ffi::std_different_7(begin3, end3) {
                                                {
                                                    let iter2: Ptr =
                                                        ffi::rb_tree_iterator_star_3(begin3);
                                                    {
                                                        let time: Ptr = iter2.add(PAIR_FIRST_2);
                                                        let chunk_2: Ptr =
                                                            *iter2.add(PAIR_SECOND_5).cast::<Ptr>();
                                                        if *time.cast::<i32>()
                                                            == *this
                                                                .add(MAP_EDITOR_STATE_HISTORY)
                                                                .add(STATE_HISTORY_CURRENT_STATE)
                                                                .cast::<i32>()
                                                        {
                                                            the_chunk = chunk_2;
                                                        }
                                                    }
                                                }
                                                ffi::rb_tree_iterator_next_3(begin3);
                                            }
                                        }
                                        // Apply that entry to the appropriate object or editor
                                        if !the_chunk.is_null() {
                                            {
                                                match *type_value.cast::<u32>() as i32 {
                                                    key if key == (SKY_EDITOR as i32) => {
                                                        if ffi::sky_editor_read_chunk(
                                                            *this
                                                                .add(MAP_EDITOR_SKY_EDITOR)
                                                                .cast::<Ptr>(),
                                                            the_chunk,
                                                        ) {
                                                            ffi::sky_lighting_changed(
                                                                *((*this
                                                                    .add(MAP_EDITOR_SCENEGRAPH)
                                                                    .cast::<Ptr>())
                                                                .add(SCENE_GRAPH_SKY))
                                                                .cast::<Ptr>(),
                                                                *((*this
                                                                    .add(MAP_EDITOR_SCENEGRAPH)
                                                                    .cast::<Ptr>())
                                                                .add(SCENE_GRAPH_TERRAIN_OBJECT))
                                                                .cast::<Ptr>()
                                                                    != NULL,
                                                            );
                                                        }
                                                    }
                                                    key if key == (LEVEL as i32) => {
                                                        ffi::level_read_chunk(
                                                            *((*this
                                                                .add(MAP_EDITOR_SCENEGRAPH)
                                                                .cast::<Ptr>())
                                                            .add(SCENE_GRAPH_LEVEL))
                                                            .cast::<Ptr>(),
                                                            the_chunk,
                                                        );
                                                    }
                                                    _ => {
                                                        let o: Ptr = ffi::create_object_from_desc(
                                                            the_chunk.add(SAVED_CHUNK_DESC),
                                                        );
                                                        if !o.is_null() {
                                                            if ffi::actors_editor_add_entity_2(
                                                                *this
                                                                    .add(MAP_EDITOR_SCENEGRAPH)
                                                                    .cast::<Ptr>(),
                                                                o,
                                                                NULL,
                                                                false,
                                                                true,
                                                            ) {
                                                            } else {
                                                                {
                                                                    crate::logging::Line::new(ERROR, b"__", b"map_editor.cpp", 2604)
                                                                        .bytes(b"Failed at adding object to scenegraph")
                                                                        .newline();
                                                                }
                                                            }
                                                        } else {
                                                            {
                                                                crate::logging::Line::new(ERROR, b"__", b"map_editor.cpp", 2607)
                                                                    .bytes(b"Failed at constructing object")
                                                                    .newline();
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                ffi::rb_tree_iterator_next_2(begin2);
                            }
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1_2);
            }
        }
        {
            let range1_3: Ptr =
                (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let obj_2: Ptr = *view::cursor(begin1_3).cast::<Ptr>();
                    {
                        static mut k_buf_size: i32 = 256i32;
                        let msg_storage = std::pin::pin!(Storage::<256>::new(None));
                        let msg = msg_storage.zeroed();
                        ffi::format_string(
                            msg,
                            k_buf_size,
                            c_text(c"added_object %d"),
                            ffi::object_get_id(obj_2),
                        );
                        {
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::level_message(
                                *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_LEVEL))
                                .cast::<Ptr>(),
                                tmp_4.create(|dst| {
                                    ffi::init_basic_string(dst, msg);
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1_3, 8);
            }
        }
        if (*ffi::global_g_no_reflection_capture().cast::<bool>() as i32) == (false as i32) {
            ffi::scene_graph_load_reflection_capture_cubemaps(
                *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
            );
        }
        ffi::scene_graph_send_message_to_all_objects(
            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
            FINALIZE_LOADED_CONNECTIONS,
        );
        // Restore selection
        {
            let range1_4: Ptr = selected_ids;
            let begin1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_4 = begin1_4_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_4).first);
            });
            let end1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_4 = end1_4_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_4).last);
            });
            while view::cursor(begin1_4) != view::cursor(end1_4) {
                {
                    let selected_id: i32 = *view::cursor(begin1_4).cast::<i32>();
                    {
                        let obj_3: Ptr = ffi::scene_graph_get_object_from_id(
                            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                            selected_id,
                        );
                        if !obj_3.is_null() {
                            ffi::object_select(obj_3, true);
                        }
                    }
                }
                view::advance_cursor(begin1_4, 4);
            }
        }
    }
}

// MapEditor::Undo
pub(crate) unsafe extern "C" fn map_editor_undo(this: Ptr) {
    unsafe {
        if *this.add(MAP_EDITOR_TERRAIN_PREVIEW_MODE).cast::<bool>() {
            ffi::display_message(
                c_text(c"Cannot undo"),
                c_text(c"It is not possible to undo while previewing terrain"),
            );
            return;
        }
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::ribbon_flash(
                *this.add(MAP_EDITOR_GUI).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"undo"));
                }),
            );
        }
        if !ffi::map_editor_can_undo(this) {
            return;
        }
        let old_state: i32 = *this
            .add(MAP_EDITOR_STATE_HISTORY)
            .add(STATE_HISTORY_CURRENT_STATE)
            .cast::<i32>();
        {
            let place = this
                .add(MAP_EDITOR_STATE_HISTORY)
                .add(STATE_HISTORY_CURRENT_STATE);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
        };
        ffi::map_editor_bring_all_to_current_state(this, old_state);
        ffi::scene_graph_update_physics_transforms(*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>());
        let graphics: Ptr = ffi::graphics_instance();
        if *this
            .add(MAP_EDITOR_STATE_HISTORY)
            .add(STATE_HISTORY_CURRENT_STATE)
            .cast::<i32>()
            <= *graphics
                .add(GRAPHICS_NAV_MESH_OUT_OF_DATE_CHUNK)
                .cast::<i32>()
        {
            *graphics.add(GRAPHICS_NAV_MESH_OUT_OF_DATE).cast::<bool>() = false;
        }
    }
}

// MapEditor::CanRedo
pub(crate) unsafe extern "C" fn map_editor_can_redo(this: Ptr) -> bool {
    unsafe {
        if (((*this.add(MAP_EDITOR_STATE).cast::<u32>() as i32) != (K_IDLE as i32))
            || (*this
                .add(MAP_EDITOR_STATE_HISTORY)
                .add(STATE_HISTORY_CURRENT_STATE)
                .cast::<i32>()
                >= (*this
                    .add(MAP_EDITOR_STATE_HISTORY)
                    .add(STATE_HISTORY_NUM_STATES)
                    .cast::<i32>())
                .wrapping_sub(1i32)))
            || ffi::online_is_active(ffi::online_instance())
        {
            return false;
        }
        true
    }
}

// MapEditor::Redo
pub(crate) unsafe extern "C" fn map_editor_redo(this: Ptr) {
    unsafe {
        if *this.add(MAP_EDITOR_TERRAIN_PREVIEW_MODE).cast::<bool>() {
            ffi::display_message(
                c_text(c"Cannot redo"),
                c_text(c"It is not possible to redo while previewing terrain"),
            );
            return;
        }
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::ribbon_flash(
                *this.add(MAP_EDITOR_GUI).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"redo"));
                }),
            );
        }
        if ffi::map_editor_can_redo(this) {
            let old_state: i32 = *this
                .add(MAP_EDITOR_STATE_HISTORY)
                .add(STATE_HISTORY_CURRENT_STATE)
                .cast::<i32>();
            {
                let place = this
                    .add(MAP_EDITOR_STATE_HISTORY)
                    .add(STATE_HISTORY_CURRENT_STATE);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
            ffi::map_editor_bring_all_to_current_state(this, old_state);
            ffi::scene_graph_update_physics_transforms(
                *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
            );
        }
    }
}

// MapEditor::SetViewNavMesh
pub(crate) unsafe extern "C" fn map_editor_set_view_nav_mesh(this: Ptr, enabled: bool) {
    unsafe {
        ffi::scene_graph_set_nav_mesh_visible(
            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
            enabled,
        );
    }
}

// MapEditor::IsViewingNavMesh
pub(crate) unsafe extern "C" fn map_editor_is_viewing_nav_mesh(this: Ptr) -> bool {
    unsafe { ffi::scene_graph_is_nav_mesh_visible(*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()) }
}

// MapEditor::AddLightProbes
pub(crate) unsafe extern "C" fn map_editor_add_light_probes(this: Ptr) {
    unsafe {
        let selected_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let selected = selected_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        ffi::map_editor_return_selected(this, selected);
        if (view::elements::<8>(selected).len() == (1i32 as u64))
            && ((ffi::object_get_type(
                *(view::elements::<8>(selected).get(0i32 as u64)).cast::<Ptr>(),
            ) as i32)
                == (PLACEHOLDER_OBJECT as i32))
        {
            // Add probes to selected area
            let scale_storage = std::pin::pin!(Storage::<12>::new(None));
            let scale = {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                scale_storage.create(|dst| {
                    ffi::star(
                        dst,
                        tmp.create(|dst| {
                            view::Components::<3>::load(
                                ((*(view::elements::<8>(selected).get(0i32 as u64)).cast::<Ptr>())
                                    .add(OBJECT_BOX))
                                .add(BOX_DIMS),
                            )
                            .mul(view::Components::<3>::load(ffi::object_get_scale(
                                *(view::elements::<8>(selected).get(0i32 as u64)).cast::<Ptr>(),
                            )))
                            .store(dst);
                        }),
                        0.5f32,
                    );
                })
            };
            let translation_storage = std::pin::pin!(Storage::<12>::new(None));
            let translation = translation_storage.create(|dst| {
                copy_bytes(
                    ffi::object_get_translation(
                        *(view::elements::<8>(selected).get(0i32 as u64)).cast::<Ptr>(),
                    ),
                    dst,
                    12,
                );
            });
            let rotation_storage = std::pin::pin!(Storage::<16>::new(None));
            let rotation = rotation_storage.create(|dst| {
                ffi::init_quaternion_3(
                    dst,
                    ffi::object_get_rotation(
                        *(view::elements::<8>(selected).get(0i32 as u64)).cast::<Ptr>(),
                    ),
                );
            });
            {
                let orientation = std::pin::pin!(Storage::<16>::new(None));
                crate::main::engine::place_light_probes(
                    *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                    view::Components::load(translation),
                    orientation.create(|dst| {
                        ffi::init_quaternion_3(dst, rotation);
                    }),
                    view::Components::load(scale),
                );
            }
        } else {
            // Cover entire level with probes
            let minval_storage = std::pin::pin!(Storage::<12>::new(None));
            let minval = minval_storage.create(|dst| {
                (view::Components::<3>([
                    3.402_823_5E38_f32,
                    3.402_823_5E38_f32,
                    3.402_823_5E38_f32,
                ]))
                .store(dst);
            });
            let maxval_storage = std::pin::pin!(Storage::<12>::new(None));
            let maxval = maxval_storage.create(|dst| {
                (view::Components::<3>([
                    -3.402_823_5E38_f32,
                    -3.402_823_5E38_f32,
                    -3.402_823_5E38_f32,
                ]))
                .store(dst);
            });
            {
                let range2: Ptr = (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_VISIBLE_OBJECTS);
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
                        let visible_object: Ptr = view::cursor(begin2);
                        {
                            let objtrans_storage = std::pin::pin!(Storage::<12>::new(None));
                            let objtrans = objtrans_storage.create(|dst| {
                                copy_bytes(
                                    ffi::object_get_translation(*visible_object.cast::<Ptr>()),
                                    dst,
                                    12,
                                );
                            });
                            *maxval.wrapping_add(0).cast::<f32>() =
                                crate::math::scalar::maximum::<f32>(
                                    (maxval.wrapping_add(0)).cast::<f32>().read(),
                                    (objtrans.wrapping_add(0)).cast::<f32>().read(),
                                );
                            *minval.wrapping_add(0).cast::<f32>() =
                                crate::math::scalar::minimum::<f32>(
                                    (minval.wrapping_add(0)).cast::<f32>().read(),
                                    (objtrans.wrapping_add(0)).cast::<f32>().read(),
                                );
                            *maxval.wrapping_add(4).cast::<f32>() =
                                crate::math::scalar::maximum::<f32>(
                                    (maxval.wrapping_add(4)).cast::<f32>().read(),
                                    (objtrans.wrapping_add(4)).cast::<f32>().read(),
                                );
                            *minval.wrapping_add(4).cast::<f32>() =
                                crate::math::scalar::minimum::<f32>(
                                    (minval.wrapping_add(4)).cast::<f32>().read(),
                                    (objtrans.wrapping_add(4)).cast::<f32>().read(),
                                );
                            *maxval.wrapping_add(8).cast::<f32>() =
                                crate::math::scalar::maximum::<f32>(
                                    (maxval.wrapping_add(8)).cast::<f32>().read(),
                                    (objtrans.wrapping_add(8)).cast::<f32>().read(),
                                );
                            *minval.wrapping_add(8).cast::<f32>() =
                                crate::math::scalar::minimum::<f32>(
                                    (minval.wrapping_add(8)).cast::<f32>().read(),
                                    (objtrans.wrapping_add(8)).cast::<f32>().read(),
                                );
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            let translation_2_storage = std::pin::pin!(Storage::<12>::new(None));
            let translation_2 = {
                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                translation_2_storage.create(|dst| {
                    ffi::div(
                        dst,
                        tmp_5.create(|dst| {
                            view::Components::<3>::load(maxval)
                                .add(view::Components::<3>::load(minval))
                                .store(dst);
                        }),
                        2.0f32,
                    );
                })
            };
            let rotation_2_storage = std::pin::pin!(Storage::<16>::new(None));
            let rotation_2 = rotation_2_storage.create(|dst| {
                ffi::init_quaternion_2(dst);
            });
            let scale_2_storage = std::pin::pin!(Storage::<12>::new(None));
            let scale_2 = {
                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                scale_2_storage.create(|dst| {
                    view::Components::<3>::load(tmp_6.create(|dst| {
                        view::Components::<3>::load(maxval)
                            .sub(view::Components::<3>::load(minval))
                            .store(dst);
                    }))
                    .mul(view::Components::<3>::splat(0.6_f32))
                    .store(dst);
                })
            };
            {
                let orientation = std::pin::pin!(Storage::<16>::new(None));
                crate::main::engine::place_light_probes(
                    *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                    view::Components::load(translation_2),
                    orientation.create(|dst| {
                        ffi::init_quaternion_3(dst, rotation_2);
                    }),
                    view::Components::load(scale_2),
                );
            }
        }
    }
}

// MapEditor::BakeLightProbes
pub(crate) unsafe extern "C" fn map_editor_bake_light_probes(this: Ptr, pass: i32) {
    unsafe {
        if !(view::elements::<164>(
            ((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
            .add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES),
        )
        .is_empty())
        {
            let light_probes: Ptr = (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION);
            {
                let mut i: u64 = 0i32 as u64;
                let len: u64 =
                    view::elements::<164>(light_probes.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES))
                        .len();
                while i < len {
                    {
                        let entry_storage = std::pin::pin!(Storage::<8>::new(None));
                        let entry = entry_storage.create(|dst| {
                            zero_bytes(dst, 8);
                        });
                        *entry.add(LIGHT_PROBE_UPDATE_ENTRY_ID).cast::<i32>() =
                            *((view::elements::<164>(
                                light_probes.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES),
                            )
                            .get(i))
                            .add(LIGHT_PROBE_ID))
                            .cast::<i32>();
                        *entry.add(LIGHT_PROBE_UPDATE_ENTRY_PASS).cast::<i32>() = pass;
                        ffi::queue_push(light_probes.add(LIGHT_PROBE_COLLECTION_TO_PROCESS), entry);
                    }
                    i = i.wrapping_add(1u64);
                }
            }
            if pass == 1i32 {
                *ffi::global_k_light_probe2pass().cast::<bool>() = true;
            }
        }
    }
}

// MapEditor::SetImposter
pub(crate) unsafe extern "C" fn map_editor_set_imposter(this: Ptr, set: bool) {
    unsafe {
        ffi::map_editor_return_selected(this, this.add(MAP_EDITOR_SELECTED));
        {
            let range1: Ptr = this.add(MAP_EDITOR_SELECTED);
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
                    let i: Ptr = view::cursor(begin1);
                    {
                        ffi::object_set_imposter(*i.cast::<Ptr>(), set);
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// MapEditor::AddEntityFromDesc
pub(crate) unsafe extern "C" fn map_editor_add_entity_from_desc(
    scenegraph: Ptr,
    desc: Ptr,
    level_loading: bool,
) -> Ptr {
    unsafe { add_description(scenegraph, desc, level_loading, None) }
}

pub(crate) unsafe fn add_description(
    scenegraph: Ptr,
    desc: Ptr,
    level_loading: bool,
    request: Option<crate::main::scenegraph::roster::Reservation<'_>>,
) -> Ptr {
    unsafe {
        if *((view::elements::<32>(desc.add(ENTITY_DESCRIPTION_FIELDS)).get(0i32 as u64))
            .add(ENTITY_DESCRIPTION_FIELD_TYPE))
        .cast::<i32>()
            != (EDF_ENTITY_TYPE as i32)
        {
            ffi::display_error_2(
                c_text(c"Error"),
                c_text(c"No type info given to MapEditor::AddEntityFromDesc"),
            );
            return NULL;
        }
        let o: Ptr = ffi::create_object_from_desc(desc);
        if !o.is_null() {
            if let Some(ids) = request
                && !ids.bind(o)
            {
                ffi::delete_object(o);
                return NULL;
            }
            if ffi::actors_editor_add_entity_2(scenegraph, o, NULL, false, level_loading) {
                o
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"map_editor.cpp", 2769)
                        .bytes(b"Failed adding entity from desc to scenegraph")
                        .newline();
                }
                ffi::delete_object(o);
                NULL
            }
        } else {
            NULL
        }
    }
}

// MapEditor::ReceiveMessage
pub(crate) unsafe extern "C" fn map_editor_receive_message(_this: Ptr, msg: Ptr) {
    unsafe {
        if ffi::std_equal(msg, c_text(c"DisplaySettings")) {
        } else {
            if ffi::std_equal(msg, c_text(c"carve_against_terrain")) {}
        }
    }
}

// MapEditor::LoadDialogueFile
pub(crate) unsafe extern "C" fn map_editor_load_dialogue_file(this: Ptr, path: Ptr) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ((*this.add(MAP_EDITOR_STATE).cast::<u32>() as i32) == (K_IDLE as i32))
                && (ffi::map_editor_load_entities_from_file(
                    this,
                    tmp.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            c_text(c"Data/Objects/placeholder/empty_placeholder.xml"),
                        );
                    }),
                ) == 0i32)
        } {
            let sp_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_script_params)));
            let sp = sp_storage.create(|dst| {
                ffi::init_script_params(dst);
            });
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::script_params_as_add_string(
                    sp,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Dialogue"));
                    }),
                    path,
                );
            }
            ffi::entity_description_add_script_params(
                view::elements::<48>(this.add(MAP_EDITOR_ADD_DESC_LIST)).get(0i32 as u64),
                EDF_SCRIPT_PARAMS,
                ffi::script_params_get_parameter_map(sp),
            );
            ffi::map_editor_set_tool(this, ADD_ONCE);
        }
    }
}

// MapEditor::WasLastSaveOnCurrentUndoChunk

// Check if we've performed an action that warrants a new save (meaning action that effects the undo stack).
pub(crate) unsafe extern "C" fn map_editor_was_last_save_on_current_undo_chunk(this: Ptr) -> bool {
    unsafe {
        let chunkit_storage = std::pin::pin!(Storage::<8>::new(None));
        let chunkit = chunkit_storage.put(ffi::state_history_get_current_chunk(
            this.add(MAP_EDITOR_STATE_HISTORY),
        ));
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                chunkit,
                tmp.create(|dst| {
                    ffi::list_end_2(
                        dst,
                        this.add(MAP_EDITOR_STATE_HISTORY).add(STATE_HISTORY_CHUNKS),
                    );
                }),
            )
        } {
            ffi::saved_chunk_get_global_id(ffi::list_iterator_get(chunkit))
                == *this
                    .add(MAP_EDITOR_LAST_SAVED_CHUNK_GLOBAL_ID)
                    .cast::<u32>()
        } else {
            // We assume that no chunks means we haven't opened the editor because that will create a base undo object.
            true
        }
    }
}

// MapEditor::SetLastSaveOnCurrentUndoChunk
pub(crate) unsafe extern "C" fn map_editor_set_last_save_on_current_undo_chunk(this: Ptr) {
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"map_editor.cpp", 2814)
                .bytes(b"Reseting undo block value")
                .newline();
        }
        // Remember what undo position we last saved in
        let chunkit_storage = std::pin::pin!(Storage::<8>::new(None));
        let chunkit = chunkit_storage.put(ffi::state_history_get_current_chunk(
            this.add(MAP_EDITOR_STATE_HISTORY),
        ));
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                chunkit,
                tmp_2.create(|dst| {
                    ffi::list_end_2(
                        dst,
                        this.add(MAP_EDITOR_STATE_HISTORY).add(STATE_HISTORY_CHUNKS),
                    );
                }),
            )
        } {
            *this
                .add(MAP_EDITOR_LAST_SAVED_CHUNK_GLOBAL_ID)
                .cast::<u32>() = ffi::saved_chunk_get_global_id(ffi::list_iterator_get(chunkit));
            {
                crate::logging::Line::new(INFO, b"__", b"map_editor.cpp", 2819)
                    .bytes(b"Reseting undo block value to ")
                    .number(
                        (ffi::saved_chunk_get_global_id(ffi::list_iterator_get(chunkit))) as u32,
                    )
                    .newline();
            }
        } else {
            *this
                .add(MAP_EDITOR_LAST_SAVED_CHUNK_GLOBAL_ID)
                .cast::<u32>() = 0i32 as u32;
        }
    }
}

// MapEditor::SaveLevel
pub(crate) unsafe extern "C" fn map_editor_save_level(this: Ptr, type_value: u32) {
    unsafe {
        if *this.add(MAP_EDITOR_TERRAIN_PREVIEW_MODE).cast::<bool>() {
            ffi::display_message(
                c_text(c"Cannot save level"),
                c_text(c"It is not possible to save while previewing terrain"),
            );
            return;
        }
        // Overgrowth Online: in a session the host's copy is the level, and the host saves it; a
        // builder's save asks the host to
        if ffi::online_is_client(ffi::online_instance()) {
            if ffi::online_may_use_editor(ffi::online_instance()) {
                ffi::online_request_save(ffi::online_instance());
            } else {
                ffi::display_message(
                    c_text(c"Cannot save level"),
                    c_text(c"In a multiplayer session the host saves the level."),
                );
            }
            return;
        }
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::level_message(
                *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                    .cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"save_selected_dialogue"));
                }),
            );
        }
        ffi::level_loader_save_level(*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(), type_value);
        ffi::edit_sync_mark_saved(ffi::online_instance().add(ONLINE_EDIT_SYNC));
        ffi::online_note_host_saved(
            ffi::online_instance(),
            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
        );
        ffi::map_editor_set_last_save_on_current_undo_chunk(this);
        ffi::level_set_meta_data_clean(
            *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                .cast::<Ptr>(),
        );
        if ffi::path_is_valid(
            (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL_PATH),
        ) && *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
            .add(SCENE_GRAPH_LEVEL_HAS_BEEN_PREVIOUSLY_SAVED))
        .cast::<bool>()
        {
            ffi::engine_add_level_path_to_recent_levels(
                ffi::engine_instance(),
                (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL_PATH),
            );
        }
    }
}

// MapEditor::CreateObject
pub(crate) unsafe extern "C" fn map_editor_create_object(this: Ptr, path: Ptr) -> i32 {
    unsafe { create_editor_part(this, path, None) }
}

pub(crate) unsafe fn create_editor_part(
    this: Ptr,
    path: Ptr,
    request: Option<crate::main::scenegraph::roster::Reservation<'_>>,
) -> i32 {
    unsafe {
        let mut id: i32 = 1i32.wrapping_neg();
        let desc_list_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let desc_list = desc_list_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        let file_type_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let file_type = file_type_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        let source_storage = std::pin::pin!(Storage::<4108>::new(None));
        let source = source_storage.create(|dst| {
            ffi::init_path(dst);
        });
        ffi::actors_editor_load_entities_from_file_2(path, desc_list, file_type, source);
        for (i, part) in crate::main::scenegraph::roster::descriptors(desc_list, request) {
            let obj: Ptr = crate::editors::map_editor::add_description(
                *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                i,
                false,
                request,
            );
            if !obj.is_null() {
                id = ffi::object_get_id(obj);
                use crate::main::scenegraph::roster::{Factory, note};
                note(
                    *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                    obj,
                    part,
                    path,
                    Factory::Editor,
                    NULL,
                );
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"map_editor.cpp", 2868)
                        .bytes(b"Failed at creating part of object ")
                        .text(path)
                        .newline();
                }
            }
        }
        ffi::map_editor_queue_save_history_state(this);
        id
    }
}

// MapEditor::ReturnSelected
pub(crate) unsafe extern "C" fn map_editor_return_selected(this: Ptr, selected_objects: Ptr) {
    unsafe {
        ffi::vector_clear(selected_objects);
        {
            let range1: Ptr =
                (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                            ffi::vector_push_back(selected_objects, object);
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// MapEditor::DeleteID
pub(crate) unsafe extern "C" fn map_editor_delete_id(this: Ptr, val: i32) {
    unsafe {
        let obj: Ptr = ffi::scene_graph_get_object_from_id(
            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
            val,
        );
        let _active_camera: Ptr = ffi::active_cameras_get();
        if !obj.is_null() && ((ffi::object_get_type(obj) as i32) == (CAMERA_TYPE as i32)) {
            {
                crate::logging::Line::new(ERROR, b"__", b"map_editor.cpp", 2889)
                    .bytes(b"Tried deleting camera object")
                    .newline();
            }
        } else {
            if !obj.is_null() {
                ffi::map_editor_remove_object(
                    this,
                    obj,
                    *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                    true,
                );
            }
        }
    }
}

// MapEditor::IsTypeEnabled
pub(crate) unsafe extern "C" fn map_editor_is_type_enabled(this: Ptr, type_value: u32) -> bool {
    unsafe { ffi::type_enable_is_type_enabled(this.add(MAP_EDITOR_TYPE_ENABLE), type_value) }
}

// MapEditor::SetTypeEnabled
pub(crate) unsafe extern "C" fn map_editor_set_type_enabled(
    this: Ptr,
    type_value: u32,
    enabled: bool,
) {
    unsafe {
        ffi::type_enable_set_type_enabled(this.add(MAP_EDITOR_TYPE_ENABLE), type_value, enabled);
        {
            let range1: Ptr =
                (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                        if !(ffi::type_enable_is_type_enabled(
                            this.add(MAP_EDITOR_TYPE_ENABLE),
                            ffi::object_get_type(obj),
                        )) {
                            ffi::object_select(obj, false);
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// MapEditor::SetTypeVisible
pub(crate) unsafe extern "C" fn map_editor_set_type_visible(
    this: Ptr,
    type_value: u32,
    visible: bool,
) {
    unsafe {
        ffi::type_enable_set_type_enabled(this.add(MAP_EDITOR_TYPE_VISIBLE), type_value, visible);
        {
            let range1: Ptr =
                (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                        *obj.add(OBJECT_EDITOR_VISIBLE).cast::<bool>() =
                            ffi::type_enable_is_type_enabled(
                                this.add(MAP_EDITOR_TYPE_VISIBLE),
                                ffi::object_get_type(obj),
                            );
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// MapEditor::DuplicateObject
pub(crate) unsafe extern "C" fn map_editor_duplicate_object(this: Ptr, obj: Ptr) -> i32 {
    unsafe {
        let desc_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_entity_description)));
        let desc = desc_storage.create(|dst| {
            ffi::init_entity_description(dst);
        });
        ffi::object_get_desc(obj, desc);
        ffi::clear_desc_id(desc);
        let new_obj: Ptr = ffi::map_editor_add_entity_from_desc(
            *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
            desc,
            false,
        );
        let mut id: i32 = 1i32.wrapping_neg();
        if !new_obj.is_null() {
            id = ffi::object_get_id(new_obj);
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"map_editor.cpp", 2928)
                    .bytes(b"Failed at creating a duplicate")
                    .newline();
            }
        }
        ffi::map_editor_queue_save_history_state(this);
        id
    }
}

// MapEditor::GetSelectedCameraObject
pub(crate) unsafe extern "C" fn map_editor_get_selected_camera_object(this: Ptr) -> Ptr {
    unsafe {
        let mut selected: Ptr = NULL;
        let mut multiple: bool = false;
        // Check for any camera preview objects
        {
            let range1: Ptr =
                (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                        if (ffi::object_get_type(obj) as i32) == (PLACEHOLDER_OBJECT as i32) {
                            let po: Ptr = obj;
                            if (ffi::placeholder_object_get_special_type(po) as i32)
                                == (K_CAM_PREVIEW as i32)
                            {
                                if selected == NULL {
                                    selected = po;
                                } else {
                                    multiple = true;
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        // If multiple camera preview objects are found, then check for any that are selected
        if multiple {
            {
                let range2: Ptr =
                    (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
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
                            if (ffi::object_get_type(obj_2) as i32) == (PLACEHOLDER_OBJECT as i32) {
                                let po_2: Ptr = obj_2;
                                if ((ffi::placeholder_object_get_special_type(po_2) as i32)
                                    == (K_CAM_PREVIEW as i32))
                                    && (ffi::object_selected(po_2) != 0u32)
                                {
                                    selected = po_2;
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
        }
        selected
    }
}

// MapEditor::ClearUndoHistory
pub(crate) unsafe extern "C" fn map_editor_clear_undo_history(this: Ptr) {
    unsafe {
        ffi::state_history_clear(this.add(MAP_EDITOR_STATE_HISTORY));
        ffi::map_editor_queue_save_history_state(this);
    }
}

// MapEditor::CarveAgainstTerrain
pub(crate) unsafe extern "C" fn map_editor_carve_against_terrain(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = (*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                .add(SCENE_GRAPH_VISIBLE_STATIC_MESHES);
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
                    let eo: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        if ffi::object_selected(eo) != 0u32 {
                            let results_storage = std::pin::pin!(Storage::<384>::new(Some(
                                ffi::drop_csg_result_combined
                            )));
                            let results = results_storage.create(|dst| {
                                ffi::init_csg_result_combined(dst);
                            });
                            if ffi::collide_objects(
                                *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_BULLET_WORLD))
                                .cast::<Ptr>(),
                                ffi::terrain_object_get_model(
                                    *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                                        .add(SCENE_GRAPH_TERRAIN_OBJECT))
                                    .cast::<Ptr>(),
                                ),
                                ffi::object_get_transform(
                                    *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                                        .add(SCENE_GRAPH_TERRAIN_OBJECT))
                                    .cast::<Ptr>(),
                                ),
                                ffi::env_object_get_model(eo),
                                ffi::object_get_transform(eo),
                                results,
                            ) {
                                let mut model: Ptr = ffi::models_get_model(
                                    ffi::models_instance(),
                                    *eo.add(ENV_OBJECT_MODEL_ID).cast::<i32>(),
                                );
                                let old_model_texel_density: f32 =
                                    *model.add(MODEL_TEXEL_DENSITY).cast::<f32>();
                                let model_info_storage = std::pin::pin!(Storage::<96>::new(Some(
                                    ffi::drop_csg_model_info
                                )));
                                let model_info = model_info_storage.create(|dst| {
                                    ffi::init_csg_model_info(dst);
                                });
                                ffi::add_csg_result(
                                    results
                                        .add(CSG_RESULT_COMBINED_RESULT)
                                        .wrapping_add(192)
                                        .wrapping_add(96),
                                    model_info,
                                    model,
                                    false,
                                );
                                ffi::add_csg_result(
                                    results.add(CSG_RESULT_COMBINED_RESULT),
                                    model_info,
                                    ffi::terrain_object_get_model(
                                        *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                                            .add(SCENE_GRAPH_TERRAIN_OBJECT))
                                        .cast::<Ptr>(),
                                    ),
                                    true,
                                );
                                // Transform from world space back to model space
                                let inv_transform_storage =
                                    std::pin::pin!(Storage::<64>::new(None));
                                let inv_transform = inv_transform_storage.create(|dst| {
                                    ffi::invert(dst, ffi::object_get_transform(eo));
                                });
                                {
                                    let mut i: u64 = 0i32 as u64;
                                    let len: u64 =
                                        view::elements::<8>(model_info.add(CSG_MODEL_INFO_VERTS))
                                            .len();
                                    while i < len {
                                        {
                                            ffi::multiply_mat4_vec3_d(
                                                inv_transform,
                                                view::elements::<8>(
                                                    model_info.add(CSG_MODEL_INFO_VERTS),
                                                )
                                                .get(i),
                                            );
                                        }
                                        i = i.wrapping_add(3i32 as u64);
                                    }
                                }
                                if !(ffi::check_shape_valid(
                                    model_info.add(CSG_MODEL_INFO_FACES),
                                    model_info.add(CSG_MODEL_INFO_VERTS),
                                )) {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"map_editor.cpp",
                                            2990,
                                        )
                                        .bytes(b"Model is invalid")
                                        .newline();
                                    }
                                } else {
                                    *eo.add(ENV_OBJECT_MODEL_ID).cast::<i32>() =
                                        ffi::model_from_csg_model_info(model_info);
                                    model = ffi::models_get_model(
                                        ffi::models_instance(),
                                        *eo.add(ENV_OBJECT_MODEL_ID).cast::<i32>(),
                                    );
                                    *model.add(MODEL_TEXEL_DENSITY).cast::<f32>() =
                                        old_model_texel_density;
                                    ffi::env_object_set_csg_modified(eo);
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

// MapEditor::ExecuteSaveLevelChanges
pub(crate) unsafe extern "C" fn map_editor_execute_save_level_changes(this: Ptr) {
    unsafe {
        if *this.add(MAP_EDITOR_TERRAIN_PREVIEW_MODE).cast::<bool>() {
            ffi::display_message(
                c_text(c"Mesh preview will not be saved"),
                 c_text(
                    c"Terrain preview mode is enabled, the previewed terrain will not be saved and the old one will be restored"
                )
            );
            if !(*this.add(MAP_EDITOR_TERRAIN_PREVIEW).cast::<Ptr>()).is_null() {
                ffi::scene_graph_unlink_object(
                    *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                    *this.add(MAP_EDITOR_TERRAIN_PREVIEW).cast::<Ptr>(),
                );
                ffi::delete_terrain_object(*this.add(MAP_EDITOR_TERRAIN_PREVIEW).cast::<Ptr>());
                *this.add(MAP_EDITOR_TERRAIN_PREVIEW).cast::<Ptr>() = NULL;
            } else {
                let terrain: Ptr = *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_TERRAIN_OBJECT))
                .cast::<Ptr>();
                ffi::terrain_object_set_terrain_color_texture(
                    terrain,
                    view::characters(
                        this.add(MAP_EDITOR_REAL_TERRAIN_INFO)
                            .add(TERRAIN_INFO_COLORMAP),
                    )
                    .first,
                );
                ffi::terrain_object_set_terrain_weight_texture(
                    terrain,
                    view::characters(
                        this.add(MAP_EDITOR_REAL_TERRAIN_INFO)
                            .add(TERRAIN_INFO_WEIGHTMAP),
                    )
                    .first,
                );
                ffi::terrain_object_set_terrain_detail_textures(
                    terrain,
                    this.add(MAP_EDITOR_REAL_TERRAIN_INFO)
                        .add(TERRAIN_INFO_DETAIL_MAP_INFO),
                );
            }
            ffi::map_editor_exit_terrain_preview_mode(this);
        }
        ffi::map_editor_save_level(this, K_SAVE_IN_PLACE);
    }
}

// GetCamBasis
pub(crate) unsafe extern "C" fn get_cam_basis(basis: Ptr) {
    unsafe {
        let cam: Ptr = ffi::active_cameras_get();
        view::Components::<3>::load(ffi::camera_get_up_vector(cam)).store(basis.add(BASIS_UP));
        view::Components::<3>::load(ffi::camera_get_facing(cam)).store(basis.add(BASIS_FACING));
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_2.create(|dst| {
                ffi::normalize(
                    dst,
                    tmp.create(|dst| {
                        view::Components::<3>::load(basis.add(BASIS_FACING))
                            .cross(view::Components::<3>::load(basis.add(BASIS_UP)))
                            .store(dst);
                    }),
                );
            }))
            .store(basis.add(BASIS_RIGHT));
        }
    }
}

// DetermineToolMode
pub(crate) unsafe extern "C" fn determine_tool_mode(type_value: u32) -> u32 {
    unsafe {
        let mouse: Ptr = ffi::input_get_mouse(ffi::input_instance());
        let keyboard: Ptr = ffi::input_get_keyboard(ffi::input_instance());
        {
            match type_value as i32 {
                key if key == (ROTATE as i32) => {
                    if *(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize))
                        .cast::<i32>()
                        != 0i32
                    {
                        return ROTATE_SPHERE;
                    } else {
                        return ROTATE_CIRCLE;
                    }
                    if *(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize))
                        .cast::<i32>()
                        != 0i32
                    {
                        return TRANSLATE_CAMERA_PLANE;
                    } else {
                        if ffi::key_command_check_down(
                            keyboard,
                            K_NORMAL_TRANSFORM as i32,
                            KIMF_LEVEL_EDITOR_GENERAL,
                        ) {
                            return TRANSLATE_FACE_NORMAL;
                        } else {
                            return TRANSLATE_FACE_PLANE;
                        }
                    }
                    if *(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize))
                        .cast::<i32>()
                        != 0i32
                    {
                        return SCALE_WHOLE;
                    } else {
                        if ffi::key_command_check_down(
                            keyboard,
                            K_NORMAL_TRANSFORM as i32,
                            KIMF_LEVEL_EDITOR_GENERAL,
                        ) {
                            return SCALE_NORMAL;
                        } else {
                            return SCALE_PLANE;
                        }
                    }
                    if !false {
                        {
                            crate::logging::Line::new(FATAL, b"__", b"map_editor.cpp", 3056)
                                .bytes(b"Failed assert \x22false\x22")
                                .newline();
                        }
                    }
                    TRANSLATE_CAMERA_PLANE
                }
                key if key == (TRANSLATE as i32) => {
                    if *(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize))
                        .cast::<i32>()
                        != 0i32
                    {
                        return TRANSLATE_CAMERA_PLANE;
                    } else {
                        if ffi::key_command_check_down(
                            keyboard,
                            K_NORMAL_TRANSFORM as i32,
                            KIMF_LEVEL_EDITOR_GENERAL,
                        ) {
                            return TRANSLATE_FACE_NORMAL;
                        } else {
                            return TRANSLATE_FACE_PLANE;
                        }
                    }
                    if *(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize))
                        .cast::<i32>()
                        != 0i32
                    {
                        return SCALE_WHOLE;
                    } else {
                        if ffi::key_command_check_down(
                            keyboard,
                            K_NORMAL_TRANSFORM as i32,
                            KIMF_LEVEL_EDITOR_GENERAL,
                        ) {
                            return SCALE_NORMAL;
                        } else {
                            return SCALE_PLANE;
                        }
                    }
                    if !false {
                        {
                            crate::logging::Line::new(FATAL, b"__", b"map_editor.cpp", 3056)
                                .bytes(b"Failed assert \x22false\x22")
                                .newline();
                        }
                    }
                    TRANSLATE_CAMERA_PLANE
                }
                key if key == (SCALE as i32) => {
                    if *(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize))
                        .cast::<i32>()
                        != 0i32
                    {
                        return SCALE_WHOLE;
                    } else {
                        if ffi::key_command_check_down(
                            keyboard,
                            K_NORMAL_TRANSFORM as i32,
                            KIMF_LEVEL_EDITOR_GENERAL,
                        ) {
                            return SCALE_NORMAL;
                        } else {
                            return SCALE_PLANE;
                        }
                    }
                    if !false {
                        {
                            crate::logging::Line::new(FATAL, b"__", b"map_editor.cpp", 3056)
                                .bytes(b"Failed assert \x22false\x22")
                                .newline();
                        }
                    }
                    TRANSLATE_CAMERA_PLANE
                }
                _ => {
                    if !false {
                        {
                            crate::logging::Line::new(FATAL, b"__", b"map_editor.cpp", 3056)
                                .bytes(b"Failed assert \x22false\x22")
                                .newline();
                        }
                    }
                    TRANSLATE_CAMERA_PLANE
                }
            }
        }
    }
}

// GetTranslationBasis
pub(crate) unsafe extern "C" fn get_translation_basis(
    clicked_point: Ptr,
    clicked_normal: Ptr,
    basis: Ptr,
    object: Ptr,
    box_value: Ptr,
    tool_mode: u32,
) -> bool {
    unsafe {
        let obj_transform: Ptr = ffi::object_get_transform(object);
        let obj_rot: Ptr = ffi::object_get_rotation(object);
        let box_face_index: i32 = {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            ffi::box_get_hit_face_index(
                box_value,
                tmp_2.create(|dst| {
                    ffi::star_2(
                        dst,
                        tmp.create(|dst| {
                            ffi::invert_2(dst, obj_rot);
                        }),
                        clicked_normal,
                    );
                }),
                tmp_4.create(|dst| {
                    ffi::mat4_star(
                        tmp_3.create(|dst| {
                            ffi::invert(dst, obj_transform);
                        }),
                        clicked_point,
                    )
                    .store(dst);
                }),
            )
        };
        if box_face_index != 1i32.wrapping_neg() {
            {
                match tool_mode as i32 {
                    key if key == (TRANSLATE_FACE_PLANE as i32) => {
                        {
                            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_6.create(|dst| {
                                ffi::star_2(
                                    dst,
                                    obj_rot,
                                    tmp_5.create(|dst| {
                                        ffi::box_get_plane_tangent(box_face_index).store(dst);
                                    }),
                                );
                            }))
                            .store(basis.add(BASIS_UP));
                        }
                        {
                            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_8.create(|dst| {
                                ffi::star_2(
                                    dst,
                                    obj_rot,
                                    tmp_7.create(|dst| {
                                        ffi::box_get_plane_normal(box_face_index).store(dst);
                                    }),
                                );
                            }))
                            .store(basis.add(BASIS_FACING));
                        }
                    }
                    key if key == (TRANSLATE_FACE_NORMAL as i32) => {
                        {
                            let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_10.create(|dst| {
                                ffi::star_2(
                                    dst,
                                    obj_rot,
                                    tmp_9.create(|dst| {
                                        ffi::box_get_plane_tangent(box_face_index).store(dst);
                                    }),
                                );
                            }))
                            .store(basis.add(BASIS_UP));
                        }
                        {
                            let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_12.create(|dst| {
                                ffi::star_2(
                                    dst,
                                    obj_rot,
                                    tmp_11.create(|dst| {
                                        ffi::box_get_plane_normal(box_face_index).store(dst);
                                    }),
                                );
                            }))
                            .store(basis.add(BASIS_FACING));
                        }
                    }
                    _ => {
                        return false;
                    }
                }
            }
            {
                let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_14.create(|dst| {
                    ffi::star_2(
                        dst,
                        obj_rot,
                        tmp_13.create(|dst| {
                            ffi::box_get_plane_bitangent(box_face_index).store(dst);
                        }),
                    );
                }))
                .store(basis.add(BASIS_RIGHT));
            }
            true
        } else {
            false
        }
    }
}

// GetScaleBasis

// Returns false if no basis selected
pub(crate) unsafe extern "C" fn get_scale_basis(
    clicked_point: Ptr,
    clicked_normal: Ptr,
    basis: Ptr,
    p: Ptr,
    object: Ptr,
    box_value: Ptr,
    tool_mode: u32,
) -> bool {
    unsafe {
        let obj_transform: Ptr = ffi::object_get_transform(object);
        let obj_rot: Ptr = ffi::object_get_rotation(object);
        let i: i32 = {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            ffi::box_get_hit_face_index(
                box_value,
                tmp_2.create(|dst| {
                    ffi::star_2(
                        dst,
                        tmp.create(|dst| {
                            ffi::invert_2(dst, obj_rot);
                        }),
                        clicked_normal,
                    );
                }),
                tmp_4.create(|dst| {
                    ffi::mat4_star(
                        tmp_3.create(|dst| {
                            ffi::invert(dst, obj_transform);
                        }),
                        clicked_point,
                    )
                    .store(dst);
                }),
            )
        };
        if i == 1i32.wrapping_neg() {
            return false;
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_6.create(|dst| {
                ffi::star_2(
                    dst,
                    obj_rot,
                    tmp_5.create(|dst| {
                        ffi::box_get_plane_tangent(i).store(dst);
                    }),
                );
            }))
            .store(basis.add(BASIS_UP));
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_8.create(|dst| {
                ffi::star_2(
                    dst,
                    obj_rot,
                    tmp_7.create(|dst| {
                        ffi::box_get_plane_normal(i).store(dst);
                    }),
                );
            }))
            .store(basis.add(BASIS_FACING));
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_10.create(|dst| {
                ffi::star_2(
                    dst,
                    obj_rot,
                    tmp_9.create(|dst| {
                        ffi::box_get_plane_bitangent(i).store(dst);
                    }),
                );
            }))
            .store(basis.add(BASIS_RIGHT));
        }
        if (tool_mode as i32) == (SCALE_NORMAL as i32) {
            view::Components::<3>::load(clicked_point).store(p);
        } else {
            {
                let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_12.create(|dst| {
                    ffi::mat4_star(
                        obj_transform,
                        tmp_11.create(|dst| {
                            ffi::box_get_plane_point(box_value, i).store(dst);
                        }),
                    )
                    .store(dst);
                }))
                .store(p);
            }
        }
        true
    }
}

// GetRotationBasis
pub(crate) unsafe extern "C" fn get_rotation_basis(
    clicked_point: Ptr,
    clicked_normal: Ptr,
    basis: Ptr,
    p: Ptr,
    around: Ptr,
    object: Ptr,
    box_value: Ptr,
) -> bool {
    unsafe {
        let obj_transform: Ptr = ffi::object_get_transform(object);
        let obj_rot: Ptr = ffi::object_get_rotation(object);
        let i: i32 = {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            ffi::box_get_hit_face_index(
                box_value,
                tmp_2.create(|dst| {
                    ffi::star_2(
                        dst,
                        tmp.create(|dst| {
                            ffi::invert_2(dst, obj_rot);
                        }),
                        clicked_normal,
                    );
                }),
                tmp_4.create(|dst| {
                    ffi::mat4_star(
                        tmp_3.create(|dst| {
                            ffi::invert(dst, obj_transform);
                        }),
                        clicked_point,
                    )
                    .store(dst);
                }),
            )
        };
        if i == 1i32.wrapping_neg() {
            return false;
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_6.create(|dst| {
                ffi::star_2(
                    dst,
                    obj_rot,
                    tmp_5.create(|dst| {
                        ffi::box_get_plane_tangent(i).store(dst);
                    }),
                );
            }))
            .store(basis.add(BASIS_UP));
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_8.create(|dst| {
                ffi::star_2(
                    dst,
                    obj_rot,
                    tmp_7.create(|dst| {
                        ffi::box_get_plane_normal(i).store(dst);
                    }),
                );
            }))
            .store(basis.add(BASIS_FACING));
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_10.create(|dst| {
                ffi::star_2(
                    dst,
                    obj_rot,
                    tmp_9.create(|dst| {
                        ffi::box_get_plane_bitangent(i).store(dst);
                    }),
                );
            }))
            .store(basis.add(BASIS_RIGHT));
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_11.create(|dst| {
                ffi::box_get_plane_normal(i).store(dst);
            }))
            .store(around);
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_13.create(|dst| {
                ffi::mat4_star(
                    obj_transform,
                    tmp_12.create(|dst| {
                        ffi::box_get_plane_point(box_value, i).store(dst);
                    }),
                )
                .store(dst);
            }))
            .store(p);
        }
        true
    }
}

// GetTranslation
pub(crate) unsafe fn get_translation(
    mouseray: Ptr,
    snapping_enabled: bool,
    _cam_moved: Ptr,
    control_editor_info: Ptr,
    tool: Ptr,
    object: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        static mut translation_snap_incr: f32 = 0.5f32;
        let new_point_storage = std::pin::pin!(Storage::<12>::new(None));
        let new_point = new_point_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let old_point_storage = std::pin::pin!(Storage::<12>::new(None));
        let old_point = old_point_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            match *tool.add(TOOL_MODE).cast::<u32>() as i32 {
                key if key == (TRANSLATE_FACE_NORMAL as i32) => {
                    {
                        let tmp = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                        ffi::ray_line_closest_point(
                            crate::view::Components::<3>::load(tmp.create(|dst| {
                                copy_bytes(mouseray.add(LINE_SEGMENT_START), dst, 12);
                            })),
                            crate::view::Components::<3>::load(tmp_3.create(|dst| {
                                ffi::normalize(
                                    dst,
                                    tmp_2.create(|dst| {
                                        view::Components::<3>::load(mouseray.add(LINE_SEGMENT_END))
                                            .sub(view::Components::<3>::load(
                                                mouseray.add(LINE_SEGMENT_START),
                                            ))
                                            .store(dst);
                                    }),
                                );
                            })),
                            crate::view::Components::<3>::load(tmp_4.create(|dst| {
                                copy_bytes(
                                    control_editor_info.add(CONTROL_EDITOR_INFO_CLICKED_POINT),
                                    dst,
                                    12,
                                );
                            })),
                            crate::view::Components::<3>::load(tmp_5.create(|dst| {
                                copy_bytes(
                                    control_editor_info
                                        .add(CONTROL_EDITOR_INFO_BASIS)
                                        .add(BASIS_FACING),
                                    dst,
                                    12,
                                );
                            })),
                            new_point,
                        );
                    }
                    {
                        let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                        ffi::ray_line_closest_point(
                            crate::view::Components::<3>::load(tmp_6.create(|dst| {
                                copy_bytes(
                                    control_editor_info
                                        .add(CONTROL_EDITOR_INFO_START_MOUSERAY)
                                        .add(LINE_SEGMENT_START),
                                    dst,
                                    12,
                                );
                            })),
                            crate::view::Components::<3>::load(tmp_8.create(|dst| {
                                ffi::normalize(
                                    dst,
                                    tmp_7.create(|dst| {
                                        view::Components::<3>::load(
                                            control_editor_info
                                                .add(CONTROL_EDITOR_INFO_START_MOUSERAY)
                                                .add(LINE_SEGMENT_END),
                                        )
                                        .sub(view::Components::<3>::load(
                                            control_editor_info
                                                .add(CONTROL_EDITOR_INFO_START_MOUSERAY)
                                                .add(LINE_SEGMENT_START),
                                        ))
                                        .store(dst);
                                    }),
                                );
                            })),
                            crate::view::Components::<3>::load(tmp_9.create(|dst| {
                                copy_bytes(
                                    control_editor_info.add(CONTROL_EDITOR_INFO_CLICKED_POINT),
                                    dst,
                                    12,
                                );
                            })),
                            crate::view::Components::<3>::load(tmp_10.create(|dst| {
                                copy_bytes(
                                    control_editor_info
                                        .add(CONTROL_EDITOR_INFO_BASIS)
                                        .add(BASIS_FACING),
                                    dst,
                                    12,
                                );
                            })),
                            old_point,
                        );
                    }
                }
                key if key == (TRANSLATE_FACE_PLANE as i32)
                    || key == (TRANSLATE_CAMERA_PLANE as i32) =>
                {
                    let dir_storage = std::pin::pin!(Storage::<12>::new(None));
                    let dir = {
                        let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                        dir_storage.create(|dst| {
                            ffi::normalize(
                                dst,
                                tmp_11.create(|dst| {
                                    view::Components::<3>::load(mouseray.add(LINE_SEGMENT_END))
                                        .sub(view::Components::<3>::load(
                                            mouseray.add(LINE_SEGMENT_START),
                                        ))
                                        .store(dst);
                                }),
                            );
                        })
                    };
                    let mut to_dist: f32 = ffi::ray_plane_intersection(
                        mouseray.add(LINE_SEGMENT_START),
                        dir,
                        control_editor_info.add(CONTROL_EDITOR_INFO_CLICKED_POINT),
                        control_editor_info
                            .add(CONTROL_EDITOR_INFO_BASIS)
                            .add(BASIS_FACING),
                    );
                    if to_dist > 0.0f32 {
                        {
                            let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_12.create(|dst| {
                                view::Components::<3>::load(dir)
                                    .mul(view::Components::<3>::splat(to_dist))
                                    .store(dst);
                            }))
                            .store(new_point);
                        }
                        {
                            let target = new_point;
                            view::Components::<3>::load(target)
                                .add(view::Components::<3>::load(
                                    mouseray.add(LINE_SEGMENT_START),
                                ))
                                .store(target)
                        };
                    } else {
                        return view::Components::<3>::splat(0.0f32);
                    }
                    {
                        let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_14.create(|dst| {
                            ffi::normalize(
                                dst,
                                tmp_13.create(|dst| {
                                    view::Components::<3>::load(
                                        control_editor_info
                                            .add(CONTROL_EDITOR_INFO_START_MOUSERAY)
                                            .add(LINE_SEGMENT_END),
                                    )
                                    .sub(view::Components::<3>::load(
                                        control_editor_info
                                            .add(CONTROL_EDITOR_INFO_START_MOUSERAY)
                                            .add(LINE_SEGMENT_START),
                                    ))
                                    .store(dst);
                                }),
                            );
                        }))
                        .store(dir);
                    }
                    to_dist = ffi::ray_plane_intersection(
                        control_editor_info
                            .add(CONTROL_EDITOR_INFO_START_MOUSERAY)
                            .add(LINE_SEGMENT_START),
                        dir,
                        control_editor_info.add(CONTROL_EDITOR_INFO_CLICKED_POINT),
                        control_editor_info
                            .add(CONTROL_EDITOR_INFO_BASIS)
                            .add(BASIS_FACING),
                    );
                    if to_dist > 0.0f32 {
                        {
                            let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_15.create(|dst| {
                                view::Components::<3>::load(dir)
                                    .mul(view::Components::<3>::splat(to_dist))
                                    .store(dst);
                            }))
                            .store(old_point);
                        }
                        {
                            let target = old_point;
                            view::Components::<3>::load(target)
                                .add(view::Components::<3>::load(
                                    control_editor_info
                                        .add(CONTROL_EDITOR_INFO_START_MOUSERAY)
                                        .add(LINE_SEGMENT_START),
                                ))
                                .store(target)
                        };
                    } else {
                        return view::Components::<3>::splat(0.0f32);
                    }
                }
                _ => {
                    crate::logging::Line::new(WARNING, b"__", b"map_editor.cpp", 3169)
                        .bytes(b"Unhandled tool_->mode value: ")
                        .c_string(get_tool_mode_string(*tool.add(TOOL_MODE).cast::<u32>()))
                        .newline();
                }
            }
        }
        let delta_translation_storage = std::pin::pin!(Storage::<12>::new(None));
        let delta_translation = delta_translation_storage.create(|dst| {
            view::Components::<3>::load(new_point)
                .sub(view::Components::<3>::load(old_point))
                .store(dst);
        });
        if snapping_enabled {
            let obj_rotate: Ptr = ffi::object_get_rotation(object);
            {
                let tmp_17 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_18 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_18.create(|dst| {
                    ffi::star_2(
                        dst,
                        tmp_17.create(|dst| {
                            ffi::invert_2(dst, ffi::object_get_rotation(object));
                        }),
                        delta_translation,
                    );
                }))
                .store(delta_translation);
            }
            {
                let mut i: i32 = 0i32;
                while i < 3i32 {
                    {
                        *(delta_translation.wrapping_offset((i as isize).wrapping_mul(4)))
                            .cast::<f32>() = f32::floor(
                            (*(delta_translation.wrapping_offset((i as isize).wrapping_mul(4)))
                                .cast::<f32>()
                                / translation_snap_incr)
                                + 0.5f32,
                        ) * translation_snap_incr;
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            {
                let tmp_19 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_19.create(|dst| {
                    ffi::star_2(dst, obj_rotate, delta_translation);
                }))
                .store(delta_translation);
            }
        }
        crate::view::Components::<3>::load(delta_translation)
    }
}

// GetScale
#[expect(
    clippy::too_many_arguments,
    reason = "Shared editor tool and snapping inputs follow the original GetScale signature"
)]
pub(crate) unsafe fn get_scale(
    mouseray: Ptr,
    trans: Ptr,
    snapping_enabled: bool,
    cam_moved: Ptr,
    control_editor_info: Ptr,
    tool: Ptr,
    object: Ptr,
    box_value: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        static mut scale_snap_incr: f32 = 1.5f32;
        if !trans.is_null() {
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp.create(|dst| {
                    (view::Components::<3>::splat(0.0f32)).store(dst);
                }))
                .store(trans);
            }
        }
        let new_clicked_point_storage = std::pin::pin!(Storage::<12>::new(None));
        let new_clicked_point = new_clicked_point_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let old_clicked_point_storage = std::pin::pin!(Storage::<12>::new(None));
        let old_clicked_point = old_clicked_point_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let original_click_dir_storage = std::pin::pin!(Storage::<12>::new(None));
        let original_click_dir = {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            original_click_dir_storage.create(|dst| {
                ffi::normalize(
                    dst,
                    tmp_2.create(|dst| {
                        view::Components::<3>::load(
                            control_editor_info
                                .add(CONTROL_EDITOR_INFO_START_MOUSERAY)
                                .add(LINE_SEGMENT_END),
                        )
                        .sub(view::Components::<3>::load(
                            control_editor_info
                                .add(CONTROL_EDITOR_INFO_START_MOUSERAY)
                                .add(LINE_SEGMENT_START),
                        ))
                        .store(dst);
                    }),
                );
            })
        };
        if (*tool.add(TOOL_MODE).cast::<u32>() as i32) == (SCALE_NORMAL as i32) {
            let mouseray_dir_storage = std::pin::pin!(Storage::<12>::new(None));
            let mouseray_dir = {
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                mouseray_dir_storage.create(|dst| {
                    ffi::normalize(
                        dst,
                        tmp_3.create(|dst| {
                            view::Components::<3>::load(mouseray.add(LINE_SEGMENT_END))
                                .sub(view::Components::<3>::load(
                                    mouseray.add(LINE_SEGMENT_START),
                                ))
                                .store(dst);
                        }),
                    );
                })
            };
            {
                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                ffi::ray_line_closest_point(
                    crate::view::Components::<3>::load(tmp_4.create(|dst| {
                        copy_bytes(mouseray.add(LINE_SEGMENT_START), dst, 12);
                    })),
                    crate::view::Components::<3>::load(tmp_5.create(|dst| {
                        copy_bytes(mouseray_dir, dst, 12);
                    })),
                    crate::view::Components::<3>::load(tmp_6.create(|dst| {
                        copy_bytes(tool.add(TOOL_CENTER), dst, 12);
                    })),
                    crate::view::Components::<3>::load(tmp_7.create(|dst| {
                        ffi::sub(
                            dst,
                            control_editor_info
                                .add(CONTROL_EDITOR_INFO_BASIS)
                                .add(BASIS_FACING),
                        );
                    })),
                    new_clicked_point,
                );
            }
            {
                let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                ffi::ray_line_closest_point(
                    crate::view::Components::<3>::load(tmp_8.create(|dst| {
                        copy_bytes(
                            control_editor_info.add(CONTROL_EDITOR_INFO_START_CAM_POS),
                            dst,
                            12,
                        );
                    })),
                    crate::view::Components::<3>::load(tmp_9.create(|dst| {
                        copy_bytes(original_click_dir, dst, 12);
                    })),
                    crate::view::Components::<3>::load(tmp_10.create(|dst| {
                        copy_bytes(tool.add(TOOL_CENTER), dst, 12);
                    })),
                    crate::view::Components::<3>::load(tmp_11.create(|dst| {
                        ffi::sub(
                            dst,
                            control_editor_info
                                .add(CONTROL_EDITOR_INFO_BASIS)
                                .add(BASIS_FACING),
                        );
                    })),
                    old_clicked_point,
                );
            }
        } else {
            if (*tool.add(TOOL_MODE).cast::<u32>() as i32) == (SCALE_PLANE as i32) {
                let mouseray_dir_2_storage = std::pin::pin!(Storage::<12>::new(None));
                let mouseray_dir_2 = {
                    let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                    mouseray_dir_2_storage.create(|dst| {
                        ffi::normalize(
                            dst,
                            tmp_12.create(|dst| {
                                view::Components::<3>::load(mouseray.add(LINE_SEGMENT_END))
                                    .sub(view::Components::<3>::load(
                                        mouseray.add(LINE_SEGMENT_START),
                                    ))
                                    .store(dst);
                            }),
                        );
                    })
                };
                let mut to_dist: f32 = {
                    let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
                    ffi::ray_plane_intersection(
                        mouseray.add(LINE_SEGMENT_START),
                        mouseray_dir_2,
                        tool.add(TOOL_CENTER),
                        tmp_13.create(|dst| {
                            ffi::sub(
                                dst,
                                control_editor_info
                                    .add(CONTROL_EDITOR_INFO_BASIS)
                                    .add(BASIS_FACING),
                            );
                        }),
                    )
                };
                if to_dist > 0.0f32 {
                    {
                        let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_15.create(|dst| {
                            view::Components::<3>::load(mouseray.add(LINE_SEGMENT_START))
                                .add(view::Components::<3>::load(tmp_14.create(|dst| {
                                    view::Components::<3>::load(mouseray_dir_2)
                                        .mul(view::Components::<3>::splat(to_dist))
                                        .store(dst);
                                })))
                                .store(dst);
                        }))
                        .store(new_clicked_point);
                    }
                } else {
                    if !false {
                        {
                            crate::logging::Line::new(FATAL, b"__", b"map_editor.cpp", 3204)
                                .bytes(b"Failed assert \x22false\x22")
                                .newline();
                        }
                    }
                    return view::Components::<3>::splat(1.0f32);
                }
                {
                    let tmp_17 = std::pin::pin!(Storage::<12>::new(None));
                    to_dist = ffi::ray_plane_intersection(
                        control_editor_info.add(CONTROL_EDITOR_INFO_START_CAM_POS),
                        original_click_dir,
                        tool.add(TOOL_CENTER),
                        tmp_17.create(|dst| {
                            ffi::sub(
                                dst,
                                control_editor_info
                                    .add(CONTROL_EDITOR_INFO_BASIS)
                                    .add(BASIS_FACING),
                            );
                        }),
                    );
                }
                if to_dist > 0.0f32 {
                    {
                        let tmp_18 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_19 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_19.create(|dst| {
                            view::Components::<3>::load(
                                control_editor_info.add(CONTROL_EDITOR_INFO_START_CAM_POS),
                            )
                            .add(view::Components::<3>::load(tmp_18.create(|dst| {
                                view::Components::<3>::load(original_click_dir)
                                    .mul(view::Components::<3>::splat(to_dist))
                                    .store(dst);
                            })))
                            .store(dst);
                        }))
                        .store(old_clicked_point);
                    }
                } else {
                    if !false {
                        {
                            crate::logging::Line::new(FATAL, b"__", b"map_editor.cpp", 3211)
                                .bytes(b"Failed assert \x22false\x22")
                                .newline();
                        }
                    }
                    return view::Components::<3>::splat(1.0f32);
                }
            }
        }
        let initial_rel_point_storage = std::pin::pin!(Storage::<12>::new(None));
        let initial_rel_point = initial_rel_point_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let scale_storage = std::pin::pin!(Storage::<12>::new(None));
        let scale = scale_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        if (*tool.add(TOOL_MODE).cast::<u32>() as i32) == (SCALE_WHOLE as i32) {
            let cam: Ptr = ffi::active_cameras_get();
            let cam_facing_storage = std::pin::pin!(Storage::<12>::new(None));
            let cam_facing = cam_facing_storage.create(|dst| {
                copy_bytes(ffi::camera_get_facing(cam), dst, 12);
            });
            let center_storage = std::pin::pin!(Storage::<12>::new(None));
            let center = center_storage.create(|dst| {
                copy_bytes(tool.add(TOOL_CENTER), dst, 12);
            });
            let mouseray_dir_3_storage = std::pin::pin!(Storage::<12>::new(None));
            let mouseray_dir_3 = {
                let tmp_21 = std::pin::pin!(Storage::<12>::new(None));
                mouseray_dir_3_storage.create(|dst| {
                    ffi::normalize(
                        dst,
                        tmp_21.create(|dst| {
                            view::Components::<3>::load(mouseray.add(LINE_SEGMENT_END))
                                .sub(view::Components::<3>::load(
                                    mouseray.add(LINE_SEGMENT_START),
                                ))
                                .store(dst);
                        }),
                    );
                })
            };
            let t: f32 = ffi::ray_plane_intersection(
                mouseray.add(LINE_SEGMENT_START),
                mouseray_dir_3,
                center,
                cam_facing,
            );
            let curr_mouse_on_plane_storage = std::pin::pin!(Storage::<12>::new(None));
            let curr_mouse_on_plane = {
                let tmp_22 = std::pin::pin!(Storage::<12>::new(None));
                curr_mouse_on_plane_storage.create(|dst| {
                    view::Components::<3>::load(mouseray.add(LINE_SEGMENT_START))
                        .add(view::Components::<3>::load(tmp_22.create(|dst| {
                            ffi::star(dst, mouseray_dir_3, t);
                        })))
                        .store(dst);
                })
            };
            let t3: f32 = ffi::ray_plane_intersection(
                control_editor_info.add(CONTROL_EDITOR_INFO_START_CAM_POS),
                original_click_dir,
                center,
                cam_facing,
            );
            let orig_mouse_on_plane_storage = std::pin::pin!(Storage::<12>::new(None));
            let orig_mouse_on_plane = {
                let tmp_23 = std::pin::pin!(Storage::<12>::new(None));
                orig_mouse_on_plane_storage.create(|dst| {
                    view::Components::<3>::load(
                        control_editor_info.add(CONTROL_EDITOR_INFO_START_CAM_POS),
                    )
                    .add(view::Components::<3>::load(tmp_23.create(|dst| {
                        ffi::star(dst, original_click_dir, t3);
                    })))
                    .store(dst);
                })
            };
            let length_real_old: f32 = {
                let tmp_24 = std::pin::pin!(Storage::<12>::new(None));
                ffi::length(tmp_24.create(|dst| {
                    view::Components::<3>::load(orig_mouse_on_plane)
                        .sub(view::Components::<3>::load(center))
                        .store(dst);
                }))
            };
            let length_new: f32 = {
                let tmp_25 = std::pin::pin!(Storage::<12>::new(None));
                ffi::length(tmp_25.create(|dst| {
                    view::Components::<3>::load(curr_mouse_on_plane)
                        .sub(view::Components::<3>::load(center))
                        .store(dst);
                }))
            };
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
            ffi::mat4_set_uniform_scale(old_scale, length_real_old);
            let new_scale_storage = std::pin::pin!(Storage::<64>::new(None));
            let new_scale = new_scale_storage.create(|dst| {
                ffi::init_mat4(dst);
            });
            ffi::mat4_set_uniform_scale(new_scale, length_new);
            let circle_transform_storage = std::pin::pin!(Storage::<64>::new(None));
            let circle_transform = circle_transform_storage.create(|dst| {
                ffi::init_mat4(dst);
            });
            ffi::mat4_set_column(circle_transform, 0i32, cam_right);
            ffi::mat4_set_column(circle_transform, 1i32, cam_up);
            ffi::mat4_set_column(circle_transform, 2i32, cam_facing);
            {
                let tmp_26 = std::pin::pin!(Storage::<12>::new(None));
                ffi::mat4_set_translation_part(
                    circle_transform,
                    tmp_26.create(|dst| {
                        view::Components::<3>::load(center)
                            .add(view::Components::<3>::load(cam_moved))
                            .store(dst);
                    }),
                );
            }
            {
                let tmp_27 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_28 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_29 = std::pin::pin!(Storage::<4>::new(None));
                ffi::debug_draw_add_circle_2(
                    ffi::debug_draw_instance(),
                    tmp_27.create(|dst| {
                        ffi::mat4_star_2(dst, circle_transform, old_scale);
                    }),
                    tmp_28.create(|dst| {
                        (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 0.5f32])).store(dst);
                    }),
                    DELETE_ON_UPDATE,
                    tmp_29.put(DD_XRAY),
                );
            }
            {
                let tmp_30 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_31 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_32 = std::pin::pin!(Storage::<4>::new(None));
                ffi::debug_draw_add_circle_2(
                    ffi::debug_draw_instance(),
                    tmp_30.create(|dst| {
                        ffi::mat4_star_2(dst, circle_transform, new_scale);
                    }),
                    tmp_31.create(|dst| {
                        (view::Components::<4>([1.0f32, 1.0f32, 1.0f32, 0.5f32])).store(dst);
                    }),
                    DELETE_ON_UPDATE,
                    tmp_32.put(DD_XRAY),
                );
            }
            if (length_real_old > (0i32 as f32)) && (length_new > (0i32 as f32)) {
                view::Components::<3>::splat(length_new / length_real_old).store(scale);
            }
        } else {
            {
                let tmp_33 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_34 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_35 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_36 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_36.create(|dst| {
                    ffi::star_2(
                        dst,
                        ffi::object_get_rotation(object),
                        tmp_35.create(|dst| {
                            view::Components::<3>::load(tmp_33.create(|dst| {
                                view::Components::<3>::load(
                                    object
                                        .add(OBJECT_START_TRANSFORM)
                                        .add(SEPARATED_TRANSFORM_SCALE),
                                )
                                .mul(view::Components::<3>::splat(-1.0f32))
                                .store(dst);
                            }))
                            .mul(view::Components::<3>::load(tmp_34.create(|dst| {
                                ffi::box_get_point(
                                    box_value,
                                    *tool.add(TOOL_CONTROL_VERTEX).cast::<i32>(),
                                )
                                .store(dst);
                            })))
                            .store(dst);
                        }),
                    );
                }))
                .store(initial_rel_point);
            }
            {
                let target = initial_rel_point;
                view::Components::<3>::load(target)
                    .add(view::Components::<3>::load(
                        object
                            .add(OBJECT_START_TRANSFORM)
                            .add(SEPARATED_TRANSFORM_TRANSLATION),
                    ))
                    .store(target)
            };
            let new_clicked_point_local_storage = std::pin::pin!(Storage::<12>::new(None));
            let new_clicked_point_local = {
                let tmp_37 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_38 = std::pin::pin!(Storage::<12>::new(None));
                new_clicked_point_local_storage.create(|dst| {
                    ffi::star_2(
                        dst,
                        tmp_37.create(|dst| {
                            ffi::invert_2(dst, ffi::object_get_rotation(object));
                        }),
                        tmp_38.create(|dst| {
                            view::Components::<3>::load(new_clicked_point)
                                .sub(view::Components::<3>::load(initial_rel_point))
                                .store(dst);
                        }),
                    );
                })
            };
            let old_clicked_point_local_storage = std::pin::pin!(Storage::<12>::new(None));
            let old_clicked_point_local = {
                let tmp_39 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_40 = std::pin::pin!(Storage::<12>::new(None));
                old_clicked_point_local_storage.create(|dst| {
                    ffi::star_2(
                        dst,
                        tmp_39.create(|dst| {
                            ffi::invert_2(dst, ffi::object_get_rotation(object));
                        }),
                        tmp_40.create(|dst| {
                            view::Components::<3>::load(old_clicked_point)
                                .sub(view::Components::<3>::load(initial_rel_point))
                                .store(dst);
                        }),
                    );
                })
            };
            {
                let mut i: i32 = 0i32;
                while i < 3i32 {
                    {
                        if *(old_clicked_point_local.wrapping_offset((i as isize).wrapping_mul(4)))
                            .cast::<f32>()
                            == 0.0f32
                        {
                            if !false {
                                {
                                    crate::logging::Line::new(
                                        FATAL,
                                        b"__",
                                        b"map_editor.cpp",
                                        3256,
                                    )
                                    .bytes(b"Failed assert \x22false\x22")
                                    .newline();
                                }
                            }
                            return view::Components::<3>::splat(1.0f32);
                        }
                        *(scale.wrapping_offset((i as isize).wrapping_mul(4))).cast::<f32>() =
                            *(new_clicked_point_local
                                .wrapping_offset((i as isize).wrapping_mul(4)))
                            .cast::<f32>()
                                / *(old_clicked_point_local
                                    .wrapping_offset((i as isize).wrapping_mul(4)))
                                .cast::<f32>();
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
        if snapping_enabled {
            let log_scale_snap_incr: f32 = ffi::logf(scale_snap_incr);
            {
                let mut i_2: i32 = 0i32;
                while i_2 < 3i32 {
                    {
                        let neg: bool = *(scale.wrapping_offset((i_2 as isize).wrapping_mul(4)))
                            .cast::<f32>()
                            < 0.0f32;
                        *(scale.wrapping_offset((i_2 as isize).wrapping_mul(4))).cast::<f32>() =
                            f32::floor(
                                (ffi::logf(f32::abs(
                                    *(scale.wrapping_offset((i_2 as isize).wrapping_mul(4)))
                                        .cast::<f32>(),
                                )) / log_scale_snap_incr)
                                    + 0.5f32,
                            );
                        *(scale.wrapping_offset((i_2 as isize).wrapping_mul(4))).cast::<f32>() =
                            ffi::std_pow(
                                scale_snap_incr,
                                *(scale.wrapping_offset((i_2 as isize).wrapping_mul(4)))
                                    .cast::<f32>(),
                            );
                        if neg {
                            {
                                let place = scale.wrapping_offset((i_2 as isize).wrapping_mul(4));
                                *place.cast::<f32>() = *place.cast::<f32>() * -1.0f32;
                            };
                        }
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
        }
        if !trans.is_null() && ((*tool.add(TOOL_MODE).cast::<u32>() as i32) != (SCALE_WHOLE as i32))
        {
            let new_initial_rel_point_storage = std::pin::pin!(Storage::<12>::new(None));
            let new_initial_rel_point = {
                let tmp_42 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_43 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_44 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_45 = std::pin::pin!(Storage::<12>::new(None));
                new_initial_rel_point_storage.create(|dst| {
                    ffi::star_2(
                        dst,
                        ffi::object_get_rotation(object),
                        tmp_45.create(|dst| {
                            view::Components::<3>::load(tmp_43.create(|dst| {
                                view::Components::<3>::load(tmp_42.create(|dst| {
                                    view::Components::<3>::load(
                                        object
                                            .add(OBJECT_START_TRANSFORM)
                                            .add(SEPARATED_TRANSFORM_SCALE),
                                    )
                                    .mul(view::Components::<3>::load(scale))
                                    .store(dst);
                                }))
                                .mul(view::Components::<3>::splat(-1.0f32))
                                .store(dst);
                            }))
                            .mul(view::Components::<3>::load(tmp_44.create(|dst| {
                                ffi::box_get_point(
                                    box_value,
                                    *tool.add(TOOL_CONTROL_VERTEX).cast::<i32>(),
                                )
                                .store(dst);
                            })))
                            .store(dst);
                        }),
                    );
                })
            };
            {
                let target = new_initial_rel_point;
                view::Components::<3>::load(target)
                    .add(view::Components::<3>::load(
                        object
                            .add(OBJECT_START_TRANSFORM)
                            .add(SEPARATED_TRANSFORM_TRANSLATION),
                    ))
                    .store(target)
            };
            {
                let tmp_46 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_46.create(|dst| {
                    view::Components::<3>::load(initial_rel_point)
                        .sub(view::Components::<3>::load(new_initial_rel_point))
                        .store(dst);
                }))
                .store(trans);
            }
        }
        crate::view::Components::<3>::load(scale)
    }
}

// GetRotation
pub(crate) unsafe extern "C" fn get_rotation(
    output: Ptr,
    mouseray: Ptr,
    snapping_enabled: bool,
    cam_moved: Ptr,
    control_editor_info: Ptr,
    tool: Ptr,
    object: Ptr,
    box_value: Ptr,
    cursor: Ptr,
) -> Ptr {
    unsafe {
        static ONCE_ANGLE_SNAP_INCR: OnceValue<4> = OnceValue::new(None);
        let angle_snap_incr = ONCE_ANGLE_SNAP_INCR.get(|dst| {
            *dst.cast::<f32>() = 30_f32;
        });
        let around_storage = std::pin::pin!(Storage::<12>::new(None));
        let around = around_storage.create(|dst| {
            copy_bytes(tool.add(TOOL_AROUND), dst, 12);
        });
        let mut angle: f32 = 0.0f32;
        let dir_storage = std::pin::pin!(Storage::<12>::new(None));
        let dir = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            dir_storage.create(|dst| {
                ffi::normalize(
                    dst,
                    tmp.create(|dst| {
                        view::Components::<3>::load(mouseray.add(LINE_SEGMENT_END))
                            .sub(view::Components::<3>::load(
                                mouseray.add(LINE_SEGMENT_START),
                            ))
                            .store(dst);
                    }),
                );
            })
        };
        let a_storage = std::pin::pin!(Storage::<12>::new(None));
        let a = a_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let b_storage = std::pin::pin!(Storage::<12>::new(None));
        let b = b_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let p_storage = std::pin::pin!(Storage::<12>::new(None));
        let p = p_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let n_storage = std::pin::pin!(Storage::<12>::new(None));
        let n = n_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let new_point_storage = std::pin::pin!(Storage::<12>::new(None));
        let new_point = new_point_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let rotation_storage = std::pin::pin!(Storage::<16>::new(None));
        let rotation = rotation_storage.create(|dst| {
            ffi::init_quaternion_2(dst);
        });
        if (*tool.add(TOOL_MODE).cast::<u32>() as i32) == (ROTATE_SPHERE as i32) {
            let mouse_pos: Ptr = (ffi::input_get_mouse(ffi::input_instance())).add(MOUSE_POS);
            let cam: Ptr = ffi::active_cameras_get();
            let mut sensitivity: f32 = 0.1_f32;
            let temp_radius_storage = std::pin::pin!(Storage::<12>::new(None));
            let temp_radius = temp_radius_storage.create(|dst| {
                ffi::star(dst, box_value.add(BOX_DIMS), 0.5f32);
            });
            {
                let target = temp_radius;
                view::Components::<3>::load(target)
                    .mul(view::Components::<3>::load(ffi::object_get_scale(object)))
                    .store(target)
            };
            {
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                sensitivity = sensitivity
                    * (ffi::distance(
                        tool.add(TOOL_CENTER),
                        tmp_2.create(|dst| {
                            ffi::camera_get_pos(cam).store(dst);
                        }),
                    ) / ffi::length(temp_radius));
            }
            angle = (*mouse_pos.cast::<i32>())
                .wrapping_sub(*tool.add(TOOL_OLD_MOUSEX).cast::<i32>()) as f32;
            angle = angle * sensitivity;
            *tool.add(TOOL_OLD_MOUSEX).cast::<i32>() = *mouse_pos.cast::<i32>();
            let x_rot_storage = std::pin::pin!(Storage::<16>::new(None));
            let x_rot = x_rot_storage.create(|dst| {
                ({
                    let v = view::Components::<3>::load(ffi::camera_get_up_vector(cam)).0;
                    view::Components::<4>([
                        v[0],
                        v[1],
                        v[2],
                        ((angle / 180.0f32) * std::f32::consts::PI),
                    ])
                })
                .store(dst);
            });
            let mat_storage = std::pin::pin!(Storage::<64>::new(None));
            let _mat = mat_storage.create(|dst| {
                ffi::init_mat4(dst);
            });
            let x_rot_quat_storage = std::pin::pin!(Storage::<16>::new(None));
            let x_rot_quat = {
                let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                x_rot_quat_storage.create(|dst| {
                    ffi::init_quaternion(
                        dst,
                        tmp_3.create(|dst| {
                            copy_bytes(x_rot, dst, 16);
                        }),
                    );
                })
            };
            angle = (*mouse_pos.wrapping_add(4).cast::<i32>())
                .wrapping_sub(*tool.add(TOOL_OLD_MOUSEY).cast::<i32>()) as f32;
            angle = angle * sensitivity;
            angle = angle * -1.0f32;
            *tool.add(TOOL_OLD_MOUSEY).cast::<i32>() = *mouse_pos.wrapping_add(4).cast::<i32>();
            let y_rot_storage = std::pin::pin!(Storage::<16>::new(None));
            let y_rot = {
                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                y_rot_storage.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(tmp_4.create(|dst| {
                            view::Components::<3>::load(ffi::camera_get_up_vector(cam))
                                .cross(view::Components::<3>::load(ffi::camera_get_facing(cam)))
                                .store(dst);
                        }))
                        .0;
                        view::Components::<4>([
                            v[0],
                            v[1],
                            v[2],
                            ((angle / 180.0f32) * std::f32::consts::PI),
                        ])
                    })
                    .store(dst);
                })
            };
            let y_rot_quat_storage = std::pin::pin!(Storage::<16>::new(None));
            let y_rot_quat = {
                let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                y_rot_quat_storage.create(|dst| {
                    ffi::init_quaternion(
                        dst,
                        tmp_5.create(|dst| {
                            copy_bytes(y_rot, dst, 16);
                        }),
                    );
                })
            };
            {
                let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                ffi::quaternion_assign(
                    tool.add(TOOL_TRACKBALL_ACCUMULATE),
                    tmp_7.create(|dst| {
                        ffi::star_3(
                            dst,
                            tmp_6.create(|dst| {
                                ffi::star_3(dst, x_rot_quat, y_rot_quat);
                            }),
                            tool.add(TOOL_TRACKBALL_ACCUMULATE),
                        );
                    }),
                );
            }
            ffi::quaternion_assign(rotation, tool.add(TOOL_TRACKBALL_ACCUMULATE));
        }
        if (*tool.add(TOOL_MODE).cast::<u32>() as i32) == (ROTATE_CIRCLE as i32) {
            {
                let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_8.create(|dst| {
                    ffi::sub(
                        dst,
                        control_editor_info
                            .add(CONTROL_EDITOR_INFO_BASIS)
                            .add(BASIS_FACING),
                    );
                }))
                .store(n);
            }
            view::Components::<3>::load(tool.add(TOOL_CENTER)).store(p);
            let mut to_dist: f32 =
                ffi::ray_plane_intersection(mouseray.add(LINE_SEGMENT_START), dir, p, n);
            if to_dist < (0i32 as f32) {
                ffi::init_quaternion_2(output);
                return output;
            }
            {
                let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_10.create(|dst| {
                    view::Components::<3>::load(mouseray.add(LINE_SEGMENT_START))
                        .add(view::Components::<3>::load(tmp_9.create(|dst| {
                            view::Components::<3>::load(dir)
                                .mul(view::Components::<3>::splat(to_dist))
                                .store(dst);
                        })))
                        .store(dst);
                }))
                .store(new_point);
            }
            {
                let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                to_dist = ffi::ray_plane_intersection(
                    control_editor_info
                        .add(CONTROL_EDITOR_INFO_START_MOUSERAY)
                        .add(LINE_SEGMENT_START),
                    tmp_12.create(|dst| {
                        ffi::normalize(
                            dst,
                            tmp_11.create(|dst| {
                                view::Components::<3>::load(
                                    control_editor_info
                                        .add(CONTROL_EDITOR_INFO_START_MOUSERAY)
                                        .add(LINE_SEGMENT_END),
                                )
                                .sub(view::Components::<3>::load(
                                    control_editor_info
                                        .add(CONTROL_EDITOR_INFO_START_MOUSERAY)
                                        .add(LINE_SEGMENT_START),
                                ))
                                .store(dst);
                            }),
                        );
                    }),
                    p,
                    n,
                );
            }
            if to_dist < (0i32 as f32) {
                ffi::init_quaternion_2(output);
                return output;
            }
            let old_point_storage = std::pin::pin!(Storage::<12>::new(None));
            let old_point = {
                let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
                old_point_storage.create(|dst| {
                    view::Components::<3>::load(
                        control_editor_info
                            .add(CONTROL_EDITOR_INFO_START_MOUSERAY)
                            .add(LINE_SEGMENT_START),
                    )
                    .add(view::Components::<3>::load(tmp_15.create(|dst| {
                        view::Components::<3>::load(tmp_14.create(|dst| {
                            ffi::normalize(
                                dst,
                                tmp_13.create(|dst| {
                                    view::Components::<3>::load(
                                        control_editor_info
                                            .add(CONTROL_EDITOR_INFO_START_MOUSERAY)
                                            .add(LINE_SEGMENT_END),
                                    )
                                    .sub(view::Components::<3>::load(
                                        control_editor_info
                                            .add(CONTROL_EDITOR_INFO_START_MOUSERAY)
                                            .add(LINE_SEGMENT_START),
                                    ))
                                    .store(dst);
                                }),
                            );
                        }))
                        .mul(view::Components::<3>::splat(to_dist))
                        .store(dst);
                    })))
                    .store(dst);
                })
            };
            {
                let tmp_16 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_17 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_17.create(|dst| {
                    ffi::normalize(
                        dst,
                        tmp_16.create(|dst| {
                            view::Components::<3>::load(new_point)
                                .sub(view::Components::<3>::load(p))
                                .store(dst);
                        }),
                    );
                }))
                .store(a);
            }
            {
                let tmp_18 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_19 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_19.create(|dst| {
                    ffi::normalize(
                        dst,
                        tmp_18.create(|dst| {
                            view::Components::<3>::load(old_point)
                                .sub(view::Components::<3>::load(p))
                                .store(dst);
                        }),
                    );
                }))
                .store(b);
            }
            let a_dot_b: f32 = view::Components::<3>::load(a).dot(view::Components::<3>::load(b));
            if ((a_dot_b < (1i32.wrapping_neg() as f32)) || (a_dot_b > 1_f32))
                || (a_dot_b == (0i32 as f32))
            {
                ffi::init_quaternion_2(output);
                return output;
            }
            let a_cross_b_storage = std::pin::pin!(Storage::<12>::new(None));
            let a_cross_b = a_cross_b_storage.create(|dst| {
                view::Components::<3>::load(a)
                    .cross(view::Components::<3>::load(b))
                    .store(dst);
            });
            angle = ffi::atan2f(
                view::Components::<3>::load(n).dot(view::Components::<3>::load(a_cross_b)),
                a_dot_b,
            );
            view::Components::<3>::load(
                control_editor_info
                    .add(CONTROL_EDITOR_INFO_BASIS)
                    .add(BASIS_FACING),
            )
            .store(around);
            if snapping_enabled {
                let angle_snap_incr_rad: f32 =
                    *angle_snap_incr.cast::<f32>() * crate::math::scalar::DEG_TO_RAD;
                angle = f32::floor((angle / angle_snap_incr_rad) + 0.5f32) * angle_snap_incr_rad;
            }
            // handle rotation cursor
            if (*tool.add(TOOL_MODE).cast::<u32>() as i32) == (ROTATE_CIRCLE as i32) {
                ffi::game_cursor_set_cursor(cursor, ROTATE_CIRCLE_CURSOR);
                let screen_p1_storage = std::pin::pin!(Storage::<12>::new(None));
                let screen_p1 = screen_p1_storage.create(|dst| {
                    ffi::camera_project_point(
                        ffi::active_cameras_get(),
                        *(tool
                            .add(TOOL_CENTER)
                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>(),
                        *(tool
                            .add(TOOL_CENTER)
                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>(),
                        *(tool
                            .add(TOOL_CENTER)
                            .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                        .cast::<f32>(),
                    )
                    .store(dst);
                });
                let screen_p2_storage = std::pin::pin!(Storage::<12>::new(None));
                let screen_p2 = screen_p2_storage.create(|dst| {
                    ffi::camera_project_point(
                        ffi::active_cameras_get(),
                        *(new_point.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>(),
                        *(new_point.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>(),
                        *(new_point.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>(),
                    )
                    .store(dst);
                });
                let screen_l_storage = std::pin::pin!(Storage::<12>::new(None));
                let screen_l = screen_l_storage.create(|dst| {
                    view::Components::<3>::load(screen_p2)
                        .sub(view::Components::<3>::load(screen_p1))
                        .store(dst);
                });
                let mut cursor_rotation: f32 = 0.0f32;
                if *(screen_l.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                    == (0i32 as f32)
                {
                    if *(screen_l.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                        < (0i32 as f32)
                    {
                        cursor_rotation = -90.0f32;
                    } else {
                        cursor_rotation = 90.0f32;
                    }
                } else {
                    let slope: f32 = *(screen_l.wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>()
                        / *(screen_l.wrapping_offset((0i32 as isize).wrapping_mul(4)))
                            .cast::<f32>();
                    if *(screen_l.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                        < 0.0f32
                    {
                        cursor_rotation =
                            (ffi::atanf(slope) * crate::math::scalar::RAD_TO_DEG) + 90.0f32;
                    } else {
                        cursor_rotation =
                            (ffi::atanf(slope) * crate::math::scalar::RAD_TO_DEG) - 90.0f32;
                    }
                }
                ffi::game_cursor_set_rotation(cursor, cursor_rotation);
            }
            {
                let tmp_20 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_21 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_22 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_23 = std::pin::pin!(Storage::<4>::new(None));
                ffi::debug_draw_add_line_3(
                    ffi::debug_draw_instance(),
                    tmp_20.create(|dst| {
                        view::Components::<3>::load(p)
                            .add(view::Components::<3>::load(cam_moved))
                            .store(dst);
                    }),
                    tmp_21.create(|dst| {
                        view::Components::<3>::load(mouseray.add(LINE_SEGMENT_END))
                            .add(view::Components::<3>::load(cam_moved))
                            .store(dst);
                    }),
                    tmp_22.create(|dst| {
                        (view::Components::<4>([
                            (0i32 as f32),
                            (0i32 as f32),
                            (0i32 as f32),
                            0.5f32,
                        ]))
                        .store(dst);
                    }),
                    DELETE_ON_UPDATE,
                    tmp_23.put(DD_XRAY),
                );
            }
            {
                let tmp_24 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_25 = std::pin::pin!(Storage::<16>::new(None));
                ffi::quaternion_assign(
                    rotation,
                    tmp_25.create(|dst| {
                        ffi::init_quaternion(
                            dst,
                            tmp_24.create(|dst| {
                                ({
                                    let v = view::Components::<3>::load(around).0;
                                    view::Components::<4>([v[0], v[1], v[2], angle])
                                })
                                .store(dst);
                            }),
                        );
                    }),
                );
            }
        }
        // Handle snaps
        if snapping_enabled {
            if f32::abs(angle) >= *angle_snap_incr.cast::<f32>() {
                angle = (crate::math::scalar::sign(angle) as f32) * *angle_snap_incr.cast::<f32>();
            } else {
                angle = 0i32 as f32;
            }
        }
        ffi::init_quaternion_3(output, rotation);
        output
    }
}

// StartMouseTransformation
pub(crate) unsafe extern "C" fn start_mouse_transformation(
    type_value: u32,
    obj: Ptr,
    control_editor_info: Ptr,
    c: Ptr,
    mouseray: Ptr,
    cursor: Ptr,
) {
    unsafe {
        ffi::line_segment_assign(
            control_editor_info.add(CONTROL_EDITOR_INFO_START_MOUSERAY),
            mouseray,
        );
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::camera_get_pos(ffi::active_cameras_get()).store(dst);
            }))
            .store(control_editor_info.add(CONTROL_EDITOR_INFO_START_CAM_POS));
        }
        view::Components::<3>::load(c.add(COLLISION_HIT_WHERE))
            .store(control_editor_info.add(CONTROL_EDITOR_INFO_CLICKED_POINT));
        // turn off camera controls
        if *ffi::active_cameras_get()
            .add(CAMERA_M_CAMERA_OBJECT)
            .cast::<Ptr>()
            != NULL
        {
            ffi::camera_object_ignore_mouse_input(
                *ffi::active_cameras_get()
                    .add(CAMERA_M_CAMERA_OBJECT)
                    .cast::<Ptr>(),
                true,
            );
        }
        let mode: u32 = ffi::determine_tool_mode(type_value);
        let obj_transform_storage = std::pin::pin!(Storage::<64>::new(None));
        let obj_transform = obj_transform_storage.create(|dst| {
            ffi::init_mat4_2(dst, ffi::object_get_transform(obj));
        });
        let obj_rot_storage = std::pin::pin!(Storage::<16>::new(None));
        let obj_rot = obj_rot_storage.create(|dst| {
            ffi::init_quaternion_3(dst, ffi::object_get_rotation(obj));
        });
        let box_face_index: i32 = {
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            ffi::box_get_hit_face_index(
                obj.add(OBJECT_BOX),
                tmp_3.create(|dst| {
                    ffi::star_2(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::invert_2(dst, obj_rot);
                        }),
                        c.add(COLLISION_HIT_NORMAL),
                    );
                }),
                tmp_5.create(|dst| {
                    ffi::mat4_star(
                        tmp_4.create(|dst| {
                            ffi::invert(dst, obj_transform);
                        }),
                        control_editor_info.add(CONTROL_EDITOR_INFO_CLICKED_POINT),
                    )
                    .store(dst);
                }),
            )
        };
        let which_face_clicked: i32 = box_face_index;
        {
            match mode as i32 {
                key if key == (TRANSLATE_FACE_PLANE as i32) || key == (SCALE_PLANE as i32) => {
                    *control_editor_info
                        .add(CONTROL_EDITOR_INFO_FACE_DISPLAY)
                        .add(FACE_DISPLAY_PLANE)
                        .cast::<bool>() = true;
                    *control_editor_info
                        .add(CONTROL_EDITOR_INFO_FACE_SELECTED)
                        .cast::<i32>() = which_face_clicked;
                }
                key if key == (TRANSLATE_FACE_NORMAL as i32)
                    || key == (SCALE_NORMAL as i32)
                    || key == (ROTATE_CIRCLE as i32) =>
                {
                    *control_editor_info
                        .add(CONTROL_EDITOR_INFO_FACE_DISPLAY)
                        .add(FACE_DISPLAY_FACING)
                        .cast::<bool>() = true;
                    *control_editor_info
                        .add(CONTROL_EDITOR_INFO_FACE_SELECTED)
                        .cast::<i32>() = which_face_clicked;
                }
                _ => {
                    crate::logging::Line::new(WARNING, b"__", b"map_editor.cpp", 3423)
                        .bytes(b"Unhandled mode: ")
                        .c_string(get_tool_mode_string(mode))
                        .newline();
                }
            }
        }
        *control_editor_info
            .add(CONTROL_EDITOR_INFO_TOOL)
            .add(TOOL_MODE)
            .cast::<u32>() = mode;
        {
            match type_value as i32 {
                key if key == (ROTATE as i32) => {
                    if (*control_editor_info
                        .add(CONTROL_EDITOR_INFO_TOOL)
                        .add(TOOL_MODE)
                        .cast::<u32>() as i32)
                        == (ROTATE_CIRCLE as i32)
                    {
                        let rt_center_storage = std::pin::pin!(Storage::<12>::new(None));
                        let rt_center = rt_center_storage.create(|dst| {
                            copy_bytes(
                                control_editor_info
                                    .add(CONTROL_EDITOR_INFO_TOOL)
                                    .add(TOOL_CENTER),
                                dst,
                                12,
                            );
                        });
                        let rt_around_storage = std::pin::pin!(Storage::<12>::new(None));
                        let rt_around = rt_around_storage.create(|dst| {
                            copy_bytes(
                                control_editor_info
                                    .add(CONTROL_EDITOR_INFO_TOOL)
                                    .add(TOOL_AROUND),
                                dst,
                                12,
                            );
                        });
                        {
                            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::get_rotation_basis(
                                tmp_7.create(|dst| {
                                    copy_bytes(
                                        control_editor_info.add(CONTROL_EDITOR_INFO_CLICKED_POINT),
                                        dst,
                                        12,
                                    );
                                }),
                                tmp_8.create(|dst| {
                                    copy_bytes(c.add(COLLISION_HIT_NORMAL), dst, 12);
                                }),
                                control_editor_info.add(CONTROL_EDITOR_INFO_BASIS),
                                rt_center,
                                rt_around,
                                obj,
                                obj.add(OBJECT_BOX),
                            );
                        }
                        view::Components::<3>::load(rt_center).store(
                            control_editor_info
                                .add(CONTROL_EDITOR_INFO_TOOL)
                                .add(TOOL_CENTER),
                        );
                        view::Components::<3>::load(rt_around).store(
                            control_editor_info
                                .add(CONTROL_EDITOR_INFO_TOOL)
                                .add(TOOL_AROUND),
                        );
                    } else {
                        view::Components::<3>::load(ffi::object_get_translation(obj)).store(
                            control_editor_info
                                .add(CONTROL_EDITOR_INFO_TOOL)
                                .add(TOOL_CENTER),
                        );
                    }
                    *control_editor_info
                        .add(CONTROL_EDITOR_INFO_TOOL)
                        .add(TOOL_OLD_MOUSEX)
                        .cast::<i32>() = *((ffi::input_get_mouse(ffi::input_instance()))
                        .add(MOUSE_POS))
                    .cast::<i32>();
                    *control_editor_info
                        .add(CONTROL_EDITOR_INFO_TOOL)
                        .add(TOOL_OLD_MOUSEY)
                        .cast::<i32>() = *(((ffi::input_get_mouse(ffi::input_instance()))
                        .add(MOUSE_POS))
                    .wrapping_add(4))
                    .cast::<i32>();
                    {
                        let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::quaternion_assign(
                            control_editor_info
                                .add(CONTROL_EDITOR_INFO_TOOL)
                                .add(TOOL_TRACKBALL_ACCUMULATE),
                            tmp_9.create(|dst| {
                                ffi::init_quaternion_2(dst);
                            }),
                        );
                    }
                    {
                        let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
                        tmp_11.create(|dst| {
                            get_rotation(
                                dst,
                                mouseray,
                                false,
                                tmp_10.create(|dst| {
                                    (view::Components::<3>::splat(0.0f32)).store(dst);
                                }),
                                control_editor_info,
                                control_editor_info.add(CONTROL_EDITOR_INFO_TOOL),
                                obj,
                                obj.add(OBJECT_BOX),
                                cursor,
                            );
                        });
                    }
                }
                key if key == (TRANSLATE as i32) => {
                    if (*control_editor_info
                        .add(CONTROL_EDITOR_INFO_TOOL)
                        .add(TOOL_MODE)
                        .cast::<u32>() as i32)
                        == (TRANSLATE_CAMERA_PLANE as i32)
                    {
                        ffi::get_cam_basis(control_editor_info.add(CONTROL_EDITOR_INFO_BASIS));
                    } else {
                        if {
                            let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
                            !(ffi::get_translation_basis(
                                tmp_12.create(|dst| {
                                    copy_bytes(
                                        control_editor_info.add(CONTROL_EDITOR_INFO_CLICKED_POINT),
                                        dst,
                                        12,
                                    );
                                }),
                                tmp_13.create(|dst| {
                                    copy_bytes(c.add(COLLISION_HIT_NORMAL), dst, 12);
                                }),
                                control_editor_info.add(CONTROL_EDITOR_INFO_BASIS),
                                obj,
                                obj.add(OBJECT_BOX),
                                *control_editor_info
                                    .add(CONTROL_EDITOR_INFO_TOOL)
                                    .add(TOOL_MODE)
                                    .cast::<u32>(),
                            ))
                        } {
                            ffi::fatal_error(c_text(c"Error"), c_text(c"Bad translation mode."));
                        }
                    }
                    {
                        let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
                        tmp_15.create(|dst| {
                            ffi::get_translation(
                                mouseray,
                                false,
                                tmp_14.create(|dst| {
                                    (view::Components::<3>::splat(0.0f32)).store(dst);
                                }),
                                control_editor_info,
                                control_editor_info.add(CONTROL_EDITOR_INFO_TOOL),
                                obj,
                            )
                            .store(dst);
                        });
                    }
                }
                key if key == (SCALE as i32) => {
                    {
                        let scale_tool_center_storage = std::pin::pin!(Storage::<12>::new(None));
                        let scale_tool_center = scale_tool_center_storage.create(|dst| {
                            copy_bytes(
                                control_editor_info
                                    .add(CONTROL_EDITOR_INFO_TOOL)
                                    .add(TOOL_CENTER),
                                dst,
                                12,
                            );
                        });
                        if {
                            let tmp_16 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_17 = std::pin::pin!(Storage::<12>::new(None));
                            ((mode as i32) == (SCALE_WHOLE as i32))
                                || !(ffi::get_scale_basis(
                                    tmp_16.create(|dst| {
                                        copy_bytes(
                                            control_editor_info
                                                .add(CONTROL_EDITOR_INFO_CLICKED_POINT),
                                            dst,
                                            12,
                                        );
                                    }),
                                    tmp_17.create(|dst| {
                                        copy_bytes(c.add(COLLISION_HIT_NORMAL), dst, 12);
                                    }),
                                    control_editor_info.add(CONTROL_EDITOR_INFO_BASIS),
                                    scale_tool_center,
                                    obj,
                                    obj.add(OBJECT_BOX),
                                    *control_editor_info
                                        .add(CONTROL_EDITOR_INFO_TOOL)
                                        .add(TOOL_MODE)
                                        .cast::<u32>(),
                                ))
                        } {
                            view::Components::<3>::load(ffi::object_get_translation(obj)).store(
                                control_editor_info
                                    .add(CONTROL_EDITOR_INFO_TOOL)
                                    .add(TOOL_CENTER),
                            );
                        } else {
                            view::Components::<3>::load(scale_tool_center).store(
                                control_editor_info
                                    .add(CONTROL_EDITOR_INFO_TOOL)
                                    .add(TOOL_CENTER),
                            );
                        }
                        // Back to object space
                        let inv_storage = std::pin::pin!(Storage::<64>::new(None));
                        let inv = inv_storage.create(|dst| {
                            ffi::invert(dst, ffi::object_get_transform(obj));
                        });
                        let point_storage = std::pin::pin!(Storage::<12>::new(None));
                        let point = point_storage.create(|dst| {
                            ffi::mat4_star(
                                inv,
                                control_editor_info.add(CONTROL_EDITOR_INFO_CLICKED_POINT),
                            )
                            .store(dst);
                        });
                        let mut point_dist: f32 = 0i32 as f32;
                        *control_editor_info
                            .add(CONTROL_EDITOR_INFO_TOOL)
                            .add(TOOL_CONTROL_VERTEX)
                            .cast::<i32>() = ffi::box_get_nearest_point_index(
                            obj.add(OBJECT_BOX),
                            point,
                            (&raw mut point_dist).cast::<u8>(),
                        );
                        {
                            let tmp_18 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_19 = std::pin::pin!(Storage::<12>::new(None));
                            tmp_19.create(|dst| {
                                ffi::get_scale(
                                    mouseray,
                                    NULL,
                                    false,
                                    tmp_18.create(|dst| {
                                        (view::Components::<3>::splat(0.0f32)).store(dst);
                                    }),
                                    control_editor_info,
                                    control_editor_info.add(CONTROL_EDITOR_INFO_TOOL),
                                    obj,
                                    obj.add(OBJECT_BOX),
                                )
                                .store(dst);
                            });
                        }
                    }
                }
                _ => {
                    if !false {
                        {
                            crate::logging::Line::new(FATAL, b"__", b"map_editor.cpp", 3482)
                                .bytes(b"Failed assert \x22false\x22")
                                .newline();
                        }
                    }
                }
            }
        }
    }
}

// GetMouseTransformation
pub(crate) unsafe extern "C" fn get_mouse_transformation(
    type_value: u32,
    obj: Ptr,
    control_editor_info: Ptr,
    snapping_enabled: bool,
    mouseray: Ptr,
    curr_transform: Ptr,
    cursor: Ptr,
) -> bool {
    unsafe {
        let cam_moved_storage = std::pin::pin!(Storage::<12>::new(None));
        let cam_moved = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            cam_moved_storage.create(|dst| {
                view::Components::<3>::load(tmp.create(|dst| {
                    ffi::camera_get_pos(ffi::active_cameras_get()).store(dst);
                }))
                .sub(view::Components::<3>::load(
                    control_editor_info.add(CONTROL_EDITOR_INFO_START_CAM_POS),
                ))
                .store(dst);
            })
        };
        let cam_corrected_mouseray_storage = std::pin::pin!(Storage::<24>::new(None));
        let cam_corrected_mouseray = cam_corrected_mouseray_storage.create(|dst| {
            ffi::init_line_segment(dst);
        });
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_2.create(|dst| {
                view::Components::<3>::load(mouseray.add(LINE_SEGMENT_START))
                    .sub(view::Components::<3>::load(cam_moved))
                    .store(dst);
            }))
            .store(cam_corrected_mouseray.add(LINE_SEGMENT_START));
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_3.create(|dst| {
                view::Components::<3>::load(mouseray.add(LINE_SEGMENT_END))
                    .sub(view::Components::<3>::load(cam_moved))
                    .store(dst);
            }))
            .store(cam_corrected_mouseray.add(LINE_SEGMENT_END));
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_4.create(|dst| {
                (view::Components::<3>::splat(0.0f32)).store(dst);
            }))
            .store(curr_transform.add(SEPARATED_TRANSFORM_TRANSLATION));
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_5.create(|dst| {
                (view::Components::<3>::splat(1.0f32)).store(dst);
            }))
            .store(curr_transform.add(SEPARATED_TRANSFORM_SCALE));
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
            ffi::quaternion_assign(
                curr_transform.add(SEPARATED_TRANSFORM_ROTATION),
                tmp_6.create(|dst| {
                    ffi::init_quaternion_2(dst);
                }),
            );
        }
        {
            match type_value as i32 {
                key if key == (TRANSLATE as i32) => {
                    {
                        let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_7.create(|dst| {
                            ffi::get_translation(
                                cam_corrected_mouseray,
                                snapping_enabled,
                                cam_moved,
                                control_editor_info,
                                control_editor_info.add(CONTROL_EDITOR_INFO_TOOL),
                                obj,
                            )
                            .store(dst);
                        }))
                        .store(curr_transform.add(SEPARATED_TRANSFORM_TRANSLATION));
                    }
                    {
                        let target = curr_transform.add(SEPARATED_TRANSFORM_TRANSLATION);
                        view::Components::<3>::load(target)
                            .add(view::Components::<3>::load(cam_moved))
                            .store(target)
                    };
                    return view::Components::<3>::load(
                        curr_transform.add(SEPARATED_TRANSFORM_TRANSLATION),
                    )
                    .0 != view::Components::<3>::load(ffi::object_get_translation(obj)).0;
                }
                key if key == (ROTATE as i32) => {
                    {
                        let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::quaternion_assign(
                            curr_transform.add(SEPARATED_TRANSFORM_ROTATION),
                            tmp_8.create(|dst| {
                                get_rotation(
                                    dst,
                                    cam_corrected_mouseray,
                                    snapping_enabled,
                                    cam_moved,
                                    control_editor_info,
                                    control_editor_info.add(CONTROL_EDITOR_INFO_TOOL),
                                    obj,
                                    obj.add(OBJECT_BOX),
                                    cursor,
                                );
                            }),
                        );
                    }
                    {
                        let target = curr_transform.add(SEPARATED_TRANSFORM_TRANSLATION);
                        view::Components::<3>::load(target)
                            .add(view::Components::<3>::load(cam_moved))
                            .store(target)
                    };
                    return ffi::different(
                        curr_transform.add(SEPARATED_TRANSFORM_ROTATION),
                        ffi::object_get_rotation(obj),
                    );
                }
                key if key == (SCALE as i32) => {
                    {
                        let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_9.create(|dst| {
                            ffi::get_scale(
                                cam_corrected_mouseray,
                                curr_transform.add(SEPARATED_TRANSFORM_TRANSLATION),
                                snapping_enabled,
                                cam_moved,
                                control_editor_info,
                                control_editor_info.add(CONTROL_EDITOR_INFO_TOOL),
                                obj,
                                obj.add(OBJECT_BOX),
                            )
                            .store(dst);
                        }))
                        .store(curr_transform.add(SEPARATED_TRANSFORM_SCALE));
                    }
                    {
                        let target = curr_transform.add(SEPARATED_TRANSFORM_TRANSLATION);
                        view::Components::<3>::load(target)
                            .add(view::Components::<3>::load(cam_moved))
                            .store(target)
                    };
                    return view::Components::<3>::load(
                        curr_transform.add(SEPARATED_TRANSFORM_SCALE),
                    )
                    .0 != view::Components::<3>::load(ffi::object_get_scale(obj)).0;
                }
                _ => {
                    crate::logging::Line::new(WARNING, b"__", b"map_editor.cpp", 3512)
                        .bytes(b"Unknown EditorTypes::Tool ")
                        .c_string(editor_types_get_tool_string(type_value))
                        .newline();
                }
            }
        }
        false
    }
}

// EndTransformation
pub(crate) unsafe extern "C" fn end_transformation(
    scenegraph: Ptr,
    _type_value: u32,
    mut control_obj: Ptr,
    control_editor_info: Ptr,
    cursor: Ptr,
) {
    unsafe {
        {
            let range1: Ptr = scenegraph.add(SCENE_GRAPH_OBJECTS);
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
                            ffi::object_handle_transformation_occurred(obj);
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        if control_obj != NULL {
            // turn on camera controls
            if *ffi::active_cameras_get()
                .add(CAMERA_M_CAMERA_OBJECT)
                .cast::<Ptr>()
                != NULL
            {
                ffi::camera_object_ignore_mouse_input(
                    *ffi::active_cameras_get()
                        .add(CAMERA_M_CAMERA_OBJECT)
                        .cast::<Ptr>(),
                    false,
                );
            }
            if (*control_editor_info
                .add(CONTROL_EDITOR_INFO_TOOL)
                .add(TOOL_MODE)
                .cast::<u32>() as i32)
                == (ROTATE_CIRCLE as i32)
            {
                ffi::game_cursor_set_rotation(cursor, 0i32 as f32);
            }
            control_obj = NULL;
        }
    }
}

// MapEditor::UpdateTransformTool
pub(crate) unsafe extern "C" fn map_editor_update_transform_tool(
    this: Ptr,
    scenegraph: Ptr,
    type_value: u32,
    mouseray: Ptr,
    c: Ptr,
    cursor: Ptr,
) {
    unsafe {
        let _p3537 = crate::graphics::frame_timers::zone(c"UpdateTransformTool()");
        let mouse: Ptr = ffi::input_get_mouse(ffi::input_instance());
        let keyboard: Ptr = ffi::input_get_keyboard(ffi::input_instance());
        let mut input_happened: bool = false;
        let mut transformation_happened: bool = false;
        if ((*(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize)).cast::<i32>()
            != 0i32)
            || (*(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), RIGHT as isize)).cast::<i32>()
                != 0i32))
            && !(*(array_element::<1>(mouse.add(MOUSE_MOUSE_DOUBLE_CLICK), LEFT as isize))
                .cast::<bool>())
        {
            if (*this.add(MAP_EDITOR_STATE).cast::<u32>() as i32) == (K_IDLE as i32) {
                if ((ffi::mouse_was_clicked_this_timestep(mouse)
                    && *c.add(COLLISION_HIT).cast::<bool>())
                    && !(*c.add(COLLISION_HIT_WHAT).cast::<Ptr>()).is_null())
                    && (ffi::object_selected(*c.add(COLLISION_HIT_WHAT).cast::<Ptr>()) != 0u32)
                {
                    // We are just starting to drag
                    *this.add(MAP_EDITOR_CONTROL_OBJ).cast::<Ptr>() =
                        *c.add(COLLISION_HIT_WHAT).cast::<Ptr>();
                    input_happened = true;
                    ffi::start_mouse_transformation(
                        type_value,
                        *this.add(MAP_EDITOR_CONTROL_OBJ).cast::<Ptr>(),
                        this.add(MAP_EDITOR_CONTROL_EDITOR_INFO),
                        c,
                        mouseray,
                        cursor,
                    );
                }
            } else {
                // We are continuing to drag
                input_happened = true;
                let snapping_enabled: bool = ffi::key_command_check_down(
                    keyboard,
                    K_SNAP_TRANSFORM as i32,
                    KIMF_LEVEL_EDITOR_GENERAL,
                );
                if !(*this.add(MAP_EDITOR_CONTROL_OBJ).cast::<Ptr>()).is_null() {
                    transformation_happened = ffi::get_mouse_transformation(
                        type_value,
                        *this.add(MAP_EDITOR_CONTROL_OBJ).cast::<Ptr>(),
                        this.add(MAP_EDITOR_CONTROL_EDITOR_INFO),
                        snapping_enabled,
                        mouseray,
                        this.add(MAP_EDITOR_CURR_TOOL_TRANSFORM),
                        cursor,
                    );
                }
            }
        }
        // Apply the transformation
        if input_happened && ((*this.add(MAP_EDITOR_STATE).cast::<u32>() as i32) == (K_IDLE as i32))
        {
            let _p3565 = crate::graphics::frame_timers::zone(c"Starting transform");
            if ffi::key_command_check_down(
                keyboard,
                K_CLONE_TRANSFORM as i32,
                KIMF_LEVEL_EDITOR_GENERAL,
            ) {
                let copy_desc_list_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                let copy_desc_list = copy_desc_list_storage.create(|dst| {
                    ffi::init_vector(dst);
                });
                ffi::actors_editor_copy_selected_entities(scenegraph, copy_desc_list);
                ffi::actors_editor_unlocalize_i_ds(copy_desc_list, scenegraph);
                ffi::map_editor_deselect_all(scenegraph);
                let new_objects_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                let new_objects = new_objects_storage.create(|dst| {
                    ffi::init_vector_2(dst);
                });
                {
                    let range3: Ptr = copy_desc_list;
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
                            let i: Ptr = view::cursor(begin3);
                            {
                                let mut new_entity: Ptr = ffi::create_object_from_desc(i);
                                if !new_entity.is_null() {
                                    ffi::vector_push_back(
                                        new_objects,
                                        (&raw mut new_entity).cast::<u8>(),
                                    );
                                    if (*new_entity.add(OBJECT_PERMISSION_FLAGS).cast::<i32>()
                                        & (CAN_SELECT as i32))
                                        != 0i32
                                    {
                                        ffi::object_select(new_entity, true);
                                    }
                                    if ffi::actors_editor_add_entity_3(
                                        scenegraph, new_entity, NULL, false,
                                    ) {
                                    } else {
                                        {
                                            crate::logging::Line::new(
                                                ERROR,
                                                b"__",
                                                b"map_editor.cpp",
                                                3581,
                                            )
                                            .bytes(
                                                b"Failed to add entity to scenegraph while cloning",
                                            )
                                            .newline();
                                        }
                                        ffi::delete_object(new_entity);
                                    }
                                } else {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"map_editor.cpp",
                                            3585,
                                        )
                                        .bytes(b"Failed to entity")
                                        .newline();
                                    }
                                }
                            }
                        }
                        view::advance_cursor(begin3, 48);
                    }
                }
                {
                    let range3_2: Ptr = new_objects;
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
                            let new_object: Ptr = view::cursor(begin3_2);
                            {
                                ffi::object_receive_object_message(
                                    *new_object.cast::<Ptr>(),
                                    FINALIZE_LOADED_CONNECTIONS,
                                );
                            }
                        }
                        view::advance_cursor(begin3_2, 8);
                    }
                }
            }
            *this.add(MAP_EDITOR_STATE).cast::<u32>() = K_TRANSFORM_DRAG;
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
                            view::Components::<3>::load(ffi::object_get_translation(obj)).store(
                                obj.add(OBJECT_START_TRANSFORM)
                                    .add(SEPARATED_TRANSFORM_TRANSLATION),
                            );
                            ffi::quaternion_assign(
                                obj.add(OBJECT_START_TRANSFORM)
                                    .add(SEPARATED_TRANSFORM_ROTATION),
                                ffi::object_get_rotation(obj),
                            );
                            view::Components::<3>::load(ffi::object_get_scale(obj)).store(
                                obj.add(OBJECT_START_TRANSFORM)
                                    .add(SEPARATED_TRANSFORM_SCALE),
                            );
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
        } else {
            if ((*this.add(MAP_EDITOR_STATE).cast::<u32>() as i32) == (K_TRANSFORM_DRAG as i32))
                && !input_happened
            {
                ffi::end_transformation(
                    scenegraph,
                    type_value,
                    *this.add(MAP_EDITOR_CONTROL_OBJ).cast::<Ptr>(),
                    this.add(MAP_EDITOR_CONTROL_EDITOR_INFO),
                    cursor,
                );
                *this
                    .add(MAP_EDITOR_CONTROL_EDITOR_INFO)
                    .add(CONTROL_EDITOR_INFO_FACE_SELECTED)
                    .cast::<i32>() = 1i32.wrapping_neg();
                *this
                    .add(MAP_EDITOR_CONTROL_EDITOR_INFO)
                    .add(CONTROL_EDITOR_INFO_FACE_DISPLAY)
                    .add(FACE_DISPLAY_FACING)
                    .cast::<bool>() = false;
                *this
                    .add(MAP_EDITOR_CONTROL_EDITOR_INFO)
                    .add(CONTROL_EDITOR_INFO_FACE_DISPLAY)
                    .add(FACE_DISPLAY_PLANE)
                    .cast::<bool>() = false;
                *this.add(MAP_EDITOR_STATE).cast::<u32>() = K_IDLE;
                ffi::map_editor_queue_save_history_state(this);
                ffi::scene_graph_update_physics_transforms(
                    *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                );
            } else {
                if ((*this.add(MAP_EDITOR_STATE).cast::<u32>() as i32) == (K_TRANSFORM_DRAG as i32))
                    && transformation_happened
                {
                    let moved_objects_storage =
                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                    let moved_objects = moved_objects_storage.create(|dst| {
                        ffi::init_vector_3(dst);
                    });
                    let _p3608 = crate::graphics::frame_timers::zone(c"Updating transform");
                    {
                        let range4: Ptr = scenegraph.add(SCENE_GRAPH_OBJECTS);
                        let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4 = begin4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range4).first);
                        });
                        let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4 = end4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range4).last);
                        });
                        while view::cursor(begin4) != view::cursor(end4) {
                            {
                                let obj_2: Ptr = *view::cursor(begin4).cast::<Ptr>();
                                {
                                    if ffi::object_selected(obj_2) != 0u32 {
                                        {
                                            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                                            ffi::object_set_translation(
                                                obj_2,
                                                tmp_3.create(|dst| {
                                                    view::Components::<3>::load(
                                                        obj_2
                                                            .add(OBJECT_START_TRANSFORM)
                                                            .add(SEPARATED_TRANSFORM_TRANSLATION),
                                                    )
                                                    .add(view::Components::<3>::load(
                                                        this.add(MAP_EDITOR_CURR_TOOL_TRANSFORM)
                                                            .add(SEPARATED_TRANSFORM_TRANSLATION),
                                                    ))
                                                    .store(dst);
                                                }),
                                            );
                                        }
                                        {
                                            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                                            ffi::object_set_rotation(
                                                obj_2,
                                                tmp_4.create(|dst| {
                                                    ffi::star_3(
                                                        dst,
                                                        this.add(MAP_EDITOR_CURR_TOOL_TRANSFORM)
                                                            .add(SEPARATED_TRANSFORM_ROTATION),
                                                        obj_2
                                                            .add(OBJECT_START_TRANSFORM)
                                                            .add(SEPARATED_TRANSFORM_ROTATION),
                                                    );
                                                }),
                                            );
                                        }
                                        {
                                            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                                            ffi::object_set_scale(
                                                obj_2,
                                                tmp_5.create(|dst| {
                                                    view::Components::<3>::load(
                                                        this.add(MAP_EDITOR_CURR_TOOL_TRANSFORM)
                                                            .add(SEPARATED_TRANSFORM_SCALE),
                                                    )
                                                    .mul(view::Components::<3>::load(
                                                        obj_2
                                                            .add(OBJECT_START_TRANSFORM)
                                                            .add(SEPARATED_TRANSFORM_SCALE),
                                                    ))
                                                    .store(dst);
                                                }),
                                            );
                                        }
                                        ffi::object_handle_transformation_occurred(obj_2);
                                        {
                                            let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
                                            ffi::vector_push_back_2(
                                                moved_objects,
                                                tmp_6.put(ffi::object_get_id(obj_2)),
                                            );
                                        }
                                    }
                                }
                            }
                            view::advance_cursor(begin4, 8);
                        }
                    }
                    if !(view::elements::<4>(moved_objects).is_empty()) {
                        let _p3620 =
                            crate::graphics::frame_timers::zone(c"Send moved_objects message");
                        let oss_storage = std::pin::pin!(Storage::<376>::new(Some(
                            ffi::drop_basic_ostringstream
                        )));
                        let oss = oss_storage.create(|dst| {
                            ffi::init_basic_ostringstream(dst);
                        });
                        ffi::std_append(oss, c_text(c"moved_objects"));
                        {
                            let range5: Ptr = moved_objects;
                            let begin5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin5 = begin5_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range5).first);
                            });
                            let end5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end5 = end5_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range5).last);
                            });
                            while view::cursor(begin5) != view::cursor(end5) {
                                {
                                    let moved_object: i32 = *view::cursor(begin5).cast::<i32>();
                                    {
                                        ffi::basic_ostream_append(
                                            ffi::std_append(oss, c_text(c" ")),
                                            moved_object,
                                        );
                                    }
                                }
                                view::advance_cursor(begin5, 4);
                            }
                        }
                        {
                            let tmp_7 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::level_message(
                                *((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_LEVEL))
                                .cast::<Ptr>(),
                                tmp_7.create(|dst| {
                                    ffi::basic_ostringstream_str(dst, oss);
                                }),
                            );
                        }
                    }
                }
            }
        }
    }
}

// IsBeingMoved
pub(crate) unsafe extern "C" fn is_being_moved(map_editor: Ptr, object: Ptr) -> bool {
    unsafe {
        if !(*object.add(OBJECT_PARENT).cast::<Ptr>()).is_null()
            && ffi::is_being_moved(map_editor, *object.add(OBJECT_PARENT).cast::<Ptr>())
        {
            true
        } else {
            ((*map_editor.add(MAP_EDITOR_STATE).cast::<u32>() as i32) == (K_TRANSFORM_DRAG as i32))
                && (*map_editor.add(MAP_EDITOR_CONTROL_OBJ).cast::<Ptr>() == object)
        }
    }
}

// MapEditor::AddColorToHistory
pub(crate) unsafe extern "C" fn map_editor_add_color_to_history(
    this: Ptr,
    mut color: crate::view::Components<4>,
) {
    let color = (&raw mut color).cast::<u8>();
    unsafe {
        view::Components::<4>::load(color).store(this.add(MAP_EDITOR_COLOR_HISTORY_CANDIDATE));
        *this.add(MAP_EDITOR_COLOR_HISTORY_COUNTDOWN).cast::<i32>() = 5i32;
    }
}

// MapEditor::GameplayObjectsEnabled
pub(crate) unsafe extern "C" fn map_editor_gameplay_objects_enabled(this: Ptr) -> bool {
    unsafe { *this.add(MAP_EDITOR_GAMEPLAY_OBJECTS_ENABLED).cast::<bool>() }
}

// MapEditor::CreateObjectFromHost
pub(crate) unsafe extern "C" fn map_editor_create_object_from_host(
    this: Ptr,
    path: Ptr,
    pos: Ptr,
    host_id: i32,
    stripped_npc: bool,
) -> bool {
    unsafe {
        let ret_val: i32 = ffi::map_editor_load_entities_from_file(this, path);
        if stripped_npc {
            // Match the host's generated character template. Loading the full
            // authored prefab would add phantom armor, weapons and story links
            // that the host deliberately omitted from this reinforcement.
            let actor_storage = std::pin::pin!(Storage::<8>::new(None));
            let actor = {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<1>::new(None));
                actor_storage.create(|dst| {
                    ffi::std_find_if(
                        dst,
                        tmp.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::elements::<48>(this.add(MAP_EDITOR_ADD_DESC_LIST)).first,
                            );
                        }),
                        tmp_2.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::elements::<48>(this.add(MAP_EDITOR_ADD_DESC_LIST)).last,
                            );
                        }),
                        tmp_3.create(|dst| {
                            {
                                zero_bytes(dst, 1);
                            };
                        }),
                    );
                })
            };
            if {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(actor)
                    == view::cursor(tmp_4.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<48>(this.add(MAP_EDITOR_ADD_DESC_LIST)).last,
                        );
                    }))
            } {
                return false;
            }
            let clean_storage =
                std::pin::pin!(Storage::<48>::new(Some(ffi::drop_entity_description)));
            let clean = clean_storage.create(|dst| {
                ffi::init_entity_description_2(dst, view::cursor(actor));
            });
            ffi::vector_clear_4(clean.add(ENTITY_DESCRIPTION_CHILDREN));
            {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<1>::new(None));
                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                tmp_12.create(|dst| {
                    ffi::vector_erase_2(
                        dst,
                        clean.add(ENTITY_DESCRIPTION_FIELDS),
                        tmp_9.create(|dst| {
                            ffi::init_normal_iterator_2(
                                dst,
                                tmp_8.create(|dst| {
                                    ffi::std_remove_if(
                                        dst,
                                        tmp_5.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<32>(
                                                    clean.add(ENTITY_DESCRIPTION_FIELDS),
                                                )
                                                .first,
                                            );
                                        }),
                                        tmp_6.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<32>(
                                                    clean.add(ENTITY_DESCRIPTION_FIELDS),
                                                )
                                                .last,
                                            );
                                        }),
                                        tmp_7.create(|dst| {
                                            {
                                                zero_bytes(dst, 1);
                                            };
                                        }),
                                    );
                                }),
                            );
                        }),
                        tmp_11.create(|dst| {
                            ffi::init_normal_iterator_2(
                                dst,
                                tmp_10.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<32>(clean.add(ENTITY_DESCRIPTION_FIELDS))
                                            .last,
                                    );
                                }),
                            );
                        }),
                    );
                });
            }
            {
                let tmp_13 = std::pin::pin!(Storage::<1>::new(None));
                ffi::entity_description_add_bool(clean, EDF_IS_PLAYER, tmp_13.put(false));
            }
            ffi::vector_assign(this.add(MAP_EDITOR_ADD_DESC_LIST), 1i32 as u64, clean);
            *this.add(MAP_EDITOR_CREATE_AS_PREFAB).cast::<bool>() = false;
        }
        {
            let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_15 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            tmp_15.create(|dst| {
                ffi::actors_editor_add_entities_at_position_2(
                    dst,
                    this.add(MAP_EDITOR_ADD_DESC_LIST_SOURCE),
                    *this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>(),
                    this.add(MAP_EDITOR_ADD_DESC_LIST),
                    tmp_14.create(|dst| {
                        copy_bytes(pos, dst, 12);
                    }),
                    *this.add(MAP_EDITOR_CREATE_AS_PREFAB).cast::<bool>(),
                    host_id,
                );
            });
        }
        ret_val == 0i32
    }
}
pub(crate) unsafe extern "C" fn map_editor_create_object_from_host_callback(
    _environment: Ptr,
    desc: Ptr,
) -> bool {
    unsafe { (ffi::get_type_from_desc(desc) as i32) == (MOVEMENT_OBJECT as i32) }
}
pub(crate) unsafe extern "C" fn map_editor_create_object_from_host_callback_2(
    _environment: Ptr,
    field: Ptr,
) -> bool {
    unsafe {
        {
            ((((*field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>()
                == (EDF_IS_PLAYER as i32))
                || (*field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>()
                    == (EDF_CONNECTIONS as i32)))
                || (*field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>()
                    == (EDF_CONNECTIONS_FROM as i32)))
                || (*field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>()
                    == (EDF_ITEM_CONNECTIONS as i32)))
                || (*field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>()
                    == (EDF_ENV_OBJECT_ATTACH as i32))
        }
    }
}

// MapEditor::ExitTerrainPreviewMode
pub(crate) unsafe extern "C" fn map_editor_exit_terrain_preview_mode(this: Ptr) {
    unsafe {
        if *this.add(MAP_EDITOR_TERRAIN_PREVIEW_MODE).cast::<bool>() {
            if !(*((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                .add(SCENE_GRAPH_TERRAIN_OBJECT))
            .cast::<Ptr>())
            .is_null()
            {
                *((*((*this.add(MAP_EDITOR_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_TERRAIN_OBJECT))
                .cast::<Ptr>())
                .add(TERRAIN_OBJECT_PREVIEW_MODE))
                .cast::<bool>() = false;
            }
            *this.add(MAP_EDITOR_TERRAIN_PREVIEW_MODE).cast::<bool>() = false;
        }
    }
}

pub(crate) unsafe extern "C" fn history_save_pending(this: Ptr) -> bool {
    unsafe { this.add(MAP_EDITOR_SAVE_COUNTDOWN).cast::<i32>().read() > 0 }
}

fn get_tool_mode_string(value: u32) -> Ptr {
    c_text(match value {
        SCALE_WHOLE => c"SCALE_WHOLE",
        SCALE_PLANE => c"SCALE_PLANE",
        SCALE_NORMAL => c"SCALE_NORMAL",
        TRANSLATE_CAMERA_PLANE => c"TRANSLATE_CAMERA_PLANE",
        TRANSLATE_FACE_PLANE => c"TRANSLATE_FACE_PLANE",
        TRANSLATE_FACE_NORMAL => c"TRANSLATE_FACE_NORMAL",
        ROTATE_SPHERE => c"ROTATE_SPHERE",
        ROTATE_CIRCLE => c"ROTATE_CIRCLE",
        _ => c"(unknown tool mode string value)",
    })
}

fn editor_types_get_tool_string(value: u32) -> Ptr {
    c_text(match value {
        ADD_ONCE => c"ADD_ONCE",
        TRANSLATE => c"TRANSLATE",
        SCALE => c"SCALE",
        ROTATE => c"ROTATE",
        OMNI => c"OMNI",
        NO_TOOL => c"NO_TOOL",
        CONNECT => c"CONNECT",
        DISCONNECT => c"DISCONNECT",
        _ => c"(unknown tool type)",
    })
}

pub(crate) unsafe extern "C" fn color_history(dst: Ptr, editor: Ptr, index: i32) {
    unsafe {
        if (0..20).contains(&index) {
            dst.copy_from(
                editor.add(MAP_EDITOR_COLOR_HISTORY + index as usize * 16),
                16,
            );
        } else {
            dst.write_bytes(0, 16);
        }
    }
}
