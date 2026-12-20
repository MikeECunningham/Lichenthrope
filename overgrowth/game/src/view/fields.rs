//! Shared views of live engine state. Every field is checked
//! against the matching SDK header by the layout assertions under abi/.
//! An address refers directly to the member. A pointer read loads the
//! member itself, so it can be null even when the containing object exists.
use crate::Ptr;

macro_rules! read {
    ($name:ident, $field:ident, $offset:literal, $ty:ty) => {
        #[inline]
        pub(crate) unsafe extern "C" fn $name(object: Ptr) -> $ty {
            const $field: usize = $offset;
            unsafe { object.add($field).cast::<$ty>().read() }
        }
    };
}
macro_rules! address {
    ($name:ident, $field:ident, $offset:literal) => {
        #[inline]
        pub(crate) unsafe extern "C" fn $name(object: Ptr) -> Ptr {
            const $field: usize = $offset;
            unsafe { object.add($field) }
        }
    };
}

address!(attack_asset, ATTACK_SCRIPT_GETTER_ATTACK_REF, 0);
address!(challenge_data, CHALLENGE_STATE_SNAPSHOT, 0);

// Camera
read!(camera_get_camera_object, CAMERA_M_CAMERA_OBJECT, 1240, Ptr);
read!(camera_view_locked, CAMERA_VIEW_LOCKED, 0, bool);

// Engine
read!(engine_cursor_visible, ENGINE_CURSOR, 15112, bool);
read!(
    engine_game_speed,
    ENGINE_CURRENT_GLOBAL_SCALE_MULT,
    20644,
    f32
);
read!(engine_is_level_loaded, ENGINE_LEVEL_LOADED, 20564, bool);
read!(
    engine_rendered_view_count,
    ENGINE_RENDERED_VIEW_COUNT,
    20572,
    u32
);

// Graphics
address!(graphics_current_gl_state, GRAPHICS_CURRENT_GL_STATE, 12);
address!(
    graphics_current_render_target,
    GRAPHICS_CURRENT_TARGET,
    1600
);
address!(graphics_features, GRAPHICS_FEATURES, 1);

// GraphicsFeatures
read!(
    graphics_features_frame_buffer_fsaa_enabled,
    GRAPHICS_FEATURES_FRAME_BUFFER_FSAA_ENABLED,
    1,
    bool
);
read!(
    graphics_features_hdr_enable,
    GRAPHICS_FEATURES_HDR_ENABLE,
    0,
    bool
);

// Graphics
read!(graphics_media_mode, GRAPHICS_MEDIA_MODE, 52, bool);
read!(
    graphics_scissor_test_enabled,
    GRAPHICS_SCISSOR_TEST_ENABLED,
    50,
    bool
);

// InputGeom
read!(input_geom_get_chunky_mesh, INPUT_GEOM_M_CHUNKY_MESH, 0, Ptr);
read!(
    input_geom_get_convex_volume_count,
    INPUT_GEOM_M_VOLUME_COUNT,
    59524,
    i32
);
address!(input_geom_get_convex_volumes, INPUT_GEOM_M_VOLUMES, 18564);
read!(input_geom_get_mesh, INPUT_GEOM_M_MESH, 8, Ptr);
address!(input_geom_get_mesh_bounds_max, INPUT_GEOM_M_MESH_B_MAX, 28);
address!(input_geom_get_mesh_bounds_min, INPUT_GEOM_M_MESH_B_MIN, 16);
address!(
    input_geom_get_off_mesh_connection_areas,
    INPUT_GEOM_M_OFF_MESH_CON_AREAS,
    14976
);
read!(
    input_geom_get_off_mesh_connection_count,
    INPUT_GEOM_M_OFF_MESH_CON_COUNT,
    18560,
    i32
);
address!(
    input_geom_get_off_mesh_connection_dirs,
    INPUT_GEOM_M_OFF_MESH_CON_DIRS,
    14464
);
address!(
    input_geom_get_off_mesh_connection_flags,
    INPUT_GEOM_M_OFF_MESH_CON_FLAGS,
    15488
);
address!(
    input_geom_get_off_mesh_connection_id,
    INPUT_GEOM_M_OFF_MESH_CON_ID,
    16512
);
address!(
    input_geom_get_off_mesh_connection_rads,
    INPUT_GEOM_M_OFF_MESH_CON_RADS,
    12416
);
address!(
    input_geom_get_off_mesh_connection_verts,
    INPUT_GEOM_M_OFF_MESH_CON_VERTS,
    128
);

// Input
read!(input_get_num_local_players, INPUT_NUM_PLAYERS, 4408, u32);
read!(
    input_last_controller_button_instance,
    INPUT_LAST_CONTROLLER_BUTTON_INSTANCE,
    4476,
    i32
);
read!(
    input_last_controller_button_time,
    INPUT_LAST_CONTROLLER_BUTTON_TIME,
    4480,
    f32
);
read!(
    input_local_keyboard_player_index,
    INPUT_KEYBOARD_LOCAL_PLAYER,
    4412,
    i32
);

// ItemObject
address!(
    item_object_color_texture_ref,
    ITEM_OBJECT_COLOR_TEXTURE_REF,
    2096
);

// ItemObjectScriptReader
read!(
    item_object_script_reader_get,
    ITEM_OBJECT_SCRIPT_READER_OBJ,
    8,
    Ptr
);

// LevelSet
address!(level_set_level_paths, LEVEL_SET_LEVEL_PATHS, 56);

// MapEditor
read!(
    map_editor_get_scene_graph,
    MAP_EDITOR_SCENEGRAPH,
    22952,
    Ptr
);
read!(
    map_editor_get_terrain_preview_mode,
    MAP_EDITOR_TERRAIN_PREVIEW_MODE,
    23164,
    bool
);

// MovementObject
address!(
    movement_object_get_actor_script,
    MOVEMENT_OBJECT_ACTOR_SCRIPT_PATH,
    2248
);
address!(
    movement_object_get_current_control_script,
    MOVEMENT_OBJECT_CURRENT_CONTROL_SCRIPT_PATH,
    2216
);
address!(
    movement_object_get_npc_object_script,
    MOVEMENT_OBJECT_OBJECT_NPC_SCRIPT_PATH,
    1232
);
address!(
    movement_object_get_pc_object_script,
    MOVEMENT_OBJECT_OBJECT_PC_SCRIPT_PATH,
    1264
);

// Object
address!(object_get_script_params, OBJECT_SP, 360);

// Online
read!(online_build_session, ONLINE_BUILD_SESSION, 4808, bool);
read!(online_coop_cutscene, ONLINE_COOP_CUTSCENE, 6041, bool);
read!(online_lobby_ai_style, ONLINE_LOBBY_AI_STYLE, 6592, i32);
read!(
    online_lobby_allow_all_pause,
    ONLINE_LOBBY_ALLOW_ALL_PAUSE,
    6589,
    bool
);
read!(
    online_lobby_allow_latecomers,
    ONLINE_LOBBY_ALLOW_LATECOMERS,
    6985,
    bool
);
read!(
    online_lobby_auto_admission,
    ONLINE_LOBBY_AUTO_ADMISSION,
    6984,
    bool
);
read!(online_lobby_build, ONLINE_LOBBY_BUILD, 6816, bool);
address!(online_lobby_campaign, ONLINE_LOBBY_CAMPAIGN, 6856);
read!(
    online_lobby_force_teams,
    ONLINE_LOBBY_FORCE_TEAMS,
    6597,
    bool
);
read!(
    online_lobby_host_controls_teams,
    ONLINE_LOBBY_HOST_CONTROLS_TEAMS,
    6598,
    bool
);
read!(
    online_lobby_host_player_id,
    ONLINE_LOBBY_AUTHORITY,
    6600,
    u32
);
read!(online_lobby_layout, ONLINE_LOBBY_LAYOUT, 6920, u32);
address!(online_lobby_map, ONLINE_LOBBY_MAP, 6888);
address!(online_lobby_mode, ONLINE_LOBBY_MODE, 6824);
read!(online_lobby_waiting, ONLINE_LOBBY_WAITING, 6576, bool);
read!(
    online_remote_cutscene_active,
    ONLINE_REMOTE_CUTSCENE_ACTIVE,
    6040,
    bool
);
read!(
    online_save_request_from,
    ONLINE_SAVE_REQUEST_FROM,
    4724,
    i32
);
read!(
    online_single_player_run,
    ONLINE_SINGLE_PLAYER_RUN,
    6578,
    bool
);
read!(
    online_single_player_setup,
    ONLINE_SINGLE_PLAYER_SETUP,
    6577,
    bool
);
read!(online_time_frozen, ONLINE_TIME_FROZEN, 4480, bool);

// ScriptableUI
read!(
    scriptable_ui_is_initialized,
    SCRIPTABLE_UI_INITIALIZED,
    26,
    bool
);
pub(crate) unsafe extern "C" fn graphics_features_set_hdr_enable(features: Ptr, enabled: bool) {
    unsafe {
        features.add(0).cast::<bool>().write(enabled);
    }
}
pub(crate) unsafe extern "C" fn graphics_features_set_frame_buffer_fsaa_enabled(
    features: Ptr,
    enabled: bool,
) {
    unsafe {
        features.add(1).cast::<bool>().write(enabled);
    }
}

// Setters touch exactly the checked primitive field. They are not used for
// virtual calls or any setter that runs game logic or retains references.
macro_rules! write {
    ($name:ident, $field:ident, $offset:literal, $ty:ty) => {
        #[inline]
        pub(crate) unsafe extern "C" fn $name(object: Ptr, value: $ty) {
            const $field: usize = $offset;
            unsafe { object.add($field).cast::<$ty>().write(value) }
        }
    };
    ($name:ident, $field:ident, $offset:literal) => {
        #[inline]
        pub(crate) unsafe extern "C" fn $name(object: Ptr) {
            const $field: usize = $offset;
            unsafe { object.add($field).cast::<bool>().write(true) }
        }
    };
}

read!(
    ah_floating_element_get_element,
    AH_FLOATING_ELEMENT_ELEMENT,
    8,
    Ptr
);
address!(
    ah_floating_element_centering,
    AH_FLOATING_ELEMENT_CENTER,
    16
);
read!(
    as_debugger_get_current_line,
    AS_DEBUGGER_CURRENT_LINE,
    4280,
    i32
);
address!(
    animation_client_get_retarget_new,
    ANIMATION_CLIENT_RETARGET_NEW,
    2752
);
read!(atlas_node_tree_get_node_root, ATLAS_NODE_TREE_ROOT, 8, Ptr);
read!(
    attack_script_getter_mirror,
    ATTACK_SCRIPT_GETTER_MIRROR,
    16,
    bool
);
address!(average_color_color, AVERAGE_COLOR_COLOR, 60);
pub(crate) unsafe fn buffer_extrapolating(p: crate::Ptr) -> bool {
    unsafe { (*p.cast::<crate::snapshot::buffer::Buffer>()).extrapolating() }
}
pub(crate) unsafe fn buffer_render_src_ms(p: crate::Ptr) -> f64 {
    unsafe { (*p.cast::<crate::snapshot::buffer::Buffer>()).source_ms() }
}
address!(
    debug_draw_element_get_lifespan,
    DEBUG_DRAW_ELEMENT_LIFESPAN,
    8
);
address!(
    detail_object_surface_drawn_transforms,
    DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCE_TRANSFORMS,
    24
);
read!(
    detail_object_surface_batch_height,
    DETAIL_OBJECT_SURFACE_BATCH_HEIGHT,
    52,
    f32
);
read!(
    detail_object_surface_detail_model_id,
    DETAIL_OBJECT_SURFACE_DETAIL_MODEL_ID,
    128,
    i32
);
read!(
    detail_object_surface_view_dist,
    DETAIL_OBJECT_SURFACE_VIEW_DIST,
    1400,
    f32
);
read!(
    dynamic_light_object_light_id,
    DYNAMIC_LIGHT_OBJECT_LIGHT_ID,
    648,
    i32
);
write!(
    engine_set_forced_split_screen_mode,
    ENGINE_FORCED_SPLIT_SCREEN_MODE,
    40, u32
);
address!(
    env_object_detail_object_surfaces,
    ENV_OBJECT_DETAIL_OBJECT_SURFACES,
    1120
);
read!(
    expanded_zip_file_get_num_entries,
    EXPANDED_ZIP_FILE_NUM_ENTRIES,
    24,
    u32
);
write!(game_cursor_set_rotation, GAME_CURSOR_M_ROTATION, 192, f32);
write!(graphics_set_media_mode, GRAPHICS_MEDIA_MODE, 52, bool);
read!(heightmap_image_width, HEIGHTMAP_IMAGE_WIDTH, 4, i32);
read!(heightmap_image_checksum, HEIGHTMAP_IMAGE_CHECKSUM, 12, u16);
address!(heightmap_image_path, HEIGHTMAP_IMAGE_REL_PATH, 40);
address!(hotspot_get_script_file, HOTSPOT_M_SCRIPT_FILE, 800);
write!(imui_text_set_render_flags, IMUI_TEXT_RENDER_FLAGS, 156, i32);
write!(
    input_set_keyboard_menu_navigation_shared,
    INPUT_KEYBOARD_MENU_SHARED,
    4472, bool
);
write!(
    input_set_mouse_sensitivity,
    INPUT_MOUSE_SENSITIVITY,
    5568, f32
);
read!(joystick_last_menu_press, JOYSTICK_LAST_MENU_PRESS, 336, u64);
write!(object_set_enabled, OBJECT_ENABLED, 45, bool);
write!(online_build_on_load, ONLINE_BUILD_ON_LOAD, 4752);
read!(
    editor_transform_change_target,
    EDITOR_TRANSFORM_CHANGE_ID,
    8,
    i32
);
read!(process_handle_idle, PROCESS_HANDLE_IDLE, 0, bool);
read!(
    shader_uniform_type_as_shader_uniform_type_type,
    SHADER_UNIFORM_TYPE_VALUE,
    0,
    u32
);
read!(skeleton_asset_checksum, SKELETON_ASSET_CHECKSUM, 392, u16);
read!(
    sound_group_info_get_num_variants,
    SOUND_GROUP_INFO_NUM_VARIANTS,
    56,
    i32
);
read!(sound_group_info_get_delay, SOUND_GROUP_INFO_DELAY, 60, f32);
read!(
    sound_group_info_get_volume,
    SOUND_GROUP_INFO_VOLUME,
    64,
    f32
);
read!(
    sound_group_info_get_max_distance,
    SOUND_GROUP_INFO_MAX_DISTANCE,
    68,
    f32
);
write!(tile_mesh_set_context, TILE_MESH_M_CTX, 160, Ptr);
read!(
    tile_mesh_get_nav_mesh_query,
    TILE_MESH_M_NAV_QUERY,
    184,
    Ptr
);
read!(basic_link_get_discard, BASIC_LINK_DISCARD, 160, bool);
write!(basic_link_signal_discard, BASIC_LINK_DISCARD, 160);
read!(
    rc_mesh_loader_obj_get_verts,
    RC_MESH_LOADER_OBJ_M_VERTS,
    40,
    Ptr
);
read!(
    rc_mesh_loader_obj_get_tris,
    RC_MESH_LOADER_OBJ_M_TRIS,
    48,
    Ptr
);
read!(
    rc_mesh_loader_obj_get_vert_count,
    RC_MESH_LOADER_OBJ_M_VERT_COUNT,
    64,
    i32
);
read!(
    rc_mesh_loader_obj_get_tri_count,
    RC_MESH_LOADER_OBJ_M_TRI_COUNT,
    68,
    i32
);
